//! Bind the measured lane to the actual colliders built by the city.
//! No second copy of the ground, synthetic door slab, log pile or sill.
use super::*;
use std::collections::BTreeSet;
use std::sync::OnceLock;

const RISER: u32 = 0x5000_0000;

pub(super) fn original() -> CollisionWorld {
    static BASE: OnceLock<CollisionWorld> = OnceLock::new();
    let base = BASE.get_or_init(crate::city::built_collision_world);
    let world = CollisionWorld {
        boxes: base.boxes.clone(),
        convex_prisms: base
            .convex_prisms
            .iter()
            .map(|p| SolidConvexPrism {
                min_y: p.min_y,
                max_y: p.max_y,
                planes: p.planes.clone(),
                footprint: p.footprint.clone(),
            })
            .collect(),
    };
    assert_eq!(
        world
            .solid_footprints_in_band(WALK_BAND_LO, WALK_BAND_HI)
            .len(),
        1848
    );
    world
}

fn assigned(id: g::SolidId) -> g::Owner {
    g::Owner { id, support: None }
}

fn landmark(body: SolidBox) -> Option<(u32, f32)> {
    // The exported contour indices are checked against the real walking
    // band below. Three uninterrupted spans border the delivered DryCut.
    let corners = [body.min.x, body.min.z, body.max.x, body.max.z].map(f32::to_bits);
    let id = match corners {
        [0xc35aa666, 0xc3246666, 0xc35a599a, 0xc2b98a79] => 178,
        [0xc35aa666, 0xc2a55e41, 0xc35a599a, 0xc23d3333] => 179,
        [0xc350a666, 0xc2c0cccd, 0xc350599a, 0xbfc2394d] => 202,
        _ => return None,
    };
    assert_eq!(body.min.y, 0.);
    assert_eq!(body.max.y, 0.25 - 0.01);
    Some((id, if id == 202 { body.min.x } else { body.max.x }))
}

// Cut the existing riser in Z at actual delivered stations, never in X.
// Only the part overlooking the trial is fitted. The vertical side remains
// physical and no tread or walking link is created.
fn riser(
    world: &mut CollisionWorld,
    surface: &StreetSurface,
    caps: &mut Vec<g::Cap>,
    id: u32,
    x: f32,
    old: SolidBox,
) {
    let patch = |p: &[f32; 3]| p[0] == x && old.min.z <= p[2] && p[2] <= old.max.z;
    let mut samples = Vec::new();
    for triangle in surface
        .triangles()
        .iter()
        .filter(|t| t.patch == 31 && t.support == STREET)
    {
        samples.extend(
            triangle
                .corners
                .map(|i| surface.vertices()[i as usize])
                .into_iter()
                .filter(patch)
                .map(|p| (p[2], p[1])),
        );
    }
    let xs = [old.min.x, old.max.x];
    // Include a true end of a stone when it falls within a longer edge.
    for z in [old.min.z, old.max.z] {
        if !samples.iter().any(|p| p.0 == z)
            && let Some(h) = surface.point_on(STREET, [f64::from(x), f64::from(z)])
        {
            samples.push((z, h.world_y as f32));
        }
    }
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    samples.dedup();
    assert!(samples.len() > 1, "unbound riser {id}");
    let first = samples[0].0;
    let last = samples.last().unwrap().0;
    if id == 179 || id == 202 {
        assert_eq!(last, -53.125)
    }
    if first > old.min.z {
        let mut lead = old;
        lead.max.z = first;
        world.boxes.push(lead);
    }
    for (i, p) in samples.windows(2).enumerate() {
        let (a, base_a) = p[0];
        let (b, base_b) = p[1];
        assert!(a < b);
        let y = base_a + old.max.y;
        let z = base_b + old.max.y;
        let collider = g::Collider::Box(world.boxes.len());
        let solid = g::SolidId(RISER + (id << 12) + u32::try_from(i).unwrap());
        assert!(i < 4096);
        let min = Vec3::new(xs[0], base_a.min(base_b), a);
        let max = Vec3::new(xs[1], y.max(z), b);
        world.boxes.push(SolidBox { min, max });
        let corners = |u, v| [[xs[1], u, a], [xs[1], v, b], [xs[0], v, b], [xs[0], u, a]];
        caps.push(g::Cap {
            collider,
            solid,
            bottom: corners(base_a, base_b),
            top: corners(y, z),
        });
    }
    if last < old.max.z {
        let mut tail = old;
        tail.min.z = last;
        world.boxes.push(tail);
    }
    eprintln!(
        "M2_KERB contour={id} x={x} z=[{first},{last}] parts={}",
        samples.len() - 1
    );
}

pub(super) fn prepare(site: &city::Site) -> (CollisionWorld, g::Bindings) {
    let mut world = original();
    let mut assigned_boxes = Vec::new();
    let mut caps = Vec::new();
    let mut ground = 0;
    let mut balcony = 0;
    let mut store = 0;
    let mut marked = BTreeSet::new();
    let mut contour = 0;
    for mut body in std::mem::take(&mut world.boxes) {
        if [body.min, body.max] == site.ground_box {
            ground += 1;
            continue;
        }
        let number = contour;
        if body.min.y <= WALK_BAND_HI && body.max.y >= WALK_BAND_LO {
            contour += 1
        }
        if let Some((id, x)) = landmark(body) {
            assert_eq!(id, number);
            assert!(marked.insert(id));
            riser(&mut world, &site.street, &mut caps, id, x, body);
            continue;
        }
        let key = g::Collider::Box(world.boxes.len());
        if [body.min, body.max] == site.balcony {
            balcony += 1;
            body.min.y += site.balcony_lift;
            body.max.y += site.balcony_lift;
            assigned_boxes.push((key, g::SolidId(city::BALCONY)));
        } else if body.min == Vec3::new(-357., 8.5, -135.5)
            && body.max == Vec3::new(-350., 19., -53.5)
        {
            store += 1;
            assert_eq!(site.store.bottom_y, body.min.y + site.gate.bottom_y);
            assert_eq!(site.store.top_y, body.max.y + site.gate.bottom_y);
            body.min.y = site.store.bottom_y;
            body.max.y = site.store.top_y;
            assigned_boxes.push((key, g::SolidId::try_from(site.store.solid.0).unwrap()));
        }
        world.boxes.push(body);
    }
    assert_eq!((ground, balcony, store), (1, 1, 1));
    assert_eq!(marked, BTreeSet::from([178, 179, 202]));
    let mut shell_ids = BTreeSet::new();
    for h in &site.shells {
        let mut counts = 0;
        assert!(shell_ids.insert(h.id));
        for (i, p) in world.convex_prisms.iter_mut().enumerate() {
            if h.polygon.len() == p.footprint.len()
                && p.footprint.iter().all(|v| h.polygon.contains(v))
            {
                counts += 1;
                p.min_y = (p.min_y + h.lift).min(h.bottom);
                p.max_y += h.lift;
                assigned_boxes.push((g::Collider::Prism(i), g::SolidId(h.id)));
            }
        }
        assert_eq!(counts, 1, "shell {:x} {:?}", h.id, h.polygon);
    }
    assert_eq!(
        shell_ids.len(),
        match site.scope {
            city::Scope::Control => 13,
            city::Scope::Display => 16,
        }
    );
    let mut bindings = g::Bindings::new(&site.street, &world, |_| false).unwrap();
    bindings.classify(|_| g::Below::Solid);
    for (key, id) in assigned_boxes {
        bindings.bind(key, assigned(id)).unwrap();
    }
    for cap in &caps {
        bindings.bind(cap.collider, assigned(cap.solid)).unwrap();
    }
    bindings.set_caps(&world, &caps).unwrap();
    let id = g::SolidId::try_from(site.gate.solid.0).unwrap();
    assert_eq!(u64::from(id), site.gate.solid.0);
    bindings.bind(g::Collider::Active(0), assigned(id)).unwrap();
    eprintln!(
        "M2_OBSTACLES {:?} ground_removed={ground} shell_count={} balcony={balcony} store={store} caps={} boxes={} prisms={}",
        site.profile,
        shell_ids.len(),
        caps.len(),
        world.boxes.len(),
        world.convex_prisms.len()
    );
    (world, bindings)
}

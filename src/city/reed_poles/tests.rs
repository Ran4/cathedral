use super::*;
use crate::city::{
    CityPlan, OpeningKind, build_street_props, building_verticals, cats, create_materials,
    door_edges, jetty_bands, plan, plan_facade_openings, point_in_polygon, shop_signs,
};
use cathedral_sim::NavData;

const MOORINGS: &str = "named_moorings_2";
const AVERIL: &str = "omb_f0128";
const HOMES: [(&str, usize); 7] = [
    ("g2rhs", 0), // Averil Skell
    ("eatan", 3), // Gile Tarn
    ("bn1id", 3), // Idonea Tarn
    ("gw4ld", 3), // Wyn Alder
    ("g7tbn", 1), // Tobin Alder
    ("g4ewt", 1), // Ewart Alder
    ("a9rnh", 1), // Renn Hobbe
];

type Face = [Vec3; 3];

/// Read back the actual street batches, including the independent random
/// draw for doorstep clutter and any split across tile boundaries.
fn street_faces(plan: &CityPlan) -> (Vec<Face>, Vec<Face>) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let world = app.world_mut();
    let materials = create_materials(
        world.resource::<AssetServer>(),
        &mut Assets::default(),
        &mut Assets::default(),
    );
    let mut meshes = Assets::default();
    build_street_props(
        &mut world.commands(),
        &mut meshes,
        &materials,
        plan,
        &door_edges(),
    );
    world.flush();
    let (mut wood, mut iron) = (Vec::new(), Vec::new());
    let mut query = world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform)>();
    for (mesh, material, transform) in query.iter(world) {
        let target = if material.0 == materials.timber {
            &mut wood
        } else if material.0 == materials.iron {
            &mut iron
        } else {
            continue;
        };
        let mesh = meshes.get(&mesh.0).unwrap();
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
        for tri in indices.chunks_exact(3) {
            if points[tri[0]][1] > 2.5 {
                target.push(
                    [0, 1, 2].map(|i| transform.transform_point(Vec3::from_array(points[tri[i]]))),
                );
            }
        }
    }
    (wood, iron)
}

/// Vertical intervals cut out by a slice through the rendered triangles.
fn spans(faces: &[Face], plane: impl Fn(Vec3) -> f32) -> Vec<(f32, f32)> {
    let mut cuts = Vec::new();
    for &[a, b, c] in faces {
        let mut ys = [(a, b), (b, c), (c, a)].into_iter().filter_map(|(p, q)| {
            let (u, v) = (plane(p), plane(q));
            ((u < 0.0) != (v < 0.0)).then(|| p.lerp(q, u / (u - v)).y)
        });
        if let (Some(l), Some(r)) = (ys.next(), ys.next()) {
            cuts.push((l.min(r), l.max(r)));
        }
    }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rows: Vec<(f32, f32)> = Vec::new();
    for (lo, hi) in cuts {
        if let Some(last) = rows.last_mut()
            && lo < last.1 + 0.001
        {
            last.1 = last.1.max(hi);
        } else {
            rows.push((lo, hi));
        }
    }
    rows
}

#[test]
fn street_batches_match_the_warehouse_and_actual_household_doors() {
    let plan = plan::load();
    let (wood, iron) = street_faces(&plan);
    let doors = door_edges();
    let doc: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/world/homes.json")).unwrap();
    let homes = &doc["homes"];
    assert_eq!(homes["g2rhs"]["building"], AVERIL);
    let houses = HOMES.map(|(actor, count)| {
        let home = &homes[actor];
        let id = home["building"].as_str().unwrap();
        assert_eq!(home["edge"].as_u64().unwrap() as usize, doors[id]);
        (id, count)
    });
    for (id, count) in [(MOORINGS, 5)].into_iter().chain(houses) {
        let b = plan.buildings.iter().find(|b| b.id == id).unwrap();
        let edge = doors[id];
        let a = Vec2::from_array(b.polygon[edge]);
        let end = Vec2::from_array(b.polygon[(edge + 1) % b.polygon.len()]);
        let out = -(end - a).normalize().perp() * plan::signed_area(&b.polygon).signum();
        let local = |p: Vec3| {
            let d = p.xz() - (a + end) * 0.5;
            Vec3::new(d.dot(-out.perp()), p.y, d.dot(out))
        };
        let over_door = |faces: &[Face]| {
            faces
                .iter()
                .map(|tri| tri.map(local))
                .filter(|tri| {
                    tri.iter()
                        .all(|p| p.x.abs() < 3.0 && (-0.05..0.45).contains(&p.z))
                })
                .collect::<Vec<_>>()
        };
        let shafts = over_door(&wood);
        let brackets = over_door(&iron);
        let rows = spans(&shafts, |p| p.x);
        assert_eq!(rows.len(), count, "{id}");
        // Looking up from a standing player's eye, even the near view
        // must leave daylight between adjacent poles.
        let eye = 0.91 + crate::controller::EYE_OFFSET;
        let distance = if id == "omb_i0209" { 1.05 } else { 3.8 };
        let projected: Vec<_> = shafts
            .iter()
            .map(|tri| tri.map(|p| Vec3::new(p.x, (p.y - eye) / (distance - p.z), p.z)))
            .collect();
        let seen = spans(&projected, |p| p.x);
        assert_eq!(seen.len(), count, "{id} from below");
        assert!(seen.windows(2).all(|pair| pair[1].0 - pair[0].1 > 0.01));
        for side in [-1.0, 1.0] {
            // Poles must reach beyond both supports. Cut across the seats
            // halfway out from the wall, clear of the straps and shoes.
            assert_eq!(spans(&shafts, |p| p.x - side * 1.82).len(), count, "{id}");
            let support: Vec<_> = brackets
                .iter()
                .copied()
                .filter(|tri| tri.iter().all(|p| (1.0..1.7).contains(&(p.x * side))))
                .collect();
            assert!(
                support.iter().flatten().any(|p| p.z < 0.0),
                "{id} not fixed"
            );
            let seats = spans(&support, |p| p.z - 0.27);
            assert_eq!(seats.len(), if id == AVERIL { 3 } else { count }, "{id}");
            for &(_, seat) in &seats {
                assert!(
                    support
                        .iter()
                        .flatten()
                        .any(|p| p.z > 0.38 && (0.10..0.13).contains(&(p.y - seat))),
                    "{id} missing upturn"
                );
            }
            for ((_, seat), (bottom, top)) in seats.iter().zip(&rows) {
                assert!((bottom - seat).abs() < 0.002 && top - bottom > 0.11, "{id}");
            }
        }
        if id == AVERIL {
            assert!(shafts.is_empty());
            assert!(
                brackets
                    .iter()
                    .flatten()
                    .all(|p| (1.0..1.7).contains(&p.x.abs()))
            );
        }
    }
}

#[test]
fn the_slip_and_the_shipped_lanes_have_a_clear_approach_below_the_racks() {
    let plan = plan::load();
    let nav = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let slip = plan.roads.iter().find(|r| r.id == "reed_route").unwrap();
    let yard = plan
        .sites
        .iter()
        .find(|s| s.id == "alder_moorings")
        .unwrap();
    let mut racks = 0;
    for b in &plan.buildings {
        let (mut wood, mut iron) = (MeshData::default(), MeshData::default());
        hang(&b.id, Vec2::ZERO, Vec2::Y, &mut wood, &mut iron);
        if wood.is_empty() && iron.is_empty() {
            continue;
        }
        racks += 1;
        assert_eq!(b.district, "Reed Ward");
        assert!(shop_signs::picture_for(b).is_none() && !cats::shelters(&b.id));
        let door = nav.door(&b.id).unwrap();
        let (base, eave) = building_verticals(b);
        let openings = plan_facade_openings(b, Some(door.edge), base, eave);
        let face = &openings[door.edge];
        let leaf = face.iter().find(|o| o.kind == OpeningKind::Door).unwrap();
        let a = Vec2::from_array(b.polygon[door.edge]);
        let edge = Vec2::from_array(b.polygon[(door.edge + 1) % b.polygon.len()]) - a;
        let center = a + edge.normalize() * leaf.along;
        let out = -edge.normalize().perp() * plan::signed_area(&b.polygon).signum();
        let from = if b.id == MOORINGS {
            assert_eq!(door.edge, 2);
            assert!(point_in_polygon(center, &yard.polygon));
            let p = Vec2::from_array(slip.points[2]).lerp(Vec2::from_array(slip.points[3]), 0.57);
            assert!((p - center).normalize().dot(out) > 0.99);
            p
        } else {
            center + out * if b.id == "omb_i0209" { 1.05 } else { 3.8 }
        };
        let threshold = nav.node_point(door.node);
        let mut street = threshold;
        street.x = f64::from(from.x);
        street.z = f64::from(from.y);
        assert!(nav.segment_walkable_exact(street, threshold), "{}", b.id);
        let ceiling = jetty_bands(b, base, eave).map_or(eave, |bands| bands[0].top);
        for &[x, y, z] in wood.positions.iter().chain(&iron.positions) {
            assert!(x.abs() < edge.length() * 0.5 && z < 0.45);
            assert!(y > crate::controller::WALK_BAND_HI && y > leaf.max_y() + 0.14 && y < ceiling);
            assert!(
                face.iter()
                    .all(|o| y > o.max_y() + 0.105 || y < o.min_y() - 0.085),
                "{} blocks an opening",
                b.id
            );
        }
        assert!(
            wood.positions.iter().all(|p| p[2] > 0.13),
            "{} hits the timber frame",
            b.id
        );
    }
    assert_eq!(racks, 8);
}

#[test]
fn the_oldest_pole_has_a_black_surface_and_an_open_split_facing_the_street() {
    let (mut wood, mut iron) = (MeshData::default(), MeshData::default());
    hang(MOORINGS, Vec2::ZERO, Vec2::Y, &mut wood, &mut iron);
    let mut dark = 0;
    let mut old = 0;
    let mut root = 0;
    let mut lip = 0;
    for (&[x, y, z], &[r, g, b, _]) in wood.positions.iter().zip(&wood.colors) {
        if y < 3.56 {
            assert!(r > 1.0, "blackened a younger pole");
            continue;
        }
        old += 1;
        if r.max(g).max(b) < 0.3 {
            dark += 1;
        }
        // Signed distance to the shaft axis along the normal of the lower
        // front facet. Split edges are flush, its floor is recessed.
        let depth = (z - 0.28) * 0.924 - (y - 3.675) * 0.383;
        if x.abs() < 1.0 && r > 4.0 && depth > 0.058 {
            lip += 1;
        }
        if x.abs() < 1.0 && r < 0.05 && depth < 0.048 {
            root += 1;
        }
    }
    assert!(dark * 4 > old * 3 && root > 2 && lip > 2);
}

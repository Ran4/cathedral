use super::*;
use crate::city::{self, building_verticals, jetty_bands, plan};
use layout::{GALLERY, MID, WATCH};

fn nearly(a: f32, b: f32) {
    assert!((a - b).abs() < 0.0001, "{a} ≠ {b}");
}

fn nav() -> cathedral_sim::NavData {
    cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .expect("committed street map")
}

#[test]
fn the_three_reservations_follow_the_parcels_and_leave_the_actual_doors_free() {
    let plan = plan::load();
    let nav = nav();
    let mut found = 0;
    for house in &plan.buildings {
        for (i, p) in house.polygon.iter().enumerate() {
            let Some((s0, s1)) = reserved_edge(&house.id, i) else {
                continue;
            };
            let edge = Vec2::from_array(house.polygon[(i + 1) % house.polygon.len()])
                - Vec2::from_array(*p);
            nearly(edge.length(), s1);
            let door = nav.door(&house.id).expect("a street door");
            assert_ne!(door.edge, i);
            let (wall, start, street, node) = match house.id.as_str() {
                WORKSHOP => (1, 0., 3, 3820),
                SHOP => (1, 1.70, 2, 2566),
                TOWER => (2, 13.70, 0, 656),
                _ => panic!("unexpected reservation on {}", house.id),
            };
            assert_eq!((i, s0, door.edge, door.node), (wall, start, street, node));
            found += 1;
        }
    }
    assert_eq!(found, 3);
    assert_eq!(reserved_edge(SHOP, 0), None);
    assert_eq!(reserved_edge(SHOP, 10), None);
}

#[test]
fn the_low_shop_eave_clears_the_gallery_laterally_even_at_the_bridge_corner() {
    let plan = plan::load();
    let shop = plan.buildings.iter().find(|h| h.id == SHOP).unwrap();
    let (base, eave) = building_verticals(shop);
    let bands = jetty_bands(shop, base, eave).expect("jettied shop");
    let last = bands.last().unwrap();
    nearly(last.bottom, 6.30);
    nearly(last.offset, 0.68);
    let a = Vec2::from_array(shop.polygon[1]);
    let along = (Vec2::from_array(shop.polygon[2]) - a).normalize();
    let outward = -along.perp();
    let at = |s: f32, d: f32| (a + along * s + outward * d).to_array();
    let mut roof = city::MeshData::default();
    city::add_building_roof(
        &mut roof,
        &mut city::MeshData::default(),
        &last.polygon,
        eave,
    );
    let low = roof
        .positions
        .iter()
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    assert!((6.31..6.33).contains(&low));
    let out = last.offset + city::EAVES_OVERHANG;
    let d = GRADINE[3]
        .plan
        .corners()
        .map(|p| (p - a).dot(outward))
        .into_iter()
        .fold(f32::INFINITY, f32::min);
    assert!((0.58..0.60).contains(&(d - out)));
    let eaves = |depth| [at(-1., 0.), at(10.6, 0.), at(10.6, depth), at(-1., depth)];
    assert!(!intersects_clearance(&eaves(out), low, 10.));
    assert!(intersects_clearance(&eaves(out + 0.25), low, 10.));
    assert!(!intersects_clearance(&eaves(out + 0.25), 6.50, 10.));
    // Keep the existing yard landing around the adjacent corner, too.
    let origin = Vec2::from_array(shop.polygon[0]);
    let dir = (a - origin).normalize();
    let yard = |s: f32, d: f32| (origin + dir * s - dir.perp() * d).to_array();
    assert!(!intersects_clearance(
        &[
            yard(4.58, 0.13),
            yard(6.42, 0.13),
            yard(6.42, 1.57),
            yard(4.58, 1.57)
        ],
        3.095,
        3.205
    ));
}

#[test]
fn clearance_follows_the_rake_the_skew_and_the_body_through_a_turn() {
    let check = |x: f32, z: f32, y: f32| {
        let p = Strip::rect(x - 0.01, x + 0.01, z - 0.01, z + 0.01);
        intersects_clearance(&p.corners().map(|q| q.to_array()), y, y)
    };
    assert!(check(40.50, -163.50, 3.85)); // former obstruction
    assert!(check(41.40, -175.86, 11.06));
    assert!(!check(41.40, -175.86, 11.07));
    assert!(!check(41.90, -176.40, 9.)); // window return
    assert!(check(33.20, -171.00, 2.95)); // underneath the outer flight
    assert!(!check(33.20, -171.00, 4.0));
    assert!(check(33.20, -171.00, 7.0));
    assert!(!check(33.20, -171.00, 10.)); // high above the same tread
    assert!(check(-19.60, 157.70, 5.90));
    assert!(check(-31., 161., 6.49));
    assert!(!check(-31., 161., 6.51));
    assert!(!check(-26., 163.10, 5.));
    assert!(!check(-36., 159., 5.));
    assert!(check(-10. + 0.34, 155.50, 1.40)); // shoulder
    assert!(!check(-10. + 0.40, 155.50, 1.40));
    // Crossing edges, no vertex in the other polygon. Both windings.
    let mut cross = [[-53., 160.], [-1., 160.], [-1., 160.1], [-53., 160.1]];
    assert!(intersects_clearance(&cross, 5., 6.));
    cross.reverse();
    assert!(intersects_clearance(&cross, 5., 6.));
    assert!(!intersects_clearance(&[], 0., 9.));
}

#[test]
fn the_rain_finds_each_deck_the_old_boards_the_light_slot_and_the_open_square() {
    use CoverMaterial::{Stone, Timber};
    for (x, z, top, kind) in [
        (37.5, -170., 3.24, Timber),
        (37.5, -167., MID, Timber),
        (37.5, -175.8, WATCH, Stone),
        (41.4, -175.86, WATCH, Stone),
        (40.5, -163.50, 2.765, Stone),
        (37.5, -163.5, 4.50, Stone),
        (-41., 159.5, 3.06, Timber),
        (-31., 161., GALLERY, Timber),
        (-18., 155., GALLERY, Stone),
    ] {
        let (height, material) = rain_surface(x, z).expect("under a real surface");
        nearly(height, top);
        assert_eq!(material, kind);
    }
    for (x, z) in [
        (28.8, -170.),
        (38.82, -170.),
        (41.87, -176.40),
        (33., -164.),
        (-36., 159.),
        (-31., 159.),
        (-31., 165.),
        (-7.5, 155.50),
        (f32::NAN, 0.),
    ] {
        assert_eq!(rain_surface(x, z), None, "{x} / {z}");
    }
    for run in Run::BELL.into_iter().chain(Run::GRADINE) {
        for tread in run.treads() {
            let p = tread.plan.corners();
            let centre = (p[0] + p[2]) * 0.5;
            let (height, material) = rain_surface(centre.x, centre.y).unwrap();
            nearly(height, tread.y);
            assert_eq!(material, tread.material);
        }
    }
}

mod cut_margin;
mod movement;
mod return_steps;

use crate::controller::{CollisionWorld, WALK_BAND_HI, WALK_BAND_LO};
use bevy::math::vec3;

fn mesh_cost(layers: &[city::MeshData]) -> usize {
    let mut triangles = 0;
    for mesh in layers {
        assert_eq!(mesh.brush, [1.; 4]);
        let n = mesh.positions.len();
        assert!(n > 0);
        assert_eq!(
            (mesh.normals.len(), mesh.colors.len(), mesh.uvs.len()),
            (n, n, n)
        );
        assert!(mesh.uvs.iter().flatten().all(|v| v.is_finite()));
        for triangle in mesh.indices.chunks_exact(3) {
            let at = |i: usize| Vec3::from_array(mesh.positions[triangle[i] as usize]);
            let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            let winding = (at(1) - at(0)).cross(at(2) - at(0)).normalize_or_zero();
            assert!(
                normal.dot(winding) > 0.98,
                "bad triangle at {:?}: {normal:?} {winding:?}",
                at(0)
            );
            triangles += 1;
        }
    }
    triangles
}

fn bell_geometry() -> (CollisionWorld, [city::MeshData; 3]) {
    let mut world = CollisionWorld::default();
    let mut layers = [
        city::MeshData::default(),
        city::MeshData::default(),
        city::MeshData::default(),
    ];
    // The walls of the porch, with the arch to the square and the gate, and what stands there.
    for solid in city::bell_square::tests::porch() {
        world.add_convex_prism(&solid.ring, solid.low, solid.high);
    }
    let [stone, wood, iron] = &mut layers;
    bellfoot(stone, wood, iron, &mut world);
    (world, layers)
}

#[test]
fn the_two_posts_and_ten_low_steps_match_the_ordered_export() {
    let (world, mut layers) = bell_geometry();
    let triangles = mesh_cost(&layers);
    // The walls of the porch are with those of the tower in the list of the city.
    let mut baked = CollisionWorld::default();
    let [stone, wood, iron] = &mut layers;
    bellfoot(stone, wood, iron, &mut baked);
    let solids = baked.solids().len();
    eprintln!("M1B Bellfoot: {triangles} triangles in existing batches, {solids} solids");
    let band = baked.solid_footprints_in_band(WALK_BAND_LO, WALK_BAND_HI);
    assert_eq!(band.len(), 12);
    let export: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/world/collision_footprints.json"
    ))
    .unwrap();
    let polys: Vec<Vec<[f32; 2]>> = serde_json::from_value(export["footprints"].clone()).unwrap();
    let measured: Vec<Vec<_>> = band
        .iter()
        .map(|p| p.iter().map(|v| v.to_array()).collect())
        .collect();
    // Other districts can move this contiguous run to a different index.
    assert!(
        polys
            .windows(measured.len())
            .any(|run| run == measured.as_slice()),
        "{measured:?}"
    );
    // The streets go through both walls, by the arch and by the gate.
    for ([x0, x1], [from, to]) in [
        ([34.45, 35.15], [-169.1, -164.9]),
        ([39.95, 40.65], [-171.26, -167.86]),
    ] {
        for [z0, z1] in [[-176.5, from], [to, -163.5]] {
            let part = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
            assert!(polys.iter().any(|ring| *ring == part), "{part:?}");
        }
    }
    assert!(world.contains_point(vec3(40.30, 2.25, -163.50)));
    assert!(!world.contains_point(vec3(40.30, 3.10, -163.50)));
    assert!(world.contains_point(vec3(37.5, 8.65, -175.80)));
    assert!(!world.contains_point(vec3(41.8, 8.65, -176.40)));
    let nav = nav();
    for x in [28., 33., 37.5] {
        for j in 0..=78 {
            let z = -174.5 + 0.25 * j as f32;
            assert!(nav.is_walkable(x as f64, z as f64));
            assert!(!world.blocks_walk_band(x, z, WALK_BAND_LO, WALK_BAND_HI));
        }
    }
    assert!(triangles < 15_000 && solids < 250);
}

#[test]
fn porch_posts_bear_on_their_shoes_and_a_side_step_opens_the_view_to_feet() {
    let (world, [stone, wood, _]) = bell_geometry();
    for x in [34.8, 40.3] {
        let foot = wood
            .positions
            .iter()
            .map(|&p| Vec3::from_array(p))
            .filter(|p| (p.x - x).abs() < 0.20 && (p.z + 163.5).abs() < 0.20)
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        nearly(foot.y, 0.59);
        assert!(stone.positions.iter().any(|&v| {
            let p = Vec3::from_array(v);
            (p.y - foot.y).abs() < 0.0001 && p.xz().distance(foot.xz()) < 0.002
        }));
        assert!(world.contains_point(foot));
    }

    // P02 looks obliquely across the first treads. A pedestrian at the
    // arch is visible at eye level, but their feet only clear the stone
    // after moving left across the square.
    let clear = |eye: Vec3, y: f32| {
        let to = vec3(36.25, y, -163.50) - eye;
        world.nearest_ray_hit(eye, to, to.length()).is_none()
    };
    let start = vec3(43.50, 1.552, -154.);
    assert!(clear(start, 1.552));
    assert!(!clear(start, 0.25));
    assert!(clear(start - Vec3::X * 2., 0.25));
    assert!(clear(vec3(37.50, 1.552, -166.6), 0.25));
}

/// What one sees from Bell Way at a place on the mouth: how far out the nearest face is.
fn seen_from_bell_way(mesh: &city::MeshData, x: f32, y: f32) -> Option<f32> {
    let faces = mesh.indices.chunks_exact(3).filter_map(|tri| {
        let [a, b, c] =
            [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
        let (u, v, d) = ((b - a).xy(), (c - a).xy(), Vec2::new(x, y) - a.xy());
        let det = u.perp_dot(v);
        if det.abs() < 1e-8 {
            return None;
        }
        let (s, t) = (d.perp_dot(v) / det, u.perp_dot(d) / det);
        let z = a.z + s * (b.z - a.z) + t * (c.z - a.z);
        let within = s >= -0.0001 && t >= -0.0001 && s + t <= 1.0001;
        (within && (-163.8..-163.1).contains(&z)).then_some(z)
    });
    faces.max_by(f32::total_cmp)
}

#[test]
fn the_ring_of_the_mouth_goes_in_behind_its_posts() {
    let (_, [stone, wood, _]) = bell_geometry();
    // How far the oak of the posts is in front of the stone, at the least.
    let clear = |stone: &city::MeshData| {
        let mut least = f32::INFINITY;
        for x in [34.64, 34.75, 34.85, 34.96, 38.46, 38.55, 38.65, 38.71] {
            for y in (0..50).map(|n| 2.30 + 0.02 * n as f32) {
                let oak = seen_from_bell_way(&wood, x, y).expect("a post");
                let behind = seen_from_bell_way(stone, x, y).map_or(f32::INFINITY, |z| oak - z);
                least = least.min(behind);
            }
        }
        least
    };
    assert!(clear(&stone) > 0.01, "{}", clear(&stone));
    // Between the posts it still stands out from the wall over it.
    let ring = seen_from_bell_way(&stone, 36.70, 3.06).unwrap();
    let wall = seen_from_bell_way(&stone, 36.70, 3.30).unwrap();
    assert!((0.02..0.05).contains(&(ring - wall)), "{ring} {wall}");
    // Control: as thick as on a bridge it lies across them.
    let mut thick = city::MeshData::default();
    super::bellfoot::mouth_ring(&mut thick);
    assert!(clear(&thick) < -0.05, "{}", clear(&thick));
}

#[test]
fn bellfoot_stone_caps_rise_continuously_with_headroom_for_the_view() {
    let (world, [stone, _, _]) = bell_geometry();
    for (run, x, first, out) in [
        (Run::Porch, 39.025, 9, Vec3::NEG_X),
        (Run::Porch, 41.975, 9, Vec3::X),
        (Run::Tower, 41.975, 0, Vec3::X),
    ] {
        for i in first..run.count() {
            let tread = run.tread(i);
            let front = tread.plan.z1;
            let back = if i + 1 == run.count() {
                run.bounds().z0
            } else {
                run.tread(i + 1).plan.z1
            };
            for t in [0.25, 0.75] {
                let z = front + (back - front) * t;
                let y = rendered_top(&stone, x, z);
                let expected = tread.y + 1.30 + 0.205 * t;
                assert!(
                    (y - expected).abs() < 0.012,
                    "{run:?} tread {i} at {z}: {y}"
                );
                let from = vec3(x, tread.y, z) - out * 0.25;
                assert!(
                    world
                        .nearest_ray_hit(from + Vec3::Y * 1.24, out, 0.4)
                        .is_some()
                );
                assert!(
                    world
                        .nearest_ray_hit(from + Vec3::Y * 1.552, out, 0.4)
                        .is_none()
                );
            }
        }
    }
}

#[test]
fn each_low_standard_bears_on_stone_and_the_two_oak_elbows_close_the_turn() {
    let (world, [stone, wood, iron]) = bell_geometry();
    for (x, out) in [(39.025, Vec3::NEG_X), (41.975, Vec3::X)] {
        for i in [3, 6] {
            let tread = Run::Porch.tread(i);
            let z = tread.plan.z1 - 0.135;
            let bed = rendered_top(&stone, x, z);
            nearly(bed, tread.y);
            let bottom = iron
                .positions
                .iter()
                .filter(|p| (p[0] - x).abs() < 0.08 && (p[2] - z).abs() < 0.09)
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            nearly(bottom, bed);
            let head = rendered_top(&iron, x, z);
            let top = rendered_top(&wood, x, z);
            assert!((0.015..0.085).contains(&(top - head)));
            assert!(
                world
                    .nearest_ray_hit(vec3(x, head, z) - out * 0.25, out, 0.4)
                    .is_some()
            );
        }
    }
    for x in [34.45, 38.95] {
        let elbow = rendered_top(&wood, x, -174.72);
        assert!((WATCH + 1.24..WATCH + 1.32).contains(&elbow));
    }
}

/// Vertical line against the actual triangle mesh so a good controller
/// result cannot disguise an unsupported railing or a level coping.
fn rendered_top(mesh: &city::MeshData, x: f32, z: f32) -> f32 {
    mesh.indices
        .chunks_exact(3)
        .filter_map(|tri| {
            let [a, b, c] =
                [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
            let u = (b - a).xz();
            let v = (c - a).xz();
            let det = u.perp_dot(v);
            if det.abs() < 1e-8 {
                return None;
            }
            let d = Vec2::new(x, z) - a.xz();
            let s = d.perp_dot(v) / det;
            let t = u.perp_dot(d) / det;
            (s >= -0.0001 && t >= -0.0001 && s + t <= 1.0001)
                .then_some(a.y + s * (b.y - a.y) + t * (c.y - a.y))
        })
        .max_by(f32::total_cmp)
        .unwrap_or_else(|| panic!("no face above {x}/{z}"))
}

#[test]
fn all_three_upper_grips_stop_rays_on_the_beam_including_the_joints() {
    let (world, _) = bell_geometry();
    for (x, dir) in [(32.40, Vec3::NEG_X), (34.20, Vec3::X), (39.20, Vec3::NEG_X)] {
        for n in 1..19 * 8 {
            let t = n as f32 / (19. * 8.);
            let axis = vec3(x, MID + 0.205 + 1.30 + 4.305 * t, -168. - 6.72 * t);
            assert!(
                world.nearest_ray_hit(axis, dir, 0.30).is_some(),
                "gap at {axis:?}"
            );
            assert!(
                world
                    .nearest_ray_hit(axis + Vec3::Y * 0.232, dir, 0.30)
                    .is_none(),
                "above the grip at {axis:?}"
            );
        }
        // A ray between the two first upright posts clears the timber.
        assert!(
            world
                .nearest_ray_hit(vec3(x, 5.61, -168.41), dir, 0.30)
                .is_none()
        );
    }
}

#[test]
fn p13_and_the_two_side_steps_lose_the_name_only_behind_the_watch_walk() {
    // Sibbe Vell on the square in the P13 checkpoint, with the adult
    // name anchor 0.90 m above the simulation position.
    let name = vec3(18.64266, 1.81, -173.89162);
    let eye = vec3(41.40, 10.262, -175.86);
    let hit = eye.lerp(name, (eye.y - WATCH) / (eye.y - name.y));
    assert!(hit.xz().distance(Vec2::new(37.22, -175.50)) < 0.01);
    for from in [
        eye,
        vec3(39.15, eye.y, -175.56),
        vec3(36.86, eye.y, -175.55),
    ] {
        assert!(bellfoot_deck_between(from, name));
        assert!(bellfoot_deck_between(name, from));
        assert!(!bellfoot_deck_between(from.with_y(1.552), name));
    }
    // At P44 the same sight line goes over the end, and at P45 beneath.
    for y in [eye.y, 1.552] {
        assert!(!bellfoot_deck_between(vec3(33.20, y, -175.55), name));
    }
    assert!(!bellfoot_deck_between(eye, eye.lerp(hit, 0.98)));
}

#[test]
fn p21_loses_the_name_in_the_second_timber_step_and_p21_1_recovers_it() {
    // Same adult anchor (p00b0) in both checkpoints, 0.90 m above body Y.
    let name = vec3(24.125, 1.81, -171.125);
    let eye = vec3(37.50, 5.752, -167.);
    let moved = vec3(33.702_732, 5.752, -167.);
    // Both rays descend to crosswalk height beyond its edge. The old
    // three-slab predicate therefore gave the same answer for both views.
    for from in [eye, moved] {
        let crossing = from.lerp(name, (MID - from.y) / (name.y - from.y));
        assert!(crossing.z < BELL[0].plan.z0 - 0.62);
        assert!(!BELL.iter().any(|floor| floor.occludes(from, name)));
    }
    let at_z = |from: Vec3, z: f32| from.lerp(name, (z - from.z) / (name.z - from.z));
    let step = Run::Outside.tread(1);
    let entry = at_z(eye, step.plan.z1);
    let exit = eye.lerp(name, (step.bottom - eye.y) / (name.y - eye.y));
    assert!(entry.distance(vec3(33.220, 4.491, -168.320)) < 0.001);
    assert!(exit.distance(vec3(32.607, 4.310, -168.509)) < 0.001);
    assert!((entry.distance(exit) - 0.666).abs() < 0.001);
    assert!(step.occludes(eye, name));
    assert!(bellfoot_deck_between(eye, name));
    assert!(bellfoot_deck_between(name, eye));
    let cm = (name - eye).normalize() * 0.01;
    let (world, _) = bell_geometry();
    assert!(!world.contains_point(entry - cm));
    assert!(world.contains_point(entry.lerp(exit, 0.5)));
    assert!(!world.contains_point(exit + cm));
    assert!(!bellfoot_deck_between(eye, entry - cm));
    assert!(!bellfoot_deck_between(exit + cm, name));

    let flight = Run::Outside.bounds();
    assert!(at_z(moved, flight.z1).x < flight.x0 - 0.76);
    assert!(!Run::Outside.treads().any(|s| s.occludes(moved, name)));
    assert!(!bellfoot_deck_between(moved, name));
    assert!(!bellfoot_deck_between(name, moved));
}

#[test]
fn the_return_blocks_only_its_steps_leaving_air_and_the_open_rail_bay_visible() {
    for step in Run::Outside.treads() {
        let z = step.plan.centre().y;
        let across = |y: f32| bellfoot_deck_between(vec3(32.65, y, z), vec3(34.10, y, z));
        assert!(across((step.bottom + step.y) * 0.5));
        assert!(!across(step.bottom - 0.01));
        assert!(!across(step.y + 0.01));
        let vertical = |x| bellfoot_deck_between(vec3(x, 9., z), vec3(x, 1.8, z));
        assert!(!vertical(step.plan.x0));
        assert!(vertical(step.plan.x0 + 0.01));
        assert!(vertical(step.plan.x1 - 0.01));
        assert!(!vertical(step.plan.x1));
    }
    let (world, _) = bell_geometry();
    let eye = vec3(31.90, 5.61, -168.41);
    let through = vec3(34.70, eye.y, eye.z);
    assert!(world.nearest_ray_hit(eye, Vec3::X, 2.8).is_none());
    assert!(!bellfoot_deck_between(eye, through));
    // The stone flight opposite is outside this local correction.
    let above = vec3(40.50, 5.61, -168.41);
    let below = above.with_y(3.80);
    assert!(Run::Tower.tread(1).occludes(above, below));
    assert!(!bellfoot_deck_between(above, below));
}

#[test]
fn a_deck_side_blocks_a_name_but_the_reveal_open_well_and_rail_gap_do_not() {
    let vertical = |x, z| bellfoot_deck_between(vec3(x, 10., z), vec3(x, 1.8, z));
    assert!(vertical(37.5, -167.));
    assert!(vertical(41.55, -175.90));
    assert!(vertical(41.80, -176.20));
    assert!(!vertical(41.80, -176.40));
    assert!(!vertical(37.5, -171.));
    // The top plane alone would miss this crossing through the fascia.
    let a = vec3(31., 8.57, -175.);
    assert!(bellfoot_deck_between(a, vec3(43., a.y, a.z)));
    assert!(!bellfoot_deck_between(a, vec3(32.15, a.y, a.z)));
    let inside = vec3(32.8, a.y, a.z);
    assert!(!bellfoot_deck_between(inside, inside));
    let from = vec3(36.50, WATCH + 1.552, -175.64);
    let through = vec3(36.50, 7.70, -173.);
    assert!(!bellfoot_deck_between(from, through));
    let (world, _) = bell_geometry();
    assert!(
        world
            .nearest_ray_hit(from, through - from, from.distance(through))
            .is_none()
    );
    // The same slab test on a slant must not fill its triangular corners.
    let mut slant = BELL[0];
    slant.plan.skew = 2.;
    assert!(slant.occludes(vec3(41., 6., -165.), vec3(41., 1., -165.)));
    assert!(!slant.occludes(vec3(41., 6., -167.), vec3(41., 1., -167.)));
}

/// The low wall lets the light of the yard in under the stair, as before it had a gate.
#[test]
fn the_sky_over_the_yard_is_seen_from_the_middle_of_the_porch() {
    let (mut world, _) = bell_geometry();
    let sky = |world: &CollisionWorld| {
        let seen = |z: f32| {
            let eye = vec3(37.5, 1.552, z);
            let to = vec3(44., 4.6, z) - eye;
            usize::from(world.nearest_ray_hit(eye, to, to.length()).is_none())
        };
        [-175., -174., -173., -172.].map(seen).iter().sum::<usize>()
    };
    assert_eq!(sky(&world), 4);
    // Control: a wall as high as that to the square.
    world.add_box(vec3(39.95, 0., -176.5), vec3(40.65, 3.95, -163.5));
    assert_eq!(sky(&world), 0);
}

#[test]
fn both_approaches_see_the_far_turn_before_the_crosswalk() {
    let (world, [_, wood, _]) = bell_geometry();
    for (run, step, z, rail, outer) in [
        (Run::Porch, 14, -163.80, -167.925_f32, 34.45),
        (Run::Tower, 7, -170.15, -166.075, 32.30),
    ] {
        // The opposite return is still ahead even with the near one hidden.
        let target = vec3(38.60, MID + 1.23, rail);
        let dir = Vec3::Z * (rail + 167.).signum();
        for x in [40.50, 41.40] {
            let eye = vec3(x, run.tread(step).y + 1.552, z);
            let to = target - eye;
            let d = world.nearest_ray_hit(eye, to, to.length()).unwrap();
            let hit = eye + to.normalize() * d;
            nearly(hit.z, -167. + dir.z * 0.85);
            nearly(rendered_top(&wood, hit.x, rail), MID + 1.30);
        }
        let crown = |x: f32| {
            wood.positions
                .iter()
                .zip(&wood.colors)
                .find(|(p, _)| {
                    (p[0] - x).abs() < 0.025
                        && (p[1] - MID - 1.30).abs() < 0.0001
                        && (p[2] - rail).abs() < 0.07
                })
                .unwrap()
                .1[1]
        };
        assert!(crown(38.95) > 1.5 * crown(outer));
        let gap = vec3(target.x, MID + 0.8, -167.);
        assert!(world.nearest_ray_hit(gap, dir, 1.5).is_none());
        let post = gap.with_x(38.875);
        nearly(world.nearest_ray_hit(post, dir, 1.5).unwrap(), 0.858);
    }

    // Both long boards pass the old butt joints at full walking height.
    for z in [-167.34, -166.67] {
        for x in [38.56, 40.30] {
            nearly(rendered_top(&wood, x, z), MID);
        }
    }
}

#[test]
fn the_watch_walk_shades_the_paving_and_leaves_the_view_between_balusters_open() {
    let (world, _) = bell_geometry();
    let from = vec3(36.60, WATCH + 1.552, -175.75);
    let y = MID + 0.8;
    let down = world.nearest_ray_hit(from, Vec3::NEG_Y, 12.).unwrap();
    nearly(down, 1.552);
    assert!(
        world
            .nearest_ray_hit(vec3(36.5, y, -167.), Vec3::NEG_Z, 1.5)
            .is_none()
    );
    assert!(
        world
            .nearest_ray_hit(vec3(36.5, MID + 1.25, -167.), Vec3::NEG_Z, 1.5)
            .is_some()
    );
    assert!(
        world
            .nearest_ray_hit(vec3(37.5, 1.552, -174.4), Vec3::Z, 19.)
            .is_none()
    );
    assert!(
        world
            .nearest_ray_hit(vec3(33., 1.552, -155.), Vec3::NEG_Z, 19.)
            .is_none()
    );
}

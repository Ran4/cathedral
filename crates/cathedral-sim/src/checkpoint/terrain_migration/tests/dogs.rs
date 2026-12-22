use super::*;
use crate::DogId;

/// Reconstruct the measured gang_fore queue by exact XZ from the shipped
/// bake. 689 and 9159 coincide at index 7. A node here supplies coordinates
/// only, never evidence of a particular support or an outgoing permission.
fn bracken_path() -> Vec<Vec3> {
    let nav = &map().0;
    assert_eq!(nav.node_xz(689), nav.node_xz(9159));
    let nodes = [
        3843, 9899, 3310, 3311, 9161, 9160, 2375, 689, 2376, 690, 691, 8004, 692, 693, 8005, 694,
        695, 8006, 696, 697, 8007, 698, 699, 8008, 700, 701, 702, 8009, 703, 704, 8010, 705, 706,
        8011, 707, 708, 709, 710, 711, 8012, 712, 8013, 713, 714, 715, 716, 717, 7876, 543, 544,
        545, 546, 6748, 6747, 6746, 308, 6731, 6730, 6729, 6728, 6727, 6726, 6725, 6724, 6723,
        6722, 6721, 6720, 6719, 6718, 6717, 6716, 307,
    ];
    let mut path: Vec<_> = nodes.into_iter().map(|n| nav.node_point(n)).collect();
    path.push(Vec3::new(-45.6922692726836, WALK_Y, 226.14066898938006));
    assert_eq!(path.len(), 74);
    path
}

fn scene() -> Survey {
    Survey {
        lift: 12.0,
        variation: |at| 0.01 * at.x - 0.02 * at.z,
        passage: |leg| {
            assert_eq!(leg.end.field.role, Role::Dog);
            if !map().0.segment_walkable_exact(leg.from.at, leg.to.at) {
                return Err(Fault::BlockedLeg {
                    obstacle: "walk mask".into(),
                });
            }
            Ok(Passage::Street)
        },
        ..Default::default()
    }
}

#[test]
fn bracken_and_pip_use_saved_bases_and_each_actual_xz_exactly_once() {
    let nav = &map().0;
    let dogs = crate::dogs::seed_pack(nav);
    let scene = scene();
    let doors = BTreeMap::new();
    assert!(!nav.is_walkable(-43.4, 248.5));
    assert_eq!(nav.node_point(3842), Vec3::new(-58.875, WALK_Y, 247.375));
    for (name, base, mut body, mut path) in [
        (
            "Bracken",
            nav.node_point(3842),
            Vec3::new(-51.6119527156558, WALK_Y, 255.49036265275885),
            bracken_path(),
        ),
        (
            "Pip",
            Vec3::new(-221.2, WALK_Y, -255.5),
            Vec3::new(-215.83148801274396, WALK_Y, -238.84015292928495),
            vec![
                nav.node_point(7),
                Vec3::new(-217.67331939258716, WALK_Y, -254.96716214262878),
            ],
        ),
    ] {
        let dog = dogs.iter().find(|dog| dog.name == name).unwrap();
        assert_eq!(base, dog.base);
        let mut home = base;
        let original = (home, body, path.clone());
        let mut plan = plan::Plan::new(&scene, scene.model, WALKING, &doors, None);
        fields::dog(&dog.id, &mut home, &mut body, &mut path, &mut plan).unwrap();
        assert_eq!((home, body, path.clone()), original);
        let field = Field::new(Role::Dog, &dog.id, 0);
        assert_eq!(plan.bindings.tracks[&field].steps.len(), path.len());
        fields::dog(&dog.id, &mut home, &mut body, &mut path, &mut plan.patch).unwrap();
        let projected = |p: Vec3| Vec3::new(p.x, (12.0 + (0.01 * p.x - 0.02 * p.z)) + WALK_Y, p.z);
        assert_eq!(home, projected(base));
        assert_eq!(body, projected(original.1));
        for (&before, &after) in original.2.iter().zip(&path) {
            assert_eq!(after, projected(before));
        }
        let mut verify =
            plan::Plan::new(&scene, scene.model, WALKING, &doors, Some(&plan.bindings));
        let once = (home, body, path.clone());
        fields::dog(&dog.id, &mut home, &mut body, &mut path, &mut verify).unwrap();
        assert_eq!((home, body, path), once);
        assert_eq!(verify.bindings, plan.bindings);
    }
}

#[test]
fn cinder_keeps_the_saved_base_instead_of_resolving_a_spawn_again() {
    let nav = &map().0;
    assert!(!nav.is_walkable(-112.0, 270.0));
    let mut cinder = crate::dogs::seed_pack(nav)
        .into_iter()
        .find(|dog| dog.name == "Cinder")
        .unwrap();
    assert_eq!(cinder.base, nav.node_point(766));
    assert_eq!(cinder.base, Vec3::new(-102.375, WALK_Y, 268.875));
    let mut scene = Survey::default();
    scene.private.dog_path = |_| &mut [];
    let other = Vec3::new(-96.96760782580532, WALK_Y, 250.38130324447715);
    assert!(nav.segment_walkable_exact(cinder.base, other));
    assert!(cinder.position_m.distance(other) < cinder.leash_m);
    for saved in [cinder.base, other] {
        cinder.base = saved;
        let mut world = street_world();
        world.dogs.push(cinder.clone());
        let (marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
        assert_eq!(world.dogs[0].base, saved + Vec3::Y * 3.0);
        scene.reread(&mut world, WALKING, &marks);
    }
}

#[test]
fn planar_food_and_leash_limits_are_independent_of_support_height() {
    // Measured A/B endpoint differences. This checks the saved geometry,
    // not food decisions or a new drift step. A separate leg check is still
    // mandatory for both endpoints and the intervening walk mask.
    for (name, axis, limit, base_y, near, far) in [
        (
            "Bracken",
            Vec3::X,
            6.0,
            11.668809006846438,
            0.11959086267659202,
            0.11960892188675487,
        ),
        (
            "Bracken",
            Vec3::X,
            6.0,
            14.306624626584965,
            -0.06820912541552104,
            -0.06821942325869834,
        ),
        (
            "Pip",
            Vec3::Z,
            24.0,
            2.8,
            0.0022153848639989704,
            0.00221728430790602,
        ),
        (
            "Pip",
            Vec3::Z,
            24.0,
            3.8,
            0.006256579155556441,
            0.006261943470059261,
        ),
    ] {
        let dog = crate::dogs::seed_pack(&map().0)
            .into_iter()
            .find(|d| d.name == name)
            .unwrap();
        for (extra, dy) in [(0.0, near), (0.001, far)] {
            let mut base = dog.base;
            let mut at = base;
            let mut path = [base + axis * (limit + extra)];
            let scene = Survey {
                lift: base_y,
                variation: |_| 0.0,
                waypoint_delta: dy,
                ..scene()
            };
            let doors = BTreeMap::new();
            let mut plan = plan::Plan::new(&scene, scene.model, WALKING, &doors, None);
            fields::dog(&dog.id, &mut base, &mut at, &mut path, &mut plan).unwrap();
            fields::dog(&dog.id, &mut base, &mut at, &mut path, &mut plan.patch).unwrap();
            assert_eq!(
                crate::world::planar_within(base, path[0], limit),
                extra == 0.0
            );
            assert_eq!(base, at);
            assert!((path[0].y - base.y - dy).abs() < 1e-12);
            assert!(path[0].distance_squared(base) > limit * limit);
        }
    }
}

#[test]
fn invalid_last_dog_point_obstruction_or_ambiguous_support_rejects_the_whole_drift() {
    let doors = BTreeMap::new();
    let id = DogId::from_raw("dog_wick");
    let field = Field::new(Role::Dog, &id, 0);
    for (side, index, error) in [
        (Side::Frozen, 73, Fault::InvalidSample),
        (
            Side::Target,
            73,
            Fault::BlockedLeg {
                obstacle: "arch".into(),
            },
        ),
        (Side::Frozen, 7, Fault::AmbiguousSupport),
    ] {
        let mut path = bracken_path();
        let mut scene = scene();
        match &error {
            Fault::InvalidSample => path[index].z = f64::NAN,
            Fault::BlockedLeg { .. } => {
                scene.passage = |leg| {
                    if leg.side == Side::Target && leg.end.waypoint == Some(73) {
                        Err(Fault::BlockedLeg {
                            obstacle: "arch".into(),
                        })
                    } else {
                        Ok(Passage::Street)
                    }
                };
            }
            _ => {
                scene.sample = |p, lookup, lift| {
                    if p.waypoint == Some(7) && lookup == Lookup::Frozen {
                        Err(Fault::AmbiguousSupport)
                    } else {
                        ordinary(p, lookup, lift)
                    }
                };
            }
        }
        let mut home = map().0.node_point(3842);
        let mut body = Vec3::new(-51.6119527156558, WALK_Y, 255.49036265275885);
        let mut plan = plan::Plan::new(&scene, scene.model, WALKING, &doors, None);
        let result = fields::dog(&id, &mut home, &mut body, &mut path, &mut plan);
        assert_eq!(
            result,
            Err(MigrationError::At {
                side,
                field: field.clone(),
                waypoint: Some(index),
                fault: error
            })
        );
        assert_eq!(home, map().0.node_point(3842));
        assert_eq!(body.y, WALK_Y);
        assert!(path.iter().all(|p| p.y == WALK_Y));
    }
}

use super::*;
use crate::{
    city::{MeshData, plan, point_in_polygon, segment_distance_squared},
    controller::EYE_OFFSET,
    ground::{City, Ground},
};
use bevy::picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection};
use cathedral_sim::{NavData, WALK_Y, WorldClock, WorldTime};
use std::time::Duration;

fn street() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
    install(&mut app);
    app
}

fn clock(t: WorldTime) -> WorldClockState {
    WorldClockState {
        present: true,
        day: t.day,
        fraction: t.fraction,
        office: t.office,
        weekday: t.weekday,
        ..default()
    }
}

fn tick(app: &mut App, dt: f64) -> Option<Cue> {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f64(dt));
    app.update();
    app.world().resource::<Show>().cue()
}

#[test]
fn the_booth_and_its_barrier_keep_the_actual_highmarket_hours() {
    let mut app = street();
    let mut booth = app
        .world_mut()
        .query_filtered::<(&Visibility, &DynamicBarrier), With<Booth>>();
    for day in -5..10 {
        for office in Office::ALL {
            let when = clock(WorldTime::at_office(day, office));
            assert_eq!(
                market(Some(&when)).is_some(),
                day.rem_euclid(7) == 2 && matches!(office, Office::HighWick | Office::Waning)
            );
        }
    }
    let day = WorldClock::new(3600., Office::Dayspring, 2, 0.05);
    for (elapsed, open) in [
        (None, false),
        (Some(749.99), false),
        (Some(750.), true),
        (Some(1199.99), true),
        (Some(1200.), true),
        (Some(1649.99), true),
        (Some(1650.), false),
        (Some(750. + 3. * 3600.), false),
    ] {
        if let Some(t) = elapsed {
            app.insert_resource(clock(day.at(t)));
        }
        tick(&mut app, 0.1);
        let (visible, barrier) = booth.single(app.world()).unwrap();
        assert_eq!(
            (*visible == Visibility::Inherited, barrier.active),
            (open, open)
        );
    }
    app.insert_resource(WorldClockState {
        present: false,
        ..clock(day.at(750.))
    });
    tick(&mut app, 0.1);
    assert!(!app.world().resource::<Show>().playing());
}

#[test]
fn four_real_contacts_per_exchange_even_across_waning_and_a_speed_change() {
    use Hand::*;
    let mut app = street();
    app.insert_resource(clock(WorldTime::at_office(2, Office::HighWick)));
    tick(&mut app, 0.);
    let mut pieces = app
        .world_mut()
        .query::<(&Part, &Mesh3d, &Transform, &Visibility)>();
    // Measure the actual end grain on the mesh, independent of the animation's throw.
    let mut ends = [Vec3::ZERO; 2];
    let meshes = app.world().resource::<Assets<Mesh>>();
    for (part, handle, _, _) in pieces.iter(app.world()) {
        let Part::Tool(hand) = part else { continue };
        let mesh = meshes.get(&handle.0).unwrap();
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        ends[usize::from(*hand == Butcher)] = points
            .iter()
            .copied()
            .map(Vec3::from_array)
            .filter(|p| p.z > 0.)
            .max_by(|a, b| (a.x * hand.inward()).total_cmp(&(b.x * hand.inward())))
            .unwrap();
    }
    let mut heard = vec![];
    let mut moving = false;
    let mut jumped = false;
    for frame in 1..=203 {
        if frame == 28 {
            app.insert_resource(WorldClockState {
                scale: 60.,
                ..clock(WorldTime::at_office(2, Office::Waning))
            });
        }
        // 83 ms does not divide the score evenly.
        let cue = tick(&mut app, 0.083);
        let mut tips = [Vec3::ZERO; 2];
        for (part, _, at, visible) in pieces.iter(app.world()) {
            assert_eq!(*visible, Visibility::Inherited);
            match *part {
                Part::Tool(hand) => {
                    let i = usize::from(hand == Butcher);
                    tips[i] = at.transform_point(ends[i]);
                }
                Part::Man(_) => moving |= at.rotation.z.abs() > 0.075,
                Part::Ox => jumped |= at.translation.y > 0.05,
            }
        }
        if let Some(cue) = cue {
            heard.push(cue);
            if let Cue::Clack(hand) = cue {
                assert!(tips[0].distance(tips[1]) < 0.00001);
                assert!(tips[0].x * hand.inward() > 0.07);
                assert!((tips[0].y - 0.775).abs() < 0.001);
            }
        }
    }
    let exchange = [
        Cue::Squeak,
        Cue::Clack(Boatman),
        Cue::Clack(Butcher),
        Cue::Clack(Butcher),
        Cue::Clack(Boatman),
        Cue::Laugh,
    ];
    assert_eq!(heard, exchange.repeat(2));
    assert!(moving && jumped);
    assert!(
        app.world_mut()
            .query::<&bevy::audio::AudioPlayer>()
            .iter(app.world())
            .next()
            .is_none()
    );
}

/// The Wickmarket lies fourteen metres up in the terraced city, and so does a coat there.
#[test]
fn a_grey_coat_stops_the_play_on_the_terraces_too() {
    let land = Ground::of(City::Terraces);
    let near = land.over(vec3(-17., WALK_Y as f32, SILL.z));
    assert!(near.y > 10., "{near}");
    let mut app = street();
    app.insert_resource(land);
    app.insert_resource(clock(WorldTime::at_office(2, Office::Waning)));
    for _ in 0..14 {
        tick(&mut app, 0.1);
    }
    assert!(app.world().resource::<Show>().playing());
    app.world_mut().spawn((
        ActorId("ar5tl".to_owned()),
        ActorView,
        Transform::from_translation(near),
    ));
    for _ in 0..4 {
        tick(&mut app, 0.1);
    }
    assert_eq!(app.world().resource::<Show>().lift, 0.);
}

#[test]
fn any_grey_coat_cuts_a_blow_and_the_last_one_must_leave() {
    let near = vec3(-17., WALK_Y as f32, SILL.z);
    for (first, second) in [("ar5tl", "az2sm"), ("az2sm", "a7pcr"), ("a7pcr", "ar5tl")] {
        let mut app = street();
        app.insert_resource(clock(WorldTime::at_office(2, Office::Waning)));
        let actor = |name: &str, at| {
            (
                ActorId(name.to_owned()),
                ActorView,
                Transform::from_translation(at),
            )
        };
        app.world_mut().spawn(actor("p009x", near)); // the market sergeant
        app.world_mut().spawn(actor("p005t", near)); // an errand child
        let visitor = app
            .world_mut()
            .spawn(actor(first, near + Vec3::Z * 10.))
            .id();
        tick(&mut app, 0.);
        for _ in 0..13 {
            tick(&mut app, 0.1);
        }
        assert!(app.world().resource::<Show>().playing());
        app.world_mut()
            .get_mut::<Transform>(visitor)
            .unwrap()
            .translation = near;
        assert_eq!(tick(&mut app, 0.11), None);
        let lift = app.world().resource::<Show>().lift;
        assert!(lift > 0. && lift < 1.);
        let other = app.world_mut().spawn(actor(second, near)).id();
        app.world_mut().despawn(visitor);
        let mut pieces = app.world_mut().query::<(&Part, &Transform, &Visibility)>();
        for _ in 0..90 {
            assert_eq!(tick(&mut app, 0.15), None);
            for (part, pose, visibility) in pieces.iter(app.world()) {
                if matches!(part, Part::Ox) {
                    assert_eq!(*visibility, Visibility::Inherited);
                    assert_eq!(pose.translation.y, 0.);
                } else {
                    assert_eq!(*visibility, Visibility::Hidden);
                    assert!(pose.translation.y + TOOL < 0.);
                }
            }
        }
        app.world_mut()
            .get_mut::<Transform>(other)
            .unwrap()
            .translation = SILL + Vec3::X * 7.5;
        tick(&mut app, 0.9);
        assert_eq!(app.world().resource::<Show>().lift, 0.);
        app.world_mut().despawn(other);
        for _ in 0..6 {
            assert_eq!(tick(&mut app, 0.1), None);
        }
        assert_eq!(app.world().resource::<Show>().lift, 0.);
        for _ in 0..6 {
            assert_eq!(tick(&mut app, 0.1), None);
        }
        assert!(app.world().resource::<Show>().playing());
        assert_eq!(
            pieces
                .iter(app.world())
                .filter(|(_, _, v)| **v == Visibility::Inherited)
                .count(),
            5
        );
        let next: Vec<_> = (0..16).filter_map(|_| tick(&mut app, 0.1)).collect();
        assert_eq!(next, [Cue::Squeak, Cue::Clack(Hand::Boatman)]);
        app.world_mut().write_message(WorldLoaded);
        assert_eq!(tick(&mut app, 0.2), None);
        assert_eq!(app.world().resource::<Show>().phase, 0.);
        app.world_mut().spawn(actor(first, near));
        app.world_mut().write_message(WorldLoaded);
        tick(&mut app, 0.01);
        assert_eq!(app.world().resource::<Show>().lift, 0.);
    }
}

fn first_hit(eye: Vec3, target: Vec3, shapes: &[MeshData], poses: &[Transform]) -> usize {
    let ray = Ray3d::new(eye, Dir3::new(target - eye).unwrap());
    shapes
        .iter()
        .zip(poses)
        .enumerate()
        .filter_map(|(i, (m, pose))| {
            let hit = ray_mesh_intersection(
                ray,
                &pose.compute_affine(),
                &m.positions,
                None,
                Some(&m.indices),
                None,
                Backfaces::Cull,
            )?;
            Some((i, hit.distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("missed every mesh")
        .0
}

#[test]
fn the_whole_booth_is_off_the_approach_and_all_three_faces_read_from_the_street() {
    use Hand::*;
    let plan = plan::load();
    let square = plan.sites.iter().find(|s| s.id == "wickmarket").unwrap();
    let road = plan.roads.iter().find(|r| r.id == "west_approach").unwrap();
    let field = crate::city::tests::built_collision_world();
    let nav = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let shapes = [
        model::stage(),
        model::man(Boatman),
        model::man(Butcher),
        model::ox(),
        model::tool(Boatman),
        model::tool(Butcher),
    ];
    let frame = Transform::from_translation(SILL).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    for &p in &shapes[0].positions {
        let at = frame.transform_point(Vec3::from_array(p)).xz();
        assert!(point_in_polygon(at, &square.polygon));
        for edge in road.points.windows(2) {
            let distance = segment_distance_squared(at, edge[0].into(), edge[1].into()).sqrt();
            assert!(
                distance > road.width_m * 0.5 + 0.80,
                "projects onto the road at {at}"
            );
        }
    }
    // Even the extreme allowed lane offsets fit past the stage in both
    // directions. The baked street does not quite follow the plan's axis.
    let wick = nav.place("The Wickmarket").unwrap().node;
    let gate = nav.place("The Wool Gate").unwrap().node;
    for (from, to) in [(gate, wick), (wick, gate)] {
        let route = nav.route_nodes(from, to).unwrap();
        for edge in nav.offset_route(&route, 0.70).windows(2) {
            let d =
                segment_distance_squared(SILL.xz(), edge[0].as_vec3().xz(), edge[1].as_vec3().xz());
            assert!(d.sqrt() > HALF.xz().length() + 0.35);
        }
    }
    for (x, z, pitch) in [(-19.50, 271.25, 1.0_f32), (-13.35, 272.60, 0.7)] {
        let eye = vec3(x, WALK_Y as f32 + EYE_OFFSET, z);
        assert!(nav.is_walkable(x.into(), z.into()));
        // The entire stage must fit inside the controller's 70° field of view.
        let forward = (SILL - eye).xz().normalize();
        for &p in &shapes[0].positions {
            let ray = frame.transform_point(Vec3::from_array(p)) - eye;
            let up = ray.y.atan2(forward.dot(ray.xz())).to_degrees();
            assert!((up - pitch).abs() < 34., "frame clipped from {eye}");
        }
        let local = frame.rotation.inverse() * (eye - SILL);
        for t in [0., 1.40, 3.20, 4.69, 6.35] {
            let p = Pose::at(t, 1.);
            let poses = [
                Transform::IDENTITY,
                p.player(Boatman, false),
                p.player(Butcher, false),
                p.ox(),
                p.player(Boatman, true),
                p.player(Butcher, true),
            ];
            for (i, face) in [
                (1, vec3(-0.102, 0.254, -0.146)),
                (2, vec3(0.102, 0.254, -0.146)),
                (3, vec3(0.205, 0.234, 0.03)),
                (4, vec3(0.48, 0., 0.)),
                (5, vec3(-0.51, 0.075, 0.)),
            ] {
                let target = poses[i].transform_point(face);
                assert_eq!(
                    first_hit(local, target, &shapes, &poses),
                    i,
                    "from {eye} at {t}s"
                );
                let ray = frame.transform_point(target) - eye;
                assert!(field.nearest_ray_hit(eye, ray, ray.length()).is_none());
            }
        }
    }
}

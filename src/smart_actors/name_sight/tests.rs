//! Names behind walls, doors and posts, and in the streets of both cities.

use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};

use bevy::{
    camera::{ComputedCameraValues, RenderTargetInfo},
    ecs::system::SystemState,
    time::TimeUpdateStrategy,
};
use cathedral_sim::{NavData, terrain};

use super::*;
use crate::{
    controller::{PlayerCamera, SeeThrough},
    ground::{City, Ground},
    smart_actors::{
        PLAYER_ID,
        actors::{ActorNameLabel, NameAnchor, position_actor_name_labels},
        body::ReflexState,
        model::WorldMirror,
        targeting::{ActorFocus, FocusedActor},
    },
};

/// The eye of the player and the name over somebody, over the street that they stand on.
const EYE_M: f32 = 1.56;
const NAME_M: f32 = 1.81;
const TICK_MS: u64 = 50;

/// Somebody ten metres ahead of the player, with nothing between them.
struct Street {
    app: App,
    label: Entity,
}

impl Street {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                TICK_MS,
            )))
            .init_resource::<WorldMirror>()
            .init_resource::<CollisionWorld>()
            .init_resource::<ReflexState>()
            .add_systems(Update, position_actor_name_labels);
        let (eye, name) = (Vec3::Y * EYE_M, Vec3::new(0.0, NAME_M, 10.0));
        let world = app.world_mut();
        world.spawn((
            NameAnchor(resident()),
            GlobalTransform::from_translation(name),
        ));
        world.spawn((
            PlayerCamera,
            Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: UVec2::new(1920, 1080),
                        scale_factor: 1.0,
                    }),
                    clip_from_view: Mat4::perspective_infinite_reverse_rh(1.2, 16.0 / 9.0, 0.1),
                    ..default()
                },
                ..default()
            },
            GlobalTransform::from(Transform::from_translation(eye).looking_at(name, Vec3::Y)),
        ));
        let label = world
            .spawn((
                ActorNameLabel(resident()),
                Node::default(),
                Visibility::Hidden,
                TextColor::default(),
                BackgroundColor::default(),
                TextShadow::default(),
            ))
            .id();
        app.update();
        Self { app, label }
    }

    /// Nothing between them but this box.
    fn only(&mut self, min: [f32; 3], max: [f32; 3]) {
        let mut solids = CollisionWorld::default();
        solids.add_box(min.into(), max.into());
        self.app.insert_resource(solids);
    }

    /// Somebody else with a name is there too.
    fn stand(&mut self, x: f32, z: f32) {
        let name = NameAnchor(ActorId(format!("{x} {z}")));
        let at = GlobalTransform::from_xyz(x, NAME_M, z);
        self.app.world_mut().spawn((name, at));
    }

    /// How much of the name there is so many ticks later.
    fn after(&mut self, ticks: u32) -> f32 {
        for _ in 0..ticks {
            self.app.update();
        }
        let world = self.app.world();
        match world.get::<Visibility>(self.label) {
            Some(Visibility::Hidden) => 0.0,
            _ => world.get::<TextColor>(self.label).unwrap().alpha(),
        }
    }

    fn say(&mut self, who: &str, to: Option<&str>) {
        let world = self.app.world_mut();
        let now = world.resource::<Time>().elapsed_secs_f64();
        let [who, to] = [Some(who), to].map(|id| id.map(|id| ActorId(id.into())));
        let mut reflex = world.resource_mut::<ReflexState>();
        reflex.note_speech(who.unwrap(), to, "Good day.", now);
    }

    /// Put the resident under the crosshair, or nobody.
    fn look_at_them(&mut self, looks: bool) {
        let actor = looks.then(|| FocusedActor {
            actor_id: resident(),
            entity: Entity::PLACEHOLDER,
            ray_distance_m: 9.5,
            body_distance_m: 10.0,
        });
        self.app.insert_resource(ActorFocus { actor, item: None });
    }
}

fn resident() -> ActorId {
    ActorId("resident".into())
}

#[test]
fn a_name_goes_behind_a_wall_and_comes_back_over_a_parapet() {
    let mut street = Street::new();
    assert_eq!(
        street.after(0),
        1.0,
        "a name is there at once in plain sight"
    );

    street.only([-3.0, 0.0, 4.9], [3.0, 4.0, 5.1]);
    let fading = street.after(1);
    assert!(fading > 0.5 && fading < 1.0, "{fading}");
    assert_eq!(street.after(5), 0.0);

    // As high as those of the terraces, and seen over.
    street.only([-3.0, 0.0, 4.9], [3.0, 1.3, 5.1]);
    let coming = street.after(1);
    assert!(coming > 0.0 && coming < 0.5, "{coming}");
    assert_eq!(street.after(5), 1.0);

    // Too narrow to hide anybody.
    street.only([-0.1, 0.0, 7.9], [0.1, 4.0, 8.1]);
    assert_eq!(street.after(6), 1.0);
    // They lean on it from this side.
    street.only([-3.0, 0.0, 10.2], [3.0, 4.0, 10.6]);
    assert_eq!(street.after(6), 1.0);
    // And from the other.
    street.only([-3.0, 0.0, 9.2], [3.0, 4.0, 9.6]);
    assert_eq!(street.after(6), 0.0);
}

#[test]
fn a_shut_door_hides_a_name_and_an_open_one_does_not() {
    let mut street = Street::new();
    let door = DynamicBarrier {
        half_size: Vec3::new(1.0, 2.0, 0.05),
        active: true,
    };
    let world = street.app.world_mut();
    let door = world.spawn((door, Transform::from_xyz(0.0, 2.0, 5.0))).id();
    assert_eq!(street.after(6), 0.0);
    let world = street.app.world_mut();
    world.get_mut::<DynamicBarrier>(door).unwrap().active = false;
    assert_eq!(street.after(6), 1.0);
    // Nor does a grate, that stops only a body.
    let world = street.app.world_mut();
    world.get_mut::<DynamicBarrier>(door).unwrap().active = true;
    world.entity_mut(door).insert(SeeThrough);
    assert_eq!(street.after(6), 1.0);
}

/// Their voice comes over the wall, and so does their name, until some time after the last
/// word. Two others who talk there have no names.
#[test]
fn who_talks_with_the_player_keeps_the_name_behind_a_wall() {
    let ticks = |seconds: f32| (seconds * 1000.0) as u32 / TICK_MS as u32;
    for answer in [false, true] {
        let mut street = Street::new();
        if !answer {
            // The player says something to them, and then a wall comes between.
            street.look_at_them(true);
            street.say(PLAYER_ID, None);
            assert_eq!(street.after(1), 1.0);
            street.look_at_them(false);
        }
        street.only([-3.0, 0.0, 4.9], [3.0, 4.0, 5.1]);
        if answer {
            assert_eq!(street.after(6), 0.0);
            for to in [Some("neighbour"), None] {
                street.say("resident", to);
                assert_eq!(street.after(6), 0.0, "to {to:?}");
            }
            street.say("resident", Some(PLAYER_ID));
        }
        assert_eq!(street.after(ticks(TALK_S - 1.0)), 1.0, "{answer}");
        // They go on without a name for whom it is. Three seconds for the line, and then
        // those of the pause.
        street.say("resident", None);
        assert_eq!(street.after(ticks(TALK_S + 2.0)), 1.0, "{answer}");
        assert_eq!(street.after(ticks(2.0)), 0.0, "{answer}");
    }
}

/// However many there are, a frame looks for only a few of them. All have their turn, and
/// the nearest first.
#[test]
fn a_crowd_is_looked_for_a_few_at_a_time() {
    let ids: Vec<ActorId> = (0..500).map(|i| ActorId(format!("p{i:03}"))).collect();
    let people = ids.iter().enumerate();
    let people: Vec<(&ActorId, Vec3)> = people
        .map(|(i, id)| (id, Vec3::Z * (1.0 + i as f32 * 0.05)))
        .collect();
    let looks = RefCell::new(Vec::new());
    // Every other one is behind something.
    let hides = |name: Vec3| {
        let number = ((name.z - 1.0) / 0.05).round() as usize;
        looks.borrow_mut().push(number);
        number % 2 == 1
    };
    let mut sight = NameSight::default();
    let mut shown = Vec::new();
    for frame in 0..500_usize.div_ceil(LOOKS_A_FRAME) {
        shown = sight.look(&people, 0.016, hides, |_, _| false);
        let first = frame * LOOKS_A_FRAME;
        let turn: Vec<usize> = (first..(first + LOOKS_A_FRAME).min(500)).collect();
        assert!(looks.take().starts_with(&turn), "frame {frame}");
    }
    for (number, shown) in shown.into_iter().enumerate() {
        assert_eq!(shown, if number % 2 == 1 { 0.0 } else { 1.0 }, "{number}");
    }
    assert_eq!(sight.people.len(), 500);
    sight.look(&people[..3], 0.016, hides, |_, _| false);
    assert_eq!(sight.people.len(), 3, "who is gone is forgotten");
}

/// Where many are in the picture the three nearest keep their names, and whoever the player
/// looks at or talks with. The others fade, and come back when most have gone. Whoever stands
/// behind the player does not count.
#[test]
fn a_crowd_has_only_the_names_that_there_is_room_for() {
    let ids: Vec<ActorId> = (0..40).map(|i| ActorId(format!("p{i:03}"))).collect();
    let people = ids.iter().enumerate();
    let people: Vec<(&ActorId, Vec3)> = people
        .map(|(i, id)| (id, Vec3::Z * (1.0 + i as f32)))
        .collect();
    let frame = |sight: &mut NameSight, many: usize, aimed: Option<usize>, talks: Option<usize>| {
        let people = &people[..many];
        let talks = |id: &ActorId, _| talks.is_some_and(|i| *id == ids[i]);
        let mut shown = sight.look(people, 0.05, |_| false, talks);
        let ahead = |name: Vec3| name.z > 0.0;
        sight.thin_out(people, &mut shown, 0.05, aimed.map(|i| &ids[i]), ahead);
        shown
    };
    let named = |many, aimed, talks| {
        let mut sight = NameSight::default();
        for _ in 0..20 {
            frame(&mut sight, many, aimed, talks);
        }
        let shown = frame(&mut sight, many, aimed, talks);
        assert!(shown.iter().all(|shown| *shown == 0.0 || *shown == 1.0));
        (0..many).filter(|&i| shown[i] > 0.0).collect::<Vec<_>>()
    };
    assert_eq!(named(CROWD, None, None).len(), CROWD);
    assert_eq!(named(CROWD + 1, None, None), [0, 1, 2]);
    assert_eq!(named(40, Some(30), Some(20)), [0, 1, 2, 20, 30]);

    let mut sight = NameSight::default();
    for _ in 0..5 {
        frame(&mut sight, CROWD, None, None);
    }
    let fading = frame(&mut sight, CROWD + 1, None, None);
    assert!(fading[5] > 0.5 && fading[5] < 1.0, "{fading:?}");
    assert_eq!((fading[0], fading[CROWD]), (1.0, 0.0));
    for (many, named) in [(CROWD_IS_OVER + 1, 3), (CROWD_IS_OVER, CROWD_IS_OVER)] {
        let mut shown = Vec::new();
        for _ in 0..5 {
            shown = frame(&mut sight, many, None, None);
        }
        let left = shown.iter().filter(|shown| **shown > 0.0);
        assert_eq!(left.count(), named, "of {many}");
    }

    // Ten behind the player, nearer than the five ahead.
    let around: Vec<(&ActorId, Vec3)> = ids[..15]
        .iter()
        .zip(0..15)
        .map(|(id, i)| {
            let z = if i < 10 { -1.0 } else { 1.0 };
            (id, Vec3::Z * z * (1.0 + i as f32))
        })
        .collect();
    let mut sight = NameSight::default();
    let mut shown = Vec::new();
    for _ in 0..5 {
        shown = sight.look(&around, 0.05, |_| false, |_, _| false);
        sight.thin_out(&around, &mut shown, 0.05, None, |name| name.z > 0.0);
    }
    assert_eq!(shown[10..], [1.0; 5]);

    // Whoever turns round to a crowd sees three names, and not first all of them.
    let mut sight = NameSight::default();
    let mut shown = Vec::new();
    for turned in [false, false, false, false, false, true] {
        shown = sight.look(&people, 0.05, |_| false, |_, _| false);
        sight.thin_out(&people, &mut shown, 0.05, None, |_| turned);
    }
    let left: Vec<usize> = (0..40).filter(|&i| shown[i] > 0.0).collect();
    assert_eq!(left, [0, 1, 2]);
}

/// Of names on top of each other only the nearest is whole. The others fade, and come back when
/// there is room. Where the two are a little apart, or as near as each other, nothing blinks.
#[test]
fn a_name_makes_way_for_a_nearer_one() {
    let ids: Vec<ActorId> = (0..3).map(|i| ActorId(format!("p{i}"))).collect();
    // How far to the right the name is, how far off its owner, and how strong it is there.
    let frame = |sight: &mut NameSight, names: &[(f32, f32, f32)]| {
        let people = ids.iter().zip(names);
        let people: Vec<(&ActorId, Vec3)> = people
            .map(|(id, (_, far, _))| (id, Vec3::Z * *far))
            .collect();
        let signs = names.iter().map(|&(x, distance_m, strength)| {
            let corner = Vec2::new(x, 500.0);
            Some(Sign {
                place: Rect::from_corners(corner, corner + Vec2::new(108.0, 26.0)),
                distance_m,
                strength,
            })
        });
        let signs: Vec<Option<Sign>> = signs.collect();
        let mut shown = sight.look(&people, 0.05, |_| false, |_, _| false);
        sight.make_way(&people, &signs, &mut shown, 0.05);
        shown
    };

    let mut sight = NameSight::default();
    let near = (100.0, 4.0, 1.0);
    let mut last = frame(&mut sight, &[near, (300.0, 5.0, 1.0)]);
    assert_eq!(last, [1.0, 1.0]);
    // The second walks behind the first, stops just beside, and goes on.
    for (x, frames, left) in [
        (150.0, 5, 0.0),
        (212.0, 9, 0.0),
        (215.0, 5, 1.0),
        (206.0, 9, 1.0),
        (204.0, 5, 0.0),
    ] {
        for _ in 0..frames {
            let shown = frame(&mut sight, &[near, (x, 5.0, 1.0)]);
            assert!((shown[1] - last[1]).abs() < 0.26, "{x}: {last:?} {shown:?}");
            assert_eq!(shown[0], 1.0, "{x}");
            last = shown;
        }
        assert_eq!(last[1], left, "{x}");
    }

    // Two who stand side by side sway, and the one who has the name keeps it.
    let mut sight = NameSight::default();
    assert_eq!(
        frame(&mut sight, &[(100.0, 4.0, 1.0), (150.0, 4.1, 1.0)]),
        [1.0, 0.0],
        "whoever comes into the picture has the name at once, or not at all"
    );
    for i in 0..100 {
        let sway = 0.2 * (i as f32 * 0.7).sin();
        let shown = frame(
            &mut sight,
            &[
                (100.0 + 14.0 * sway, 4.0 + sway, 1.0),
                (150.0, 4.1 - sway, 1.0),
            ],
        );
        assert_eq!(shown, [1.0, 0.0], "{i}");
    }
    for _ in 0..5 {
        last = frame(&mut sight, &[(100.0, 4.0, 1.0), (150.0, 3.0, 1.0)]);
    }
    assert_eq!(last, [0.0, 1.0]);

    // Who has made way takes no room, and neither does a name that can hardly be read.
    let row = [100.0, 180.0, 260.0].map(|x| (x, x / 20.0, 1.0));
    assert_eq!(frame(&mut NameSight::default(), &row), [1.0, 0.0, 1.0]);
    let faint = [(100.0, 14.0, 0.14), (120.0, 20.0, 1.0)];
    assert_eq!(frame(&mut NameSight::default(), &faint), [0.0, 1.0]);
    // Whoever talks with the player has the name before a nearer one who does not.
    let mut sight = NameSight::default();
    let pair = [near, (120.0, 5.0, 1.0)];
    frame(&mut sight, &pair);
    for _ in 0..5 {
        sight.people.get_mut(&ids[1]).unwrap().talk_s = TALK_S;
        last = frame(&mut sight, &pair);
    }
    assert_eq!(last, [0.0, 1.0]);
}

/// The same on the screen, by the size that the last layout gave the labels.
#[test]
fn a_name_on_the_screen_makes_way_for_a_nearer_one() {
    let mut street = Street::new();
    let nearer = ActorId("nearer".into());
    let world = street.app.world_mut();
    let at = |x: f32| GlobalTransform::from_xyz(x, NAME_M, 5.0);
    let anchor = world.spawn((NameAnchor(nearer.clone()), at(0.0))).id();
    let label = world
        .spawn((
            ActorNameLabel(nearer),
            Node::default(),
            Visibility::Hidden,
            TextColor::default(),
            BackgroundColor::default(),
            TextShadow::default(),
        ))
        .id();
    assert_eq!(street.after(6), 1.0, "without a layout there is no size");
    let world = street.app.world_mut();
    world.entity_mut(anchor).insert(at(3.0));
    for label in [label, street.label] {
        world.entity_mut(label).insert(ComputedNode {
            size: Vec2::new(216.0, 94.0),
            inverse_scale_factor: 0.5,
            ..default()
        });
    }
    assert_eq!(street.after(1), 1.0, "beside each other there is room");
    street.app.world_mut().entity_mut(anchor).insert(at(0.0));
    let fading = street.after(1);
    assert!(fading > 0.5 && fading < 1.0, "{fading}");
    assert_eq!(street.after(5), 0.0);
    assert_eq!(
        street.app.world().get::<Visibility>(label),
        Some(&Visibility::Inherited)
    );
    street.app.world_mut().entity_mut(anchor).insert(at(3.0));
    assert_eq!(street.after(6), 1.0);
}

/// The crowd is who is in the picture. Two just beside it are nearer than anybody in it, and
/// yet the resident is one of the nearest three.
#[test]
fn whoever_stands_beside_the_picture_takes_no_name_from_the_crowd_in_it() {
    let mut street = Street::new();
    for z in 11..21 {
        street.stand(0.5, z as f32);
    }
    for side in [-1.0, 1.0] {
        street.stand(side * 3.3, 2.3);
        street.stand(side, 8.5);
    }
    assert_eq!(street.after(6), 1.0);
    street.stand(0.0, 7.0);
    assert_eq!(street.after(6), 0.0);
}

/// Along a free way in the street nobody's name is hidden by something that is not drawn
/// there, and no high wall of the terraces lets one through.
#[test]
fn names_are_seen_along_the_streets_and_not_through_the_terraces() {
    for city in [City::Level, City::Terraces] {
        let ground = Ground::of(city);
        let (nav, solids) = match city {
            City::Level => {
                let json = include_str!("../../../assets/world/navigation.json");
                let bits = include_bytes!("../../../assets/world/navigation.bin");
                let nav = NavData::from_parts(json, bits).unwrap();
                (nav, crate::city::built_collision_world())
            }
            City::Terraces => {
                let mut app = crate::city::built_terraces();
                app.update();
                let mut solids = app.world_mut().resource_mut::<CollisionWorld>();
                (NavData::terraced().unwrap(), std::mem::take(&mut *solids))
            }
        };
        let mut world = World::new();
        world.insert_resource(solids);
        let mut state = SystemState::<Between>::new(&mut world);
        let between = state.get(&world).unwrap();
        let hides = |from: Vec2, to: Vec2| {
            let [eye, name] = [(from, EYE_M), (to, NAME_M)]
                .map(|(plan, over)| ground.over(plan.extend(over).xzy()));
            between.hides(eye, name)
        };

        // The way is as wide as a body there. So nothing stands in the line between the
        // two while it is no lower and no higher over the street than a body.
        let nodes: Vec<_> = (0..nav.node_count()).map(|i| nav.node_point(i)).collect();
        let (mut ways, mut lost) = (0, Vec::new());
        for from in nodes.iter().step_by(7) {
            for to in nodes.iter().step_by(5) {
                let long = from.distance(*to);
                if !(8.0..14.0).contains(&long) || !nav.segment_walkable_exact(*from, *to) {
                    continue;
                }
                let [a, b] = [from, to].map(|node| node.as_vec3().xz());
                let [low, high] = [ground.y(a) + EYE_M, ground.y(b) + NAME_M - EYES_M];
                let level = (0..=28).all(|i| {
                    let share = i as f32 / 28.0;
                    let over = low.lerp(high, share) - ground.y(a.lerp(b, share));
                    (0.35..1.8).contains(&over)
                });
                if level {
                    ways += 1;
                    if hides(a, b) {
                        lost.push([a, b]);
                    }
                }
            }
        }
        eprintln!(
            "LIV_NAMES {city:?} ways={ways} lost={} {lost:?}",
            lost.len()
        );
        assert!(ways > 500, "{city:?}: {ways}");
        assert!(lost.len() * 200 <= ways, "{city:?}: {lost:?}");

        if city == City::Level {
            continue;
        }
        let mut high = 0;
        for part in terrain::walls().iter().flat_map(|wall| wall.windows(2)) {
            let [a, b] = [part[0], part[1]].map(|p| Vec2::new(p[0] as f32, p[1] as f32));
            if a.distance(b) < 1.5 {
                continue;
            }
            // From well below the wall to well above it.
            let out = (b - a).normalize().perp();
            let at = [-3.0, -1.0, 1.0, 3.0].map(|side| a.midpoint(b) + out * side);
            let y = at.map(|p| ground.y(p));
            let steady = (y[1] - y[0]).abs() < 0.4 && (y[3] - y[2]).abs() < 0.4;
            if steady && (y[2] - y[1]).abs() >= 4.0 {
                high += 1;
                assert!(hides(at[0], at[3]) && hides(at[3], at[0]), "{part:?}");
            }
        }
        eprintln!("LIV_NAMES high={high}");
        assert!(high > 20, "{high}");

        // Five hundred people around the Tallage, and everybody within reach of a name.
        let middle = Vec2::new(-213.0, 40.0);
        let mut near: Vec<Vec2> = nodes.iter().map(|node| node.as_vec3().xz()).collect();
        near.sort_by(|a, b| a.distance(middle).total_cmp(&b.distance(middle)));
        let ids: Vec<ActorId> = (0..500).map(|i| ActorId(format!("p{i:03}"))).collect();
        let place = |plan: Vec2, over: f32| ground.over(plan.extend(over).xzy());
        let people = ids.iter().zip(&near);
        let people: Vec<(&ActorId, Vec3)> = people
            .map(|(id, plan)| (id, place(*plan, NAME_M)))
            .collect();
        let (eye, asked) = (place(middle, EYE_M), Cell::new(0));
        let mut sight = NameSight::default();
        let start = Instant::now();
        for _ in 0..600 {
            let hides = |name| {
                asked.set(asked.get() + 1);
                between.hides(eye, name)
            };
            sight.look(&people, 0.016, hides, |_, _| false);
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / 600.0;
        eprintln!(
            "LIV_NAMES people=500 asked={} us={us:.1}",
            asked.get() / 600
        );
        assert_eq!(asked.get(), 600 * LOOKS_A_FRAME);
    }
}

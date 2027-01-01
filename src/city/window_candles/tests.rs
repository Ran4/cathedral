use super::*;
use crate::{
    city::build_city,
    controller::CollisionWorld,
    smart_actors::{
        bridge::{BridgeCommand, BridgeEvent, BridgeHandle, BridgeInbox},
        local_engine::{self, SaveSettings},
        model::Position,
    },
};
use bevy::{asset::AssetPlugin, mesh::VertexAttributeValues, time::TimeUpdateStrategy};
use cathedral_sim::{EngineMessage, round::home_doors::HomeRest};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[test]
fn each_evening_has_a_dark_stair_interval_and_a_gentle_snuff() {
    let seed = stable_hash("omb_f0063") ^ stable_hash("p000v").rotate_left(16);
    let e = Evening::new(seed, 2);
    assert_ne!(e.leave, Evening::new(seed, 3).leave);
    for (minute, expected) in [
        (0.0, [0., 0.]),
        (12. * 60., [0., 0.]),
        (18. * 60., [0., 0.]),
        (e.strike + 1.5, [0.5, 0.]),
        (e.leave, [1., 0.]),
        (e.leave + 1., [0.5, 0.]),
        (e.leave + 2., [0., 0.]),
        (e.leave + 10., [0., 0.]),
        (e.leave + 11., [0., 0.5]),
        (e.leave + 12., [0., 1.]),
        (e.snuff, [0., 1.]),
        (e.snuff + 3., [0., 0.5]),
        (e.snuff + 6., [0., 0.]),
        (1439., [0., 0.]),
    ] {
        assert_eq!(e.levels(minute), expected, "{minute}");
    }
}

/// The windows over the Cut stand in pairs. One of a pair is lit at dusk, and the other at bedtime,
/// and every storey has a bright one.
#[test]
fn both_windows_of_a_pair_over_the_cut_have_a_candle() {
    let (mut pairs, mut high) = (0, 0);
    for house in &crate::city::plan::load().buildings {
        let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
        fronts::glaze(&mut windows, &mut rooms, house);
        let mut layout = Layout::default();
        layout.record(house, 0.0, 0.0, &windows);
        let Some(bays) = layout.buildings.get(&house.id) else {
            continue;
        };
        let candles = bays.iter().flat_map(|bay| [bay.downstairs, bay.upstairs]);
        let mut candles: Vec<_> = candles.flatten().collect();
        candles.sort_unstable();
        let panes: Vec<_> = (1..=windows.positions.len() / 4).collect();
        assert_eq!(candles, panes, "{}", house.id);
        let middles = windows.positions.chunks_exact(4);
        let middles = middles.map(|pane| (Vec3::from(pane[0]) + Vec3::from(pane[2])) * 0.5);
        // The house between Cinder Row and the Needle has storeys over both.
        let rows: BTreeSet<_> = middles
            .map(|at| {
                let storey = (at.y / BUILDING_FLOOR_HEIGHT).floor() as i32;
                (storey, fronts::over_the_street(&house.id, at.xz()))
            })
            .collect();
        let bright = bays.iter().filter(|bay| bay.gain == 1.0).count();
        assert_eq!(bright, rows.len(), "{}", house.id);
        let storeys: BTreeSet<_> = rows.iter().map(|(storey, _)| storey).collect();
        high += usize::from(storeys.len() > 1);
        // Only from the lowest row does the light reach the street.
        let low = |pane: &Pane| pane.at.y < 2.0 * BUILDING_FLOOR_HEIGHT;
        assert!(layout.street.iter().all(low), "{}", house.id);
        assert!(bays.iter().all(|bay| bay.downstairs.is_some()));
        pairs += bays.iter().filter(|bay| bay.upstairs.is_some()).count();
    }
    assert!(pairs > 60 && high > 10, "{pairs} pairs, {high} high fronts");
}

/// A house of four storeys with two windows on each of them to the street and to the yard. All of
/// them are in the middle of the house, so that none is that of a front.
fn tall_glass(house: &Building, storeys: i32) -> MeshData {
    let mut glass = MeshData::default();
    let corners = house.polygon.iter().map(|&at| Vec2::from_array(at));
    let [x, z] = (corners.sum::<Vec2>() / house.polygon.len() as f32).to_array();
    for (storey, out, along) in (0..storeys)
        .flat_map(|storey| [1.0, -1.0].map(|out| (storey, out)))
        .flat_map(|(storey, out)| [-1.95, 1.05].map(|along| (storey, out, along)))
    {
        let slot = glass.positions.len() as f32 / 4.0 + 1.0;
        let foot = storey as f32 * BUILDING_FLOOR_HEIGHT + 1.0;
        for [right, up] in [[0.0, 0.0], [0.9, 0.0], [0.9, 1.2], [0.0, 1.2]] {
            let at = [x + along + right, foot + up, z + 0.5 * out];
            glass.positions.push(at);
            glass.normals.push([0.0, 0.0, out]);
            glass.uvs_b.push([slot, 0.0]);
        }
    }
    glass
}

/// The household has the two lowest storeys as before. Those who live higher up have a light of
/// their own, which does not reach the street.
#[test]
fn the_storeys_over_the_second_have_their_own_hours() {
    let plan = crate::city::plan::load();
    let plain = |house: &&Building| !fronts::fronted(&house.id);
    let (mut lit, mut dark) = (0, 0);
    for house in plan.buildings.iter().filter(plain).take(200) {
        let mut layout = Layout::default();
        layout.record(house, 0.0, 0.0, &tall_glass(house, 4));
        let slots = |bays: &[Bay]| -> Vec<usize> {
            let slots = bays.iter().flat_map(|bay| [bay.downstairs, bay.upstairs]);
            let mut slots: Vec<usize> = slots.flatten().collect();
            slots.sort_unstable();
            slots
        };
        assert_eq!(
            slots(&layout.buildings[&house.id]),
            [1, 2, 3, 4, 5, 6, 7, 8]
        );
        assert!(layout.street.iter().all(|pane| pane.slot <= 8));
        let homes = &layout.above[&house.id];
        lit += homes.len();
        dark += 2 - homes.len();
        for home in homes {
            let slots = slots(&home.rooms);
            assert!(slots == [9, 10, 11, 12] || slots == [13, 14, 15, 16]);
            // One is bright to the street, and one to the yard.
            let bright = home.rooms.iter().filter(|bay| bay.gain == 1.0);
            let bright: Vec<_> = bright.filter_map(|bay| bay.downstairs).collect();
            assert_eq!(bright.len(), 2);
            assert_ne!((bright[0] - 1) % 4 / 2, (bright[1] - 1) % 4 / 2);
        }
        if let [second, third] = &homes[..] {
            let hours = [second, third].map(|home| Evening::new(home.seed, 2));
            assert_ne!(hours[0].strike, hours[1].strike);
        }
        // Control: over a house of two storeys there is nobody.
        let mut layout = Layout::default();
        layout.record(house, 0.0, 0.0, &tall_glass(house, 2));
        assert!(layout.above.is_empty());
    }
    let share = lit as f32 / (lit + dark) as f32;
    assert!((0.5..0.7).contains(&share), "{share}");
}

/// A tavern and a lodging house are lit where nobody lives: the whole hall until bedtime, and then
/// the rooms over it. Another house where nobody lives stays dark.
#[test]
fn a_tavern_is_lit_where_nobody_lives() {
    let plan = crate::city::plan::load();
    let (mut lit, mut dark) = (0, 0);
    for house in &plan.buildings {
        let mut layout = Layout::default();
        layout.record(house, 0.0, 0.0, &tall_glass(house, 2));
        let open = ["tavern", "lodging"].contains(&house.use_name.as_str());
        assert_eq!(layout.taverns.len(), usize::from(open), "{}", house.id);
        let Some(company) = layout.taverns.get(&house.id) else {
            dark += 1;
            continue;
        };
        lit += 1;
        let evening = Evening::new(company.seed, 2);
        let storeys = |minute: f32| {
            let mut samples = [0.0; 9];
            company.light(2, minute, &mut samples);
            // The first four panes are in the hall.
            [&samples[1..5], &samples[5..]].map(|storey| {
                let (low, high) = storey.iter().fold((1.0_f32, 0.0_f32), |(low, high), &s| {
                    (low.min(s), high.max(s))
                });
                (low > 0.89, high > 0.0)
            })
        };
        // All of them are bright, or none is lit.
        assert_eq!(
            storeys(evening.strike + 10.0),
            [(true, true), (false, false)]
        );
        assert_eq!(
            storeys(evening.leave + 13.0),
            [(false, false), (true, true)]
        );
        assert_eq!(storeys(evening.snuff + 6.0), [(false, false); 2]);
    }
    assert!(lit > 10 && dark > 700, "{lit} taverns, {dark} others");
}

// Use the local host with its ordinary clock, cast, case, movement slices
// and fake replies. Only mirror the two messages the window system needs.
fn receive(
    inbox: Res<BridgeInbox>,
    handle: Res<BridgeHandle>,
    mut clock: ResMut<WorldClockState>,
    mut loaded: MessageWriter<WorldLoaded>,
) {
    while let Some(event) = inbox.try_recv() {
        match event {
            BridgeEvent::Disconnected(reason)
            | BridgeEvent::Saved(Err(reason))
            | BridgeEvent::Loaded(Err(reason)) => panic!("{reason}"),
            BridgeEvent::Loaded(Ok(_)) => {
                loaded.write(WorldLoaded);
            }
            BridgeEvent::Message(message) => match *message {
                EngineMessage::Clock {
                    day,
                    day_fraction,
                    office,
                    weekday,
                    brightness,
                    scale,
                    seconds_per_day,
                } => {
                    *clock = WorldClockState {
                        present: true,
                        day,
                        fraction: day_fraction,
                        office,
                        weekday,
                        brightness,
                        scale,
                        seconds_per_day,
                    };
                }
                EngineMessage::Speech { event_id, .. } => handle
                    .try_send(BridgeCommand::SpeechPresented {
                        speech_event_id: event_id.0,
                    })
                    .unwrap(),
                _ => {}
            },
            _ => {}
        }
    }
}

const STEP: Duration = Duration::from_millis(400);

fn opening(extra: u32, dir: Option<&Path>) -> App {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../default_config.ron")).unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.smart_actors.extra_ambient_npcs = extra;
    config.smart_actors.clock.start_office = "lamplight".into();
    config.weather.mode = "clear".into();
    let (handle, inbox, guard, engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: dir.unwrap_or(Path::new("/dev/null")).to_owned(),
            boot_slot: None,
        },
    );
    assert!(matches!(
        inbox.try_recv(),
        Some(BridgeEvent::ProcessStarted)
    ));
    handle
        .try_send(BridgeCommand::Hello {
            position_m: Position::new(0.0, 0.91, 95.0).unwrap(),
            spatial_seq: 0,
        })
        .unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(Time::<Virtual>::from_max_delta(STEP))
        .insert_resource(guard)
        .insert_resource(handle)
        .insert_resource(inbox)
        .insert_non_send(engine)
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<CollisionWorld>()
        .init_resource::<WorldClockState>()
        .add_systems(Startup, build_city)
        .add_systems(
            PreUpdate,
            (local_engine::pump_local_engine, receive).chain(),
        );
    install(&mut app);
    app.update();
    let engine = app.world().non_send::<LocalEngine>();
    let round = engine.round().unwrap();
    assert_eq!(
        engine.world().unwrap().characters.len(),
        520 + extra as usize
    );
    assert_eq!(round.enrolled(), 514 + extra as usize);
    assert_eq!(
        round
            .sources()
            .iter()
            .map(|s| s.keeper.as_ref().unwrap().as_str())
            .collect::<Vec<_>>(),
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
        ]
    );
    let pot = round
        .stalls()
        .iter()
        .find(|s| s.name == "The Hungry Ox pot")
        .unwrap();
    assert_eq!(pot.vendor.as_ref().unwrap().as_str(), "g5brt");
    let c = app.world().resource::<WorldClockState>();
    assert_eq!(
        (c.day, c.fraction, c.scale, c.seconds_per_day),
        (2, 0.75, 1., 3600.)
    );
    app
}

// Inspect the final tiled meshes, not a second version of the opening rules.
// Each tri has a constant address, even where a tile splits a recess.
fn aperture_centres(app: &mut App) -> Vec<Vec3> {
    let mut query = app.world_mut().query::<(
        &Name,
        &Mesh3d,
        &MeshMaterial3d<WindowGlassMaterial>,
        &Transform,
    )>();
    let ecs = app.world();
    let candles = ecs.resource::<Candles>();
    let mut indices = vec![[0, 0]; candles.samples.len()];
    let mut centres = vec![Vec3::ZERO; indices.len()];
    for (name, mesh, material, transform) in query.iter(ecs) {
        let room = name.as_str().starts_with("Ombreval window rooms [");
        if !room && !name.as_str().starts_with("Ombreval windows [") {
            continue;
        }
        let mat = ecs
            .resource::<Assets<WindowGlassMaterial>>()
            .get(&material.0)
            .unwrap();
        assert_eq!(mat.extension.candles, candles.buffer);
        assert_eq!(mat.base.unlit, room);
        if !room {
            assert_eq!(mat.base.alpha_mode, AlphaMode::Blend);
            // From 22 m the pane is all one sees. Within 12 m there is glass, but through the
            // densest quarry (`window_glass.wgsl`) a fifth of the room and its candle as well.
            let fade = mat.extension.fade;
            assert_eq!((fade.x, fade.y), (12., 22.));
            assert!(fade.z > 0.3 && 1.3 * fade.z < 0.8, "{fade}");
        }
        let mesh = ecs.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
        let Some(VertexAttributeValues::Float32x2(coords)) = mesh.attribute(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!("no pane indices in {name}")
        };
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points in {name}")
        };
        let mut slot = 0;
        for (i, vertex) in mesh.indices().unwrap().iter().enumerate() {
            let [index, depth] = coords[vertex];
            if i % 3 == 0 {
                slot = index as usize;
                assert!(slot > 0);
            }
            assert_eq!(index, slot as f32);
            indices[slot][usize::from(room)] += 1;
            if room {
                assert!((0.16..1.51).contains(&depth));
            } else {
                assert_eq!(depth, super::super::ROOM_DEPTH);
                centres[slot] += (Vec3::from_array(points[vertex]) + transform.translation) / 6.;
            }
        }
    }
    // Behind the last ones there is a real room (`hungry_ox.rs`).
    // So there is behind those of its newer rooms, and the very last are those of its loft.
    let late = &candles.layout.late;
    let rooms = candles.layout.rooms.iter();
    let lodgers: Vec<usize> = rooms
        .chain(&candles.layout.lodgers)
        .map(|&(slot, _)| slot)
        .collect();
    for (slot, &count) in indices.iter().enumerate().skip(1) {
        let real = late.contains(&slot) || lodgers.contains(&slot);
        assert_eq!(count, [6, if real { 0 } else { 30 }], "{slot}");
    }
    let first = indices.len() - lodgers.len();
    assert_eq!(late.len(), 2);
    assert_eq!(late[1], late[0] + 1);
    assert_eq!(lodgers, (late[1] + 1..indices.len()).collect::<Vec<_>>());
    assert_eq!(first, late[1] + 1);
    centres
}

/// The light on the street comes from where the glass is drawn, on either ground.
#[test]
fn candlelight_falls_from_the_drawn_windows_in_both_cities() {
    for terraced in [false, true] {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::transform::TransformPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<CollisionWorld>()
        .init_resource::<crate::city::gates::GateRuntime>()
        .add_message::<crate::soundscape::SoundscapeCue>()
        .add_systems(Startup, build_city);
        if terraced {
            crate::city::terrain_trial::View::terraces().install(&mut app);
        }
        app.update();
        let centres = aperture_centres(&mut app);
        let street = &lights(&app).layout.street;
        assert!(street.len() > 1_000);
        for pane in street {
            let drawn = centres[pane.slot];
            assert!(pane.at.distance(drawn) < 0.01, "{} {drawn}", pane.at);
        }
        assert_eq!(street.iter().any(|pane| pane.at.y > 20.0), terraced);
        let world = app.world_mut();
        let spills = world
            .query_filtered::<(), With<Spill>>()
            .iter(world)
            .count();
        assert_eq!(spills, SPILLS);
    }
}

#[test]
fn generated_housemates_share_a_real_door_but_keep_their_own_hours() {
    let mut app = opening(96, None);
    let mut candles = app.world_mut().remove_resource::<Candles>().unwrap();
    let engine = app.world().non_send::<LocalEngine>();
    let town = engine.world().unwrap();
    let nav = town.nav.as_ref().unwrap();
    let mut neighbours: HashMap<_, Vec<_>> = HashMap::new();
    for id in town.characters.keys() {
        if let Some(home) = town.places.home_of(id) {
            let door = nav
                .doors()
                .iter()
                .find(|d| nav.node_point(d.node) == home.point)
                .unwrap();
            neighbours
                .entry(door.building.as_str())
                .or_default()
                .push(id.as_str());
        }
    }
    assert!(neighbours.len() > 413, "new doors as well as housemates");
    assert_eq!(
        candles.households.len(),
        neighbours.values().map(Vec::len).sum::<usize>()
    );
    let mut clock = *app.world().resource::<WorldClockState>();
    let mut distinct = Vec::new();
    for (building, people) in neighbours {
        if people.len() != 2 {
            continue;
        }
        let [first, second] = [people[0], people[1]].map(|id| {
            let seed = stable_hash(building) ^ stable_hash(id).rotate_left(16);
            candles.households.iter().find(|h| h.seed == seed).unwrap()
        });
        if candles.layout.buildings[building].len() < 2 {
            continue;
        }
        let [Some(a), Some(b)] = [first, second].map(|h| {
            let slot = h.rooms.iter().find_map(|r| r.downstairs)?;
            Some((Evening::new(h.seed, 2).strike, slot))
        }) else {
            continue;
        };
        assert_ne!(a.1, b.1);
        if (a.0 - b.0).abs() > 4. {
            distinct.push(if a.0 < b.0 { (a, b) } else { (b, a) });
        }
    }
    assert!(!distinct.is_empty());
    for ((strike, early), (_, late)) in distinct {
        clock.fraction = f64::from(strike + 3.5) / MINUTES;
        candles.project(Some(town), false, Some(&clock), Inn::default());
        assert!(candles.samples[early] > 0.);
        assert_eq!(candles.samples[late], 0.);
    }

    // Same clock, same-sized cast. A pause is a no-op, but replacing the
    // world must still rebind every room even if no time elapsed.
    let evening = candles.samples.clone();
    assert!(!candles.project(Some(town), false, Some(&clock), Inn::default()));
    assert!(candles.project(Some(town), true, Some(&clock), Inn::default()));
    assert_eq!(candles.samples, evening);
    clock.fraction = Office::HighWick.start_fraction();
    clock.brightness = 1.;
    assert!(candles.project(Some(town), false, Some(&clock), Inn::default()));
    assert_eq!(candles.samples[0], 1.);
    assert!(candles.samples[1..].iter().all(|&s| s == 0.));
}

/// The most gables beside each other over a street with fronts without a light to it.
fn darkest(candles: &Candles) -> usize {
    let mut most = 0;
    for row in fronts::rows() {
        let mut dark = 0;
        for home in row {
            let bays = candles.layout.buildings[home.house].iter();
            let mut panes = bays
                .filter(|bay| bay.front == Some(home.edge))
                .filter_map(|bay| bay.downstairs);
            dark += home.gables;
            if panes.any(|slot| candles.samples[slot] > 0.5) {
                dark = 0;
            }
            most = most.max(dark);
        }
    }
    most
}

/// With the shipped cast and with a crowd: at eight in the evening some front is always lit.
#[test]
fn the_cut_is_never_dark_for_three_gables() {
    for extra in [0, 1000] {
        let mut app = opening(extra, None);
        let mut candles = app.world_mut().remove_resource::<Candles>().unwrap();
        let engine = app.world().non_send::<LocalEngine>();
        let town = engine.world();
        let mut clock = *app.world().resource::<WorldClockState>();
        clock.fraction = 20.0 / 24.0;
        candles.project(town, true, Some(&clock), Inn::default());
        let found = darkest(&candles);
        println!(
            "CANDLES extra={extra} clerks={} dark={found}",
            candles.clerks.len()
        );
        assert!(found < DARK_GABLES, "{extra}: {found} dark gables");
        // Control: without those who sit late there are too many.
        candles.clerks.clear();
        candles.last = None;
        candles.project(town, false, Some(&clock), Inn::default());
        assert!(darkest(&candles) >= DARK_GABLES, "{extra}");
    }
}

/// All the windows in the fronts.
fn glazed() -> Layout {
    let mut layout = Layout::default();
    let [mut windows, mut rooms] = [MeshData::default(), MeshData::default()];
    for house in &crate::city::plan::load().buildings {
        fronts::glaze(&mut windows, &mut rooms, house);
        layout.record(house, 0.0, 0.0, &windows);
    }
    layout
}

/// Nobody sits late in a house that is nailed up. The one beside it has the light.
#[test]
fn a_house_that_is_nailed_up_stays_dark() {
    let layout = glazed();
    let clerks = layout.clerks(&[]);
    let sits = |house| clerks.iter().any(|clerk| clerk.seed == stable_hash(house));
    for (empty, beside) in [("omb_f0291", "omb_f0292"), ("omb_f0294", "omb_f0295")] {
        let bays = layout.buildings.get(empty).into_iter().flatten();
        assert_eq!(bays.filter(|bay| bay.front.is_some()).count(), 0, "{empty}");
        assert!(!sits(empty) && sits(beside), "{empty} {beside}");
    }
}

/// Somebody who lives in the house and has a light only to the yard leaves the street dark.
#[test]
fn a_light_to_the_yard_does_not_count_over_the_cut() {
    let layout = glazed();
    let home = |rooms| [Household { seed: 0, rooms }];
    let nobody = layout.clerks(&[]).len();
    // Eleven of them over the Cut, ten, eleven and eight over the streets in the east, and one on
    // each side of Cinder Row. In the Needle there are not three gables in a row. Over the Cut down
    // to the Shambles there are two in the west and three in the east. Then six over Crookneck
    // Lane, eight past the bellfounders and six on the way from Saint Maren's, one and two on the sides
    // of the lane behind the bonded warehouse, and one on each side of Maren's Slip. Five beside the Gradine, one on it,
    // two by the great stair and four at the upper end of Fabric Way. Within the Wool Gate there is
    // one, within the Stone Gate four, on the way to the Bellstand two, at the Chain Bridge two, by
    // the Old Sluice five, and behind the workshops of the Stone Gate one. Across from the smokehouses
    // there is one, and on the way to the Ilvane Chapel one. In the yard behind the bonded warehouse
    // there is one, and over River Cartway there are four. Round the open plots inside the western wall
    // there are three: two on one side, and one across from them. On the way from the Cut to the
    // Wickmarket there are four, and on that from the small church to the eastern wall three. Across from the
    // places by the wall of the city there are two by the kiln, two by the river gates, and one each by the
    // loads, the sacks and the bark mill. On the way from the western wall to the Wickmarket there are seven, and
    // one each on the way south from it and in the lofts of the draper. In the back streets of the south there is
    // one on the way from the tanners to the Bellstand, one along the inside of the western wall, two across from
    // the church of the River Ward, two on the way from the Tallage, four behind the west side of the Cut and three
    // on the way from Fabric Way. Along the way that goes round from Fabric Way to the Bellstand there
    // are five and six, and along the ring street eight in the east and nine in the north. Round the cathedral and
    // from there to the Tallage there are ten. In the streets between the small church and the eastern wall there
    // are six, and three and six along the road within it. In the lanes between the quarters there are three by the
    // sexton, five past the Seven Lofts, two on the way up to them, one below the Old Sluice and one behind the
    // Shambles, and three more on the way from Fabric Way.
    let first = 11 + 10 + 11 + 8 + 2 + 5 + 6 + 8 + 6 + 3 + 2;
    let then = 5 + 1 + 2 + 4 + 1 + 4 + 2 + 2 + 5 + 1;
    let across = 2 + 2 + 1 + 1 + 1;
    let west = 7 + 1 + 1;
    let back = 1 + 1 + 2 + 2 + 4 + 3;
    let north = 3 + 2 + 3 + 3 + 4 + 2 + 2 + 2 + 2 + 4 + 1;
    let church = 3 + 1 + 2 + 1 + 1 + 1 + 1;
    let east = 6 + 3 + 6;
    let lanes = 3 + 5 + 2 + 1 + 1 + 3;
    let base = first + then + 1 + 1 + 1 + 4 + 3 + 4 + 3 + across + west + back + north;
    assert_eq!(nobody, base + church + east + lanes);
    let yard = Bay {
        downstairs: Some(usize::MAX),
        ..default()
    };
    assert_eq!(layout.clerks(&home(vec![yard])).len(), nobody);
    // Control: with a light in every front nobody has to sit late.
    let fronts = layout.buildings.values().flatten().copied().collect();
    assert_eq!(layout.clerks(&home(fronts)).len(), 0);
}

/// Only an explicitly requested evidence run writes checkpoints. Require
/// an empty private input directory and never use a player's save path.
fn evidence() -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("CATHEDRAL_12_EVIDENCE_DIR")?);
    assert!(base.starts_with("/tmp") && base != Path::new("/tmp"));
    assert_eq!(base.canonicalize().unwrap(), base);
    assert!(base.read_dir().unwrap().next().is_none());
    let dir = base.join(format!("windows-12-{}", std::process::id()));
    let mut private = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    private.create(&dir).unwrap();
    println!("CANDLES_12_FIXTURES={}", dir.display());
    Some(dir)
}

fn lights(app: &App) -> &Candles {
    app.world().resource::<Candles>()
}

/// The light of every window but those that are always lit.
fn homes(candles: &Candles) -> &[f32] {
    let layout = &candles.layout;
    let inn = layout.late.len() + layout.rooms.len() + layout.lodgers.len();
    &candles.samples[1..candles.samples.len() - inn]
}

/// The Hungry Ox shows no light by day. As it gets dark both its windows shine, until the morning,
/// and throw their light on the street.
#[test]
fn the_windows_of_the_inn_shine_all_night() {
    let [mut glass, mut frames] = [MeshData::default(), MeshData::default()];
    crate::city::hungry_ox::glaze(&mut glass, &mut frames, None, [1.0; 3]);
    let mut layout = Layout::default();
    layout.keep_lit(&glass);
    assert_eq!(layout.late, [1, 2]);
    let mut candles = Candles {
        samples: vec![0.0; layout.panes + 1],
        layout,
        lit: Vec::new(),
        households: Vec::new(),
        clerks: Vec::new(),
        taverns: Vec::new(),
        above: Vec::new(),
        census: None,
        buffer: Handle::default(),
        last: None,
    };
    let clock = cathedral_sim::WorldClock::new(86_400.0, Office::HighWick, 2, 0.05);
    for (hour, lit) in [
        (12.0, 0.0),
        (16.9, 0.0),
        (20.0, LATE),
        (23.5, LATE),
        (28.0, LATE),
        (31.0, 0.0),
    ] {
        let now = (hour - 12.0) * 3_600.0;
        candles.project(
            None,
            false,
            Some(&WorldClockState {
                present: true,
                fraction: clock.at(now).fraction,
                brightness: clock.brightness(now),
                ..default()
            }),
            Inn::default(),
        );
        assert_eq!(candles.samples[1..], [lit; 2], "{hour}");
        assert_eq!(candles.lit.len(), if lit > 0.0 { 2 } else { 0 }, "{hour}");
    }
}

// Extraction takes the bytes. A new light has to reach the *existing*
// material buffer after that, including on the very first change.
fn take_upload(app: &mut App, buffer: &Handle<ShaderBuffer>) -> Vec<u8> {
    assert_eq!(&lights(app).buffer, buffer);
    let bytes = app
        .world_mut()
        .resource_mut::<Assets<ShaderBuffer>>()
        .get_mut(buffer)
        .unwrap()
        .data
        .take()
        .unwrap();
    let samples = &lights(app).samples;
    assert_eq!(bytes.len(), samples.len() * 4);
    for (value, word) in samples.iter().zip(bytes.chunks_exact(4)) {
        assert_eq!(value.to_le_bytes(), word);
    }
    bytes
}

/// The hall and the chamber of a house that has a front: two windows beside each other in it.
fn front_pair(candles: &Candles, centres: &[Vec3], building: &str) -> [usize; 2] {
    let mut bays = candles.layout.buildings[building].iter();
    let bay = bays.find(|bay| bay.front.is_some() && bay.gain == 1. && bay.upstairs.is_some());
    let bay = bay.unwrap();
    let pair = [bay.downstairs.unwrap(), bay.upstairs.unwrap()];
    let [hall, chamber] = pair.map(|i| centres[i]);
    assert!((hall.y - chamber.y).abs() < 0.001);
    assert!(hall.xz().distance(chamber.xz()) < 1.1);
    pair
}

fn street_pair(candles: &Candles, centres: &[Vec3], building: &str, x: f32, z: f32) -> [usize; 2] {
    let bay = candles.layout.buildings[building]
        .iter()
        .find(|bay| {
            bay.downstairs
                .is_some_and(|s| centres[s].xz().distance(vec2(x, z)) < 0.3)
        })
        .unwrap();
    let pair = [bay.downstairs.unwrap(), bay.upstairs.unwrap()];
    let [bottom, top] = pair.map(|i| centres[i]);
    assert!((top.y - bottom.y - BUILDING_FLOOR_HEIGHT).abs() < 0.001);
    assert!(top.xz().distance(bottom.xz()) < 1.);
    assert_eq!(bay.gain, 1.);
    pair
}

#[test]
fn fabric_way_on_the_shipped_clock() {
    let dir = evidence();
    let mut app = opening(0, dir.as_deref());
    let centres = aperture_centres(&mut app);
    let candles = lights(&app);
    let buffer = candles.buffer.clone();
    let fabric = front_pair(candles, &centres, "omb_f0063");
    let store = front_pair(candles, &centres, "omb_f0062");
    let wick = street_pair(candles, &centres, "omb_f0057", -30.10, 277.25);
    let engine = app.world().non_send::<LocalEngine>();
    let town = engine.world().unwrap();
    let id = town.characters["p000v"].id();
    let home = town.nav.as_ref().unwrap().node_point(939);
    assert_eq!(town.places.home_of(id).unwrap().point, home);
    assert!(town.characters["p000v"].position_m().distance(home) > 25.);
    let residents: HashSet<String> = Layout::residents(town)
        .keys()
        .map(|id| id.to_string())
        .collect();
    assert_eq!(candles.households.len(), 413);
    let pairs = candles
        .households
        .iter()
        .filter(|h| {
            h.rooms
                .iter()
                .any(|b| b.downstairs.is_some() && b.upstairs.is_some())
        })
        .count();
    assert_eq!(pairs, 364);
    let singles = candles
        .households
        .iter()
        .filter(|h| h.rooms.iter().all(|b| b.upstairs.is_none()))
        .count();
    assert_eq!(singles, 49);
    assert!(candles.samples[1..].iter().all(|&s| s == 0.));
    take_upload(&mut app, &buffer);

    // At 1x and 3600 s/day each movement poll advances 9.6 game seconds.
    // The full city walks through the evening. No teleports or clock jumps.
    let mut arrival = None;
    let mut stairs = Vec::new();
    for step in 1..=1594 {
        let slot = match step {
            938 => Some("supper12"), // 20:30:05
            1169 => Some("turn12"),  // 21:07:02
            1250 => Some("rise12"),  // 21:20:00
            1594 => Some("night12"), // 22:15:02
            _ => None,
        };
        if let Some(slot) = slot
            && dir.is_some()
        {
            app.world()
                .resource::<BridgeHandle>()
                .try_send(BridgeCommand::Save {
                    slot: slot.into(),
                    host: default(),
                })
                .unwrap();
        }
        app.update();
        let clock = app.world().resource::<WorldClockState>();
        let seconds = clock.fraction * 86400.;
        let candles = lights(&app);
        let sample = |pair: [usize; 2]| pair.map(|i| candles.samples[i]);
        let [down, up] = sample(fabric);
        assert_eq!(sample(store), [0., 0.]);
        assert_eq!(down * up, 0.);
        let engine = app.world().non_send::<LocalEngine>();
        let town = engine.world().unwrap();
        let porter = &town.characters["p000v"];
        if arrival.is_none()
            && engine.round().unwrap().home_rest(town, porter.id()) == Some(HomeRest::AtDoor)
        {
            assert!(porter.position_m().distance(home) <= 3.);
            arrival = Some(seconds);
            println!(
                "Fabric Way arrival on day {} at {seconds:.1} seconds",
                clock.day
            );
        }
        if let Some(slot) = slot {
            assert_eq!(clock.day, 2);
            assert!((seconds - (64800. + f64::from(step) * 9.6)).abs() < 0.1);
            println!("{slot} day {} at {seconds:.1} seconds", clock.day);
        }
        match step {
            938 => {
                assert!(down > 0.89 && sample(wick)[0] > 0.89);
                let occupied = candles
                    .households
                    .iter()
                    .chain(&candles.clerks)
                    .chain(&candles.taverns)
                    .chain(&candles.above)
                    .flat_map(|h| &h.rooms)
                    .filter_map(|b| b.downstairs)
                    .collect::<Vec<_>>();
                assert!(occupied.iter().all(|&i| candles.samples[i] > 0.));
                // Some of the tall taverns have guests under the roof as well.
                let inns = candles.layout.taverns.keys();
                let inns = inns.filter_map(|id| candles.layout.above.get(id));
                let inns = inns.flatten().flat_map(|home| &home.rooms);
                let mut inns = inns.filter_map(|bay| bay.downstairs).peekable();
                assert!(inns.peek().is_some());
                assert!(inns.all(|i| candles.samples[i] > 0.));
                assert_eq!(
                    homes(candles).iter().filter(|&&s| s > 0.).count(),
                    occupied.len()
                );
                // In two in three of the tall houses where somebody lives there is a light over
                // the second storey as well.
                let tall = |id: &&String| {
                    candles.layout.above.contains_key(*id) && residents.contains(id.as_str())
                };
                let homes = candles.layout.buildings.keys().filter(tall);
                let [mut lit, mut all] = [0, 0];
                for id in homes {
                    let above = candles.layout.above[id].iter().flat_map(|home| &home.rooms);
                    let mut panes = above.filter_map(|bay| bay.downstairs);
                    all += 1;
                    lit += usize::from(panes.any(|i| candles.samples[i] > 0.89));
                }
                println!("CANDLES above: {lit} of {all} tall houses");
                assert!(all > 100 && (all / 2..all).contains(&lit), "{lit} of {all}");
                // Somebody lives in ten of the 26 houses with a front over the Cut, one more is a
                // tavern, and in five somebody sits late. Each of them has a light over the street,
                // and one above the lowest row as well, but for the three with a single storey.
                let homes = &candles.layout.buildings;
                let burns = |id: &str, above: f32| {
                    let panes = homes[id].iter().filter_map(|bay| bay.downstairs);
                    let mut panes = panes.filter(|&i| candles.samples[i] > 0.5);
                    panes.any(|i| {
                        let at = centres[i];
                        at.y > above && fronts::over_the_street(id, at.xz()).is_some()
                    })
                };
                // The two sides of the Cut are the first two rows.
                let rows = &fronts::rows()[..2];
                let sits_late = |home: &&fronts::Home| {
                    let mut clerks = candles.clerks.iter();
                    clerks.any(|clerk| clerk.seed == stable_hash(home.house))
                };
                assert_eq!(rows.iter().flatten().filter(sits_late).count(), 5);
                let lit = [0.0, 2.0 * BUILDING_FLOOR_HEIGHT].map(|above| {
                    let homes = rows.iter().flatten();
                    homes.filter(|home| burns(home.house, above)).count()
                });
                assert_eq!(lit, [16, 13]);
                assert!(darkest(candles) < DARK_GABLES);
                take_upload(&mut app, &buffer);
            }
            1169 => assert!(down > 0.89 && sample(wick)[1] > 0.89),
            1250 => {
                assert_eq!([down, up], [0., 0.]);
                assert!(arrival.is_some());
                stairs = take_upload(&mut app, &buffer);
            }
            1313 => {
                assert!(up > 0.89); // 21:30
                let late = candles.clerks.iter().flat_map(|clerk| &clerk.rooms);
                let mut late = late.filter_map(|bay| bay.downstairs);
                assert!(late.all(|i| candles.samples[i] == 0.), "they are not home");
                let above = candles.above.iter().flat_map(|home| &home.rooms);
                let mut above = above.filter_map(|bay| bay.downstairs);
                assert!(above.all(|i| candles.samples[i] == 0.), "they sleep");
            }
            1413 => assert!(up > 0. && up < 0.89), // 21:46
            1594 => {
                assert_eq!(clock.brightness, 0.05);
                assert!(candles.samples[0] < 0.003);
                assert!(homes(candles).iter().all(|&s| s == 0.));
                take_upload(&mut app, &buffer);
            }
            _ => {}
        }
    }
    if dir.is_some() {
        // The asynchronous writer queues loads behind writes. Stop the
        // clock until the actual restore receipt, then take one normal step.
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.world()
            .resource::<BridgeHandle>()
            .try_send(BridgeCommand::Load {
                slot: "rise12".into(),
            })
            .unwrap();
        let start = Instant::now();
        while app.world().resource::<WorldClockState>().fraction > 22. / 24. {
            assert!(start.elapsed() < Duration::from_secs(30), "restore timeout");
            app.update();
            std::thread::yield_now();
        }
        assert_eq!(take_upload(&mut app, &buffer), stairs);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(STEP));
        app.update();
        assert_ne!(take_upload(&mut app, &buffer), stairs);
        for _ in 1..50 {
            app.update();
        }
        assert!(lights(&app).samples[fabric[1]] > 0.89);
    }
}

//! The player at the head of the long board, with the engine played by the test.

use std::time::Duration;

use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim::evening::{
    EveningView,
    shove::board::{LINE_X, STRENGTHS, Stroke, in_the_city, middle_of, speed_of, speed_to},
};

use super::*;

const FRAME: f32 = 1.0 / 60.0;

struct Table {
    app: App,
    view: View,
}

fn stroke(speed: f64, way: f64, other: Option<[f64; 2]>) -> Stroke {
    Stroke {
        speed,
        way,
        other,
        wood: 1.0,
    }
}

impl Table {
    /// In the level city, with the player so far from the middle of the board.
    fn set(x: f64, z: f64) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                FRAME,
            )))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .init_resource::<PlayerEvening>()
            .init_resource::<AccumulatedMouseMotion>()
            .insert_resource(AllRound::default())
            .add_message::<Press>();
        build(&mut app);
        let floor = in_the_city([x, z]).as_vec3().with_y(0.12 + 0.91);
        let mut looks = PlayerController::default();
        // Along the board, a little down.
        let way = (in_the_city([0.0, 0.0]) - in_the_city([1.0, 0.0])).as_vec3();
        looks.face((-way.x).atan2(-way.z), -0.16);
        let body =
            Transform::from_translation(floor).with_rotation(Quat::from_rotation_y(looks.yaw()));
        let pitch = Quat::from_rotation_x(looks.pitch());
        let body = app.world_mut().spawn((looks, body)).id();
        app.world_mut().spawn((
            PlayerCamera,
            Transform::from_xyz(0.0, EYE_OFFSET, 0.0).with_rotation(pitch),
            Projection::Perspective(PerspectiveProjection {
                fov: 70_f32.to_radians(),
                ..default()
            }),
            ChildOf(body),
        ));
        let view = View {
            hand: Some(24),
            ..default()
        };
        let mut table = Self { app, view };
        table.says();
        table.run(1.5);
        table
    }

    fn says(&mut self) {
        let view = EveningView {
            shove: self.view.clone(),
            ..default()
        };
        self.app
            .world_mut()
            .resource_mut::<PlayerEvening>()
            .take(view);
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME).round() as usize {
            self.app.update();
        }
    }

    /// Somebody shoves, and the engine says so.
    fn shoves(&mut self, by: Side, stroke: Stroke) {
        let count = self.view.made.map_or(0, |made| made.count) + 1;
        let ends = Glide::of(&stroke).ends();
        self.view.coins[by as usize] = ends[0];
        if ends[1].is_some() {
            self.view.coins[by.other() as usize] = ends[1];
        }
        self.view.made = Some(Made { count, by, stroke });
        self.view.hand = None;
        self.says();
    }

    /// The parts that are to be seen, and where they are on the board.
    fn seen(&mut self, which: Part) -> Option<Transform> {
        let world = self.app.world_mut();
        let mut parts = world.query::<(&Part, &Transform, &Visibility)>();
        let (_, at, visible) = parts
            .iter(world)
            .find(|(part, ..)| **part == which)
            .unwrap();
        (*visible != Visibility::Hidden).then_some(*at)
    }

    fn eye(&mut self) -> (Vec3, [f32; 2], f32) {
        let world = self.app.world_mut();
        let mut camera = world.query::<(&GlobalTransform, &Projection)>();
        let (at, lens) = camera.single(world).unwrap();
        let Projection::Perspective(lens) = lens else {
            panic!()
        };
        let (at, sees) = (at.translation(), lens.fov);
        let mut player = world.query::<&PlayerController>();
        let player = player.single(world).unwrap();
        (at, [player.yaw(), player.pitch()], sees)
    }

    /// Where a place on the board is in the picture, from -1 to 1 each way.
    fn in_the_picture(&mut self, at: Vec3) -> Vec2 {
        let world = self.app.world_mut();
        let board = place_of(world);
        let mut camera = world.query::<(&GlobalTransform, &Projection)>();
        let (eye, lens) = camera.single(world).unwrap();
        let Projection::Perspective(lens) = lens else {
            panic!()
        };
        let way = eye
            .affine()
            .inverse()
            .transform_point3(board.transform_point(at));
        let half = (lens.fov * 0.5).tan();
        vec2(way.x / (16.0 / 9.0), way.y) / (-way.z * half)
    }
}

fn place_of(world: &mut World) -> Transform {
    let mut parts = world.query::<(&Part, &Transform)>();
    *parts
        .iter(world)
        .find(|(part, _)| **part == Part::Board)
        .unwrap()
        .1
}

/// The board of the game is the one that the glide is worked out on.
#[test]
fn the_board_lies_where_the_sim_has_it() {
    let mut table = Table::set(2.4, 0.0);
    let place = place_of(table.app.world_mut());
    for at in [[LINE_X, 0.2], [-1.7, -0.2], [0.3, 0.0]] {
        let [x, z] = at.map(|m| m as f32);
        let off = place
            .transform_point(vec3(x, 0.0, z))
            .distance(in_the_city(at).as_vec3());
        assert!(off < 1e-3, "{at:?} is {off} m off");
    }
}

/// The fingers are on the coin however hard one is to shove, and nothing of the arm goes through the board.
#[test]
fn the_fingers_lie_on_the_coin() {
    let corners = |mesh: &Mesh| -> Vec<Vec3> {
        let at = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        at.iter().map(|at| Vec3::from(*at)).collect()
    };
    let (hand, sleeve) = (
        corners(&rig::hand_mesh()),
        corners(&hands::sleeve_mesh(false)),
    );
    let mut table = Table::set(2.4, 0.0);
    for strength in [0, 24, STRENGTHS - 1] {
        table.view.hand = Some(strength);
        table.says();
        table.run(1.0);
        let coin = table.seen(Part::Coins(2)).unwrap().translation;
        let back = coin.x - START_X as f32;
        assert!(
            (back - board::drawn_back_m(strength) as f32).abs() < 2e-3,
            "{back}"
        );
        let [pose, arm] = [Part::Hand, Part::Sleeve].map(|part| table.seen(part).unwrap());
        let top = coin.y + 0.0022;
        let hand = hand.iter().map(|at| pose.transform_point(*at));
        let on_it = hand
            .clone()
            .filter(|at| at.xz().distance(coin.xz()) < 0.019);
        let low = on_it.map(|at| at.y - top).fold(f32::MAX, f32::min);
        assert!(
            (-0.002..0.003).contains(&low),
            "the fingers are {low} m over the coin"
        );
        let low = hand.map(|at| at.y).fold(f32::MAX, f32::min);
        assert!(low > 0.0, "the hand is {low} m in the wood");
        // The sleeve goes over the rail.
        let arm = sleeve.iter().map(|at| arm.transform_point(*at));
        let low = arm
            .filter(|at| at.z > -0.35)
            .map(|at| at.y)
            .fold(f32::MAX, f32::min);
        assert!(low > 0.012, "the sleeve is {low} m over the wood");
        // And one sees the coin that one has a hand on, when one looks at the beds.
        let at = table.in_the_picture(coin);
        assert!(
            at.abs().max_element() < 1.0,
            "the coin is at {at} in the picture"
        );
    }
}

/// From the line to where it stops the coin neither jumps nor goes faster than it was sent off.
#[test]
fn the_coin_goes_from_the_hand_to_where_it_lies() {
    for (stroke, over) in [
        (stroke(speed_of(30), 0.01, Some([-1.0, 0.0])), false),
        (stroke(speed_to(middle_of(9), 0.0, 1.0), 0.0, None), false),
        (stroke(3.6, 0.0, Some([-1.2, 0.01])), false),
        (stroke(speed_of(40), 0.14, None), true),
    ] {
        let mut table = Table::set(2.4, 0.0);
        if let Some(at) = stroke.other {
            table.view.coins[1] = Some(Lies { at, over: false });
            table.says();
            table.run(0.1);
        }
        let mut last = table.seen(Part::Coins(2)).unwrap().translation;
        table.shoves(Side::Player, stroke);
        let fastest = stroke.speed as f32 * FRAME * 1.25;
        for _ in 0..(5.0 / FRAME) as usize {
            table.run(FRAME);
            let now = table.seen(Part::Coins(0)).unwrap().translation;
            let went = now.xz().distance(last.xz());
            assert!(went < fastest.max(0.04 * 1.01), "{went} m in a frame");
            last = now;
        }
        let ends = table.view.coins[0].unwrap();
        assert_eq!((last, ends.over), (lying(ends), over));
        if stroke.other.is_some() {
            let other = table.seen(Part::Coins(1)).unwrap().translation;
            assert_eq!(other, lying(table.view.coins[1].unwrap()));
        }
        assert_eq!(
            table.seen(Part::Coins(2)),
            None,
            "nobody has a hand on a coin now"
        );
    }
}

/// The eyes go with the coin, closer the further off it is, and up again to where they were, so that one can
/// shove the next a little to the side of it. Whoever moves the mouse looks where they like.
#[test]
fn the_eyes_go_with_the_coin_and_back() {
    let mut table = Table::set(2.55, 0.05);
    let (stood, looked, sees) = table.eye();
    table.shoves(
        Side::Player,
        stroke(speed_to(middle_of(8), 0.0, 1.0), 0.0, None),
    );
    let (mut last, mut least) = ((stood, looked), sees);
    for frame in 0..(4.6 / FRAME) as usize {
        table.run(FRAME);
        let (at, looks, now) = table.eye();
        assert!(
            at.distance(last.0) < 0.025,
            "the eyes jump {} m",
            at.distance(last.0)
        );
        let turned = turn(last.1[0], looks[0])
            .abs()
            .max((looks[1] - last.1[1]).abs());
        assert!(turned < 0.05, "they turn {turned} in a frame");
        (last, least) = ((at, looks), least.min(now));
        // From when it is half-way they see it, and when it lies it is near the middle.
        let coin = table.seen(Part::Coins(0)).unwrap().translation;
        let at = table.in_the_picture(coin);
        let edge = if (1.9..2.6).contains(&(frame as f32 * FRAME)) {
            0.35
        } else {
            1.0
        };
        if (0.5..2.6).contains(&(frame as f32 * FRAME)) {
            assert!(
                at.abs().max_element() < edge,
                "{frame}: the coin is at {at}"
            );
        }
    }
    assert!(least.to_degrees() < 20.0, "{}", least.to_degrees());
    let (_, looks, now) = table.eye();
    assert!(
        (now - sees).abs() < 1e-4
            && turn(looks[0], looked[0]).abs() < 1e-3
            && (looks[1] - looked[1]).abs() < 1e-3
    );

    // The next time the mouse is moved.
    table.shoves(
        Side::Player,
        stroke(speed_to(middle_of(8), 0.0, 1.0), 0.0, None),
    );
    table.run(1.0);
    table
        .app
        .world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = vec2(20.0, 0.0);
    table.run(FRAME);
    table
        .app
        .world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = Vec2::ZERO;
    let (_, looks, _) = table.eye();
    table.run(1.5);
    let (at, still, now) = table.eye();
    assert_eq!(still, looks);
    assert!((now - sees).abs() < 1e-4, "{now}");
    let up = table
        .app
        .world_mut()
        .query::<(&PlayerController, &Transform)>()
        .single(table.app.world())
        .unwrap()
        .1
        .translation;
    assert!(
        at.distance(up + Vec3::Y * EYE_OFFSET) < 1e-4,
        "one stands upright again"
    );
}

/// A stroke that was made before the player came is no news, and neither is one in another world.
#[test]
fn only_what_one_sees_is_shoved() {
    let mut table = Table::set(2.4, 0.0);
    let made = Made {
        count: 7,
        by: Side::Them,
        stroke: stroke(2.2, 0.0, None),
    };
    table
        .app
        .world_mut()
        .resource_mut::<PlayerEvening>()
        .forget();
    table.run(0.1);
    table.view.made = Some(made);
    table.view.coins[1] = Glide::of(&made.stroke).ends()[0];
    table.says();
    table.run(FRAME);
    assert!(table.app.world().resource::<Board>().run.is_none());
    let lies = table.seen(Part::Coins(1)).unwrap().translation;
    assert_eq!(lies, lying(table.view.coins[1].unwrap()));
    table.shoves(Side::Them, made.stroke);
    table.run(FRAME);
    assert!(table.app.world().resource::<Board>().run.is_some());
}

/// Whoever plays against the player puts a coin there, draws it back and lets it go, all in one movement.
#[test]
fn their_hand_has_the_coin_until_it_goes_off() {
    let mut table = Table::set(2.4, 0.0);
    let who = cathedral_sim::ActorId::from_raw("p0008");
    let mut last: Option<Shoving> = None;
    let mut all = Vec::new();
    for (phase, seconds) in [
        (Phase::StepsUp, 1.5),
        (Phase::DrawsBack, DRAWS_BACK_S as f32),
        (Phase::Glides, 2.0),
    ] {
        table.view.with = Some((who.clone(), phase));
        table.view.hand = None;
        table.says();
        if phase == Phase::Glides {
            table.shoves(
                Side::Them,
                stroke(speed_to(middle_of(6), 0.0, 1.0), 0.0, None),
            );
        }
        for _ in 0..(seconds / FRAME) as usize {
            table.run(FRAME);
            let now = *table.app.world().resource::<Shoving>();
            if let Some(last) = last.filter(|last| last.is_there() && now.is_there()) {
                let went = (now.back - last.back)
                    .abs()
                    .max((now.lifted - last.lifted).abs());
                assert!(went < 0.05, "{phase:?}: {went} m in a frame");
            }
            let coin = [Part::Coins(2), Part::Coins(1)]
                .into_iter()
                .find_map(|part| table.seen(part));
            if let Some(coin) =
                coin.filter(|_| now.is_there() && now.back >= 0.0 && now.lifted < 0.03)
            {
                let off = (coin.translation.x - START_X as f32 - now.back).abs();
                assert!(off < 1e-4, "{phase:?}: the coin is {off} m from the hand");
            }
            last = Some(now);
            all.push(now.back);
        }
    }
    let most = all.iter().fold(0.0_f32, |a, b| a.max(*b));
    assert!((most - DRAWN_M).abs() < 1e-3, "{most}");
    assert!(!last.unwrap().is_there(), "the hand is theirs again");
}

/// What one hears begins with the coin, ends with it, and is never too loud.
#[test]
fn the_coin_is_heard_for_as_long_as_it_glides() {
    let loud = |samples: &[f32]| {
        samples
            .iter()
            .fold(0.0_f32, |most, now| most.max(now.abs()))
    };
    for (stroke, ends_loud) in [
        (stroke(2.3, 0.0, None), false),
        (stroke(3.2, 0.14, None), true),
    ] {
        let glide = Glide::of(&stroke);
        let heard = sound::of(&glide);
        let seconds = heard.len() as f32 / 22_050.0;
        assert!((seconds - glide.seconds() as f32 - 0.45).abs() < 0.01);
        assert!((0.05..0.95).contains(&loud(&heard)), "{}", loud(&heard));
        let early = loud(&heard[1_000..6_000]);
        let late = loud(&heard[heard.len() - 11_000..]);
        assert!(early > 0.04, "{early}");
        assert_eq!(late > 0.1, ends_loud, "{late}");
    }
}

/// The city has room for so many meshes more, and the dice and the merels are to have some of them.
#[test]
fn there_are_few_meshes_of_it() {
    let mut table = Table::set(2.4, 0.0);
    let world = table.app.world_mut();
    assert_eq!(world.query::<&Mesh3d>().iter(world).count(), 8);
}

/// Writes what is drawn down for a picture without a graphics card, before a stroke and at some moments of it:
/// `SHOVE_OUT=/tmp/w … -- --ignored pictures_of_the_long_board`. Each file is a line of JSON and then the
/// numbers it speaks of, for each part.
#[test]
#[ignore = "writes files to look at, and proves nothing"]
fn pictures_of_the_long_board() {
    use std::io::Write;
    let out = std::path::PathBuf::from(std::env::var("SHOVE_OUT").unwrap());
    let write = |table: &mut Table, name: &str| {
        let eye = table.eye();
        let world = table.app.world_mut();
        let board = place_of(world).compute_affine().inverse();
        let mut file = std::fs::File::create(out.join(format!("{name}.board"))).unwrap();
        let mut camera = world.query_filtered::<&GlobalTransform, With<PlayerCamera>>();
        let camera = board * camera.single(world).unwrap().affine();
        let (at, way) = (camera.translation, camera.transform_vector3(Vec3::NEG_Z));
        writeln!(
            file,
            r#"{{"eye":[{},{},{}],"way":[{},{},{}],"fov":{}}}"#,
            at.x,
            at.y,
            at.z,
            way.x,
            way.y,
            way.z,
            eye.2.to_degrees()
        )
        .unwrap();
        let mut parts = world.query::<(
            &Part,
            &GlobalTransform,
            &Visibility,
            &Mesh3d,
            &MeshMaterial3d<StandardMaterial>,
        )>();
        let (meshes, materials) = (
            world.resource::<Assets<Mesh>>(),
            world.resource::<Assets<StandardMaterial>>(),
        );
        for (part, place, visible, mesh, material) in parts.iter(world) {
            if *visible == Visibility::Hidden {
                continue;
            }
            let (mesh, material) = (meshes.get(mesh).unwrap(), materials.get(material).unwrap());
            let place = board * place.affine();
            let three = |which| mesh.attribute(which).unwrap().as_float3().unwrap();
            let at: Vec<Vec3> = three(Mesh::ATTRIBUTE_POSITION)
                .iter()
                .map(|at| place.transform_point3(Vec3::from(*at)))
                .collect();
            let normals = Mat3::from(place.matrix3).inverse().transpose();
            let looks: Vec<Vec3> = three(Mesh::ATTRIBUTE_NORMAL)
                .iter()
                .map(|at| (normals * Vec3::from(*at)).normalize())
                .collect();
            let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
                mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!()
            };
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(colours)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!()
            };
            let indices: Vec<u32> = mesh.indices().unwrap().iter().map(|k| k as u32).collect();
            let (own, glow) = (material.base_color.to_linear(), material.emissive);
            writeln!(
                file,
                r#"{{"part":"{part:?}","corners":{},"indices":{},"colour":[{},{},{}],"glow":[{},{},{}],"unlit":{},"metal":{}}}"#,
                at.len(), indices.len(), own.red, own.green, own.blue, glow.red, glow.green, glow.blue, material.unlit, material.metallic
            )
            .unwrap();
            for (k, at) in at.iter().enumerate() {
                let all = at
                    .to_array()
                    .into_iter()
                    .chain(looks[k].to_array())
                    .chain(uvs[k])
                    .chain(colours[k]);
                file.write_all(&all.flat_map(f32::to_le_bytes).collect::<Vec<u8>>())
                    .unwrap();
            }
            file.write_all(
                &indices
                    .iter()
                    .flat_map(|k| k.to_le_bytes())
                    .collect::<Vec<u8>>(),
            )
            .unwrap();
        }
    };
    let mut table = Table::set(2.5, 0.0);
    *table.app.world_mut().resource_mut::<AllRound>() = AllRound::when(1.0, Vec3::ZERO);
    table.view.coins[1] = Some(Lies {
        at: [-1.17, -0.05],
        over: false,
    });
    table.view.points = Some([17, 24]);
    table.says();
    table.run(0.2);
    write(&mut table, "0_line");
    table.view.hand = Some(44);
    table.says();
    table.run(1.0);
    write(&mut table, "1_drawn_back");
    table.shoves(
        Side::Player,
        stroke(
            speed_to(middle_of(8), 0.015, 1.0),
            0.015,
            Some([-1.17, -0.05]),
        ),
    );
    for (name, seconds) in [
        ("2_off", 0.2),
        ("3_after", 0.2),
        ("4_glides", 0.5),
        ("5_slows", 0.7),
        ("6_lies", 1.0),
        ("7_up", 0.5),
    ] {
        table.run(seconds);
        write(&mut table, name);
    }
    table.view.hand = Some(24);
    table.says();
    table.run(0.2);
    write(&mut table, "8_next");
    table.view.hand = None;
    table.view.with = Some((cathedral_sim::ActorId::from_raw("p0008"), Phase::StepsUp));
    table.says();
    table.run(1.4);
    write(&mut table, "9_theirs");
    table.view.with = Some((cathedral_sim::ActorId::from_raw("p0008"), Phase::DrawsBack));
    table.says();
    table.run(0.8);
    write(&mut table, "9_theirs_back");
}

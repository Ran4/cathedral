use super::*;
use bevy::{
    asset::AssetPlugin,
    audio::{Decodable, PlaybackMode, Source},
};
use std::time::Duration;

// A serialized presentation sample only. The city tests drive the round
// from real initial conditions, including all the wells and errands.
fn landing(t: f64) -> Game {
    serde_json::from_value(serde_json::json!({
        "day": 2, "stage": "Stamp", "elapsed": t, "head": [-7.8,0.91,245.4],
        "started": 0.0, "since": 4.2, "origin": [-11.5,0.91,244.5],
        "marks": [[-7.8,0.91,245.145],[-7.8,0.91,245.655]]
    }))
    .unwrap()
}

#[test]
fn the_two_child_rigs_plant_their_actual_shoes_and_leave_the_heads_alone() {
    // Face each other across the head. This test has no running round.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<Beat>()
        .add_systems(
            Startup,
            (
                setup_body_assets,
                |mut commands: Commands, assets: Res<BodyAssets>| {
                    for (i, who) in CHILDREN.into_iter().enumerate() {
                        let id = ActorId(who.into());
                        let look = AppearanceSnapshot {
                            build: [Build::Female, Build::Male][i],
                            stature_pct: Some([68, 79][i]),
                            ..default()
                        };
                        let transform = Transform::from_xyz(0., 0.91, [-0.255, 0.255][i])
                            .with_rotation(Quat::from_rotation_y([PI, 0.0][i]));
                        let root = commands.spawn((ActorView, id.clone(), transform)).id();
                        let rig =
                            spawn_body(&mut commands, root, &assets, &id, &look, &crowd_fade());
                        commands.entity(rig.head).insert(
                            Transform::from_xyz(0., NECK_JOINT_Y, 0.)
                                .with_rotation(Quat::from_rotation_y(0.27)),
                        );
                        commands.entity(root).insert(rig);
                    }
                },
            )
                .chain(),
        )
        .add_systems(PostUpdate, stamp.before(TransformSystems::Propagate));
    for elapsed in [0.0, 0.45, IMPACT, STAMP_SECONDS] {
        app.world_mut()
            .resource_mut::<Beat>()
            .update(Some(landing(elapsed)), false);
        app.update();
        let world = app.world_mut();
        let mut actors = world.query::<(&ActorId, &BodyRig, &BodyPoseState)>();
        assert_eq!(actors.iter(world).count(), 2);
        for (actor, rig, state) in actors.iter(world) {
            let at = |entity| world.get::<GlobalTransform>(entity).unwrap();
            let sole = at(rig.right_shin).transform_point(vec3(0., ANKLE_Y - FOOT_HEIGHT, -0.082));
            let toe = at(rig.left_shin).transform_point(vec3(0., ANKLE_Y - FOOT_HEIGHT, -0.168));
            assert!(toe.y.abs() < 0.003, "{actor:?} support {toe:?}");
            assert!(
                world
                    .get::<Transform>(rig.head)
                    .unwrap()
                    .rotation
                    .abs_diff_eq(Quat::from_rotation_y(0.27), 1e-6)
            );
            let palm = at(rig.left_hand).translation();
            if elapsed == IMPACT {
                assert!(
                    sole.y.abs() < 0.003 && sole.xz().length() < 0.12,
                    "{actor:?} missed {sole:?}"
                );
                assert!(palm.y > at(rig.head).translation().y);
                assert!(!state.at_rest);
            } else if elapsed == 0.45 {
                assert!(sole.y > 0.145 && palm.y > at(rig.head).translation().y);
            } else {
                assert!(sole.y.abs() < 0.003 && palm.y < at(rig.head).translation().y - 0.25);
            }
        }
    }
}

#[test]
fn a_single_spatial_one_and_caption_even_muted_no_replay_after_load() {
    for (enabled, busy, loaded) in [
        (true, false, false),
        (true, true, false),
        (false, false, false),
        (true, false, true),
    ] {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<speech::SpeechPresentationState>()
            .init_resource::<Assets<AudioSource>>()
            .insert_resource(AudioActivity { busy })
            .insert_resource(Beat {
                sounds: enabled,
                ..default()
            })
            .add_systems(
                Update,
                (play, caption, speech::update_speech_bubbles).chain(),
            );
        for t in [
            0.,
            IMPACT - 0.01,
            IMPACT,
            IMPACT + 0.12,
            IMPACT + 0.5,
            STAMP_SECONDS,
        ] {
            let world = app.world_mut();
            world
                .resource_mut::<Time>()
                .advance_to(Duration::from_secs_f64(t));
            world
                .resource_mut::<Beat>()
                .update(Some(landing(t)), loaded && t == IMPACT);
            app.update();
            let world = app.world_mut();
            let mut sounds = world.query::<(&AudioPlayer, &PlaybackSettings, &Transform)>();
            let mut captions = world.query_filtered::<&Text, With<speech::SpeechBubble>>();
            let heard = t >= IMPACT && !loaded;
            assert_eq!(captions.iter(world).count(), usize::from(heard));
            assert_eq!(sounds.iter(world).count(), usize::from(enabled && heard));
            if heard {
                assert_eq!(captions.single(world).unwrap().0, "One!");
            }
            if enabled && heard {
                let (player, settings, at) = sounds.single(world).unwrap();
                assert!(settings.spatial && matches!(settings.mode, PlaybackMode::Despawn));
                assert_eq!(settings.volume.to_linear(), if busy { 0.24 } else { 0.86 });
                assert_eq!(settings.spatial_scale.unwrap().0, Vec3::splat(0.25));
                assert_eq!(at.translation, landing(t).head.as_vec3());
                let source = world
                    .resource::<Assets<AudioSource>>()
                    .get(&player.0)
                    .unwrap();
                assert_eq!(source.bytes.as_ref(), ONE);
            }
        }
        let world = app.world_mut();
        world
            .resource_mut::<Time>()
            .advance_to(Duration::from_secs(3));
        world.resource_mut::<Beat>().update(None, false);
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world.query::<&speech::SpeechBubble>().iter(world).count(),
            0
        );
    }
}

#[test]
fn decoded_take_has_two_sole_attacks_a_voiced_count_and_a_quiet_tail() {
    // Decode the exact shipped bytes, without an audio device.
    let src = AudioSource { bytes: ONE.into() };
    let stream = src.decoder();
    assert_eq!(
        (stream.channels().get(), stream.sample_rate().get()),
        (1, 22050)
    );
    let samples: Vec<_> = stream.collect();
    assert_eq!(samples.len(), 19845);
    assert!(samples.iter().all(|s| s.abs() < 0.89));
    let window = |a: usize, b: usize| &samples[a * 22050 / 1000..b * 22050 / 1000];
    let rms =
        |block: &[f32]| (block.iter().map(|x| x * x).sum::<f32>() / block.len() as f32).sqrt();
    assert!(rms(window(0, 12)) > 0.12 && rms(window(26, 38)) > 0.12);
    // A voiced vowel a good way past the stone transient. Search a
    // short pitch period in frames from 120 to 400 ms.
    let periodic = |s: &[f32]| {
        (45..135).any(|lag| {
            let (mut aa, mut ab, mut bb) = (0.0_f32, 0.0_f32, 0.0_f32);
            for (a, b) in s.iter().zip(&s[lag..]) {
                aa += a * a;
                ab += a * b;
                bb += b * b;
            }
            ab > 0.40 * (aa * bb).sqrt()
        })
    };
    let voiced = window(120, 400)
        .chunks_exact(800)
        .filter(|s| rms(s) > 0.045 && periodic(s))
        .count();
    assert!(voiced >= 3, "missing the spoken One!");
    assert!(rms(window(730, 900)) < 0.0001);
}

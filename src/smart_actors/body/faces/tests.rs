use super::*;
use bevy::ecs::system::RunSystemOnce;

#[test]
fn everybody_blinks_now_and_then_and_never_stares_or_dozes() {
    for seed in [0, 7, 0xDEAD_BEEF, 0x1357_2468] {
        let (mut blinks, mut shut, mut was) = (0, 0, 0.0);
        for frame in 0..60 * 120 {
            let now = f64::from(frame) / 60.0;
            let eyes = lids(now, seed, Carriage::default());
            assert!((0.0..=1.0).contains(&eyes));
            blinks += u32::from(eyes >= 0.5 && was < 0.5);
            shut += u32::from(eyes >= 0.5);
            was = eyes;
        }
        // Two minutes: a blink every three to five seconds, and a few double ones.
        assert!((20..60).contains(&blinks), "{seed:x}: {blinks}");
        assert!(shut < 60 * 12, "{seed:x}: shut for {shut} frames");
    }
    let tired = Carriage {
        weariness: 1.0,
        ..default()
    };
    assert!((0..600).all(|k| lids(f64::from(k) * 0.1, 3, tired) >= HEAVY_LIDS));
}

#[test]
fn a_talking_mouth_opens_and_shuts_again_and_again() {
    for seed in [0, 7, 0xDEAD_BEEF] {
        let line: Vec<_> = (0..600).map(|k| mouth(f64::from(k) / 60.0, seed)).collect();
        assert!(line.iter().all(|open| (0.0..=TALK_WIDTH).contains(open)));
        let opened = line
            .windows(2)
            .filter(|w| w[0] < 0.12 && w[1] >= 0.12)
            .count();
        assert!(
            (15..60).contains(&opened),
            "{seed:x}: {opened} in ten seconds"
        );
    }
}

/// Only the finest head has an expression, and only whoever speaks opens the mouth.
#[test]
fn a_face_comes_to_life_near_the_camera_and_goes_still_far_off() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ReflexState>()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(25),
        ))
        .add_systems(Startup, (setup_body_assets, bury_a_face).chain())
        .add_systems(Update, (figures::pick_detail, move_faces).chain());
    app.update();
    let people = app
        .world_mut()
        .run_system_once(|mut commands: Commands, assets: Res<BodyAssets>| {
            ["speaker", "listener"].map(|name| {
                let root = commands
                    .spawn((Transform::default(), Visibility::default()))
                    .id();
                let id = ActorId(name.into());
                let look = AppearanceSnapshot::default();
                let rig = spawn_body(&mut commands, root, &assets, &id, &look, &crowd_fade());
                commands.entity(root).insert((rig, id));
                root
            })
        })
        .unwrap();
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, GlobalTransform::from_xyz(0.0, 0.0, 3.0)))
        .id();
    let now = app.world().resource::<Time>().elapsed_secs_f64();
    app.world_mut().resource_mut::<ReflexState>().note_speech(
        ActorId("speaker".into()),
        None,
        "The bread is dear this week, and it will be dearer still before the feast.",
        now,
    );
    let face = |app: &App, person: Entity| -> Option<[f32; 2]> {
        let head = app.world().get::<BodyRig>(person).unwrap().head;
        let MeshMorphWeights::Value { weights } = app.world().get::<MeshMorphWeights>(head)? else {
            panic!("a borrowed face")
        };
        Some([weights[0], weights[1]])
    };
    let mut widest = [0.0_f32; 2];
    let mut shut = [0.0_f32; 2];
    for _ in 0..400 {
        app.update();
        for (k, &person) in people.iter().enumerate() {
            if let Some([eyes, jaw]) = face(&app, person) {
                widest[k] = widest[k].max(jaw);
                shut[k] = shut[k].max(eyes);
            }
        }
    }
    assert!(widest[0] > 0.2 && widest[1] == 0.0, "{widest:?}");
    assert!(shut.iter().all(|eyes| *eyes > 0.9), "{shut:?}");
    // The line is over, and the mouth is shut.
    assert_eq!(face(&app, people[0]).unwrap()[1], 0.0);
    *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() =
        GlobalTransform::from_xyz(0.0, 0.0, 60.0);
    for _ in 0..heads::SHARE {
        app.update();
    }
    for person in people {
        assert_eq!(face(&app, person), None);
        let rig = app.world().get::<BodyRig>(person).unwrap();
        let mesh = &app.world().get::<Mesh3d>(rig.head).unwrap().0;
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert!(!meshes.get(mesh).unwrap().has_morph_targets());
    }
    // One stays, for the renderer to know them by: the same kind of face, that fades like the rest.
    let world = app.world_mut();
    let (mesh, fade) = world
        .query_filtered::<(&Mesh3d, &VisibilityRange), With<MeshMorphWeights>>()
        .single(world)
        .unwrap();
    assert!(!fade.is_abrupt() && fade.end_margin.start > 1000.0);
    let meshes = world.resource::<Assets<Mesh>>();
    assert!(meshes.get(mesh).unwrap().has_morph_targets());
}

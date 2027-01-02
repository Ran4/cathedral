use super::*;
use crate::smart_actors::hands;
use bevy::ecs::system::RunSystemOnce;

/// A place of the city as the house counts it, over the boards of the loft.
fn own(at: Vec3) -> Vec3 {
    let frame = ROOMS.spaces.iter().find_map(|space| space.frame).unwrap();
    frame.own(at.as_dvec3()).as_vec3()
}

fn node(who: usize) -> Vec3 {
    let id = [
        "ox_gude_bed",
        "ox_lise_bed",
        "ox_rohese_bed",
        "ox_jonet_bed",
    ][who];
    let node = ROOMS.nodes.iter().find(|node| node.id == id).unwrap();
    node.at.as_vec3()
}

fn corners(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!()
    };
    at.iter().map(|at| Vec3::from(*at)).collect()
}

/// Each lies in the room behind their own door, beside the place where the round has them, with
/// the head on the pillow and the feet short of the foot of the bed.
#[test]
fn each_has_a_bed_of_their_own_length() {
    for (who, (bed, one)) in BEDS.iter().zip(&NEIGHBOURS).enumerate() {
        let floor = node(who).y + GROUND_Y;
        let frame = bed.frame(floor);
        let door = ROOMS
            .thresholds
            .iter()
            .find(|door| door.id == one.door)
            .unwrap();
        for x in [0.05, bed.long - 0.05] {
            for z in [0.05 - bed.wide * 0.5, bed.wide * 0.5 - 0.05] {
                let at = frame.transform_point(vec3(x, 1.0, z)).as_dvec3();
                let space = ROOMS.space_of(at).expect("within a room");
                let here = ROOMS.space_of(node(who).as_dvec3());
                assert_eq!(Some(space), here, "{} by {}", one.id, door.name);
            }
        }
        assert_eq!(Some(bed.part()), Part::of(node(who) + Vec3::Y), "the light of {}", one.id);
        // A step from the bed at most, and not in it.
        let beside = frame.compute_affine().inverse().transform_point3(node(who));
        let out = beside.z.abs() - bed.wide * 0.5;
        assert!((0.0..0.75).contains(&out), "{}: {beside}", one.id);
        assert!((0.0..bed.long).contains(&beside.x), "{}: {beside}", one.id);

        // Nobody is taller than 1 (`AppearanceSnapshot::stature`).
        for stature in [0.90, 0.95, 1.0] {
            let hips = Bed::hips(stature);
            let straight = hips.transform_point(Vec3::Y * GROUND_Y * stature);
            let soles = bed.soles(stature);
            assert!(soles < bed.long - 0.03, "{}: {soles}", one.id);
            // With the knees drawn up no more than one does.
            assert!(
                (-1e-5..0.10).contains(&(straight.x - soles)),
                "{}: {straight}",
                one.id
            );
            let crown = hips.transform_point(Vec3::Y * HEAD_TOP * stature);
            assert!(crown.x > 0.05, "{}: {crown}", one.id);
            // On their back.
            assert!((hips.rotation * Vec3::NEG_Z).abs_diff_eq(Vec3::Y, 1e-5));
            for at in corners(&bed.blanket(stature)) {
                assert!((PILLOW.x..bed.long).contains(&at.x), "{at}");
                assert!(at.z.abs() < bed.wide * 0.5, "{at}");
                assert!((0.33..0.80).contains(&at.y), "{at}");
            }
        }
    }
}

/// Gude goes to bed while the player looks on, and is up again when the round has her up.
#[test]
fn one_lies_down_and_gets_up_again() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<Abed>()
        .init_resource::<Loose>()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ))
        .add_systems(
            Startup,
            (
                setup_body_assets,
                hands::setup_item_prop_assets,
                keepsakes::measure,
            )
                .chain(),
        )
        .add_systems(Update, lie);
    // As the renderer's plugin does.
    app.world_mut()
        .register_required_components::<Mesh3d, Visibility>();
    app.update();
    let beside = Transform::from_translation(node(0)).with_rotation(Quat::from_rotation_y(0.7));
    app.world_mut().spawn((
        PlayerCamera,
        GlobalTransform::from_translation(node(0) + Vec3::X * 3.0),
    ));
    let root = app
        .world_mut()
        .run_system_once(move |mut commands: Commands, assets: Res<BodyAssets>| {
            let id = ActorId(NEIGHBOURS[0].id.into());
            let look = AppearanceSnapshot {
                headgear: Headgear::Coif,
                ..default()
            };
            let root = commands
                .spawn((
                    ActorView,
                    beside,
                    Visibility::default(),
                    ActorTarget::default(),
                ))
                .id();
            let rig = spawn_body(&mut commands, root, &assets, &id, &look, &crowd_fade());
            commands.entity(root).insert((rig, id.clone()));
            commands.spawn((NameAnchor(id), ChildOf(root), Transform::default()));
            root
        })
        .unwrap();
    app.update();
    let world = app.world();
    let rig = world.get::<BodyRig>(root).unwrap();
    let (body, head, hat) = (rig.body, rig.head, rig.headgear.unwrap());
    let (pelvis, torso, neck) = (rig.pelvis, rig.torso, rig.neck);
    let rest = world.get::<BodyPoseState>(root).unwrap().rest;
    let shown = |app: &App, part| *app.world().get::<Visibility>(part).unwrap();
    let covered = |app: &App| app.world().get::<heads::HeadForm>(head).unwrap().covered;
    let down = |app: &App| app.world().get::<Sleeper>(root).unwrap().down;
    let blanket = |app: &App| app.world().get::<Sleeper>(root).unwrap().blanket;
    assert!(covered(&app) && blanket(&app).is_none());

    app.world_mut().resource_mut::<Abed>().0[0] = true;
    for _ in 0..8 {
        app.update();
    }
    assert!((0.3..0.7).contains(&down(&app)), "{}", down(&app));
    assert_ne!(shown(&app, body), Visibility::Hidden);
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(down(&app), 1.0);
    for part in [body, hat] {
        assert_eq!(shown(&app, part), Visibility::Hidden);
    }
    assert!(!covered(&app));
    // The head lies on the pillow, with the face to the ceiling.
    let at = |app: &App, parts: &[Entity]| {
        let of = |part: &Entity| *app.world().get::<Transform>(*part).unwrap();
        parts.iter().map(of).fold(beside, |a, b| a * b)
    };
    let face = at(&app, &[pelvis, torso, neck, head]);
    let middle = own(face.transform_point(Vec3::Y * HEAD_CENTER_ABOVE_NECK));
    assert!(
        middle.distance(vec3(18.26, 4.555, 13.41)) < 0.05,
        "{middle}"
    );
    assert!((face.rotation * Vec3::NEG_Z).y > 0.97);
    let over = blanket(&app).expect("a blanket");
    let sheet = at(&app, &[over]);
    let foot = own(sheet.transform_point(vec3(1.9, 0.0, 0.0)));
    assert!(foot.distance(vec3(16.6, 3.9, 13.41)) < 0.02, "{foot}");
    let target = *app.world().get::<ActorTarget>(root).unwrap();
    assert!(own(beside * target.center).distance(vec3(17.9, 4.55, 13.41)) < 0.2);

    app.world_mut().resource_mut::<Abed>().0[0] = false;
    for _ in 0..25 {
        app.update();
    }
    assert_eq!(down(&app), 0.0);
    assert!(app.world().get_entity(over).is_err() && covered(&app));
    for part in [body, hat] {
        assert_eq!(shown(&app, part), Visibility::Inherited);
    }
    assert!(
        at(&app, &[pelvis])
            .translation
            .distance((beside * rest.pelvis).translation)
            < 1e-4
    );
    assert_eq!(
        *app.world().get::<ActorTarget>(root).unwrap(),
        ActorTarget::default()
    );
}

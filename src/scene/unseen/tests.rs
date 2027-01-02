use super::*;
use crate::{
    city::cathedral::inside,
    scene::{
        ALTAR_SPOT,
        nave::{CROWN_RANGE, CROWNS},
        sun_cascades,
    },
};
use bevy::{
    camera::{CameraProjection, primitives::Aabb, visibility::CascadesVisibleEntities},
    light::{
        DirectionalLightShadowMap, cascade::build_directional_light_cascades,
        check_dir_light_mesh_visibility, update_directional_light_frusta,
        update_point_light_frusta,
    },
    mesh::VertexAttributeValues,
};

/// Where somebody looks from.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// The church, which lies so much higher than in its own coordinates.
    Church(f32),
    /// The Hungry Ox, with its floor so high, and the room so much over that.
    Ox(f32, f32),
}

const OXEN: [Place; 2] = [Place::Ox(0.0, 0.0), Place::Ox(4.757, 0.6)];

impl Place {
    /// Out of its own coordinates.
    fn pose(self) -> Transform {
        match self {
            Self::Church(lift) => Transform::from_xyz(0.0, lift, 0.0),
            Self::Ox(floor, _) => Transform::from_xyz(-248.682_13, floor, -351.675_17)
                .with_rotation(Quat::from_rotation_y(5.0_f32.to_radians())),
        }
    }

    fn build(self, world: &mut World) {
        let pose = GlobalTransform::from(self.pose());
        match self {
            Self::Church(_) => world.spawn((Room, pose)),
            // The meshes have the turn of the house in them already.
            Self::Ox(_, up) => world.spawn((
                Taproom(up),
                GlobalTransform::from_translation(pose.translation()),
            )),
        };
    }

    /// Could the eye see this place, for all that is known of the walls? In its own coordinates.
    fn may_be_seen(self, eye: Vec3, at: Vec3) -> bool {
        match self {
            Self::Church(_) => may_be_seen(eye, at),
            Self::Ox(_, up) => may_be_seen_from_the_ox(up, eye, at),
        }
    }
}

/// The doors of the Hungry Ox: which wall, from where to where along the axis that it follows, how
/// high it is, and whether it stands on the floor of the room.
const DOORS: [(usize, [f32; 2], f32, bool); 5] = [
    (0, [9.35, 10.65], 2.28, false),
    (1, [21.55, 22.95], 2.32, true),
    (2, [17.86, 19.24], 2.39, true),
    (2, [13.32, 14.92], 2.39, true),
    (2, [11.50, 13.10], 2.39, true),
];
/// The warehouse on the other side of the lane, as the plan has it, and its eaves.
const WAREHOUSE: [Vec2; 4] = [
    vec2(-24.87, 26.21),
    vec2(20.79, 31.82),
    vec2(18.59, 49.68),
    vec2(-27.06, 44.08),
];
const EAVES: f32 = 9.9;

fn may_be_seen_from_the_ox(up: f32, eye: Vec3, at: Vec3) -> bool {
    let within = |low: Vec3, high: Vec3| at.cmpge(low).all() && at.cmple(high).all();
    if within(vec3(8.9, up, 16.6), vec3(20.0, up + 3.12, 28.0))
        || within(vec3(9.06, 0.0, 0.0), vec3(10.92, up + 2.6, 18.25))
    {
        return true;
    }
    let mut doors = DOORS.iter().filter(|(wall, along, high, of_the_room)| {
        let (axis, face) = [(2, 0.0), (0, 20.0), (2, 28.0)][*wall];
        let part = (face - eye[axis]) / (at[axis] - eye[axis]);
        let through = eye.lerp(at, part);
        let foot = if *of_the_room { up } else { 0.0 };
        (0.0..=1.0).contains(&part)
            && (along[0]..along[1]).contains(&through[2 - axis])
            && (foot..foot + high).contains(&through.y)
    });
    // How much of the way is within the warehouse.
    let way = at - eye;
    let mut part = [0.0_f32, 1.0];
    let mut bound = |outside_here: f32, outside_there: f32| {
        let meets = outside_here / (outside_here - outside_there);
        match (outside_here > 0.0, outside_there > 0.0) {
            (true, true) => part[1] = part[0],
            (true, false) => part[0] = part[0].max(meets),
            (false, true) => part[1] = part[1].min(meets),
            (false, false) => {}
        }
    };
    for (i, corner) in WAREHOUSE.iter().enumerate() {
        let out = -(WAREHOUSE[(i + 1) % 4] - corner).perp().normalize();
        bound(out.dot(eye.xz() - corner), out.dot(at.xz() - corner));
    }
    bound(eye.y - EAVES, at.y - EAVES);
    // Its doors and windows lie a little behind the front.
    let within = (part[1] - part[0]).max(0.0) * way.length();
    let hidden = within > 0.99 || within > 0.01 && part[1] < 1.0;
    doors.next().is_some() && !hidden
}

const TURNS: [f32; 6] = [0.0, 50.0, 90.0, 150.0, 180.0, 262.0];
/// Noon, the afternoon, and the last of the sun, seen from the church.
const SUNS: [Vec3; 3] = [
    vec3(-0.02, 0.94, 0.35),
    vec3(-0.89, 0.45, -0.08),
    vec3(-0.98, 0.13, -0.15),
];

fn camera(eye: Vec3, turn: f32, up: f32) -> (GlobalTransform, Projection) {
    let turned = Quat::from_euler(EulerRot::YXZ, turn.to_radians(), up.to_radians(), 0.0);
    let pose = Transform::from_translation(eye).with_rotation(turned);
    let lens = PerspectiveProjection {
        near: 0.05,
        far: 2_500.0,
        fov: 70.0_f32.to_radians(),
        aspect_ratio: 16.0 / 9.0,
        ..default()
    };
    (pose.into(), Projection::Perspective(lens))
}

fn forget_the_town(mut sight: ResMut<InSight>) {
    let within = |solid: &Solid| {
        let corners = || solid.0.iter().flatten();
        let low = corners().fold(Vec3::INFINITY, |low, at| low.min(*at));
        corners().all(|at| at.distance(low) < 300.0)
    };
    sight.0.as_mut().unwrap().retain(within);
}

/// The systems of Bevy that reckon what the sun draws, in their places in the frame.
fn bevys_sun(app: &mut App) {
    use SimulationLightSystems::*;
    app.insert_resource(DirectionalLightShadowMap { size: 4096 })
        .add_systems(
            PostUpdate,
            (
                build_directional_light_cascades.in_set(UpdateDirectionalLightCascades),
                update_directional_light_frusta
                    .in_set(UpdateLightFrusta)
                    .after(UpdateDirectionalLightCascades),
                check_dir_light_mesh_visibility
                    .in_set(CheckLightVisibility)
                    .after(UpdateLightFrusta),
            ),
        );
}

/// What of the sun's shadows is drawn.
#[derive(Clone, Copy, PartialEq)]
enum Drawn {
    Whole,
    Spared,
    /// As if there were no doors.
    WithoutTheTown,
}

/// The eye is in the coordinates of the place.
fn under_the_sun(
    place: Place,
    (eye, turn, up): (Vec3, f32, f32),
    sun: Vec3,
    drawn: Drawn,
) -> (App, [Entity; 2]) {
    let mut app = App::new();
    bevys_sun(&mut app);
    if drawn != Drawn::Whole {
        install(&mut app);
    }
    if drawn == Drawn::WithoutTheTown {
        let forget = forget_the_town.after(look_around).before(spare_the_sun);
        app.add_systems(PostUpdate, forget);
    }
    let world = app.world_mut();
    place.build(world);
    let (pose, lens) = camera(place.pose().transform_point(eye), turn, up);
    let frustum = lens.compute_frustum(&pose);
    let view = world.spawn((PlayerCamera, Camera::default(), lens, frustum));
    let view = view.id();
    world.entity_mut(view).insert(pose);
    let light = Transform::default().looking_to(-sun, Vec3::Y);
    let light = world.spawn((
        Sun,
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        sun_cascades(),
        GlobalTransform::from(light),
        ViewVisibility::VISIBLE,
    ));
    let light = light.id();
    (app, [view, light])
}

/// Could the eye see this place, for all that is known of the walls?
fn may_be_seen(eye: Vec3, at: Vec3) -> bool {
    let inside = |[low, high]: &[Vec3; 2]| at.cmpge(*low).all() && at.cmple(*high).all();
    let [low, high] = VEIL;
    let through = eye.lerp(at, (low.z - eye.z) / (at.z - eye.z));
    ROOM.iter().any(inside)
        || at.z > low.z
            && (low.x..high.x).contains(&through.x)
            && (low.y..high.y).contains(&through.y)
}

/// How many places in sight there are, and at how many of them something nearer to the sun
/// could be missing from a map that is read there. It is read a little way round the place: Bevy
/// moves that by 1.8 grains along either axis, and the soft edge takes three more.
fn missed(place: Place, look: (Vec3, f32, f32), sun: Vec3, drawn: Drawn) -> [usize; 2] {
    let (mut app, [view, light]) = under_the_sun(place, look, sun, drawn);
    app.update();
    let world = app.world();
    // Or else nothing would be tried here.
    let within = world.resource::<InSight>().0.is_some();
    assert!(within, "{place:?} {look:?} is not within");
    let pose = world.get::<GlobalTransform>(view).unwrap();
    let whole = &world.get::<Cascades>(light).unwrap().cascades[&view];
    let spared = &world.get::<CascadesFrusta>(light).unwrap().frusta[&view];
    let config = sun_cascades();
    let own = place.pose().compute_affine().inverse();
    let eye = own.transform_point3(pose.translation());
    let high = 35.0_f32.to_radians().tan();
    let mut count = [0; 2];
    for (across, up) in (-12..=12).flat_map(|x| (-7..=7).map(move |y| (x, y))) {
        let way = vec3(
            across as f32 / 12.1 * high * 16.0 / 9.0,
            up as f32 / 7.1 * high,
            -1.0,
        );
        for deep in [
            0.6, 3.0, 11.5, 13.9, 25.0, 33.0, 39.0, 70.0, 91.0, 112.0, 180.0, 319.0,
        ] {
            let at = pose.transform_point(way * deep);
            if !place.may_be_seen(eye, own.transform_point3(at)) {
                continue;
            }
            let mut near = 0.0;
            for (i, &far) in config.bounds.iter().enumerate() {
                let read = (near..far).contains(&deep);
                near = far * (1.0 - config.overlap_proportion);
                if !read {
                    continue;
                }
                let reach = 5.6 * whole[i].texel_size;
                let whole = ViewFrustum::from_clip_from_world(&whole[i].clip_from_world);
                count[0] += 1;
                let lost = [0.0, 4.0, 60.0, 500.0].into_iter().any(|before| {
                    let shades = (at + sun.normalize() * before).extend(1.0);
                    let sides = whole.half_spaces.iter().zip(&spared[i].half_spaces);
                    let mut sides = sides.enumerate();
                    sides.any(|(side, bounds)| {
                        let whole = bounds.0.normal_d().dot(shades);
                        let spared = bounds.1.normal_d().dot(shades);
                        side != ViewFrustum::NEAR_PLANE_IDX && spared < whole.min(reach) - 1e-3
                    })
                });
                count[1] += usize::from(lost);
            }
        }
    }
    count
}

#[test]
fn no_shadow_of_the_sun_that_is_in_sight_is_missing() {
    let mut places = 0;
    for (lift, sun) in [0.0, 30.0]
        .into_iter()
        .flat_map(|lift| SUNS.map(|sun| (lift, sun)))
    {
        for eye in [
            vec3(0.0, 1.65, 40.0),
            vec3(0.0, 1.65, 77.0),
            vec3(-36.0, 1.65, 10.0),
            vec3(60.0, 1.65, -20.0),
            vec3(0.0, 1.65, -95.0),
            vec3(8.0, 26.0, 60.0),
        ] {
            for (turn, up) in TURNS
                .into_iter()
                .flat_map(|turn| [(turn, 0.0), (turn, 24.0)])
            {
                let church = Place::Church(lift);
                let [seen, lost] = missed(church, (eye, turn, up), sun, Drawn::Spared);
                assert_eq!(lost, 0, "{eye} {turn} {up} {sun} {lift}: of {seen}");
                places += seen;
            }
        }
    }
    assert!(places > 500_000, "{places}");
    // The probe notices when the strip through the door is forgotten.
    let out = (vec3(0.0, 1.65, 60.0), 180.0, 0.0);
    let church = Place::Church(30.0);
    let [seen, lost] = missed(church, out, SUNS[0], Drawn::WithoutTheTown);
    assert!(lost > 100, "{lost} of {seen}");
}

/// The moon is the same light, and may stand anywhere.
#[test]
fn from_the_hungry_ox_no_shadow_in_sight_is_missing_either() {
    let mut places = 0;
    let moons = [vec3(0.55, 0.55, 0.63), vec3(0.2, 0.9, -0.4)];
    for place in OXEN {
        let Place::Ox(_, up) = place else {
            unreachable!()
        };
        for sun in SUNS.into_iter().chain(moons) {
            for (x, y, z) in [
                // Before the bays, at the long table, by the door to the Cut and by the hearth.
                (15.4, up + 1.6, 24.6),
                (13.3, up + 1.6, 21.9),
                (19.4, up + 1.6, 22.2),
                (18.6, up + 1.5, 27.4),
                // Between the room and the passage, in that, and by the door under the ox.
                (10.0, up + 1.6, 18.0),
                (10.0, 1.6, 8.0),
                (10.0, 1.6, 0.6),
                // Whoever flies under the boards.
                (12.4, up + 2.9, 27.4),
            ] {
                for (turn, tilt) in TURNS
                    .into_iter()
                    .flat_map(|turn| [(turn, -4.0), (turn, 24.0)])
                {
                    let look = (vec3(x, y, z), turn, tilt);
                    let [seen, lost] = missed(place, look, sun, Drawn::Spared);
                    assert_eq!(lost, 0, "{place:?} {look:?} {sun}: of {seen}");
                    places += seen;
                }
            }
        }
    }
    assert!(places > 200_000, "{places}");
    // The probe notices when what is before the door to the Cut is forgotten.
    let out = (vec3(17.0, 2.2, 22.2), 265.0, 0.0);
    let [seen, lost] = missed(OXEN[1], out, SUNS[0], Drawn::WithoutTheTown);
    assert!(lost > 100, "{lost} of {seen}");
}

/// How many houses there are in each map, and whether the church is in it.
fn houses(place: Place, look: (Vec3, f32, f32), sun: Vec3, drawn: Drawn) -> Vec<(usize, bool)> {
    let (mut app, [view, light]) = under_the_sun(place, look, sun, drawn);
    let world = app.world_mut();
    let block = |low: Vec3, high: Vec3| {
        (
            Mesh3d::default(),
            Aabb::from_min_max(low, high),
            InheritedVisibility::VISIBLE,
            GlobalTransform::IDENTITY,
        )
    };
    for (x, z) in (-17..17).flat_map(|x| (-20..20).map(move |z| (x, z))) {
        let low = vec3(x as f32 * 20.0 + 3.0, 0.0, z as f32 * 20.0 + 3.0);
        let church = low.x.abs() < 85.0 && (-130.0..100.0).contains(&low.z);
        if !church {
            world.spawn(block(low, low + vec3(14.0, 14.0, 14.0)));
        }
    }
    let church = block(vec3(-68.0, 30.0, -107.0), vec3(68.0, 112.0, 82.0));
    let church = world.spawn(church).id();
    app.update();
    let drawn = app.world().get::<CascadesVisibleEntities>(light).unwrap();
    drawn.entities[&view]
        .iter()
        .map(|map| {
            let within = map.entities.contains(&church);
            (map.entities.len() - usize::from(within), within)
        })
        .collect()
}

#[test]
fn within_the_church_hardly_a_house_is_drawn_into_the_shadows() {
    let church = Place::Church(30.0);
    let to_the_altar = (vec3(0.0, 1.65, 40.0), 0.0, 8.0);
    let whole = houses(church, to_the_altar, SUNS[0], Drawn::Whole);
    let spared = houses(church, to_the_altar, SUNS[0], Drawn::Spared);
    assert!(whole[3].0 > 1_000, "{whole:?}");
    let sum = |maps: &[(usize, bool)]| maps.iter().map(|map| map.0).sum::<usize>();
    assert!(sum(&spared) * 20 < sum(&whole), "{spared:?} of {whole:?}");
    // The church is there wherever it shades what is seen, as before.
    assert!(spared.iter().all(|map| map.1), "{spared:?}");
    // The wall of the aisle ends the view before the last map begins.
    let aside = houses(church, (to_the_altar.0, 90.0, 0.0), SUNS[0], Drawn::Spared);
    assert_eq!(aside[3], (0, false), "{aside:?}");
    // Through the door the houses are there again, though not those behind the church.
    let out = (vec3(0.0, 1.65, 70.0), 180.0, 0.0);
    let [through, all] =
        [Drawn::Spared, Drawn::Whole].map(|drawn| houses(church, out, SUNS[0], drawn));
    assert!(
        through[3].0 > 30 && through[3].0 < all[3].0,
        "{through:?} {all:?}"
    );

    // And from outside, on the square and over the vaults, nothing has changed. Nor has it behind
    // the opening picture.
    let (mut app, [view, light]) = under_the_sun(church, to_the_altar, SUNS[0], Drawn::Spared);
    app.world_mut().entity_mut(view).insert(NoCpuCulling);
    app.update();
    let bounds = &app.world().get::<CascadesFrusta>(light).unwrap().frusta[&view];
    let maps = &app.world().get::<Cascades>(light).unwrap().cascades[&view];
    for (bound, map) in bounds.iter().zip(maps) {
        let whole = ViewFrustum::from_clip_from_world(&map.clip_from_world);
        assert_eq!(**bound, whole);
    }
    for eye in [vec3(0.0, 1.65, 110.0), vec3(-41.5, 16.0, -80.0)] {
        let look = (eye, 180.0, 0.0);
        let [spared, whole] =
            [Drawn::Spared, Drawn::Whole].map(|d| houses(church, look, SUNS[1], d));
        assert_eq!(spared, whole, "{eye}");
    }
}

#[test]
fn within_the_hungry_ox_the_town_is_drawn_as_far_as_the_doors_show_it() {
    let sum = |maps: Vec<(usize, bool)>| maps.iter().map(|map| map.0).sum::<usize>();
    for place in OXEN {
        let both = |look, sun| {
            [Drawn::Spared, Drawn::Whole].map(|drawn| sum(houses(place, look, sun, drawn)))
        };
        // From the long table towards the kitchen one sees no door, but there are windows behind it.
        let [spared, whole] = both((vec3(13.3, 2.2, 21.9), 5.0, -6.0), SUNS[1]);
        assert!(whole > 300 && spared * 6 < whole, "{spared} of {whole}");
        // Towards the bays the warehouse stands before the town.
        let [spared, whole] = both((vec3(13.3, 2.2, 21.9), 185.0, -3.0), SUNS[1]);
        assert!(spared * 2 < whole, "{spared} of {whole}");
        // By the door to the Cut one looks far.
        let [spared, whole] = both((vec3(17.0, 2.2, 22.2), 275.0, 0.0), SUNS[1]);
        assert!(spared > 30 && spared < whole, "{spared} of {whole}");
        // In the lane, before the door under the ox and up on the roof all is as it was.
        for eye in [
            vec3(15.0, 2.2, 29.6),
            vec3(10.0, 1.6, -1.0),
            vec3(14.0, 14.0, 22.0),
        ] {
            let [spared, whole] = both((eye, 185.0, 0.0), SUNS[1]);
            assert_eq!(spared, whole, "{eye}");
        }
    }
}

/// In the place of Bevy's own search for what a lamp draws: one thing on every side.
fn everything(
    mut points: Query<&mut CubemapVisibleEntities>,
    mut spots: Query<&mut VisibleMeshEntities>,
) {
    for mut point in &mut points {
        for side in point.iter_mut() {
            side.entities = vec![Entity::PLACEHOLDER];
        }
    }
    for mut spot in &mut spots {
        spot.entities = vec![Entity::PLACEHOLDER];
    }
}

/// The sides of the first crown that are drawn from here, and whether the light of the altar is.
/// Every place in sight that stands in the light of the crown has to be on one of them.
fn lamps(eye: Vec3, turn: f32) -> (usize, bool) {
    use SimulationLightSystems::*;
    let lift = Vec3::Y * 30.0;
    let mut app = App::new();
    app.add_systems(
        PostUpdate,
        (
            update_point_light_frusta.in_set(UpdateLightFrusta),
            everything
                .in_set(CheckLightVisibility)
                .after(UpdateLightFrusta),
        ),
    );
    install(&mut app);
    let world = app.world_mut();
    world.spawn((Room, GlobalTransform::from_translation(lift)));
    let (pose, lens) = camera(eye + lift, turn, 5.0);
    let frustum = lens.compute_frustum(&pose);
    let view = world.spawn((PlayerCamera, frustum)).id();
    world.entity_mut(view).insert(pose);
    let gate = || InteriorShadowLight {
        enable_within_m: 130.0,
    };
    let middle = vec3(0.0, 17.2, CROWNS[0]) + lift;
    let crown = PointLight {
        range: CROWN_RANGE,
        shadow_maps_enabled: true,
        ..default()
    };
    let crown = world.spawn((crown, gate(), ViewVisibility::VISIBLE)).id();
    let crown_pose = GlobalTransform::from_translation(middle);
    world.entity_mut(crown).insert(crown_pose);
    let [from, to] = ALTAR_SPOT.map(|at| at + lift);
    let spot_pose = Transform::from_translation(from).looking_at(to, Vec3::Y);
    let spot = SpotLight {
        range: 60.0,
        outer_angle: 0.72,
        shadow_maps_enabled: true,
        ..default()
    };
    let cone = PerspectiveProjection {
        fov: 1.44,
        far: 60.0,
        ..default()
    };
    let cone = cone.compute_frustum(&spot_pose.into());
    let spot = world.spawn((spot, gate(), cone)).id();
    app.update();

    let world = app.world();
    let drawn = world.get::<CubemapVisibleEntities>(crown).unwrap();
    let sides = world.get::<CubemapFrusta>(crown).unwrap();
    let high = 35.0_f32.to_radians().tan();
    for (across, up) in (-12..=12).flat_map(|x| (-7..=7).map(move |y| (x, y))) {
        let way = vec3(
            across as f32 / 12.1 * high * 16.0 / 9.0,
            up as f32 / 7.1 * high,
            -1.0,
        );
        for deep in 1..60 {
            let at = pose.transform_point(way * deep as f32);
            if at.distance(middle) > CROWN_RANGE || !may_be_seen(eye, at - lift) {
                continue;
            }
            for (side, drawn) in sides.iter().zip(drawn.iter()) {
                let mut bounds = side.half_spaces[..=ViewFrustum::NEAR_PLANE_IDX].iter();
                // Its soft shadows are read from the next side close to an edge.
                let on_it = bounds.all(|bound| bound.normal_d().dot(at.extend(1.0)) >= -0.3);
                assert!(!on_it || !drawn.entities.is_empty(), "{eye} {turn}: {at}");
            }
        }
    }
    let count = drawn.iter().filter(|side| !side.entities.is_empty());
    let altar = world.get::<VisibleMeshEntities>(spot).unwrap();
    (count.count(), !altar.entities.is_empty())
}

/// What stands just beside the edge of one side is lit by the next. Its soft shadow is read from
/// both.
#[test]
fn a_side_of_a_lamp_reaches_a_little_past_its_edges() {
    let side = PerspectiveProjection {
        fov: std::f32::consts::FRAC_PI_2,
        ..default()
    };
    let side = side.compute_frustum(&GlobalTransform::IDENTITY);
    let lit = |low: Vec3, high: Vec3| falls_on(&Solid::block([low, high]), &side, 42.0);
    // This side ends where `x` is as far as it is deep.
    assert!(lit(vec3(9.0, -1.0, -10.0), vec3(12.0, 1.0, -9.0)));
    assert!(lit(vec3(10.4, -1.0, -10.0), vec3(12.0, 1.0, -9.0)));
    assert!(!lit(vec3(12.0, -1.0, -10.0), vec3(14.0, 1.0, -9.0)));
    // Nor does it shine backwards, or further than its range.
    assert!(!lit(vec3(-1.0, -1.0, 2.0), vec3(1.0, 1.0, 9.0)));
    assert!(lit(vec3(-1.0, -1.0, -50.0), vec3(1.0, 1.0, -42.5)));
    assert!(!lit(vec3(-1.0, -1.0, -50.0), vec3(1.0, 1.0, -43.5)));
}

#[test]
fn a_lamp_leaves_out_the_sides_that_shine_on_nothing_in_sight() {
    for eye in [
        vec3(0.0, 1.65, 66.0),
        vec3(0.0, 1.65, 20.0),
        vec3(36.0, 1.65, 50.0),
        vec3(-60.0, 1.65, -23.0),
    ] {
        for turn in TURNS {
            lamps(eye, turn);
        }
    }
    // On the way to the altar the first crown hangs behind the eye.
    let (sides, altar) = lamps(vec3(0.0, 1.65, 40.0), 0.0);
    assert!((1..=3).contains(&sides) && altar, "{sides} {altar}");
    assert_eq!(lamps(vec3(0.0, 1.65, -60.0), 0.0), (0, true));
    // On the way out it hangs before one, and the altar lies behind.
    assert_eq!(lamps(vec3(0.0, 1.65, 10.0), 180.0), (6, false));
    // From the square all of it is drawn, as before.
    assert_eq!(lamps(vec3(0.0, 1.65, 110.0), 180.0), (6, true));
}

/// Everything rests on this: from within, the west door is the only way out for the eye. Rays
/// go out to all sides, and each has to meet the stone, the glass or the door.
#[test]
fn from_within_one_sees_out_by_the_west_door_alone() {
    const RAYS: usize = 20;
    let (batches, _) = inside::batches();
    let mut faces: Vec<[Vec3; 3]> = Vec::new();
    for (name, mesh, ..) in &batches {
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
        let Some(VertexAttributeValues::Float32x3(places)) = places else {
            panic!("{name}");
        };
        for place in places {
            let at = Vec3::from_array(*place);
            let held = |[low, high]: &[Vec3; 2]| at.cmpge(*low).all() && at.cmple(*high).all();
            assert!(ROOM.iter().any(held), "{name}: {at}");
        }
        let corners: Vec<usize> = mesh.indices().unwrap().iter().collect();
        let face = |face: &[usize]| [0, 1, 2].map(|i| Vec3::from_array(places[face[i]]));
        faces.extend(corners.chunks_exact(3).map(face));
    }
    let discs = inside::roses();

    // The rays that go out by the door, and those that find a hole.
    let look = |eye: Vec3| {
        let mut out = [0; 2];
        for (axis, sign) in (0..3).flat_map(|axis| [(axis, 1.0), (axis, -1.0)]) {
            let [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
            let step = |i: usize| (i as f32 + 0.5) / RAYS as f32 * 2.0 - 1.0;
            let ray = |i: usize, j: usize| {
                let mut ray = Vec3::ZERO;
                ray[axis] = sign;
                ray[u] = step(i);
                ray[v] = step(j);
                ray
            };
            let mut met = [[false; RAYS]; RAYS];
            for face in &faces {
                let [a, b, c] = face.map(|corner| corner - eye);
                let deep = [a, b, c].map(|corner| corner[axis] * sign);
                if deep.iter().all(|&deep| deep <= 0.0) {
                    continue;
                }
                // The rays that may meet it: all of them if it reaches beside the eye.
                let beside = deep.iter().any(|&deep| deep < 0.01);
                let among = |across: usize| {
                    if beside {
                        return 0..RAYS;
                    }
                    let at = [0, 1, 2].map(|i| [a, b, c][i][across] / deep[i]);
                    let [low, high] = [at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2])];
                    let place = |at: f32| (at + 1.0) * 0.5 * RAYS as f32 - 0.5;
                    let first = place(low).ceil().clamp(0.0, RAYS as f32) as usize;
                    let last = place(high).floor().clamp(-1.0, RAYS as f32 - 1.0);
                    first..(last + 1.0) as usize
                };
                let sides = [a.cross(b), b.cross(c), c.cross(a)];
                let volume = sides[0].dot(c);
                for i in among(u) {
                    for j in among(v) {
                        let turns = sides.map(|side| side.dot(ray(i, j)));
                        let one_way = turns.iter().all(|&turn| turn >= 0.0)
                            || turns.iter().all(|&turn| turn <= 0.0);
                        let sum: f32 = turns.iter().sum();
                        met[i][j] |= one_way && sum != 0.0 && volume / sum > 0.0;
                    }
                }
            }
            for (i, j) in (0..RAYS).flat_map(|i| (0..RAYS).map(move |j| (i, j))) {
                let way = ray(i, j);
                let glass = discs.iter().any(|disc| {
                    let turned = disc.compute_affine().inverse();
                    let [from, way] = [turned.transform_point3(eye), turned.transform_vector3(way)];
                    let far = -from.z / way.z;
                    far > 0.0 && (from + way * far).truncate().length() <= 1.0
                });
                if met[i][j] || glass {
                    continue;
                }
                let door = way.z > 0.0 && {
                    let at = eye + way * (VEIL[0].z - eye.z) / way.z;
                    (VEIL[0].x..VEIL[1].x).contains(&at.x) && (VEIL[0].y..VEIL[1].y).contains(&at.y)
                };
                out[usize::from(!door)] += 1;
            }
        }
        out
    };

    for eye in [
        vec3(0.0, 1.65, 77.1),
        vec3(0.0, 1.65, 60.0),
        vec3(42.4, 9.3, 77.1),
        vec3(-42.4, 9.3, -81.4),
        vec3(12.9, 27.4, 77.1),
        vec3(-12.9, 27.4, -81.4),
        vec3(65.4, 27.4, -8.6),
        vec3(-65.4, 27.4, -37.4),
        vec3(0.0, 9.3, -103.4),
        vec3(-21.4, 1.65, -82.0),
    ] {
        assert!(within(eye), "{eye}");
        let [door, holes] = look(eye);
        // A ray may slip between two stones that meet in a line.
        assert!(holes <= 3, "{eye}: {holes}");
        assert!(door > 0 || eye.x != 0.0 || eye.y > 2.0, "{eye}");
    }
    // Over the vault of the aisle one looks out under its roof, and that is not within.
    for eye in [
        vec3(-41.5, 16.0, -80.0),
        vec3(0.0, -0.3, 0.0),
        vec3(0.0, 1.65, 79.0),
    ] {
        assert!(!within(eye), "{eye}");
    }
    assert!(look(vec3(-41.5, 16.0, -80.0))[1] > 200);
}

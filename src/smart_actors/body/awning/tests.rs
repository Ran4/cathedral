use super::*;
use sim::{WeatherKind, WeatherSample};

mod highmarket;

// These are isolated spatial and timing tests. The round and arm tests
// below them use the unmodified cast and the natural Highmarket shower.
fn person(index: u32, name: &'static str, z: f32) -> Guest<'static> {
    Guest {
        entity: Entity::from_raw_u32(index).unwrap(),
        name,
        forward: Vec2::Y,
        eye: vec3(-14., 1.56, z),
        attentive: true,
        hands_free: true,
    }
}

#[test]
fn the_nearest_free_neighbour_in_sight_within_twelve_metres_needs_company() {
    let edge = vec3(-14., 1.56, 262.);
    let solids = CollisionWorld::default();
    let baker = person(1, "a", 250.);
    assert!(baker.can_invite(edge, &solids));
    assert!(!baker.can_invite(edge + Vec3::Z * 0.001, &solids));
    assert!(!baker.can_invite(baker.eye - Vec3::Z, &solids));
    assert!(baker.can_invite(baker.eye + vec3(1., 0., 1.), &solids));
    assert!(!baker.can_invite(baker.eye + vec3(2., 0., 1.), &solids));

    let mut visit = Welcome::default();
    let open = edge - Vec3::Z * 6.;
    visit.visit(
        1.,
        Roof::Bread,
        open,
        Exposure::Open,
        &solids,
        [baker].into_iter(),
    );
    assert!(visit.invited.is_none());
    let party = || {
        [
            person(2, "b", 250.),
            Guest {
                hands_free: false,
                ..person(3, "c", 251.)
            },
            Guest {
                forward: Vec2::NEG_Y,
                ..person(4, "d", 251.5)
            },
            person(1, "a", 250.),
            person(5, "e", 249.),
        ]
        .into_iter()
    };
    let mut wall = CollisionWorld::default();
    wall.add_box(vec3(-16., 0., 253.), vec3(-12., 3., 254.));
    visit.visit(1.1, Roof::Bread, open, Exposure::Open, &wall, party());
    visit.visit(
        1.2,
        Roof::Bread,
        open,
        Exposure::OtherCover,
        &solids,
        party(),
    );
    assert!(visit.invited.is_none());
    visit.visit(1.3, Roof::Bread, open, Exposure::Open, &solids, party());
    assert_eq!(visit.hand, Some((person(1, "a", 250.).entity, 1.3)));
    // A new task during the beat withdraws the hand. It cannot pass to B.
    let busy = party().map(|g| Guest {
        attentive: g.name != "a",
        ..g
    });
    visit.visit(1.8, Roof::Bread, open, Exposure::Open, &solids, busy);
    visit.visit(1.9, Roof::Bread, open, Exposure::Open, &solids, party());
    assert!(visit.hand.is_none());
}

#[test]
fn the_two_real_roofs_share_one_invitation_until_a_dry_spell() {
    let rain = |amount, revision| WorldWeatherState {
        present: true,
        current: WeatherSample {
            kind: WeatherKind::Rain,
            precipitation: amount,
            semantic_revision: revision,
            ..WeatherSample::CLEAR
        },
        ..default()
    };
    let mut clock = WorldClockState {
        present: true,
        office: Office::Dayspring,
        ..default()
    };
    let mut welcome = Welcome::default();
    assert!(!welcome.weather(&clock, &rain(0.219, 1)));
    assert!(welcome.weather(&clock, &rain(0.22, 1)));
    let map = PrecipitationOcclusionMap::default();
    let solids = CollisionWorld::default();
    let bread = vec3(-14., 1.56, 255.);
    let porch = vec3(36., 1.56, -167.);
    let mouth = porch + Vec3::Z * 10.;
    assert_eq!(Roof::nearby(bread), Some(Roof::Bread));
    assert_eq!(Roof::nearby(mouth), Some(Roof::Bellfoot));
    assert!(bread.distance(porch) > 420.);
    assert!(Roof::Bellfoot.under(porch, &map, &Ground::default()));
    assert!(!Roof::Bellfoot.under(porch + Vec3::Y * 3., &map, &Ground::default()));
    assert!(Roof::nearby(porch + Vec3::Y * 3.).is_none());
    // The old coarse roof rectangle covered the paving in front of the
    // lintel and 0.15 m beyond the new landing. Both are open to rain.
    for outside in [vec3(36., 1.56, -161.), vec3(32., 1.56, -167.)] {
        assert!(!map.is_sheltered(outside));
        assert!(!Roof::Bellfoot.under(outside, &map, &Ground::default()));
    }
    // Under the landing and the return stair there is real cover, but
    // neither belongs to the group between the walls of the porch.
    for below in [vec3(33., 1.56, -167.), vec3(33., 1.56, -171.)] {
        assert!(map.is_sheltered(below));
        assert!(!Roof::Bellfoot.under(below, &map, &Ground::default()));
        let above = vec3(
            below.x,
            map.sample(below.x, below.z).impact_y + 1.56,
            below.z,
        );
        assert!(!map.is_sheltered(above));
        assert!(Roof::nearby(above).is_none());
    }
    let visit = |state: &mut Welcome, now, at: Vec3, standing: Vec3| {
        let roof = Roof::nearby(at).unwrap();
        let party = [0, 1].into_iter().map(|i| Guest {
            eye: standing + Vec3::X * i as f32,
            ..person(i, if i == 0 { "first" } else { "second" }, 0.)
        });
        state.visit(
            now,
            roof,
            at,
            roof.exposure(at, &map, &Ground::default(), false),
            &solids,
            party,
        );
    };
    let under = vec3(-14., 1.56, 250.);
    visit(&mut welcome, 1., under, under);
    assert!(welcome.invited.is_none());
    visit(&mut welcome, 2., bread, under);
    assert_eq!(welcome.invited, Some(Roof::Bread));
    welcome.suspend(); // left the square
    clock.office = Office::HighWick;
    assert!(!welcome.weather(&clock, &rain(0.1, 2)));
    assert!(welcome.weather(&clock, &rain(0.9, 3)));
    visit(&mut welcome, 77., mouth, porch);
    visit(&mut welcome, 79., porch, porch);
    assert!(welcome.hand.is_none() && welcome.joined.is_none());
    visit(&mut welcome, 153., bread, under);
    assert!(welcome.hand.is_none());
    assert!(!welcome.weather(&clock, &rain(0., 4)));
    clock.office = Office::Lamplight;
    assert!(!welcome.weather(&clock, &rain(1., 5)));
    clock.office = Office::Waning;
    assert!(welcome.weather(&clock, &rain(0.7, 5)));
    visit(&mut welcome, 240., mouth, porch);
    assert_eq!(welcome.invited, Some(Roof::Bellfoot));
    let host = welcome.hand.unwrap().0;
    visit(&mut welcome, 241., porch + Vec3::Z * 6., porch);
    assert!(welcome.joined.is_none());
    visit(&mut welcome, 242., porch + Vec3::Z * 2., porch);
    assert!(welcome.hand.is_none());
    assert_eq!(welcome.heads.len(), 2);
    assert!(welcome.cue(host, 2, 242.).is_none());
    assert!(matches!(welcome.cue(host, 2, 242.6), Some(Cue::Glance)));
    visit(&mut welcome, 243., mouth, porch);
    visit(&mut welcome, 243.1, porch, porch);
    assert!(welcome.heads.is_empty() && welcome.hand.is_none());
}

#[test]
fn stepping_in_mid_curl_lowers_the_hand_while_the_neighbours_turn() {
    let solids = CollisionWorld::default();
    let mut welcome = Welcome::default();
    let party = || [person(0, "a", 250.), person(1, "b", 249.)].into_iter();
    let at = vec3(-14., 1.56, 252.3);
    welcome.visit(
        0.,
        Roof::Bread,
        at + Vec3::Z,
        Exposure::Open,
        &solids,
        party(),
    );
    let host = welcome.hand.unwrap().0;
    let raised = |welcome: &Welcome, now| {
        let mut pose = PoseDeltas::default();
        welcome
            .cue(host, 1, now)
            .unwrap()
            .beckon(&mut pose, &Transform::IDENTITY, at);
        pose.right_forearm.rotation.angle_between(Quat::IDENTITY)
    };
    let peak = UNFOLD + 0.3;
    let start = raised(&welcome, peak);
    welcome.visit(peak, Roof::Bread, at, Exposure::Inside, &solids, party());
    assert!(start > 1.8 && (start - raised(&welcome, peak)).abs() < 0.001);
    let half = raised(&welcome, peak + 0.1);
    assert!((0.6..1.0).contains(&half));
    welcome.visit(
        peak + 0.22,
        Roof::Bread,
        at,
        Exposure::Inside,
        &solids,
        party(),
    );
    assert!(welcome.hand.is_none());
    assert_eq!(welcome.heads.len(), 2);
}

#[test]
fn the_basket_linen_offers_custody_and_deliberate_gestures_keep_their_arms() {
    let id = ActorId(sim::round::pie_basket::IDONEA.into());
    let appearance = AppearanceSnapshot::default();
    let rest = rest_pose(&build_scales(appearance.build), appearance.stature());
    let mut state = BodyPoseState::new(&id, rest, &appearance);
    state.tier = PoseTier::A;
    let root = Transform::from_xyz(-14., 0.91, 250.);
    let at = root.translation + vec3(0., 0.65, -4.);
    let solids = CollisionWorld::default();
    let ready = |s: &BodyPoseState| {
        Guest::from_pose(Entity::PLACEHOLDER, &id, &root, s, 1.).can_invite(at, &solids)
    };
    assert!(!ready(&state)); // hand reconciliation hasn't run
    state.set_hand_activity(Some(CarryGrip::PieBasket), None);
    assert!(state.can_draw_linen() && !ready(&state));
    state.set_hand_activity(None, Some(at));
    assert!(!ready(&state));
    state.set_hand_activity(None, None);
    state.set_grip(Some(at));
    assert!(!ready(&state));
    state.set_grip(None);
    assert!(ready(&state));
    state.start_gesture(OneShotGesture::Point, Some(at), 1.);
    assert!(!ready(&state));
}

#[test]
fn the_bellfoot_approach_is_open_until_a_real_roof_and_other_cover_still_counts() {
    let mut world = sim::World::new();
    let map = PrecipitationOcclusionMap::default();
    let data = include_str!("../../../../assets/world/shelters.json");
    world.shelters = std::sync::Arc::new(sim::ShelterMap::from_json_str(data).unwrap());
    let roof = Roof::Bellfoot;
    let exposure =
        |p, w: &sim::World| roof.exposure(p, &map, &Ground::default(), roof.other_cover(p, w));
    for (p, expected) in [
        (vec3(38.2, 1.56, -159.), Exposure::Open),
        (vec3(38.2, 1.56, -163.31), Exposure::Open),
        (vec3(38.2, 1.56, -163.32), Exposure::OtherCover),
        (vec3(38.2, 1.56, -163.51), Exposure::Inside),
        (vec3(33.25, 1.56, -165.99), Exposure::Open),
        (vec3(33.25, 1.56, -166.), Exposure::OtherCover),
        (vec3(37.5, 1.56, -167.), Exposure::Inside),
        (vec3(37.5, 5.752, -167.), Exposure::Open),
        (vec3(41.4, 10.262, -175.86), Exposure::Open),
    ] {
        assert!(world.is_sheltered((p - Vec3::Y * EYE_OFFSET).as_dvec3()));
        assert!(exposure(p, &world) == expected, "{p:?}");
        if p.y > 3. {
            assert!(Roof::nearby(p).is_none());
        }
    }
    let mut data: serde_json::Value = serde_json::from_str(data).unwrap();
    let shelters = data["shelters"].as_array_mut().unwrap();
    let mut overlapping = shelters
        .iter()
        .find(|s| s["id"] == roof.id())
        .unwrap()
        .clone();
    overlapping["id"] = "other".into();
    shelters.push(overlapping);
    world.shelters =
        std::sync::Arc::new(sim::ShelterMap::from_json_str(&data.to_string()).unwrap());
    assert!(exposure(vec3(38.2, 1.56, -159.), &world) == Exposure::OtherCover);
}

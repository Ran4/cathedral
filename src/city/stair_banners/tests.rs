use super::*;
use crate::city::terrain_trial::View;
use cathedral_sim::{NavData, Office, WorldClock};

/// How much is free over the heads of those who pass.
const FREE: f32 = 2.6;
/// The Great Rose of the Lanthorn over the floor of the church: its middle and its radius.
const ROSE: (Vec3, f32) = (vec3(0.0, 32.5, 78.0), 6.97);

fn mesh(name: &str) -> super::super::MeshData {
    let mut batches = pack::read(PACK, MAGIC, "stair_banners.bin")
        .batches
        .into_iter();
    let batch = batches.find(|batch| batch.name == name);
    batch.expect("a cloth of the pack").mesh
}

fn shown(app: &mut App) -> usize {
    app.update();
    let world = app.world_mut();
    let mut all = world.query::<(&Visibility, &DynamicBarrier)>();
    let seen = all.iter(world).filter(|(one, barrier)| {
        let there = **one != Visibility::Hidden;
        assert_eq!(barrier.active, there, "what is not seen stops nobody");
        there
    });
    seen.count()
}

/// They come at midnight and go at the next, and are not there before the clock is known.
#[test]
fn they_hang_there_on_bellday_alone() {
    let mut app = App::new();
    app.add_systems(PostUpdate, show);
    for _ in 0..3 {
        let barrier = DynamicBarrier {
            half_size: STOP,
            active: false,
        };
        app.world_mut()
            .spawn((Festive, barrier, Visibility::Hidden));
    }
    assert_eq!(shown(&mut app), 0);
    let unknown = WorldClockState::default();
    assert!(!unknown.present && unknown.weekday == Weekday::Bellday);
    app.insert_resource(unknown);
    assert_eq!(shown(&mut app), 0);
    // An hour of the clock is an hour here, and the first noon is that of Seventh.
    let clock = WorldClock::new(86_400.0, Office::HighWick, 6, 0.05);
    for (hour, there) in [
        (0.0, false),
        (11.9, false),
        (12.1, true),
        (24.0, true),
        (35.9, true),
        (36.1, false),
        (48.0, false),
    ] {
        let now = clock.at(hour * 3_600.0);
        app.insert_resource(WorldClockState {
            present: true,
            day: now.day,
            weekday: now.weekday,
            fraction: now.fraction,
            ..default()
        });
        let count = if there { 3 } else { 0 };
        assert_eq!(shown(&mut app), count, "{hour} h: {:?}", now.weekday);
    }
    // A game that is loaded has a clock of its own.
    app.world_mut().remove_resource::<WorldClockState>();
    assert_eq!(shown(&mut app), 0);
}

/// Each pole stands in the wall beside a flight, where the net has no way. Its cloth is over the heads, and
/// before the pole.
#[test]
fn nobody_walks_into_them() {
    let nav = NavData::from_parts(
        include_str!("../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../assets/world/terraces/navigation.bin"),
    )
    .unwrap();
    let mut flights = [0; 2];
    for Told { at, turn, cloth } in told() {
        let (_, off) = step(at);
        assert!((0.15..1.3).contains(&off), "{at}: {off}");
        assert!(turn.abs() < 0.2, "{at}: {turn}");
        for beside in [Vec2::ZERO, Vec2::X * 0.1, Vec2::X * -0.1] {
            let [x, z] = (at + beside).as_dvec2().to_array();
            assert!(!nav.is_walkable(x, z), "{at}");
        }
        // In the worst wind its foot swings out over the steps, which fall that way.
        for angle in SWING {
            let turned = Quat::from_rotation_x(-angle);
            let corners = mesh(cloth).positions.into_iter().map(Vec3::from);
            let corners: Vec<Vec3> = corners.map(|corner| BAR + turned * corner).collect();
            let low = corners
                .iter()
                .map(|corner| corner.y)
                .fold(f32::MAX, f32::min);
            assert!((FREE..3.2).contains(&low), "{at}: {low}");
            // The pole is 0.047 m thick from its middle at the foot, and thinner higher up.
            let middle = corners.iter().filter(|corner| corner.x.abs() < 0.1);
            let near = middle.map(|corner| corner.z).fold(f32::MAX, f32::min);
            assert!(near > 0.045, "{at}: {near}");
        }
        flights[usize::from(at.y > 200.0)] += 1;
    }
    assert_eq!(flights, [6, 2]);
}

/// Whoever comes up the stair sees all of the rose, and so does one who stands in the Wickmarket.
#[test]
fn the_rose_is_free_between_them() {
    let floor = View::terraces().church();
    let (middle, radius) = ROSE;
    // From the map to each cloth, and how far down that goes.
    let hung = told().map(|Told { at, turn, cloth }| {
        let pose = Transform::from_xyz(at.x, step(at).0, at.y);
        let pose = pose.with_rotation(Quat::from_rotation_y(turn));
        let tall = mesh(cloth).positions.into_iter().map(|p| p[1]);
        (
            pose.compute_affine().inverse(),
            tall.fold(0.0_f32, f32::min),
        )
    });
    let hung: Vec<_> = hung.collect();
    let hides = |eye: Vec3| {
        let mut hidden = 0;
        for k in 0..60 {
            let way = Vec2::from_angle(k as f32 * 2.399_963) * radius * (k as f32 / 60.0).sqrt();
            let aim = middle + vec3(way.x, floor + way.y, 0.0);
            let behind = hung.iter().any(|(back, tall)| {
                let [a, b] = [eye, aim].map(|p| back.transform_point3(p) - BAR);
                // Where the look goes through the cloth, if it does.
                let share = a.z / (a.z - b.z);
                let on = a.lerp(b, share);
                (0.0..1.0).contains(&share) && on.x.abs() < 0.56 && (*tall..0.0).contains(&on.y)
            });
            hidden += usize::from(behind);
        }
        hidden
    };
    let upper = &terrain::stairs()[1];
    for (share, side) in [0.0, 0.25, 0.5, 0.75, 0.95]
        .into_iter()
        .flat_map(|share| [-2.5, 0.0, 2.5].map(|side| (share, side)))
    {
        let [x, z] = upper.place(share * upper.length(), side);
        let eye = vec3(x as f32, upper.at(share, side) as f32 + 1.6, z as f32);
        assert_eq!(hides(eye), 0, "{eye}");
    }
    for at in [[-10.5, 243.0], [-4.0, 274.0], [-17.4, 248.4], [2.0, 256.0]] {
        let at = Vec2::from(at);
        let eye = at.extend(View::terraces().ground(at) + 1.6).xzy();
        assert_eq!(hides(eye), 0, "{eye}");
    }
    // Control: right before one of them it is in the way.
    let one = told().next().unwrap().at;
    let eye = one.extend(step(one).0 + 1.6).xzy() + vec3(0.0, 0.0, 6.0);
    assert!(hides(eye) > 5, "{}", hides(eye));
}

/// The wind lifts them towards the way it goes, and never through the pole.
#[test]
fn they_swing_with_the_wind() {
    let most = |wind: Vec2| {
        let angles = (0..600).map(|k| lifted(wind, Vec2::Y, k as f32 * 0.1, 1.0));
        angles.fold([f32::MAX, f32::MIN], |[low, high], a| {
            [low.min(a), high.max(a)]
        })
    };
    assert_eq!(most(Vec2::ZERO), [0.0, 0.0]);
    let [low, high] = most(Vec2::Y * 9.0);
    assert!(low > 0.1 && high <= SWING[1], "{low} {high}");
    let [low, high] = most(Vec2::Y * -20.0);
    assert!(low >= SWING[0] && high < 0.02, "{low} {high}");
}

/// So few triangles that they need no simple form, and nobody has two cloths alike beside each other.
#[test]
fn they_are_simple_and_of_five_colours() {
    let count = |name: &str| mesh(name).indices.len() / 3;
    assert!(count("pole") < 200, "{}", count("pole"));
    let hung: Vec<&str> = told().map(|one| one.cloth).collect();
    for name in ["red", "blue", "pale", "gold", "white"] {
        assert!(count(name) < 400, "{name}: {}", count(name));
        assert!(hung.contains(&name), "{name}");
    }
    assert!(hung.windows(2).all(|pair| pair[0] != pair[1]), "{hung:?}");
}

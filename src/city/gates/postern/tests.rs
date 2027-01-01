use super::{
    super::grates::tests::{Gates, STANDING_M, TICK, clock, walk},
    *,
};
use crate::{
    city::{carved, coswald::tests::cities, gates::works::tests::Doorway, plan},
    controller::{PhysicalPosition, TeleportPlayer},
    ground::City,
    smart_actors::saving::WorldLoaded,
};
use cathedral_sim::Office;

/// Where the walls of the tower have a hole for it: the side to the city and the side to the river.
pub(in crate::city) const WAYS: [Doorway; 2] = [
    Doorway {
        house: TOWER,
        side: 1,
        middle: 12.0,
        half: HALF_M,
        high: 2.65,
        rise: 0.75,
    },
    Doorway {
        house: TOWER,
        side: 3,
        middle: 12.0,
        half: DOOR_M,
        high: 2.0,
        rise: 0.55,
    },
];

impl Gates {
    fn put(&mut self, who: Entity, d: f32, v: f32) {
        let y = if who == self.player { STANDING_M } else { 0.0 };
        let at = at(d, v);
        let there = GlobalTransform::from_xyz(at.x, y, at.y);
        *self
            .app
            .world_mut()
            .get_mut::<GlobalTransform>(who)
            .unwrap() = there;
    }

    fn come(&mut self, d: f32, v: f32) {
        self.put(self.player, d, v);
        self.after(TICK);
    }

    /// How far the leaf is open, and whether it stops a body.
    fn leaf(&mut self) -> (f32, bool) {
        let world = self.app.world_mut();
        let mut hinges = world.query_filtered::<&Transform, With<Hinge>>();
        let open = hinges
            .single(world)
            .unwrap()
            .rotation
            .to_euler(EulerRot::YXZ)
            .0
            / -FRAC_PI_2;
        let mut locks = world.query_filtered::<&DynamicBarrier, With<Shut>>();
        (open, locks.single(world).unwrap().active)
    }

    fn is_open(&mut self) -> bool {
        let (open, stops) = self.leaf();
        (open - 1.0).abs() < 1e-3 && !stops
    }

    fn is_shut(&mut self) -> bool {
        let (open, stops) = self.leaf();
        open.abs() < 1e-3 && stops
    }

    fn heard(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.door)
    }
}

/// Outside, before the door. In the doorway, leaning on it, and from within. In the passage behind it, and far within.
const BEFORE: f32 = -14.0;
const LEANING: f32 = -9.33;
const LEANING_WITHIN: f32 = -8.25;
const BEHIND: f32 = -7.5;
const WITHIN: f32 = 2.0;

#[test]
fn the_door_shuts_at_the_curfew_and_opens_at_sunrise() {
    let mut gates = Gates::at(Office::Lamplight);
    assert!(gates.is_open() && gates.heard().is_empty());
    gates.strike(1, Office::Snuffing);
    gates.after(SWING_SECONDS * 0.5);
    assert!(!gates.is_open() && !gates.is_shut());
    gates.after(SWING_SECONDS * 0.5 + 0.2);
    assert!(gates.is_shut());
    // It falls to, and then the key turns.
    assert_eq!(gates.heard(), ["door", "key"]);
    for (day, office) in [(2, Office::Watch), (2, Office::Kindling)] {
        gates.strike(day, office);
        gates.after(30.0);
        assert!(gates.is_shut() && gates.heard().is_empty());
    }
    gates.strike(2, Office::Dayspring);
    gates.after(KEY_SECONDS - 0.2);
    assert!(gates.is_shut() && gates.heard() == ["key"]);
    gates.after(SWING_SECONDS + 0.5);
    assert!(gates.is_open() && gates.heard() == ["door"]);
    assert!(gates.said().is_empty() && gates.hint().is_empty());
}

#[test]
fn the_door_follows_a_clock_that_leaps_and_a_city_that_is_loaded() {
    // One begins at night.
    let mut gates = Gates::at(Office::Watch);
    assert!(gates.is_shut() && gates.heard().is_empty());
    // From one night into another it was open in between, and shut again.
    gates.strike(5, Office::Snuffing);
    gates.after(20.0);
    assert!(gates.is_shut());
    // Back to a day before, and to a night: that is no time that has passed.
    gates.heard();
    for (day, office, open) in [(2, Office::HighWick, true), (1, Office::Watch, false)] {
        gates.app.world_mut().write_message(WorldLoaded);
        gates.strike(day, office);
        gates.after(TICK);
        assert_eq!((gates.is_open(), gates.is_shut()), (open, !open));
        gates.after(3.0);
        assert!(gates.heard().is_empty() && gates.said().is_empty());
    }
    // Loaded where it would shut on them, it stays open until they have gone.
    gates.app.world_mut().write_message(WorldLoaded);
    gates.put(gates.player, BEHIND, 0.0);
    gates.strike(4, Office::Snuffing);
    gates.after(10.0);
    assert!(gates.is_open());
    gates.come(WITHIN, 0.0);
    gates.after(FREE_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_shut());
}

#[test]
fn without_a_clock_the_door_is_open() {
    let mut gates = Gates::at(Office::Lamplight);
    gates.app.insert_resource(WorldClockState::default());
    gates.after(30.0);
    assert!(gates.is_open() && gates.heard().is_empty());
}

#[test]
fn the_door_never_shuts_on_anybody() {
    // Wherever they are in its way, and whenever they come there.
    for (d, v) in [
        (BEHIND, 0.0),
        (-8.6, 0.6),
        (-6.7, -0.8),
        (-9.0, 0.0),
        (-6.6, 0.9),
    ] {
        for wait in [0.0, 0.5, 1.2, 2.2] {
            let mut gates = Gates::at(Office::Lamplight);
            gates.strike(1, Office::Snuffing);
            if wait > 0.0 {
                gates.after(wait);
            }
            let (before, _) = gates.leaf();
            gates.come(d, v);
            let mut open = before;
            for _ in 0..600 {
                gates.after(TICK);
                let (now, stops) = gates.leaf();
                assert!(
                    now >= open - 1e-3 && !(stops && now > THROUGH),
                    "{d} {v} {wait}: {now}"
                );
                open = now;
            }
            assert!(gates.is_open(), "{d} {v} {wait}");
            // It waits a while when they have gone, and then it shuts.
            gates.come(WITHIN, 0.0);
            gates.after(FREE_SECONDS - 0.5);
            assert!(gates.is_open());
            gates.after(SWING_SECONDS + 1.0);
            assert!(gates.is_shut());
        }
    }
    // Nor on somebody else, or a dog.
    let mut gates = Gates::at(Office::Lamplight);
    let there = at(BEHIND, 0.4);
    let there = GlobalTransform::from_xyz(there.x, 0.0, there.y);
    let dog = gates
        .app
        .world_mut()
        .spawn((StreetDog::default(), there))
        .id();
    gates.strike(1, Office::Snuffing);
    gates.after(40.0);
    assert!(gates.is_open());
    gates.put(dog, WITHIN, 0.0);
    gates.after(FREE_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_shut());
}

#[test]
fn the_watch_waits_at_sunrise_until_they_step_back() {
    let mut gates = Gates::at(Office::Kindling);
    gates.come(LEANING_WITHIN, 0.0);
    gates.strike(1, Office::Dayspring);
    gates.after(30.0);
    assert!(gates.is_shut() && gates.heard().is_empty());
    assert_eq!(gates.said(), [STEP_BACK]);
    gates.come(WITHIN, 0.0);
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_open() && gates.heard() == ["key", "door"]);
    // From outside nobody is in its way.
    let mut gates = Gates::at(Office::Kindling);
    gates.come(LEANING, 0.0);
    gates.said();
    gates.strike(1, Office::Dayspring);
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_open() && gates.said().is_empty());
}

#[test]
fn the_watch_lets_the_late_in() {
    let mut gates = Gates::at(Office::Watch);
    gates.come(-40.0, 0.0);
    assert!(gates.said().is_empty() && gates.hint().is_empty());
    gates.come(-DEEP_M - SEEN_M + 1.0, 1.0);
    assert_eq!((gates.said(), gates.hint()), (vec![HAIL], ""));
    gates.come(BEFORE, 0.0);
    assert_eq!((gates.said(), gates.hint()), (vec![], KNOCK_HINT));
    gates.call();
    assert_eq!(gates.said(), [LETS_IN]);
    gates.after(TICK);
    assert_eq!(gates.hint(), TURNING_HINT);
    gates.come(LEANING, 0.0);
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_open() && gates.hint().is_empty());
    assert_eq!(gates.heard(), ["key", "door"]);
    // As long as they stand before it, it is open. Then they come in, and it shuts behind them.
    gates.after(30.0);
    assert!(gates.is_open());
    for d in [-9.0, -8.0, -7.0] {
        gates.come(d, 0.0);
        gates.after(5.0);
        assert!(gates.is_open(), "{d}");
    }
    gates.come(-5.0, 0.0);
    gates.after(BEHIND_SECONDS.max(FREE_SECONDS) - 0.4);
    assert!(gates.is_open());
    gates.after(SWING_SECONDS + 1.0);
    assert!(gates.is_shut() && gates.heard() == ["door", "key"]);
    assert!(gates.said().is_empty());
    // Out by day, and late again: they are told again.
    gates.come(WITHIN, 0.0);
    gates.strike(3, Office::HighWick);
    gates.after(5.0);
    gates.come(-60.0, 0.0);
    gates.strike(3, Office::Snuffing);
    gates.after(5.0);
    gates.come(BEFORE, 0.0);
    assert_eq!(gates.said(), [HAIL]);
}

#[test]
fn a_knock_ends_and_can_be_made_again() {
    let mut gates = Gates::at(Office::Snuffing);
    gates.come(BEFORE, 0.0);
    gates.call();
    gates.come(-60.0, 0.0);
    gates.after(CALLED_SECONDS - 2.0);
    assert!(gates.is_open());
    gates.after(2.0 + SWING_SECONDS + 1.0);
    assert!(gates.is_shut());
    gates.come(BEFORE, 0.0);
    gates.call();
    gates.after(LONGEST_CALL_SECONDS - 5.0);
    assert!(gates.is_open());
    gates.after(5.0 + SWING_SECONDS + 1.0);
    assert!(gates.is_shut());
    assert_eq!(gates.hint(), KNOCK_HINT);
    gates.call();
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_open());
    // The sun goes up over it, and it stays.
    gates.heard();
    gates.strike(2, Office::Dayspring);
    gates.after(60.0);
    assert!(gates.is_open() && gates.heard().is_empty());
}

#[test]
fn nobody_goes_out_at_night_and_no_other_key_knocks() {
    let mut gates = Gates::at(Office::Watch);
    gates.come(BEHIND, 0.0);
    assert_eq!(gates.hint(), INSIDE_HINT);
    gates.call();
    assert_eq!(gates.said(), [LETS_NOBODY_OUT]);
    gates.after(10.0);
    assert!(gates.is_shut() && gates.heard().is_empty());
    gates.come(WITHIN, 0.0);
    assert_eq!(gates.hint(), "");
    // With the chat box open one writes an O.
    gates.come(BEFORE, 0.0);
    gates.app.world_mut().resource_mut::<ChatInputState>().open = true;
    gates.call();
    gates.after(5.0);
    assert!(gates.is_shut());
    gates.app.world_mut().resource_mut::<ChatInputState>().open = false;
    // On the wall over it, and behind the tower, nobody is at the door.
    for (d, v, y) in [
        (BEFORE, 0.0, 9.0),
        (BEFORE, 9.0, STANDING_M),
        (WITHIN, 0.0, 18.0),
    ] {
        let place = at(d, v);
        let player = gates.player;
        let there = GlobalTransform::from_xyz(place.x, y, place.y);
        *gates
            .app
            .world_mut()
            .get_mut::<GlobalTransform>(player)
            .unwrap() = there;
        gates.after(TICK);
        assert_eq!(gates.hint(), "", "{d} {v} {y}");
        gates.call();
        gates.after(5.0);
        assert!(gates.is_shut());
    }
}

#[test]
fn anybody_else_who_is_outside_is_let_in_too() {
    let mut gates = Gates::at(Office::Watch);
    let there = at(BEFORE, 0.0);
    let there = GlobalTransform::from_xyz(there.x, 0.0, there.y);
    let late = gates.app.world_mut().spawn((ActorView, there)).id();
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.3);
    assert!(gates.is_open());
    gates.put(late, WITHIN, 0.0);
    gates.after(FREE_SECONDS + SWING_SECONDS + 0.5);
    assert!(gates.is_shut());
}

fn tower() -> Building {
    let mut houses = plan::load().buildings.into_iter();
    houses.find(|house| house.id == TOWER).unwrap()
}

#[test]
fn the_measures_are_those_of_the_plan() {
    let ring: Vec<Vec2> = tower().polygon.into_iter().map(Vec2::from).collect();
    let [a, b, c, d] = ring[..] else {
        panic!("{ring:?}")
    };
    assert!(((a + b + c + d) * 0.25).distance(MIDDLE) < 0.002);
    assert!(
        (b - a).normalize().distance(INTO) < 1e-3 && (c - b).normalize().distance(NORTH) < 1e-3
    );
    assert!(((b - a).length() * 0.5 - DEEP_M).abs() < 0.005);
    assert!((INTO.length() - 1.0).abs() < 1e-5 && INTO.dot(NORTH).abs() < 1e-6);
    for (d, v) in [(0.0, 0.0), (-8.9, 1.1), (4.0, -7.0)] {
        assert!(from_the_middle(at(d, v)).distance(Vec2::new(d, v)) < 1e-4);
    }
    for [d, v] in [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]] {
        let corner = at(d * DEEP_M, v * HALF_M);
        assert!(on_its_floor(at(d * 9.9, v * 1.2)) && !on_its_floor(at(d * 10.2, v * 1.4)));
        let [x0, z0, x1, z1] = OPEN[0];
        assert!((x0..x1).contains(&corner.x) && (z0..z1).contains(&corner.y));
    }
}

/// What stops a body is where the stone and the leaf are, and the whole passage is free.
#[test]
fn a_body_goes_through_and_nowhere_else() {
    let house = tower();
    let mut world = CollisionWorld::default();
    assert!(add_solids(&mut world, &house, [-1.0, 21.0]));
    let mut other = house.clone();
    other.id = "gate_wool_1".into();
    assert!(!add_solids(
        &mut CollisionWorld::default(),
        &other,
        [0.0, 9.0]
    ));
    let ring: Vec<Vec2> = house.polygon.iter().copied().map(Vec2::from).collect();
    let solids = stone(ring.try_into().unwrap(), [-1.0, 21.0]);
    let stops = |at: Vec2, y: f32| {
        let mut own = solids
            .iter()
            .filter(|(_, [low, high])| (*low..*high).contains(&y));
        own.any(|(ring, _)| {
            crate::city::point_in_polygon(
                at,
                &ring.iter().map(|at| at.to_array()).collect::<Vec<_>>(),
            )
        })
    };
    for i in -99..=99 {
        for j in -119..=119 {
            let [d, v] = [i as f32 * 0.1 + 0.003, j as f32 * 0.1 + 0.007];
            let half = if d < SHUT_M { DOOR_M } else { HALF_M };
            let leaf = v > HINGE.y - RING_M && (SHUT_M..HINGE.x + LONG_M).contains(&d);
            let free = v.abs() < half && !leaf;
            for y in [0.1, 1.0, 1.9] {
                assert_eq!(stops(at(d, v), y), !free, "{d} {v} {y}");
            }
            // The floor, and what is over the vault.
            assert!(
                stops(at(d, v), -0.1) && stops(at(d, v), 3.5) && stops(at(d, v), 12.0),
                "{d} {v}"
            );
            assert!(free || stops(at(d, v), 3.0) || leaf);
        }
    }
    // Under the stones of the arches, but not by much.
    for (steps, high, rise, half) in [(VAULT, 2.65, 0.75, HALF_M), (ARCH, 2.0, 0.55, DOOR_M)] {
        let r: f32 = (half * half + rise * rise) / (2.0 * rise);
        let arch = |v: f32| high + rise - r + (r * r - v * v).sqrt();
        let mut before = 0.0;
        for [end, y] in steps {
            assert!(
                y > arch(end) - 0.001 && y < arch(before) && y > 2.0 * HALF_BODY_M,
                "{end} {y}"
            );
            before = end;
        }
    }
    // As the streets are baked it is whole.
    assert!(carved::CARVED.iter().any(|row| row.house == TOWER));
}

/// The leaf shuts the doorway, lies on the wall when it is open, and never swings through a stone. Nobody who leans on it
/// from outside is in its way.
#[test]
fn the_leaf_fits_its_doorway() {
    let leaf = wall_stone::tests::leaf();
    let hinge = at(HINGE.x, HINGE.y);
    let placed = |open: f32| {
        leaf.iter().map(move |&place| {
            let turned = turned(open) * place;
            let at = from_the_middle(hinge + turned.xz());
            Vec3::new(at.x, turned.y, at.y)
        })
    };
    let bounds = |open: f32| {
        placed(open).fold([Vec3::MAX, Vec3::MIN], |[low, high], at| {
            [low.min(at), high.max(at)]
        })
    };
    let [low, high] = bounds(0.0);
    assert!(
        low.z < -DOOR_M - 0.03 && low.z > -HALF_M && high.z > DOOR_M + 0.03 && high.z < HALF_M,
        "{low} {high}"
    );
    assert!(
        low.x > SHUT_M - 0.02 && low.x < HINGE.x && high.x < HINGE.x + THICK_M + RING_M,
        "{low} {high}"
    );
    // Its ring reaches out into the doorway, clear of the stone. The heads of its nails sink a little into that.
    assert!(placed(0.0).all(|at| at.x > SHUT_M - 0.012 || at.z.abs() < DOOR_M - 0.05));
    assert!(
        low.y > 0.045 && low.y < 0.08 && (high.y - HIGH_M).abs() < 0.005,
        "{low} {high}"
    );
    let [low, high] = bounds(1.0);
    assert!(
        low.z > HINGE.y - RING_M - 0.005 && high.z < HALF_M,
        "{low} {high}"
    );
    assert!(
        low.x > SHUT_M && high.x < HINGE.x + LONG_M + 0.03,
        "{low} {high}"
    );
    for step in 0..=40 {
        let [low, high] = bounds(step as f32 / 40.0);
        assert!(
            low.x > SHUT_M - 0.02 && low.z > -HALF_M && high.z < HALF_M,
            "{step}: {low} {high}"
        );
        // Under the vault, that is lowest at the walls.
        assert!(high.y < VAULT[1][1], "{high}");
    }
    let (middle, half) = (shut_middle(), shut_half());
    for step in -10..=10 {
        let v = step as f32 * 0.06;
        // Where the box stops them: out from its middle by its half and theirs.
        let mut d = -12.0;
        while in_free(middle, half, at(d, v)) {
            d += 0.002;
        }
        let stand = |d: f32| Stand { d, v, soles: 0.0 };
        assert!(
            !stand(d).swung_over() && stand(d).outside(KNOCK_M),
            "{v}: {d}"
        );
        let mut d = -5.0;
        while in_free(middle, half, at(d, v)) {
            d -= 0.002;
        }
        assert!(
            stand(d).swung_over() && stand(d).behind_the_door(),
            "{v}: {d}"
        );
    }
    // It is behind the leaf everywhere, or one would see through it.
    for (d, v) in [(HINGE.x, 1.0), (HINGE.x + THICK_M, -0.9)] {
        let far = (at(d, v) - middle).abs();
        assert!(far.x < half.x && far.y < half.z);
    }
}

fn in_free(middle: Vec2, half: Vec3, at: Vec2) -> bool {
    let away = (at - middle).abs() - Vec2::new(half.x, half.z);
    away.max(Vec2::ZERO).length() > HALF_BROAD_M
}

/// Nobody in the city has a place in the passage or beyond it, or right before it, in either city. The boxes of the wall leave it free.
#[test]
fn nobody_but_the_player_goes_through() {
    for (city, view, nav) in &cities() {
        for node in 0..nav.node_count() {
            let there = from_the_middle(Vec2::from(nav.node_xz(node).map(|k| k as f32)));
            assert!(
                !(there.y.abs() < 12.0 && there.x < DEEP_M + 0.3),
                "{city:?}: a way to {there}"
            );
        }
        for i in 0..400 {
            for j in -5..=5 {
                let spot = at(-40.0 + i as f32 * 0.125, j as f32 * 0.25)
                    .to_array()
                    .map(f64::from);
                assert!(
                    !nav.is_walkable(spot[0], spot[1])
                        || from_the_middle(Vec2::from(spot.map(|k| k as f32))).x > DEEP_M
                );
            }
        }
        // The ground is level under it, and before it on both sides.
        let Some(view) = view else { continue };
        let lift = view.town_lift(TOWER);
        for i in -56..=54 {
            for v in [-1.2, 0.0, 1.2] {
                let place = at(i as f32 * 0.2, v);
                let ground = view.height(place).unwrap_or_else(|| view.ground(place)) - lift;
                assert!(ground.abs() < 0.03, "{city:?}: {ground} at {i}");
            }
        }
    }
}

/// Through it and back by day, stopped by the leaf at night, and in from outside with the watch: on foot, in the city as it is built.
fn on_foot(city: City) {
    let mut app = walk(city);
    let mut bodies = app
        .world_mut()
        .query::<(&PhysicalPosition, &PlayerController)>();
    let mut hinges = app.world_mut().query_filtered::<&Transform, With<Hinge>>();
    let foot = hinges.single(app.world()).unwrap().translation.y;
    let mut where_ = |app: &App| {
        let (body, controller) = bodies.single(app.world()).unwrap();
        assert!(!controller.flying);
        let there = from_the_middle(body.current.xz());
        (there, body.current.y - foot - STANDING_M)
    };
    let go = |app: &mut App, d: f32, v: f32, inward: bool| {
        let place = at(d, v);
        let way = if inward { INTO } else { -INTO };
        let world = app.world_mut();
        world.resource_mut::<ButtonInput<KeyCode>>().release_all();
        world.write_message(TeleportPlayer {
            position: Vec3::new(place.x, foot + STANDING_M, place.y),
            yaw_degrees: (-way.x).atan2(-way.y).to_degrees(),
            pitch_degrees: 0.0,
            fly: false,
        });
        app.update();
    };
    let mut press = |app: &mut App, key: KeyCode, ticks: usize| {
        let mut heights = [f32::MAX, f32::MIN];
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        for _ in 0..ticks {
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
            let (there, y) = where_(app);
            // Further in the street goes up the slope, and further out the bank goes down.
            if there.x.abs() < DEEP_M + 1.0 {
                heights = [heights[0].min(y), heights[1].max(y)];
            }
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(key);
        // Nobody stumbles, or falls through the floor.
        assert!(
            heights[0] > -0.06 && heights[1] < 0.06,
            "{city:?}: {heights:?}"
        );
        where_(app).0
    };
    // By night, from both sides. What stops them lies along the axes and the way does not, so that they slide along it to a wall.
    let within = -8.35..-8.1;
    for (from, inward, ends) in [(9.0, false, within.clone()), (-15.0, true, -9.6..-9.1)] {
        go(&mut app, from, 0.0, inward);
        let there = press(&mut app, KeyCode::KeyW, 60);
        println!("{city:?}: stopped at {there}");
        assert!(ends.contains(&there.x), "{city:?}: {there}");
    }
    // They are outside. The watch lets them in, and shuts behind them.
    press(&mut app, KeyCode::KeyO, 1);
    press(&mut app, KeyCode::KeyE, 40);
    let there = press(&mut app, KeyCode::KeyW, 60);
    assert!(there.x > 8.0, "{city:?}: {there}");
    press(&mut app, KeyCode::KeyE, 80);
    go(&mut app, 0.0, 0.0, false);
    let there = press(&mut app, KeyCode::KeyW, 40);
    assert!(within.contains(&there.x), "{city:?}: {there}");
    // Out by day, along either wall, and home again.
    go(&mut app, 12.0, 0.0, false);
    app.insert_resource(clock(2, Office::Dayspring));
    press(&mut app, KeyCode::KeyE, 60);
    for v in [0.0, -0.55, 0.55] {
        go(&mut app, 12.0, v, false);
        let there = press(&mut app, KeyCode::KeyW, 70);
        assert!(there.x < -13.0, "{city:?}: {there}");
        go(&mut app, -13.0, v, true);
        let there = press(&mut app, KeyCode::KeyW, 70);
        assert!(there.x > 11.0, "{city:?}: {there}");
    }
}

#[test]
fn the_postern_is_walked_through_in_the_level_city() {
    on_foot(City::Level);
}

#[test]
fn the_postern_is_walked_through_in_the_city_that_climbs() {
    on_foot(City::Terraces);
}

/// How far a ray goes until it meets a face that is turned to it. The game does not draw the backs of any.
fn meets(faces: &[[Vec3; 3]], from: Vec3, way: Vec3) -> f32 {
    let mut least = f32::MAX;
    for &[a, b, c] in faces {
        let (p, q) = (b - a, c - a);
        let normal = p.cross(q);
        let turned = normal.dot(way);
        if turned >= 0.0 {
            continue;
        }
        let far = normal.dot(a - from) / turned;
        if far <= 0.0 || far >= least {
            continue;
        }
        let at = from + way * far;
        let within = |u: Vec3, v: Vec3| (v - u).cross(at - u).dot(normal) >= -1e-6;
        if within(a, b) && within(b, c) && within(c, a) {
            least = far;
        }
    }
    least
}

/// From where one stands before it or in it, one never sees into the hollow of the tower, not beside a stone of its arches either.
/// The first stone of an arch leans out, and there was a hole under each.
#[test]
fn nobody_sees_into_the_tower_past_its_stones() {
    let (into, north) = (INTO.extend(0.0).xzy(), NORTH.extend(0.0).xzy());
    let place =
        |d: f32, y: f32, v: f32| MIDDLE.extend(0.0).xzy() + into * d + north * v + Vec3::Y * y;
    // The doorway and the passage: how far under the line of its opening a place is, or over it.
    let free = |way: &Doorway, y: f32, v: f32| {
        let round = (way.half * way.half + way.rise * way.rise) / (2.0 * way.rise);
        if y < way.high {
            way.half - v.abs()
        } else {
            (way.half - v.abs()).min(round - v.hypot(y - way.high - way.rise + round))
        }
    };
    let [passage, doorway] = &WAYS;
    for afar in [false, true] {
        let faces: Vec<_> = wall_stone::tests::postern(afar)
            .into_iter()
            .filter(|face| {
                let low = face.iter().any(|at| at.y < 6.5);
                low && face
                    .iter()
                    .any(|at| (at.xz() - MIDDLE).dot(NORTH).abs() < 5.0)
            })
            .collect();
        assert!(faces.len() > 50, "{}", faces.len());
        // From afar the arch is of a few straight pieces.
        let spare = if afar { 0.06 } else { 0.01 };
        let mut asked = 0;
        // Straight at the tower from the city and from the river, two centimetres from place to place.
        for (way, d) in [(passage, DEEP_M), (doorway, -DEEP_M)] {
            for i in -94..=94 {
                for j in 3..218 {
                    let [v, y] = [i, j].map(|k| k as f32 * 0.02 + 0.003);
                    if free(way, y, v) < -spare {
                        let deep =
                            meets(&faces, place(d * 1.3, y, v), into * -d.signum()) - DEEP_M * 0.3;
                        assert!(
                            deep < 0.05,
                            "afar: {afar}, a hole at {v} {y} from {d}: {deep}"
                        );
                        asked += 1;
                    }
                }
            }
        }
        // From within, at the wall that the leaf shuts against.
        for i in -64..=64 {
            for j in 3..168 {
                let [v, y] = [i, j].map(|k| k as f32 * 0.02 + 0.003);
                if free(doorway, y, v) < -spare && free(passage, y, v) > spare {
                    let far = meets(&faces, place(0.0, y, v), -into);
                    // The hooks, the keep of the bolt and the hatch of the watch are before it.
                    assert!(far < 8.91, "afar: {afar}, a hole at {v} {y}: {far}");
                    asked += 1;
                }
            }
        }
        assert!(asked > 20_000, "{asked}");
        if afar {
            continue;
        }
        // And round about in every place along it. The hatch of the watch is 30 cm deep.
        for i in -199..200 {
            let d = i as f32 * 0.05 + 0.01;
            let way = if d < SHUT_M { doorway } else { passage };
            for k in 0..=90 {
                let (up, aside) = (k as f32 * 2.0).to_radians().sin_cos();
                let far = meets(&faces, place(d, 1.0, 0.0), north * aside + Vec3::Y * up);
                let there = free(way, 1.0 + far * up, far * aside);
                let hatch = aside < 0.0 && (d + 7.15).abs() < 0.3;
                assert!(
                    there > if hatch { -0.35 } else { -0.05 },
                    "a hole at {d}, {k}: {there}"
                );
            }
        }
    }
}

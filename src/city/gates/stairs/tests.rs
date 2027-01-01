use super::{
    super::grates::tests::{Gates, STANDING_M, TICK, clock, walk},
    *,
};
use crate::{
    city::{fronts::works::climbs, plan, terrain_trial::View, wall_stone, wall_walk::DECK_M},
    controller::{PhysicalPosition, TeleportPlayer},
    ground::City,
    smart_actors::saving::WorldLoaded,
};
use cathedral_sim::Office;

fn stairs(office: Office) -> Gates {
    Gates::among(office, |mut commands: Commands| {
        spawn(&mut commands, &climbs(None)[0]);
    })
}

impl Gates {
    /// Put the player so far up the stair from the leaf, and so far out from its middle.
    fn climb_to(&mut self, up: f32, out: f32) {
        let gate = self.app.world_mut().query::<&StairGate>().single(self.app.world()).unwrap();
        let at = gate.at.xz() + gate.up * up + gate.out * (out + LONG_M * 0.5);
        // As the steps go.
        let y = gate.at.y + STANDING_M + (up * 0.76).max(0.0);
        let there = GlobalTransform::from_xyz(at.x, y, at.y);
        let player = self.player;
        *self.app.world_mut().get_mut::<GlobalTransform>(player).unwrap() = there;
        self.after(TICK);
    }

    /// How far the leaf is open, and whether it stops a body.
    fn bars(&mut self) -> (f32, bool) {
        let world = self.app.world_mut();
        let (gate, pose) = world.query::<(&StairGate, &Transform)>().single(world).unwrap();
        let open = gate.door.open.value;
        assert!(pose.rotation.angle_between(gate.turned(open)) < 1e-3);
        let lock = gate.lock;
        (open, world.get::<DynamicBarrier>(lock).unwrap().active)
    }

    fn stair_is_open(&mut self) -> bool {
        self.bars() == (1.0, false)
    }

    fn stair_is_shut(&mut self) -> bool {
        self.bars() == (0.0, true)
    }

    fn rang(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.door)
    }
}

#[test]
fn the_stair_is_open_while_the_gates_of_the_city_are() {
    let mut gates = stairs(Office::Lamplight);
    assert!(gates.stair_is_open() && gates.rang().is_empty());
    gates.strike(1, Office::Snuffing);
    gates.after(SWING_SECONDS + 0.3);
    assert!(gates.stair_is_shut());
    assert_eq!(gates.rang(), ["door", "key"]);
    gates.strike(2, Office::Watch);
    gates.after(20.0);
    assert!(gates.stair_is_shut() && gates.rang().is_empty());
    gates.strike(2, Office::Dayspring);
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.4);
    assert!(gates.stair_is_open());
    assert_eq!(gates.rang(), ["key", "door"]);
    assert!(gates.said().is_empty() && gates.hint().is_empty());
    // One begins at night, and another city is loaded by day.
    let mut gates = stairs(Office::Watch);
    assert!(gates.stair_is_shut() && gates.rang().is_empty());
    gates.app.world_mut().write_message(WorldLoaded);
    gates.strike(1, Office::HighWick);
    gates.after(TICK);
    assert!(gates.stair_is_open() && gates.rang().is_empty());
}

#[test]
fn who_is_up_at_night_comes_down_and_who_asks_comes_up() {
    let mut gates = stairs(Office::Watch);
    // From the street.
    gates.climb_to(-9.0, 0.0);
    assert!(gates.hint().is_empty() && gates.said().is_empty());
    gates.climb_to(-2.0, 0.2);
    assert_eq!((gates.hint(), gates.said()), (ASK_HINT, vec![HAIL]));
    gates.call();
    assert_eq!(gates.said(), [LETS_UP]);
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.4);
    assert!(gates.stair_is_open() && gates.hint().is_empty());
    for up in [-1.0, -0.2, 0.6, 2.0, 5.0] {
        gates.climb_to(up, 0.0);
        gates.after(1.0);
        assert!(gates.stair_is_open(), "{up}");
    }
    gates.after(CALLED_SECONDS + FREE_SECONDS + SWING_SECONDS + 0.5);
    assert!(gates.stair_is_shut());
    gates.rang();
    // From above nobody is asked.
    gates.climb_to(1.0, 0.0);
    assert_eq!((gates.hint(), gates.said()), (INSIDE_HINT, vec![]));
    gates.call();
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.4);
    assert!(gates.stair_is_open() && gates.said().is_empty());
    gates.climb_to(-6.0, 0.0);
    gates.after(CALLED_SECONDS + FREE_SECONDS + SWING_SECONDS + 0.5);
    assert!(gates.stair_is_shut());
    // Up on the wall over it, and with the chat box open, nobody is at the gate.
    gates.climb_to(1.0, 0.0);
    gates.app.world_mut().resource_mut::<ChatInputState>().open = true;
    gates.call();
    gates.after(5.0);
    assert!(gates.stair_is_shut());
}

#[test]
fn the_leaf_never_shuts_on_anybody() {
    for up in [-1.1, -0.5, 0.0, 0.3] {
        for wait in [0.0, 0.4, 0.9] {
            let mut gates = stairs(Office::Lamplight);
            gates.strike(1, Office::Snuffing);
            if wait > 0.0 {
                gates.after(wait);
            }
            gates.climb_to(up, 0.1);
            gates.after(20.0);
            assert!(gates.stair_is_open(), "{up} {wait}");
            gates.climb_to(-8.0, 0.0);
            gates.after(FREE_SECONDS + SWING_SECONDS + 0.5);
            assert!(gates.stair_is_shut(), "{up} {wait}");
        }
    }
}

/// It opens by itself for one of the city who comes down.
#[test]
fn the_guard_needs_no_key() {
    let mut gates = stairs(Office::Watch);
    let world = gates.app.world_mut();
    let gate = world.query::<&StairGate>().single(world).unwrap();
    let at = gate.at.xz() + gate.up * 1.5 + gate.out * LONG_M * 0.5;
    let there = GlobalTransform::from_xyz(at.x, gate.at.y + 1.1, at.y);
    let guard = world.spawn((ActorView, there)).id();
    gates.after(KEY_SECONDS + SWING_SECONDS + 0.4);
    assert!(gates.stair_is_open());
    gates.app.world_mut().entity_mut(guard).insert(GlobalTransform::default());
    gates.after(FREE_SECONDS + SWING_SECONDS + 0.5);
    assert!(gates.stair_is_shut());
}

/// Somebody on foot in the city as it is built.
struct Walker {
    app: App,
    /// The line of the wall.
    line: wall_stone::Line,
    /// How low their soles came over the walk, and how far over it.
    heights: [f32; 2],
}

impl Walker {
    fn new(city: City) -> Self {
        let view = (city == City::Terraces).then(View::terraces);
        Self {
            app: walk(city),
            line: wall_stone::line(&plan::load(), view.as_ref()),
            heights: [f32::MAX, f32::MIN],
        }
    }

    fn at(&mut self) -> Vec3 {
        let world = self.app.world_mut();
        let (body, player) = world.query::<(&PhysicalPosition, &PlayerController)>().single(world).unwrap();
        assert!(!player.flying);
        body.current
    }

    fn put(&mut self, at: Vec3, towards: Vec2) {
        let way = (towards - at.xz()).normalize();
        self.app.world_mut().write_message(TeleportPlayer {
            position: at,
            yaw_degrees: (-way.x).atan2(-way.y).to_degrees(),
            pitch_degrees: 0.0,
            fly: false,
        });
        self.app.update();
    }

    fn keys(&mut self, keys: &[KeyCode]) {
        let mut pressed = self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        pressed.release_all();
        keys.iter().for_each(|&key| pressed.press(key));
    }

    /// Straight on to a place, as long as it gets nearer. Tells how near it came.
    fn go(&mut self, to: Vec2, running: bool) -> f32 {
        let from = self.at();
        self.put(from, to);
        self.keys(if running { &[KeyCode::KeyW, KeyCode::ShiftLeft] } else { &[KeyCode::KeyW] });
        let way = (to - from.xz()).normalize();
        let mut still = 0;
        let mut before = from;
        let mut nearest = f32::MAX;
        loop {
            self.app.update();
            self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            let at = self.at();
            self.measure(at);
            nearest = nearest.min(at.xz().distance(to));
            still = if (at - before).xz().dot(way) < 0.02 { still + 1 } else { 0 };
            before = at;
            if (to - at.xz()).dot(way) < 0.25 || still > 5 {
                break;
            }
        }
        self.keys(&[]);
        // They take a step more before they stand.
        for _ in 0..6 {
            self.app.update();
        }
        nearest
    }

    fn soles(&mut self, side: u32) -> f32 {
        let at = self.at();
        at.y - STANDING_M - self.line.along(side, at.xz())
    }

    fn measure(&mut self, at: Vec3) {
        // The nearest of the three sides.
        let polygon = plan::load().wall_polygon_xz;
        let far = |side: usize| {
            let [a, b] = [side, side + 1].map(|k| Vec2::from(polygon[k]));
            crate::city::segment_distance_squared(at.xz(), a, b)
        };
        let side = [1, 2, 3].into_iter().min_by(|&a, &b| far(a).total_cmp(&far(b))).unwrap();
        let soles = at.y - STANDING_M - self.line.along(side as u32, at.xz()) - DECK_M;
        self.heights = [self.heights[0].min(soles), self.heights[1].max(soles)];
    }
}

/// Up by the Stone Gate, through the seven towers to the Harne Gate, and down by the sleeper's stair, all on foot.
fn from_gate_to_gate(city: City) {
    let view = (city == City::Terraces).then(View::terraces);
    let [first, last] = climbs(view.as_ref())[..] else { panic!("two stairs") };
    let mut walker = Walker::new(city);
    walker.app.insert_resource(clock(2, Office::HighWick));
    for _ in 0..40 {
        walker.app.update();
    }
    let [up, _] = first.ways();
    let foot = first.way[0] - up * 2.0;
    walker.put(Vec3::new(foot.x, first.low + STANDING_M + 0.05, foot.y), first.way[0]);
    for (k, place) in first.way.into_iter().enumerate() {
        let near = walker.go(if k == 3 { place + up * 0.57 } else { place }, false);
        let at = walker.at();
        println!("{city:?}: step {k}, {near:.2} from it, soles {:.2} over the foot", at.y - STANDING_M - first.low);
        assert!(near < 0.5, "{city:?}: stopped on the stair at {at}, {near} from {k}");
    }
    let soles = walker.soles(1);
    assert!((soles - DECK_M).abs() < 0.05, "{city:?}: {soles}");

    let polygon = plan::load().wall_polygon_xz;
    let corner = |k: usize| Vec2::from(polygon[k]);
    let beside = |k: usize, u: f32, v: f32| {
        let way = (corner(k + 1) - corner(k)).normalize();
        corner(k) + way * u + way.perp() * v
    };
    let on = |k: usize, u: f32| beside(k, u, 0.0);
    walker.heights = [f32::MAX, f32::MIN];
    walker.go(on(1, 70.0), false);
    // They run from tower to tower, walk round the corner in two of them, and keep to the side of the hoardings under the roof.
    let way = [(corner(2), true), (on(2, 4.5), false), (on(2, 11.0), false), (beside(2, 15.0, -0.7), false)];
    let under_the_roof = [(beside(2, 81.0, -0.7), true), (on(2, 86.0), false), (corner(3), false)];
    let on_to_the_gate = [(on(3, 4.5), false), (on(3, 12.0), false), (on(3, 190.0), true)];
    for (to, running) in way.into_iter().chain(under_the_roof).chain(on_to_the_gate) {
        let near = walker.go(to, running);
        println!("{city:?}: {near:.2} from {to}, heights {:?}", walker.heights);
        assert!(near < 1.0, "{city:?}: stopped at {}, {near} from {to}", walker.at());
    }
    // It never fell, and no step threw it up. In the room at the corner the line of the wall has a bend, and the floor none.
    let [low, high] = walker.heights;
    assert!(low > -0.14 && high < 0.20, "{city:?}: {low} {high}");

    let up = walker.at().y;
    let [back, out] = last.ways();
    let head = last.way[4] - (last.way[4] - last.way[3]).normalize() * 0.1;
    walker.put(Vec3::new(head.x, last.high + STANDING_M + 0.05, head.y), last.way[3]);
    // Firewood is piled up before the gate, and one goes round it.
    let foot = last.way[0] - back * 0.6;
    for place in [last.way[3] + back * 0.57, last.way[3], last.way[2], last.way[1], foot, foot + out * 2.0] {
        let near = walker.go(place, false);
        assert!(near < 0.6, "{city:?}: stopped going down at {}, {near} from {place}", walker.at());
    }
    let soles = walker.at().y - STANDING_M - last.low;
    println!("{city:?}: {up:.2} up there, {soles:.2} over the foot of the other stair");
    assert!(soles.abs() < 0.25, "{city:?}: {soles}");
}

#[test]
fn one_walks_from_gate_to_gate_in_the_level_city() {
    from_gate_to_gate(City::Level);
}

#[test]
fn one_walks_from_gate_to_gate_in_the_city_that_climbs() {
    from_gate_to_gate(City::Terraces);
}

/// Whoever leans on the rail or on the battlements all the way does not come down, and the leaf stops whoever comes at night.
fn nobody_falls(city: City) {
    let view = (city == City::Terraces).then(View::terraces);
    let stair = climbs(view.as_ref())[0];
    let mut walker = Walker::new(city);
    let [up, _] = stair.ways();
    let foot = stair.way[0] - up * 2.0;
    walker.put(Vec3::new(foot.x, stair.low + STANDING_M + 0.05, foot.y), stair.way[0]);
    for _ in 0..40 {
        walker.app.update();
    }
    let near = walker.go(stair.way[1], false);
    assert!(near > 5.0, "{city:?}: {near}");
    let lifted = walker.at().y - STANDING_M - stair.low;
    assert!(lifted < 0.25, "{city:?}: {lifted}");

    let polygon = plan::load().wall_polygon_xz;
    for side in [1, 2, 3] {
        let [a, b] = [side, side + 1].map(|k| Vec2::from(polygon[k]));
        let (way, long) = (b - a).normalize_and_length();
        let long = if side == 3 { 190.0 } else { long - 10.0 };
        for lean in [-1.0, 1.0] {
            walker.heights = [f32::MAX, f32::MIN];
            let mut u: f32 = if side == 1 { 32.0 } else { 10.0 };
            while u < long {
                let from = a + way * u;
                let y = walker.line.along(side as u32, from) + DECK_M + STANDING_M + 0.05;
                walker.put(Vec3::new(from.x, y, from.y), from + way + way.perp() * lean);
                walker.keys(&[KeyCode::KeyW]);
                for _ in 0..25 {
                    walker.app.update();
                    walker.app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
                    let at = walker.at();
                    walker.measure(at);
                }
                // Past where it came, or past what stopped it there.
                let at = (walker.at().xz() - a).dot(way);
                u = (u + 9.0).max(at - 1.0);
                assert!(walker.heights[0] > -0.15, "{city:?}: side {side}, {lean}: fell at {}", walker.at());
            }
            println!("{city:?}: side {side}, {lean}: {:?}", walker.heights);
        }
    }
}

#[test]
fn nobody_falls_from_the_wall_in_the_level_city() {
    nobody_falls(City::Level);
}

#[test]
fn nobody_falls_from_the_wall_in_the_city_that_climbs() {
    nobody_falls(City::Terraces);
}

/// The leaf is as long and as high as its form, and shut it fills the way between the posts.
#[test]
fn the_leaf_is_as_its_form() {
    let [low, high] = crate::city::wall_walk::tests::leaf();
    assert!((high.x - LONG_M).abs() < 0.03 && low.x.abs() < 0.03, "{low} {high}");
    assert!((high.y - HIGH_M).abs() < 0.03 && low.y > 0.03, "{low} {high}");
    assert!(low.z.abs().max(high.z.abs()) < 0.08, "{low} {high}");
}

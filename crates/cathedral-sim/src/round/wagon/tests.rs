//! People who walk and one wagon, on an open square where nothing else is in the way.

use super::*;

const STEP: f64 = 0.05;

const WIDE: usize = 80;

/// So many metres each way with the middle at zero, and one bit for every metre.
fn paving(open: &[u8]) -> NavData {
    let doc = format!(
        r#"{{"schema_version": 1,
             "grid": {{"x0": -40.0, "z0": -40.0, "cell_m": 1.0, "w": {WIDE}, "h": {WIDE},
                       "agent_radius_m": 0.35, "bitset_file": "x.bin",
                       "bitset_bits": {}, "bitset_sha256": ""}},
             "nodes": [[0.5, 0.5]], "edges": [], "places": [], "sites": [], "doors": [],
             "reference": {{"forecourt": 0}}}}"#,
        WIDE * WIDE
    );
    NavData::from_parts(&doc, open).expect("the paving is valid")
}

fn square() -> NavData {
    paving(&[0xff; WIDE * WIDE / 8])
}

fn at(x: f64, z: f64) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

/// A step along `path` at the pace that everybody has.
fn walk(from: &mut Vec3, path: &mut Vec<Vec3>) {
    let pace = WALK_SPEED_MPS * STEP;
    match path.first() {
        Some(&next) if from.distance(next) <= pace => {
            *from = next;
            path.remove(0);
        }
        Some(&next) => *from += (next - *from).normalize() * pace,
        None => {}
    }
}

/// What somebody met on their way.
#[derive(Debug, Default)]
struct Told {
    /// Steps in the horse or the wagon, and steps that they waited.
    hit: usize,
    waited: usize,
    walked: f64,
    /// After how many seconds they were there.
    there: Option<f64>,
}

/// The wagon, and the merchant who leads it along his path.
struct Led {
    wagon: Wagon,
    merchant: Vec3,
    path: Vec<Vec3>,
}

impl Led {
    /// He has come to `to` from the south, twenty metres straight on, and goes on by `path`.
    fn at(to: Vec3, path: Vec<Vec3>) -> Self {
        let mut led = Self {
            wagon: Wagon::new(to + Vec3::Z * 20.0, 0.0),
            merchant: to + Vec3::Z * 20.0,
            path: vec![to],
        };
        while !led.path.is_empty() {
            led.step();
        }
        led.path = path;
        led
    }

    /// The same, and he has stood there for a while.
    fn standing(to: Vec3) -> Self {
        let mut led = Self::at(to, Vec::new());
        for _ in 0..40 {
            led.step();
        }
        led
    }

    fn step(&mut self) {
        walk(&mut self.merchant, &mut self.path);
        self.wagon.follow(self.merchant, 0.0, STEP);
    }

    /// Somebody walks from `from` along `path`, from now on and for a minute at most.
    fn meets(&mut self, nav: &NavData, mut from: Vec3, mut path: Vec<Vec3>) -> Told {
        let mut told = Told::default();
        for step in 1..=1200 {
            let before = from;
            let wagon = self.wagon.in_the_street(&self.path);
            if wagon.holds_up(nav, from, &mut path) {
                told.waited += 1;
            } else {
                walk(&mut from, &mut path);
            }
            assert!(path.len() < 12, "the way grows: {path:?}");
            told.walked += before.distance(from);
            self.step();
            let body = self.wagon.outline(0.25);
            told.hit += usize::from(crosses(&body, from, from));
            if path.is_empty() {
                told.there = Some(f64::from(step) * STEP);
                break;
            }
        }
        told
    }
}

#[test]
fn the_outline_lies_about_the_horse_and_the_wagon() {
    let wagon = Led::standing(at(0.0, 0.0)).wagon;
    let outline = wagon.outline(0.0);
    let is_in = |x, z| crosses(&outline, at(x, z), at(x, z));
    // Before the horse, in it, beside it, in the wagon, beside it and behind it.
    assert!(!is_in(0.0, 0.9) && is_in(0.0, 1.0) && is_in(0.3, 2.0) && !is_in(0.9, 1.5));
    assert!(is_in(1.1, 5.5) && is_in(-1.1, 7.0) && !is_in(1.3, 5.5) && !is_in(0.0, 7.2));
    // A walk through it, one that ends in it and one past it.
    assert!(crosses(&outline, at(-5.0, 5.0), at(5.0, 5.0)));
    assert!(crosses(&outline, at(-5.0, 5.0), at(0.0, 5.0)));
    assert!(!crosses(&outline, at(-5.0, 8.0), at(5.0, 8.0)));
    assert!(!crosses(&outline, at(2.0, 0.0), at(2.0, 9.0)));

    // It goes round a corner where the merchant did.
    let mut led = Led::at(at(0.0, 0.0), vec![at(20.0, 0.0)]);
    while !led.path.is_empty() {
        led.step();
    }
    let round = led.wagon.outline(0.0);
    assert!(crosses(&round, at(14.5, 0.0), at(14.5, 0.0)));
    assert!(!crosses(&round, at(0.0, 5.0), at(0.0, 5.0)));
    assert!(led.wagon.walk.len() < 40, "{}", led.wagon.walk.len());
}

/// From every side to the side across, straight or by a point that lies in the wagon.
#[test]
fn whoever_walks_goes_round_a_wagon_that_stands() {
    let nav = square();
    let middle = at(0.0, 4.5);
    let (mut met, mut longest) = (0, 0.0_f64);
    for turn in 0..48 {
        let (sin, cos) = (f64::from(turn) * std::f64::consts::TAU / 48.0).sin_cos();
        let off = at(cos * 9.0, sin * 9.0) - at(0.0, 0.0);
        let (from, to) = (middle + off, middle - off);
        for path in [vec![to], vec![middle, to]] {
            let mut led = Led::standing(at(0.0, 0.0));
            assert!(crosses(&led.wagon.outline(0.25), from, to));
            let told = led.meets(&nav, from, path);
            assert_eq!((told.hit, told.waited), (0, 0), "{from:?}: {told:?}");
            assert!(told.there.is_some(), "{from:?}: {told:?}");
            longest = longest.max(told.walked - 18.0);
            met += 1;
        }
    }
    println!("WAGON_ROUND met={met} longest={longest:.2}");
    assert!((0.05..2.5).contains(&longest), "{longest}");

    // To a place close beside it they go round it too.
    let told = Led::standing(at(0.0, 0.0)).meets(&nav, at(-9.0, 5.5), vec![at(1.65, 5.5)]);
    assert!(told.hit == 0 && told.there.is_some(), "{told:?}");

    // Whoever goes to the wagon itself gets there, and whoever is in it gets out.
    let mut led = Led::standing(at(0.0, 0.0));
    let told = led.meets(&nav, at(9.0, 4.5), vec![middle]);
    assert!(told.there.is_some_and(|seconds| seconds < 5.0), "{told:?}");
    let told = led.meets(&nav, middle, vec![at(9.0, 4.5)]);
    assert!(told.there.is_some_and(|seconds| seconds < 5.0), "{told:?}");
}

/// They come to its way at every moment, from before it is near until it is gone.
#[test]
fn whoever_crosses_lets_a_wagon_that_drives_go_by() {
    let nav = square();
    let (mut waited, mut through, mut longest) = (0, 0, 0.0_f64);
    for later in 0..40 {
        for side in [-1.0, 1.0] {
            let mut led = Led::at(at(0.0, 15.0), vec![at(0.0, -35.0)]);
            for _ in 0..later * 8 {
                led.step();
            }
            let (from, to) = (at(8.0 * side, 0.0), at(-8.0 * side, 1.0));
            // Without the rule somebody is hit.
            let mut alone = Led::at(at(0.0, 15.0), vec![at(0.0, -35.0)]);
            for _ in 0..later * 8 {
                alone.step();
            }
            let (mut blind, mut path) = (from, vec![to]);
            let hits = (0..200).filter(|_| {
                walk(&mut blind, &mut path);
                alone.step();
                crosses(&alone.wagon.outline(0.25), blind, blind)
            });
            through += usize::from(hits.count() > 0);

            let told = led.meets(&nav, from, vec![to]);
            assert_eq!(told.hit, 0, "after {later}, from {from:?}: {told:?}");
            let seconds = told.there.expect("they get there");
            longest = longest.max(seconds - from.distance(to) / WALK_SPEED_MPS);
            waited += usize::from(told.waited > 0);
        }
    }
    println!("WAGON_CROSSED waited={waited} through={through} longest={longest:.1} s");
    assert!(
        through >= 10 && waited >= through && waited < 80,
        "{waited} {through}"
    );
    assert!((3.0..9.0).contains(&longest), "{longest}");
}

/// The wagon cuts the bends of the merchant's walk. Whoever waits within one steps back.
#[test]
fn nobody_who_waits_in_a_bend_is_driven_over() {
    let nav = square();
    // North, round half a circle of three and a half metres, and south again.
    let mut turn = vec![at(3.5, 0.0)];
    turn.extend((1..6).map(|part| {
        let (sin, cos) = (f64::from(part) * std::f64::consts::PI / 6.0).sin_cos();
        at(cos * 3.5, sin * -3.5)
    }));
    turn.extend([at(-3.5, 0.0), at(-3.5, 30.0)]);
    let (mut met, mut waited) = (0, 0);
    for side in 0..24 {
        let (sin, cos) = (f64::from(side) * std::f64::consts::TAU / 24.0).sin_cos();
        for later in 0..8 {
            let mut led = Led::at(at(3.5, 15.0), turn.clone());
            for _ in 0..later * 20 {
                led.step();
            }
            let from = at(cos * 9.0, sin * 9.0);
            if crosses(&led.wagon.outline(0.4), from, from) {
                continue;
            }
            let told = led.meets(&nav, from, vec![at(-cos * 9.0, -sin * 9.0)]);
            assert_eq!(told.hit, 0, "{side} {later}: {told:?}");
            assert!(told.there.is_some(), "{side} {later}: {told:?}");
            met += 1;
            waited += usize::from(told.waited > 0);
        }
    }
    println!("WAGON_BEND met={met} waited={waited}");
    assert!(met > 150 && waited > 50, "{met} {waited}");
}

/// In its way there are people who walk before it and towards it, and some within it.
#[test]
fn whoever_walks_in_the_way_of_a_wagon_gets_out_of_it() {
    let nav = square();
    let drives = || Led::at(at(0.0, 15.0), vec![at(0.0, -35.0)]);
    // As fast as it, from a little before the merchant: they keep ahead of him.
    for ahead in [2.0, 3.0, 5.0, 8.0] {
        let told = drives().meets(&nav, at(0.2, 15.0 - ahead), vec![at(0.2, -30.0)]);
        assert_eq!((told.hit, told.waited), (0, 0), "{ahead}: {told:?}");
        assert!(told.there.is_some(), "{ahead}: {told:?}");
    }
    // Towards it, in the middle and to either side.
    for x in [-1.4, -0.7, 0.0, 0.7, 1.4] {
        let told = drives().meets(&nav, at(x, -10.0), vec![at(x, 30.0)]);
        assert_eq!(told.hit, 0, "{x}: {told:?}");
        assert!(told.there.is_some(), "{x}: {told:?}");
    }
    // Close before the merchant they step aside, and within the horse and the wagon they get
    // out in half a second. They all follow behind it then.
    for (x, behind, hits) in [
        (0.2, -1.0, 0),
        (-0.3, -0.5, 0),
        (0.8, 2.0, 3),
        (-0.8, 2.0, 3),
        (0.5, 5.5, 10),
        (-1.0, 6.5, 6),
    ] {
        let told = drives().meets(&nav, at(x, 15.0 + behind), vec![at(x, -20.0)]);
        assert!(told.hit <= hits, "{x} {behind}: {told:?}");
        assert!(
            told.waited > 0 && told.there.is_some(),
            "{x} {behind}: {told:?}"
        );
    }
}

/// Where there is no room beside it, nobody is shut in or held up for good.
#[test]
fn in_a_narrow_street_they_walk_on_as_before() {
    // A lane that is a metre broad, from end to end.
    let mut open = [0_u8; WIDE * WIDE / 8];
    for row in 0..WIDE {
        let cell = row * WIDE + WIDE / 2;
        open[cell / 8] |= 0x80 >> (cell % 8);
    }
    let nav = paving(&open);
    let mut led = Led::standing(at(0.5, 0.0));
    let told = led.meets(&nav, at(0.5, -8.0), vec![at(0.5, 20.0)]);
    assert!(told.there.is_some_and(|seconds| seconds < 15.0), "{told:?}");
}

#[test]
fn a_wagon_is_the_same_when_it_is_read_back() {
    let mut led = Led::at(at(0.0, 0.0), vec![at(20.0, 3.0)]);
    for _ in 0..50 {
        led.step();
    }
    let saved = serde_json::to_string(&led.wagon).unwrap();
    assert_eq!(serde_json::from_str::<Wagon>(&saved).unwrap(), led.wagon);
    // A save knows of the player only while they are in its way.
    assert!(!saved.contains("held"), "{saved}");
    led.wagon.wait_for(Some(led.merchant + Vec3::X), STEP);
    let saved = serde_json::to_string(&led.wagon).unwrap();
    assert!(led.wagon.waits() && saved.contains("held"), "{saved}");
    assert_eq!(serde_json::from_str::<Wagon>(&saved).unwrap(), led.wagon);
    led.wagon.wait_for(None, STEP);
    assert!(!led.wagon.waits());
    // A leap is not a walk: the wagon is straight behind him again.
    led.wagon.follow(at(-20.0, -20.0), 0.0, STEP);
    assert_eq!(led.wagon, Wagon::new(at(-20.0, -20.0), 0.0));
}

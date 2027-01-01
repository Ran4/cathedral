use super::{
    super::tests::{base_world, clock_on, person, player, test_weather, warm},
    *,
};
use crate::{
    Control,
    lore::Significance,
    nav::off_plane,
    weather::WeatherKind,
};

const HER: &str = "p00a4";
const DT: f64 = 0.25;

/// Her and the player in one of the two cities.
struct Watch {
    nav: NavData,
    world: World,
    round: Round,
    clock: WorldClock,
    now: f64,
    /// Nothing wants her down in the city.
    fed: bool,
}

impl Watch {
    fn new(nav: NavData, from: Office) -> Self {
        let nav = nav.with_rooms(crate::rooms::ROOMS_JSON).expect("the stairs begin in the streets");
        let mut world = base_world();
        let start = Vec3::new(249.1859, WALK_Y, -69.871);
        world.add_character(person(HER, start, Some("militia_and_soldier"), Significance::Minor));
        let mut you = person("player", start + Vec3::new(3.0, 0.0, 0.0), None, Significance::Minor);
        you.sheet.control = Control::Player;
        world.add_character(you);
        let clock = clock_on(from, 1);
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        Self { nav, world, round, clock, now: 0.0, fed: true }
    }

    fn her() -> ActorId {
        ActorId::from_raw(HER)
    }

    fn at(&self) -> Vec3 {
        self.world.characters[&Self::her()].position_m()
    }

    fn time(&self) -> WorldTime {
        self.clock.at(self.now)
    }

    fn beat(&mut self, held: &BTreeSet<ActorId>) {
        self.now += DT;
        self.world.current_time = Some(self.clock.at(self.now));
        self.world.step_movement(DT, &self.nav, None);
        tick(&mut self.round, &mut self.world, &self.nav, &self.clock, self.now, &player(), held);
    }

    fn until(&mut self, hour: f64, mut see: impl FnMut(&Self)) {
        while self.time().fraction * 24.0 < hour {
            self.beat(&BTreeSet::new());
            see(self);
            if self.fed {
                self.world.characters.get_mut(&Self::her()).unwrap().state.needs = Default::default();
            }
        }
    }

    fn put(&mut self, who: &ActorId, at: Vec3) {
        let state = &mut self.world.characters.get_mut(who).unwrap().state;
        state.position_m = at;
        state.movement = None;
    }

    fn node(&self, id: &str) -> Vec3 {
        self.nav.rooms().nodes.iter().find(|node| node.id == id).unwrap_or_else(|| panic!("{id}")).at
    }
}

fn cities() -> [(&'static str, NavData); 2] {
    [("level", NavData::level()), ("terraced", NavData::terraced().unwrap())]
}

/// From the morning to the night: up by a stair, to both ends, and home.
#[test]
fn she_walks_the_wall_by_day_and_sleeps_at_home() {
    for (city, nav) in cities() {
        let mut watch = Watch::new(nav, Office::Kindling);
        let home = watch.round.people[&Watch::her()].home.unwrap();
        let ends = ENDS.map(|end| watch.node(end));
        let mut before = watch.at();
        let mut seen: Vec<(usize, f64)> = Vec::new();
        let (mut up, mut all) = (0, 0);
        watch.until(20.9, |watch| {
            let (at, hour) = (watch.at(), watch.time().fraction * 24.0);
            // No stride is longer than her legs, up the stairs too.
            assert!(at.distance(before) < 2.1 * DT + 0.3, "{city} {hour:.2}: {before:?} {at:?}");
            before = at;
            if off_plane(at) {
                assert!(wall_top::rooms(&watch.world).is_none() || watch.nav.on_layer(at).is_some());
            }
            all += usize::from(hour > 8.5);
            up += usize::from(hour > 8.5 && wall_top::is_up(watch.nav.rooms(), at));
            for (end, place) in ends.iter().enumerate() {
                if at.distance(*place) < THERE_M && seen.last().is_none_or(|(last, _)| *last != end) {
                    seen.push((end, hour));
                }
            }
        });
        println!("WALL_GUARD {city} ends={seen:.1?} up={:.2}", up as f64 / all as f64);
        assert!(seen.len() >= 4, "{city} {seen:?}");
        assert!(up * 10 > all * 7, "{city}: {up} of {all}");
        // The curfew calls her home.
        watch.until(23.5, |_| ());
        assert!(watch.at().distance(home) < HOME_ARRIVE_RADIUS_M, "{city} {:?}", watch.at());
    }
}

/// Hunger calls her down to her own table, and she eats there until she is full. She does not turn on the stair for the next bite.
#[test]
fn she_comes_down_for_a_meal_and_not_for_every_bite() {
    for (city, nav) in cities() {
        let mut watch = Watch::new(nav, Office::Kindling);
        watch.fed = false;
        let home = watch.round.people[&Watch::her()].home.unwrap();
        let (mut meals, mut away) = (Vec::new(), true);
        let (mut up, mut all) = (0, 0);
        watch.until(20.9, |watch| {
            let (at, hour) = (watch.at(), watch.time().fraction * 24.0);
            let eats = at.distance(home) <= HOME_ARRIVE_RADIUS_M;
            if hour > 8.5 {
                all += 1;
                up += usize::from(wall_top::is_up(watch.nav.rooms(), at));
                if eats && away {
                    meals.push(hour);
                }
            }
            away = !eats;
        });
        println!("WALL_GUARD {city} meals={meals:.1?} up={:.2}", up as f64 / all as f64);
        assert!((1..=2).contains(&meals.len()), "{city} {meals:?}");
        assert!(up * 2 > all, "{city}: {up} of {all}");
    }
}

/// When it rains she is under the roof in the corner, and goes on when it stops.
#[test]
fn she_waits_for_the_rain_to_stop_under_the_roof() {
    let mut watch = Watch::new(NavData::terraced().unwrap(), Office::Dayspring);
    watch.until(9.0, |_| ());
    watch.world.current_weather = Some(test_weather(WeatherKind::Rain, 0.6));
    watch.until(11.5, |_| ());
    assert!(watch.at().distance(watch.node(wall_top::ROOF)) < 1.0, "{:?}", watch.at());
    assert!(watch.world.is_sheltered(watch.at()) || watch.world.nav.is_none());
    watch.world.current_weather = None;
    watch.until(12.6, |_| ());
    assert!(watch.at().distance(watch.node(ENDS[1])) < 120.0, "{:?}", watch.at());
}

/// One can walk beside her and talk: she comes along either way, and stands when one does.
#[test]
fn she_goes_along_with_whoever_talks_with_her() {
    let mut watch = Watch::new(NavData::level(), Office::Dayspring);
    let her = Watch::her();
    let from = watch.node("wall_walk_1_152");
    watch.put(&her, from);
    watch.put(&player(), from + Vec3::new(1.0, 0.0, 1.0));
    let held = warm(&her);
    for _ in 0..80 {
        watch.beat(&held);
    }
    assert!(watch.at().distance(from) < 0.2, "she stands: {:?}", watch.at());
    // The way back to the Stone Gate and the way on are as good.
    let mut you = watch.nav.rooms().nodes.iter().position(|node| node.at == from).unwrap();
    for way in [-1_i64, 1, 1, -1] {
        for _ in 0..8 {
            you = (you as i64 + way) as usize;
            let at = watch.nav.rooms().nodes[you].at;
            watch.put(&player(), at);
            // A little slower than she walks.
            for _ in 0..10 {
                watch.beat(&held);
            }
            assert!(watch.at().distance(at) < 8.0, "{:?} {at:?}", watch.at());
        }
        for _ in 0..40 {
            watch.beat(&held);
        }
        let you = watch.world.characters[&player()].position_m();
        assert!(watch.at().distance(you) < BEHIND_M, "{:?} {you:?}", watch.at());
        assert!(!watch.world.characters[&her].is_walking());
    }
    // Down in the street nobody has her company, and when nobody talks she is on her way again.
    let street = Vec3::new(from.x - 12.0, WALK_Y, from.z);
    let stood = watch.at();
    watch.put(&player(), street);
    for _ in 0..40 {
        watch.beat(&held);
    }
    assert!(watch.at().distance(stood) < 0.2);
    for _ in 0..80 {
        watch.beat(&BTreeSet::new());
    }
    assert!(watch.at().distance(stood) > 5.0);
}

/// A word from the wall does not reach the street, and a shout does.
#[test]
fn nobody_in_the_street_hears_who_is_up_there() {
    let mut watch = Watch::new(NavData::level(), Office::Dayspring);
    let up = watch.node("wall_walk_1_152");
    watch.world.nav = Some(std::sync::Arc::new(NavData::level().with_rooms(crate::rooms::ROOMS_JSON).unwrap()));
    watch.put(&Watch::her(), up);
    for (off, hears, shout) in [(1.0, true, true), (-14.24, false, true), (-19.9, false, true), (-21.0, false, false)] {
        let at = Vec3::new(up.x, up.y + off, up.z);
        watch.put(&player(), at);
        let world = &watch.world;
        assert_eq!(world.hears_between(up, at), hears, "{off}");
        let near = world.characters_within(up, HEARING_RADIUS_M, Some(&Watch::her()));
        assert_eq!(!near.is_empty(), hears, "{off}");
        let near = world.characters_within_a_shout(up, HEARING_RADIUS_M, Some(&Watch::her()));
        assert_eq!(!near.is_empty(), shout, "{off}");
        let stage = crate::attention::on_stage(world, &player(), None, &crate::attention::StageConfig::default());
        assert_eq!(stage.contains(&Watch::her()), hears, "{off}");
    }
}

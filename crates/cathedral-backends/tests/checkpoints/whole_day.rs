//! A Highmarket from the opening of the gates until they have been shut for half an hour, with the
//! real cast and the weather of the shipped game, which brings a drizzle, two downpours and a
//! thunderstorm. What is asked of it holds wherever the walls and the stairs are, so every new
//! street and every new wall is walked against here.
use super::*;
use cathedral_sim::{RoundPhase, THIRST_PARCHED, round::PartyPhase};

/// Whoever is bound for somewhere and has not come further for so long is stuck.
const STUCK_S: f64 = 20.0;

/// What went wrong, each with its first place, and how the day was.
#[derive(Default)]
struct Day {
    faults: BTreeMap<String, String>,
    still: BTreeMap<ActorId, (Vec3, f64)>,
    parched: BTreeMap<ActorId, f64>,
    wet: BTreeMap<ActorId, f64>,
    longest_wet: f64,
    under: BTreeSet<ActorId>,
    queued: [usize; 2],
    at_post: BTreeMap<Office, [usize; 2]>,
    carts: BTreeMap<String, f64>,
    wagon_points: usize,
}

/// Whether this is on one of the ways of a house. Where one leads up to a door, the open ground ends half a metre
/// before the wall, and the way is not yet so high that it counts as off the plane.
fn on_a_way_within(nav: &NavData, at: Vec3) -> bool {
    let rooms = nav.rooms();
    rooms.edges.iter().any(|&(a, b)| {
        let (a, b) = (rooms.nodes[a].at, rooms.nodes[b].at);
        let way = b - a;
        let along = (at - a).dot(way) / way.length_squared().max(1e-9);
        at.distance(a + way * along.clamp(0.0, 1.0)) < 0.05
    })
}

impl Day {
    fn fault(&mut self, what: String, at: impl std::fmt::Debug) {
        self.faults.entry(what).or_insert_with(|| format!("{at:?}"));
    }

    /// Nobody goes through a wall or off the open ground, and nobody is stuck.
    fn walks(&mut self, city: &City, nav: &NavData, before: &BTreeMap<String, Vec3>) {
        let (world, round) = (city.engine.world(), city.engine.round());
        for (id, who) in &world.characters {
            if !who.control().is_llm() || !world.is_present(id) {
                continue;
            }
            let at = who.position_m();
            let moved = before.get(id.as_str()).filter(|from| **from != at);
            if let Some(&from) = moved
                && !off_plane(from)
                && !off_plane(at)
            {
                if nav.wall_between(from, at) {
                    self.fault(format!("{id} goes through a wall"), (from, at));
                }
                if !nav.is_walkable(at.x, at.z) && !on_a_way_within(nav, at) {
                    self.fault(format!("{id} is off the open ground"), at);
                }
            }
            let bound = round.errand_debug(id).is_some_and(|errand| {
                use RoundPhase::{Approaching, Returning, Travelling};
                matches!(errand.phase, Travelling | Approaching | Returning)
            });
            let still = self.still.entry(id.clone()).or_insert((at, city.now));
            if !bound || still.0.distance(at) > 0.3 {
                *still = (at, city.now);
            } else if city.now - still.1 > STUCK_S {
                self.fault(format!("{id} is stuck"), at);
            }
            if who.needs().thirst < THIRST_PARCHED {
                *self.parched.entry(id.clone()).or_default() += city.step_seconds;
            }

            // Who has chosen a roof comes under it.
            let roof = round.weather_shelter(world, id);
            let dry = roof.is_some() && world.shelter_at(at).is_some_and(|s| roof == Some(&s.id));
            if roof.is_none() || dry {
                self.wet.remove(id);
                if dry {
                    self.under.insert(id.clone());
                }
            } else {
                let wet = self.wet.entry(id.clone()).or_default();
                *wet += city.step_seconds;
                self.longest_wet = self.longest_wet.max(*wet);
            }
        }
    }

    /// Whoever waits at a stall or a well is on the same side of every wall as what they wait for.
    fn queues(&mut self, city: &City, nav: &NavData) {
        let (world, round) = (city.engine.world(), city.engine.round());
        let at = |id: &ActorId| world.characters[id].position_m();
        for stall in round.stalls() {
            let Some(seller) = stall.vendor.as_ref().filter(|id| world.is_present(id)) else {
                continue;
            };
            let seller = at(seller);
            if seller.distance(stall.pitch) > 6.0 {
                continue;
            }
            for buyer in stall
                .queue
                .iter()
                .map(at)
                .filter(|at| at.distance(stall.pitch) < 8.0)
            {
                self.queued[0] += 1;
                if nav.wall_between(buyer, seller) {
                    self.fault(format!("a wall in the line at {}", stall.name), buyer);
                }
            }
        }
        for well in round.sources() {
            for drawer in well
                .queue
                .iter()
                .map(at)
                .filter(|at| at.distance(well.draw_point) < 8.0)
            {
                self.queued[1] += 1;
                if nav.wall_between(drawer, well.draw_point) {
                    self.fault(format!("a wall in the line at {}", well.name), drawer);
                }
            }
        }
    }

    /// The wagons go where their merchants went, and that is through no wall.
    fn wagons(&mut self, city: &City, nav: &NavData, before: &BTreeMap<String, Vec3>) {
        let world = city.engine.world();
        for cart in city.engine.round().road_carts(world) {
            let at = world.characters[&cart.leader_id].position_m();
            let gone = before
                .get(cart.leader_id.as_str())
                .map_or(0.0, |from| from.distance(at));
            *self
                .carts
                .entry(cart.party_id.as_str().to_owned())
                .or_default() += gone;
            self.wagon_points += cart.walk.len();
            if cart
                .walk
                .windows(2)
                .any(|step| nav.wall_between(step[0], step[1]))
            {
                self.fault(
                    format!("the wagon of {} goes through a wall", cart.party_id),
                    at,
                );
            }
        }
    }

    /// Ten minutes before the bell people have been where they belong for a while.
    fn posts(&mut self, city: &City) {
        let (world, round) = (city.engine.world(), city.engine.round());
        let time = clock(city);
        for (id, who) in &world.characters {
            if !who.control().is_llm() || !world.is_present(id) {
                continue;
            }
            if let Some(lead) = round.leads_of(id, time).into_iter().next() {
                let count = self.at_post.entry(time.office).or_default();
                count[1] += 1;
                count[0] += usize::from(who.position_m().distance(lead.at) <= 30.0);
            }
        }
    }
}

// Slow: its #[test] is in `mod slow` at the end of the file above.
pub(super) fn a_highmarket_goes_by_without_a_fault() {
    let nav = &assets().nav;
    let mut setup = config_with_case(Office::Dayspring);
    setup.clock = WorldClock::new(3600., Office::Dayspring, 2, 0.05);
    setup.weather.seed = 7553;
    let mut city = City::build(setup, &assets().seed, FAR_CORNER);
    city.step_seconds = WALK_STEP;
    let mut day = Day::default();
    let mut before = BTreeMap::new();
    let mut dogs: BTreeMap<String, Vec3> = BTreeMap::new();
    let mut rain = 0.0;
    let mut bells = BTreeSet::new();
    let until = ringing(2, Office::Snuffing) + 0.5 / 24.0;
    for poll in 0_usize.. {
        let messages = city.step(Vec::new());
        let time = clock(&city);
        if time.game_days() >= until {
            break;
        }
        for message in messages {
            let EngineMessage::Dogs { dogs: pack } = message else {
                continue;
            };
            for dog in pack {
                let at = dog.position_m;
                if let Some(from) = dogs.insert(dog.id.to_string(), at)
                    && nav.wall_between(from, at)
                {
                    day.fault(format!("{} goes through a wall", dog.id), (from, at));
                }
            }
        }
        let world = city.engine.world();
        let wet = world
            .current_weather
            .is_some_and(|w| w.precipitation >= 0.22);
        rain += if wet { city.step_seconds } else { 0.0 };
        day.walks(&city, nav, &before);
        day.wagons(&city, nav, &before);
        if poll % 5 == 0 {
            day.queues(&city, nav);
        }
        let (bell, at) = time.next_bell();
        if (at - time.game_days()) * 1440.0 < 10.0 && bells.insert(bell) {
            day.posts(&city);
        }
        let all = world.characters.iter();
        before = all
            .map(|(id, who)| (id.to_string(), who.position_m()))
            .collect();
    }

    let thirst = day.parched.values().copied().fold(0.0, f64::max);
    println!(
        "DAY rain {rain:.0} s, {} dogs, lines {:?}",
        dogs.len(),
        day.queued
    );
    println!(
        "DAY parched {} people, the longest for {thirst:.0} s",
        day.parched.len()
    );
    println!(
        "DAY under a roof {}, the longest on the way {:.0} s",
        day.under.len(),
        day.longest_wet
    );
    println!("DAY at their posts {:?}", day.at_post);
    println!(
        "DAY wagons {:?}, {} points of their way",
        day.carts, day.wagon_points
    );
    for (what, at) in &day.faults {
        println!("DAY FAULT {what} {at}");
    }
    assert!(day.faults.is_empty(), "{:#?}", day.faults);

    // And it was a day to be tried by: it rained, people stood in line, and the wagon came.
    assert!(rain > 300.0, "{rain}");
    assert!(
        day.queued.iter().all(|&seen| seen > 200),
        "{:?}",
        day.queued
    );
    assert!(day.under.len() > 150 && day.longest_wet < 400.0);
    assert!(thirst < 600.0, "{thirst}");
    for (bell, [there, all]) in &day.at_post {
        assert!(
            there * 5 > all * 3,
            "{there} of {all} at their posts before {bell:?} ends"
        );
    }
    assert_eq!(day.at_post.len(), 4);
    let wagon = day.carts["brede_wool_gate"];
    assert!(wagon > 500.0 && day.wagon_points > 0, "{wagon}");
    let party = cathedral_sim::PartyId::from_raw("brede_wool_gate");
    let gone = city.engine.round().party_state(&party).unwrap();
    assert_eq!(gone.phase, PartyPhase::BeyondTheWalls);
}

on_level_ground![a_highmarket_goes_by_without_a_fault];

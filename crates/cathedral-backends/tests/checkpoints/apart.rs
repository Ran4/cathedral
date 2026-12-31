//! Nobody stands in anybody else, at any hour of the day (`features/implemented/ingen_star_i_nagon.md`).
use super::ox_room::cities;
use super::*;
use cathedral_sim::{
    Character, World,
    engine::DEFAULT_NIGHT_BRIGHTNESS,
    round::{Round, standing::LANTHORN_VISITORS},
};

/// Nearer than this two bodies stand in each other.
const APART_M: f64 = 0.6;
/// How often one looks, in seconds.
const LOOK_S: f64 = 2.0;
/// In a day two that belong to nobody's plan can still stop side by side, where one of them is
/// spoken to on the way.
const PAIR_SECONDS: f64 = 600.0;
const LONGEST_S: f64 = 60.0;

/// Whether somebody stands there for all to see. At home at night they are drawn within, and
/// whoever is in custody stands where the law puts them.
fn in_sight(world: &World, round: &Round, id: &ActorId, who: &Character) -> bool {
    world.is_present(id)
        && !who.is_walking()
        && !world.custody.holds(id)
        && round.home_rest(world, id).is_none()
}

/// The game draws the eight visitors at the corner of the Lanthorn on places of their own.
fn drawn_apart(id: &ActorId, who: &Character, lanthorn: Vec3) -> bool {
    LANTHORN_VISITORS.contains(&id.as_str()) && who.position_m().distance(lanthorn) < 6.0
}

/// Those who stand nearer to each other than they should, and where the first of them is.
fn pairs(city: &City, lanthorn: Vec3) -> Vec<([ActorId; 2], Vec3)> {
    let (world, round) = (city.engine.world(), city.engine.round());
    let all = world.characters.iter();
    let mut stand: Vec<_> = all
        .filter(|(id, who)| who.control().is_llm() && in_sight(world, round, id, who))
        .collect();
    let x = |who: &Character| who.position_m().x;
    stand.sort_by(|(_, a), (_, b)| x(a).total_cmp(&x(b)));
    let mut found = Vec::new();
    for (k, (id, who)) in stand.iter().enumerate() {
        let near = stand[k + 1..]
            .iter()
            .take_while(|(_, other)| x(other) - x(who) < APART_M);
        for (other, whom) in near {
            let apart = who.position_m().distance(whom.position_m());
            let drawn = drawn_apart(id, who, lanthorn) && drawn_apart(other, whom, lanthorn);
            if apart < APART_M && !drawn {
                let mut pair = [(*id).clone(), (*other).clone()];
                pair.sort();
                found.push((pair, who.position_m()));
            }
        }
    }
    found
}

/// For how long who stood in whom, for so many `hours` after they have come where they belong from
/// where the city sets them down at `start`.
fn stood_in_each_other(
    nav: &Arc<NavData>,
    crowded: bool,
    (start, settle): (Office, f64),
    hours: f64,
) -> BTreeMap<[ActorId; 2], f64> {
    let setup = EngineConfig {
        nav: Some(Arc::clone(nav)),
        clock: WorldClock::new(3_600.0, start, 1, DEFAULT_NIGHT_BRIGHTNESS),
        ..config(start)
    };
    let mut city = City::build(setup, &assets().seed, FAR_CORNER);
    if crowded {
        city.engine.stand_in_each_other();
    }
    city.step_seconds = WALK_STEP;
    let from = start.start_fraction() + settle / 24.0;
    let lanthorn = nav.node_point(nav.place("The Lanthorn").unwrap().node);
    let mut since: BTreeMap<[ActorId; 2], f64> = BTreeMap::new();
    let mut seen = BTreeMap::new();
    let mut last_look = 0.0;
    city.step_until(12_000, "the same hour again", none, |city, _| {
        let day = city.engine.world().current_time.unwrap().game_days() - 1.0;
        if day >= from && city.now - last_look >= LOOK_S {
            last_look = city.now;
            for (pair, at) in pairs(city, lanthorn) {
                seen.insert(pair.clone(), at);
                *since.entry(pair).or_default() += LOOK_S;
            }
        }
        day >= from + hours / 24.0
    });
    let mut worst: Vec<_> = since.iter().collect();
    worst.sort_by(|(_, a), (_, b)| b.total_cmp(a));
    let sum: f64 = since.values().sum();
    println!(
        "CITY_APART terraced={} crowded={crowded} hours={hours} pairs={} seconds={sum:.0}",
        nav.is_terraced(),
        since.len()
    );
    for (pair, seconds) in worst.into_iter().take(12) {
        let ([one, other], at) = (pair, seen[pair]);
        println!("  {one} {other} {seconds:.0} s, at {at:.1}");
    }
    since
}

pub(super) fn nobody_stands_in_anybody_all_day() {
    // Both cities are counted before either is judged.
    let mut counted = Vec::new();
    for nav in cities() {
        // From the bell of nine, when some are drawn for the taverns of the evening after.
        let since = stood_in_each_other(&nav, false, (Office::Lamplight, 3.0), 24.0);
        let sum: f64 = since.values().sum();
        let longest = since.values().copied().fold(0.0, f64::max);
        counted.push((nav.is_terraced(), sum, longest));
    }
    let good = |(_, sum, longest): &(bool, f64, f64)| *sum <= PAIR_SECONDS && *longest <= LONGEST_S;
    assert!(counted.iter().all(good), "{counted:?}");
}

/// Control: without the rule it takes one morning to break it many times over.
pub(super) fn without_the_rule_they_stand_in_each_other() {
    for nav in cities() {
        let since = stood_in_each_other(&nav, true, (Office::Dayspring, 1.0), 3.0);
        let sum: f64 = since.values().sum();
        assert!(sum > 4.0 * PAIR_SECONDS, "{sum}");
    }
}

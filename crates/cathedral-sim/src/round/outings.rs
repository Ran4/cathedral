//! Errands between the bells (`features/implemented/arenden_mellan_klockorna.md`).
//!
//! A round lets its people walk when a bell rings, and they stay at their posts until the next. By
//! ten in the forenoon nobody was on the way anywhere, and one could go from the Gradine to the
//! Bellstand without meeting a soul. So thirty of those who stood many together at one post go out
//! between the bells: with a message, with a load for the works, to mend something, or to have a
//! look at the building of the Lanthorn.
//!
//! Where somebody is bound goes by the clock, so nothing of it is saved, and the round keeps its
//! posts. Hunger, thirst, rain, the law and a talk all come before it.
use super::*;

/// What takes somebody out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    Message,
    Load,
    Mend,
    Look,
}

/// What somebody brings to the works, for the body that the game draws. None of it is an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Load {
    Plank,
    Sack,
    Yoke,
}

/// Where they stop, each a few steps from the middle of it.
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub at: Vec3,
    /// As one who goes there would say it.
    name: &'static str,
}

const fn stop(x: f64, z: f64, name: &'static str) -> Stop {
    Stop {
        at: Vec3::new(x, WALK_Y, z),
        name,
    }
}

const KILNS: Stop = stop(-63.375, 142.625, "Cinder Row");
const GRADINE: Stop = stop(27.125, 127.125, "The Gradine");
const MARKET: Stop = stop(-13.625, 225.125, "the Wickmarket, below the great stair");
const SIDE_STREET: Stop = stop(53.875, 132.875, "the street above the great stair");
const BEND: Stop = stop(80.625, 66.625, "the bend of Fabric Way");
const WORKS: Stop = stop(76.125, 55.125, "the north side of the Lanthorn");
const CHAPTER: Stop = stop(80.625, -22.375, "the lane to the Chapter house");
const COSWALD: Stop = stop(197.125, 75.125, "Coswald's Yard");
const CORNER: Stop = stop(220.625, 56.125, "the corner below Coswald's Yard");
const CROOKNECK: Stop = stop(201.875, 25.625, "Crookneck Lane");
const ILVANE: Stop = stop(156.875, -17.125, "the lane to the Ilvane anchorhold");
const ANCHORHOLD: Stop = stop(146.375, -64.125, "the Ilvane anchorhold");
const APSE: Stop = stop(126.375, -118.125, "the houses behind the Lanthorn");
const BELL_WAY: Stop = stop(93.125, -136.625, "Bell Way");
const BELLSTAND: Stop = stop(36.875, -139.625, "The Bellstand");

/// Tilman Rue of the Custody goes to market on the afternoon of a Highmarket, and the puppets
/// duck when the grey coat comes past their booth by the West Approach. In the city on level
/// ground the way from home leads past it. In the one that climbs it comes down the great stair
/// and ends short of the booth, so there Rue first walks the Approach to its end, and then back
/// to the market.
const RUE: &str = "ar5tl";
const APPROACH: Stop = stop(-17.625, 289.125, "the end of the West Approach");
/// By the clock: when Rue goes back. From home it takes until five to come there.
const APPROACH_UNTIL: f64 = 17.5;

/// Whether `who` is bound for the end of the Approach on that day, and from there.
fn walks_the_approach(who: &ActorId, terraced: bool) -> bool {
    terraced && who.as_str() == RUE
}

/// The tower that is building, over the works.
const TOWER: [f64; 2] = [36.0, 66.0];

struct Way {
    errand: Errand,
    /// Those who go it, one after the other, each with the post that their round has them at.
    who: &'static [(&'static str, &'static str)],
    /// Round and round: where to, and for how many minutes of the clock, the walk there included.
    climbing: &'static [(Stop, f64)],
    /// In the city on level ground some of these lanes have no way through.
    level: &'static [(Stop, f64)],
}

const YARD: &str = "Coswald's Yard";
const BELL: &str = "The Bellstand";
const PRESS: &str = "Chapter house and Grey Press";
const ROW: &str = "Cinder Row";

static WAYS: [Way; 9] = [
    Way {
        errand: Errand::Message,
        who: &[
            ("p0045", PRESS),
            ("p0046", PRESS),
            ("p0047", PRESS),
            ("p004f", PRESS),
        ],
        // Nobody else goes all the way down the great stair.
        climbing: &[
            (BEND, 30.0),
            (GRADINE, 30.0),
            (MARKET, 34.0),
            (GRADINE, 34.0),
            (BEND, 30.0),
            (CHAPTER, 29.0),
        ],
        level: &[(BEND, 33.0), (GRADINE, 48.0), (BEND, 48.0), (CHAPTER, 33.0)],
    },
    Way {
        errand: Errand::Message,
        who: &[
            ("p004n", BELL),
            ("p004o", BELL),
            ("p004p", BELL),
            ("hansl", BELL),
        ],
        climbing: &[
            (BELL_WAY, 27.0),
            (APSE, 10.0),
            (ANCHORHOLD, 26.0),
            (ILVANE, 15.0),
            (CROOKNECK, 18.0),
            (CORNER, 12.0),
            (COSWALD, 14.0),
            (CORNER, 10.0),
            (CROOKNECK, 12.0),
            (ILVANE, 18.0),
            (ANCHORHOLD, 15.0),
            (APSE, 25.0),
            (BELL_WAY, 10.0),
            (BELLSTAND, 30.0),
        ],
        level: &[
            (BELL_WAY, 27.0),
            (APSE, 14.0),
            (BELL_WAY, 12.0),
            (BELLSTAND, 30.0),
        ],
    },
    Way {
        errand: Errand::Message,
        who: &[("bm3ot", YARD)],
        climbing: &[
            (CORNER, 10.0),
            (CROOKNECK, 12.0),
            (ILVANE, 18.0),
            (ANCHORHOLD, 15.0),
            (APSE, 25.0),
            (BELL_WAY, 10.0),
            (BELLSTAND, 30.0),
            (BELL_WAY, 26.0),
            (APSE, 10.0),
            (ANCHORHOLD, 25.0),
            (ILVANE, 14.0),
            (CROOKNECK, 18.0),
            (CORNER, 12.0),
            (COSWALD, 14.0),
        ],
        level: &[
            (BEND, 62.0),
            (SIDE_STREET, 43.0),
            (BEND, 42.0),
            (COSWALD, 62.0),
        ],
    },
    Way {
        errand: Errand::Mend,
        who: &[
            ("p007k", YARD),
            ("p007j", YARD),
            ("p007h", YARD),
            ("p002e", YARD),
            ("p007i", YARD),
        ],
        climbing: &[
            (CORNER, 11.0),
            (CROOKNECK, 12.0),
            (ILVANE, 19.0),
            (ANCHORHOLD, 20.0),
            (APSE, 32.0),
            (ANCHORHOLD, 26.0),
            (ILVANE, 15.0),
            (CROOKNECK, 18.0),
            (CORNER, 12.0),
            (COSWALD, 18.0),
        ],
        level: &[
            (CORNER, 20.0),
            (COSWALD, 16.0),
            (BEND, 64.0),
            (COSWALD, 64.0),
        ],
    },
    // For the works. They bring it from the yard, and go back with empty hands.
    Way {
        errand: Errand::Load,
        who: &[
            ("p0002", YARD),
            ("b1sbb", YARD),
            ("p000d", YARD),
            ("p000i", YARD),
            ("p000f", YARD),
            ("p007g", YARD),
            ("b3glc", YARD),
        ],
        climbing: &[(WORKS, 40.0), (COSWALD, 42.0)],
        level: &[(WORKS, 80.0), (COSWALD, 82.0)],
    },
    Way {
        errand: Errand::Look,
        who: &[("p007a", ROW), ("p007b", ROW)],
        climbing: &[
            (GRADINE, 60.0),
            (SIDE_STREET, 30.0),
            (GRADINE, 26.0),
            (KILNS, 55.0),
        ],
        // It is too far to go: they stay at their post.
        level: &[],
    },
    Way {
        errand: Errand::Look,
        who: &[("p0041", "The Gradine"), ("p003u", "The Gradine")],
        climbing: &[
            (SIDE_STREET, 45.0),
            (BEND, 45.0),
            (SIDE_STREET, 40.0),
            (GRADINE, 30.0),
        ],
        level: &[
            (SIDE_STREET, 45.0),
            (BEND, 65.0),
            (SIDE_STREET, 60.0),
            (GRADINE, 30.0),
        ],
    },
    Way {
        errand: Errand::Look,
        who: &[("p002f", YARD), ("p002d", YARD), ("p002y", YARD)],
        climbing: &[
            (CORNER, 35.0),
            (CROOKNECK, 35.0),
            (CORNER, 30.0),
            (COSWALD, 30.0),
        ],
        level: &[
            (CORNER, 40.0),
            (COSWALD, 30.0),
            (BEND, 80.0),
            (COSWALD, 70.0),
        ],
    },
    Way {
        errand: Errand::Look,
        who: &[("a4anh", BELL), ("hrosl", BELL)],
        climbing: &[
            (BELL_WAY, 45.0),
            (APSE, 30.0),
            (ANCHORHOLD, 50.0),
            (APSE, 45.0),
            (BELL_WAY, 30.0),
            (BELLSTAND, 45.0),
        ],
        level: &[
            (BELL_WAY, 45.0),
            (APSE, 30.0),
            (BELL_WAY, 30.0),
            (BELLSTAND, 45.0),
        ],
    },
];

/// What each of those with a load has, in the order of their list. Sibbe Stott sieves the lime, and
/// Gile Crake mends the bridges.
const LOADS: [Load; 7] = [
    Load::Yoke,
    Load::Sack,
    Load::Plank,
    Load::Yoke,
    Load::Plank,
    Load::Sack,
    Load::Plank,
];

/// By the clock: from when and until when they are out, and how long after the one before them in
/// the list somebody leaves. They have had time to eat in the morning, and most of them at noon.
const OUT: [[f64; 3]; 2] = [[8.5, 12.0, 0.25], [13.0, 15.0, 0.1]];
/// So long after the bell of noon somebody who had stayed at their post would still be near it.
const OFF_THE_POST: f64 = 12.25;
/// Everybody who is at a stop stands within this of the middle of it.
const AT_STOP_M: f64 = 6.0;

fn way_of(who: &str) -> Option<(usize, &'static str, &'static Way)> {
    WAYS.iter().find_map(|way| {
        let nth = way.who.iter().position(|(id, _)| *id == who)?;
        Some((nth, way.who[nth].1, way))
    })
}

impl Way {
    fn stops(&self, terraced: bool) -> &'static [(Stop, f64)] {
        if terraced { self.climbing } else { self.level }
    }

    /// Where the `nth` of them is bound now.
    fn now(&self, nth: usize, terraced: bool, time: WorldTime) -> Option<Stop> {
        let hour = time.fraction * 24.0;
        let mut spans = OUT.into_iter();
        let [from, to, step] = spans.find(|[from, to, _]| (*from..*to).contains(&hour))?;
        let mut since = (hour - from - step * nth as f64) * 60.0;
        if since < 0.0 || time.weekday == Weekday::Bellday {
            return None;
        }
        let stops = self.stops(terraced);
        let (home, last) = *stops.last()?;
        let whole: f64 = stops.iter().map(|(_, minutes)| minutes).sum();
        // From home in the afternoon, whoever bears something has to fetch it first.
        if from > 12.0 && self.errand == Errand::Load {
            since += whole - last;
        }
        since %= whole;
        let left = (to - hour) * 60.0;
        stops.iter().find_map(|(stop, minutes)| {
            let here = since < *minutes;
            // Nobody sets out with a load that they would have to put down half way when the bell
            // rings. They stay in the yard.
            let late = self.errand == Errand::Load && minutes - since > left;
            since -= minutes;
            here.then_some(if late { home } else { *stop })
        })
    }
}

/// Whether `target` is a stop on the way of `who`. The door of somebody else can lie there.
pub(super) fn is_stop(who: &ActorId, target: Vec3) -> bool {
    way_of(who.as_str()).is_some_and(|(_, _, way)| {
        let mut stops = way.climbing.iter().chain(way.level);
        stops.any(|(stop, _)| stop.at == target)
    }) || who.as_str() == RUE && target == APPROACH.at
}

/// Everywhere that `who` goes between the bells in this city.
pub(super) fn stops_of(who: &ActorId, terraced: bool) -> impl Iterator<Item = Vec3> {
    let way = way_of(who.as_str()).map(|(_, _, way)| way.stops(terraced));
    let stops = way.into_iter().flatten().map(|(stop, _)| stop.at);
    stops.chain(walks_the_approach(who, terraced).then_some(APPROACH.at))
}

/// Where a walk of `who` that ends at `end` takes them, and what for, if they are out.
pub(crate) fn bound_for(world: &World, who: &ActorId, end: Vec3) -> Option<String> {
    if who.as_str() == RUE && APPROACH.at.distance(end) <= AT_STOP_M {
        return Some(format!("{}, to look over the Highmarket", APPROACH.name));
    }
    let (nth, _, way) = way_of(who.as_str())?;
    let terraced = world.nav.as_ref()?.is_terraced();
    way.now(nth, terraced, world.current_time?)?;
    let mut stops = way.stops(terraced).iter();
    let (stop, _) = stops.find(|(stop, _)| stop.at.distance(end) <= AT_STOP_M)?;
    let why = match way.errand {
        Errand::Message => "with a message",
        Errand::Load => "on work for the building of the Lanthorn",
        Errand::Mend => "to mend something there",
        Errand::Look => "to have a look at the building of the Lanthorn",
    };
    Some(format!("{}, {why}", stop.name))
}

/// Whether somebody is on the way home, or has come there and not left again.
fn goes_home(person: &Townsperson, home: Vec3) -> bool {
    person.motion_cause == motion::MotionCause::Domestic
        && person.travel_target == Some(home)
        && !person.travel_for_intent
}

/// Whether somebody who is called home at noon has yet to go out again. They eat their fill first,
/// and do not leave a dry house for the rain. Once they are out they turn back only when they are
/// hungry.
fn stays_home(
    person: &Townsperson,
    actor: &Character,
    home: Vec3,
    weather: Option<WeatherSample>,
) -> bool {
    let is_home = actor.position_m().distance(home) <= HOME_ARRIVE_RADIUS_M;
    let eats = is_home || goes_home(person, home);
    let enough = if eats { HUNGER_MAX } else { HUNGER_HUNGRY };
    let wet = weather_shelter_threshold(actor, actor.id(), weather).is_some();
    actor.needs().hunger < enough || is_home && wet
}

/// Somebody who is out.
#[derive(Clone, Copy, Debug)]
pub struct Out {
    pub errand: Errand,
    /// Whether they stand at a stop, and do not walk.
    pub at_stop: bool,
}

impl Round {
    fn way_now(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        time: WorldTime,
    ) -> Option<(&'static Way, Stop)> {
        let (nth, post, way) = way_of(id.as_str())?;
        let person = self.people.get(id)?;
        let leg = round_leg(person, time)?;
        // Whose day has been changed has something else to do.
        if leg.label != post && !(leg.is_home && time.office == Office::HighWick) {
            return None;
        }
        let actor = world.characters.get(id)?;
        if leg.is_home && stays_home(person, actor, leg.at, world.current_weather) {
            return None;
        }
        // A few keep their post at noon and still go home for their meals, all afternoon.
        if time.office == Office::HighWick && !leg.is_home && person.home.is_some() {
            return None;
        }
        let stop = way.now(nth, nav.is_terraced(), time)?;
        // Whoever was kept on the way to the works goes on there all the same.
        let late = way.errand == Errand::Load
            && person.travel_target == Some(WORKS.at)
            && !person.travel_for_intent
            && actor.position_m().distance(WORKS.at) > AT_STOP_M;
        Some((way, if late { WORKS } else { stop }))
    }

    /// The stop that `id` is bound for or at between the bells.
    pub(super) fn outing(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        time: WorldTime,
    ) -> Option<Vec3> {
        if walks_the_approach(id, nav.is_terraced()) {
            let leg = round_leg(self.people.get(id)?, time)?;
            let market = leg.label == "The Wickmarket" && time.weekday == Weekday::Highmarket;
            let goes = market && time.fraction * 24.0 < APPROACH_UNTIL;
            return goes.then_some(APPROACH.at);
        }
        self.way_now(world, nav, id, time).map(|(_, stop)| stop.at)
    }

    /// Where `id` looks for a stall from. What is baked is for those who come by from their posts
    /// and from home, so whoever is out finds the stalls near there, and no others.
    pub(super) fn food_from(
        &self,
        nav: &NavData,
        id: &ActorId,
        position: Vec3,
        time: WorldTime,
    ) -> Vec3 {
        let market = self.market_of(nav, id, position, time);
        market.unwrap_or_else(|| self.looks_from(id, position))
    }

    /// Where `id` would be if they had not gone out.
    fn market_of(
        &self,
        nav: &NavData,
        id: &ActorId,
        position: Vec3,
        time: WorldTime,
    ) -> Option<Vec3> {
        let hour = time.fraction * 24.0;
        let (_, post, way) = way_of(id.as_str())?;
        let person = self.people.get(id)?;
        let [[from, ..], [again, until, _]] = OUT;
        if time.weekday == Weekday::Bellday || !(from..until).contains(&hour) {
            return None;
        }
        let leg = if hour < OFF_THE_POST {
            active_leg(&person.legs, Office::Dayspring, time.weekday)?
        } else {
            round_leg(person, time)?
        };
        if leg.label == post && (hour < OFF_THE_POST || person.home.is_none()) {
            // Farther off than their way goes they have not been at the post.
            let stops = way.stops(nav.is_terraced()).iter();
            let far = stops.map(|(stop, _)| stop.at.distance(leg.at));
            let far = far.reduce(f64::max)? + AT_STOP_M;
            return (position.distance(leg.at) <= far).then_some(leg.at);
        }
        // On the way home they come past the stalls as ever.
        (leg.is_home && hour >= again && !goes_home(person, leg.at)).then_some(leg.at)
    }

    /// Everybody who is out now.
    pub fn out(&self, world: &World) -> Vec<(ActorId, Out)> {
        let (Some(time), Some(nav)) = (world.current_time, world.nav.as_deref()) else {
            return Vec::new();
        };
        let who = WAYS.iter().flat_map(|way| way.who);
        let out = |(who, _): &(&'static str, &'static str)| {
            let (id, _) = self.people.get_key_value(*who)?;
            let (way, stop) = self.way_now(world, nav, id, time)?;
            let at = world.characters.get(id)?.position_m();
            let near = at.distance(stop.at) <= AT_STOP_M;
            let out = Out {
                errand: way.errand,
                at_stop: near && self.settled(world, id, at, stop.at),
            };
            Some((id.clone(), out))
        };
        who.filter_map(out).collect()
    }

    /// Who bears something now, and what. A talk or a meal on the way does not take it from them.
    pub fn loads(&self) -> &BTreeMap<ActorId, Load> {
        &self.loads
    }

    /// Whoever sets out from the yard for the works takes up a load, and bears it until they are
    /// there, or somebody leads them elsewhere, or the bell rings.
    pub(crate) fn bear_loads(&mut self, world: &World) {
        let mut loads = BTreeMap::new();
        if let (Some(time), Some(nav)) = (world.current_time, world.nav.as_deref()) {
            for way in WAYS.iter().filter(|way| way.errand == Errand::Load) {
                for ((who, post), load) in way.who.iter().zip(LOADS) {
                    if let Some(id) = self.bears(world, nav, who, post, time) {
                        loads.insert(id, load);
                    }
                }
            }
        }
        self.loads = loads;
    }

    /// `who`, if they bear something now.
    fn bears(
        &self,
        world: &World,
        nav: &NavData,
        who: &str,
        post: &str,
        time: WorldTime,
    ) -> Option<ActorId> {
        let (id, person) = self.people.get_key_value(who)?;
        let actor = world.characters.get(id)?;
        let (_, stop) = self.way_now(world, nav, id, time)?;
        let off = |place: Vec3| actor.position_m().distance(place);
        let led_away = actor.state.intent.is_some() || world.custody.holds(id);
        if stop.at != WORKS.at || off(WORKS.at) <= AT_STOP_M || led_away {
            return None;
        }
        let from_post = |leg: &RoundLeg| leg.label == post && off(leg.at) <= CENSUS_POST_RADIUS_M;
        let sets_out = person.phase == Phase::Travelling
            && person.travel_target == Some(WORKS.at)
            && !person.travel_for_intent
            && (off(COSWALD.at) <= AT_STOP_M || person.legs.iter().any(from_post));
        (sets_out || self.loads.contains_key(id)).then(|| id.clone())
    }

    /// Those who have come for it look at the tower that is building, but not whoever `talks` with
    /// the player.
    pub(crate) fn face_the_works(
        &self,
        world: &mut World,
        talks: Option<&ActorId>,
        dt: f64,
        moved: &mut BTreeSet<ActorId>,
    ) {
        for (id, out) in self.out(world) {
            if out.errand != Errand::Look || !out.at_stop || talks == Some(&id) {
                continue;
            }
            let at = world.characters[&id].position_m();
            let [x, z] = [TOWER[0] - at.x, TOWER[1] - at.z];
            seated::turn(world, &id, (-x).atan2(-z), dt, moved);
        }
    }
}

/// Everybody who goes out, with the post that they leave.
pub fn everybody() -> impl Iterator<Item = (&'static str, &'static str)> {
    WAYS.iter().flat_map(|way| way.who).copied()
}

/// For the tests: every way in one of the cities, with those who go it.
#[cfg(test)]
pub(super) fn ways(
    terraced: bool,
) -> impl Iterator<Item = (Vec<&'static str>, &'static [(Stop, f64)])> {
    let who = |way: &'static Way| way.who.iter().map(|(who, _)| *who).collect();
    WAYS.iter().map(move |way| (who(way), way.stops(terraced)))
}

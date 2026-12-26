//! Errands between the bells (`features/arenden_mellan_klockorna.md`).
//!
//! A round lets its people walk when a bell rings, and they stay at their posts until the next. By
//! ten in the forenoon nobody was on the way anywhere, and one could go from the Gradine to the
//! Bellstand without meeting a soul. So thirty of those who stood many together at one post go out
//! between the bells: with a message, with a load for the works, to mend something, or to have a
//! look at the building of the Lanthorn.
//!
//! Where somebody is bound goes by the clock alone, so nothing of it is saved, and the round keeps
//! its posts. Hunger, thirst, rain, the law and a talk all come before it.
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

const WICKMARKET: Stop = stop(-13.875, 272.125, "The Wickmarket");
const GRADINE: Stop = stop(27.125, 127.125, "The Gradine");
const SIDE_STREET: Stop = stop(53.875, 132.875, "the street above the great stair");
const BEND: Stop = stop(80.625, 66.625, "the bend of Fabric Way");
const WORKS: Stop = stop(76.125, 55.125, "the north side of the Lanthorn");
const COSWALD: Stop = stop(197.125, 75.125, "Coswald's Yard");
const CORNER: Stop = stop(220.625, 56.125, "the corner below Coswald's Yard");
const CROOKNECK: Stop = stop(201.875, 25.625, "Crookneck Lane");
const ILVANE: Stop = stop(156.875, -17.125, "the lane to the Ilvane anchorhold");
const ANCHORHOLD: Stop = stop(146.375, -64.125, "the Ilvane anchorhold");
const APSE: Stop = stop(126.375, -118.125, "the houses behind the Lanthorn");
const BELL_WAY: Stop = stop(93.125, -136.625, "Bell Way");
const BELLSTAND: Stop = stop(36.875, -139.625, "The Bellstand");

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
const WICK: &str = "The Wickmarket";

static WAYS: [Way; 9] = [
    Way {
        errand: Errand::Message,
        who: &[
            ("p0064", WICK),
            ("p005z", WICK),
            ("p005y", WICK),
            ("p005x", WICK),
        ],
        climbing: &[
            (SIDE_STREET, 43.0),
            (BEND, 22.0),
            (COSWALD, 30.0),
            (BEND, 27.0),
            (SIDE_STREET, 24.0),
            (WICKMARKET, 44.0),
        ],
        level: &[
            (SIDE_STREET, 90.0),
            (BEND, 42.0),
            (SIDE_STREET, 42.0),
            (WICKMARKET, 92.0),
        ],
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
            ("p002a", YARD),
            ("b3glc", YARD),
        ],
        climbing: &[(WORKS, 40.0), (COSWALD, 42.0)],
        level: &[(WORKS, 80.0), (COSWALD, 82.0)],
    },
    Way {
        errand: Errand::Look,
        who: &[("p005h", WICK), ("p0058", WICK)],
        climbing: &[
            (GRADINE, 60.0),
            (SIDE_STREET, 30.0),
            (GRADINE, 26.0),
            (WICKMARKET, 60.0),
        ],
        level: &[
            (GRADINE, 110.0),
            (SIDE_STREET, 30.0),
            (GRADINE, 26.0),
            (WICKMARKET, 100.0),
        ],
    },
    Way {
        errand: Errand::Look,
        who: &[("p0041", "The Gradine"), ("p006g", "The Draper's Reach")],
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

/// What each of those with a load has, in the order of their list. Sibbe Stott sieves the lime and
/// Gile Crake mends the bridges. Aldith Marle sees badly, and is better off without a plank.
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
/// the list somebody leaves. They have all had time to eat, in the morning and at noon.
const OUT: [[f64; 3]; 2] = [[8.5, 12.0, 0.25], [13.0, 15.0, 0.1]];
/// Whoever is out at noon looks for the same stalls as they did from their post.
const SAME_STALLS: std::ops::Range<f64> = 8.5..12.25;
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
        let [from, _, step] = spans.find(|[from, to, _]| (*from..*to).contains(&hour))?;
        let mut since = (hour - from - step * nth as f64) * 60.0;
        if since < 0.0 || time.weekday == Weekday::Bellday {
            return None;
        }
        let stops = self.stops(terraced);
        let whole: f64 = stops.iter().map(|(_, minutes)| minutes).sum();
        // From home in the afternoon, whoever bears something has to fetch it first.
        if from > 12.0 && self.errand == Errand::Load {
            since += whole - stops[stops.len() - 1].1;
        }
        since %= whole;
        stops.iter().find_map(|(stop, minutes)| {
            let here = since < *minutes;
            since -= minutes;
            here.then_some(*stop)
        })
    }
}

/// Whether a walk to `target` is to one of these stops.
pub(super) fn is_stop(target: Vec3) -> bool {
    let mut stops = WAYS
        .iter()
        .flat_map(|way| way.climbing.iter().chain(way.level));
    stops.any(|(stop, _)| stop.at == target)
}

/// Where a walk of `who` that ends at `end` takes them, and what for, if it is one of these.
pub(crate) fn bound_for(who: &ActorId, end: Vec3) -> Option<String> {
    let (_, _, way) = way_of(who.as_str())?;
    let mut stops = way.climbing.iter().chain(way.level);
    let (stop, _) = stops.find(|(stop, _)| stop.at.distance(end) <= AT_STOP_M)?;
    let why = match way.errand {
        Errand::Message => "with a message",
        Errand::Load => "on work for the building of the Lanthorn",
        Errand::Mend => "to mend something there",
        Errand::Look => "to have a look at the building of the Lanthorn",
    };
    Some(format!("{}, {why}", stop.name))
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
        nav: &NavData,
        id: &ActorId,
        time: WorldTime,
    ) -> Option<(&'static Way, Stop)> {
        let (nth, post, way) = way_of(id.as_str())?;
        let leg = round_leg(self.people.get(id)?, time)?;
        // Whose day has been changed has something else to do.
        if !leg.is_home && leg.label != post {
            return None;
        }
        let stop = way.now(nth, nav.is_terraced(), time)?;
        Some((way, stop))
    }

    /// The stop that `id` is bound for or at between the bells.
    pub(super) fn outing(&self, nav: &NavData, id: &ActorId, time: WorldTime) -> Option<Vec3> {
        self.way_now(nav, id, time).map(|(_, stop)| stop.at)
    }

    /// Where `id` looks for a stall from. Whoever is out finds those by the post, and no others: what
    /// is baked in the morning is for those who came by before.
    pub(super) fn food_from(&self, id: &ActorId, position: Vec3, time: WorldTime) -> Vec3 {
        let hour = time.fraction * 24.0;
        let out = SAME_STALLS.contains(&hour) && time.weekday != Weekday::Bellday;
        let post = way_of(id.as_str())
            .filter(|_| out)
            .and_then(|(_, post, _)| {
                let mut legs = self.people.get(id)?.legs.iter();
                legs.find(|leg| leg.label == post).map(|leg| leg.at)
            });
        post.unwrap_or_else(|| self.looks_from(id, position))
    }

    /// Everybody who is out now.
    pub fn out(&self, world: &World) -> Vec<(ActorId, Out)> {
        let (Some(time), Some(nav)) = (world.current_time, world.nav.as_deref()) else {
            return Vec::new();
        };
        let who = WAYS.iter().flat_map(|way| way.who);
        let out = |(who, _): &(&'static str, &'static str)| {
            let (id, _) = self.people.get_key_value(*who)?;
            let (way, stop) = self.way_now(nav, id, time)?;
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

    /// Whoever is bound for the works takes up a load when they walk off from the yard, and bears
    /// it until they are there.
    pub(crate) fn bear_loads(&mut self, world: &World) {
        let before = std::mem::take(&mut self.loads);
        let (Some(time), Some(nav)) = (world.current_time, world.nav.as_deref()) else {
            return;
        };
        for way in WAYS.iter().filter(|way| way.errand == Errand::Load) {
            for ((who, _), load) in way.who.iter().zip(LOADS) {
                let Some((id, person)) = self.people.get_key_value(*who) else {
                    continue;
                };
                let bound = self.way_now(nav, id, time).map(|(_, stop)| stop.at);
                let (Some(actor), Some(at)) = (world.characters.get(id), bound) else {
                    continue;
                };
                let near = |place: Vec3| actor.position_m().distance(place) <= AT_STOP_M;
                let post = |leg: &RoundLeg| !leg.is_home && near(leg.at);
                let sets_out = || {
                    actor.is_walking() && (near(COSWALD.at) || person.legs.iter().any(post))
                };
                if at == WORKS.at
                    && !near(at)
                    && !world.custody.holds(id)
                    && (before.contains_key(id) || sets_out())
                {
                    self.loads.insert(id.clone(), load);
                }
            }
        }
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

    /// For the tests: everybody who goes out, with their post.
    #[cfg(test)]
    pub(super) fn who_goes_out() -> impl Iterator<Item = (&'static str, &'static str, Errand)> {
        WAYS.iter()
            .flat_map(|way| way.who.iter().map(|(who, post)| (*who, *post, way.errand)))
    }
}

/// For the tests: every way in one of the cities.
#[cfg(test)]
pub(super) fn ways(terraced: bool) -> impl Iterator<Item = &'static [(Stop, f64)]> {
    WAYS.iter().map(move |way| way.stops(terraced))
}

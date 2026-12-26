//! Where people work in the houses that stand open: the workshops of Cinder Row, the halls of the
//! Draper's Reach and the churchyard of Saint Maren's (`features/gangvagarna_bakas_om.md`, "Vem
//! som går in i rummen").
//!
//! Their round ends at the street node of the place, as it always has, and every save holds that
//! as their post. Here is where they go on to from there, by the hour, and which way they look.
//! They stay on it until the next bell. Whoever has no place at an hour stands in the street with
//! the others, as Ewart Skell does when he sells and weaves in the yard.
//!
//! The way to a place can be eighty metres longer than the way to the post. So whoever looks for
//! somebody at their post has to ask here as well: the law, the census, and the walk back from a
//! well.
use super::*;

/// A room, or a part of the street before one.
#[derive(Clone, Copy, Debug)]
struct Room {
    /// The place in the city that the round names.
    post: &'static str,
    /// What it is called to those who work in it.
    name: &'static str,
    /// Whether it is under a roof.
    dry: bool,
}

/// Where somebody works between two bells.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub who: &'static str,
    room: Room,
    hours: &'static [Office],
    pub at: Vec3,
    /// In degrees.
    looks: f64,
}

const CINDER_ROW: &str = "Cinder Row";
const REACH: &str = "The Draper's Reach";
const YARD: &str = "Saint Maren's churchyard";
const CHURCH: &str = "Saint Maren's church";

const fn room(post: &'static str, name: &'static str) -> Room {
    Room {
        post,
        name,
        dry: true,
    }
}

const fn outside(post: &'static str, name: &'static str) -> Room {
    Room {
        post,
        name,
        dry: false,
    }
}

const SPARR: Room = room(CINDER_ROW, "The Sparr shop on Cinder Row");
const BEFORE_SPARR: Room = outside(CINDER_ROW, "Before the Sparr shop on Cinder Row");
const CRAKE: Room = room(CINDER_ROW, "The Crake shop on Cinder Row");
const FORGE: Room = room(CINDER_ROW, "The forge on Cinder Row");
const HALL_1: Room = room(REACH, "The first cloth hall of the Draper's Reach");
const HALL_2: Room = outside(REACH, "Before the second cloth hall of the Draper's Reach");
const HALL_3: Room = room(REACH, "The third cloth hall of the Draper's Reach");
const HALL_4: Room = room(REACH, "The fourth cloth hall of the Draper's Reach");
const BOARD: Room = outside(REACH, "Before the fourth cloth hall of the Draper's Reach");
const HALL_5: Room = room(REACH, "The fifth cloth hall of the Draper's Reach");
const HALL_6: Room = room(REACH, "The sixth cloth hall of the Draper's Reach");
const GRAVES: Room = outside(YARD, "Among the graves of Saint Maren's");
const CHARNEL: Room = outside(YARD, "Before the charnel door of Saint Maren's");
const GATE: Room = room(CHURCH, "The gate of Saint Maren's churchyard");

/// The hours of a day worker, who is at home over noon, and of those who are not.
const WORK: &[Office] = &[Office::Kindling, Office::Dayspring, Office::Waning];
const ALL_DAY: &[Office] = &[
    Office::Kindling,
    Office::Dayspring,
    Office::HighWick,
    Office::Waning,
];
const MORNING: &[Office] = &[Office::Kindling, Office::Dayspring];
const DAWN: &[Office] = &[Office::Kindling];
const FROM_DAYSPRING: &[Office] = &[Office::Dayspring, Office::HighWick, Office::Waning];
const FROM_NOON: &[Office] = &[Office::HighWick, Office::Waning];
const NOON: &[Office] = &[Office::HighWick];
const AFTERNOON: &[Office] = &[Office::Waning];

const fn place(
    who: &'static str,
    room: Room,
    hours: &'static [Office],
    [x, z]: [f64; 2],
    looks: f64,
) -> Place {
    Place {
        who,
        room,
        hours,
        at: Vec3::new(x, WALK_Y, z),
        looks,
    }
}

pub static PLACES: [Place; 32] = [
    // The Sparrs. Jonet lights the second hearth and is at the table in the street from then on.
    // Rohese paints at the easel in the morning and fires what she has painted in the afternoon.
    place("p004j", SPARR, WORK, [-94.375, 158.375], 102.0),
    place("p004i", SPARR, WORK, [-93.875, 159.625], 98.0),
    place("cj9sp", SPARR, DAWN, [-94.875, 155.375], 104.0),
    place(
        "cj9sp",
        BEFORE_SPARR,
        FROM_DAYSPRING,
        [-91.875, 164.375],
        15.0,
    ),
    place("c7kbd", BEFORE_SPARR, MORNING, [-92.625, 164.625], 13.0),
    place("c7kbd", SPARR, AFTERNOON, [-94.875, 155.375], 104.0),
    // The Crakes, over the street. Tobin and Rohese look away when they are within six metres
    // of one another (`src/smart_actors/body/averted_gaze.rs`), and here they are eighteen.
    place("c3wnk", CRAKE, WORK, [-74.375, 172.375], -48.0),
    place("c5tbo", CRAKE, WORK, [-75.375, 171.875], -42.0),
    // The fires for iron. The anvil is a step to the left of Sven's, and is his in the afternoon.
    place("p007t", FORGE, WORK, [-95.625, 149.875], 100.0),
    place("sv3n1", FORGE, MORNING, [-95.875, 146.875], 103.0),
    place("sv3n1", FORGE, AFTERNOON, [-95.875, 147.125], 165.0),
    place("p002w", FORGE, WORK, [-96.375, 144.125], 94.0),
    // The iron ell is in the third hall. From noon Ewart Skell weaves and sells in the yard, within
    // six metres of its street node, and his daughter measures. All who have a table in the halls
    // stand so near that their hands are over it (`features/folket_arbetar.md`).
    place("e1skl", HALL_3, MORNING, [83.625, 233.875], -125.0),
    place("e2rhs", HALL_1, MORNING, [38.375, 251.375], 34.0),
    place("e2rhs", HALL_3, FROM_NOON, [82.875, 234.875], -125.0),
    place("p002l", HALL_3, WORK, [80.875, 234.125], 41.0),
    place("p0068", HALL_1, WORK, [30.625, 253.125], 34.0),
    place("p006k", HALL_1, WORK, [31.375, 252.625], 34.0),
    place("p004k", HALL_2, ALL_DAY, [60.625, 239.125], 38.0),
    place("p0069", HALL_4, WORK, [127.125, 211.875], -138.0),
    place("p006a", HALL_4, WORK, [129.375, 209.875], -138.0),
    place("p006e", BOARD, WORK, [119.125, 212.375], -138.0),
    place("p006d", HALL_5, WORK, [142.625, 202.125], -137.0),
    place("p006l", HALL_5, WORK, [141.625, 203.625], -47.0),
    place("p006j", HALL_5, WORK, [152.625, 193.875], -146.0),
    place("p006h", HALL_5, WORK, [152.125, 195.375], -56.0),
    place("ecbrd", HALL_6, WORK, [175.625, 179.375], 34.0),
    // The grave they dig is two metres long, with its middle at (-150.25, -287.5). One is beside
    // it and one at its foot, and neither has to walk over it. By the lore the dead are in the
    // ground by the afternoon, and then the name is chalked over the charnel door.
    place("a8ewf", GRAVES, ALL_DAY, [-150.125, -286.625], 8.0),
    place("ax5nf", GRAVES, MORNING, [-151.875, -287.375], -86.0),
    place("ax5nf", GRAVES, NOON, [-148.875, -277.875], -105.0),
    place("ax5nf", CHARNEL, AFTERNOON, [-190.375, -248.125], -90.0),
    place("p004g", GATE, ALL_DAY, [-174.375, -272.375], 90.0),
];

/// Nobody else chooses to stand so near a place. The workshops are two metres deep, and whoever
/// stood in the mouth of one would shut its smith in.
const KEEP_OFF_M: f64 = 1.5;

/// So near their place somebody is at work, or has just come or left.
const ABOUT_WORK_M: f64 = 20.0;

impl Place {
    /// The place in the city that the round of whoever works here names.
    pub fn post(&self) -> &'static str {
        self.room.post
    }

    pub fn yaw(&self) -> f64 {
        self.looks.to_radians()
    }

    pub fn is_dry(&self) -> bool {
        self.room.dry
    }

    pub fn hours(&self) -> &'static [Office] {
        self.hours
    }
}

/// Where `who` works, if their round has them at `post` then. On a Bellday nobody brings cloth to
/// be measured, and Ewart Skell, the only one at the Reach, stays in the yard.
fn place_of(who: &str, post: &str, office: Office, weekday: Weekday) -> Option<&'static Place> {
    let shut = post == REACH && weekday == Weekday::Bellday;
    let mut places = PLACES.iter().filter(|place| place.who == who);
    places.find(|place| place.room.post == post && place.hours.contains(&office) && !shut)
}

/// Whether somebody has their place of work at `p` or beside it.
pub(super) fn taken(p: Vec3) -> bool {
    let mut places = PLACES.iter();
    places.any(|place| place.at.distance(p) < KEEP_OFF_M)
}

/// Whether there is a roof over whoever stands at `p`, at somebody's work or a step from it.
pub(crate) fn under_a_roof(p: Vec3) -> bool {
    let mut dry = PLACES.iter().filter(|place| place.room.dry);
    dry.any(|place| place.at.distance(p) < 1.0)
}

/// The place of `who` that `p` is on or a step from, whatever the hour.
fn place_at(who: &ActorId, p: Vec3) -> Option<&'static Place> {
    let mut places = PLACES.iter().filter(|place| place.who == who.as_str());
    places.find(|place| place.at.distance(p) < 1.0)
}

/// What the room is called in which `who` stands at their work. The areas of the city have only
/// the street before it.
pub fn room_of(who: &ActorId, at: Vec3) -> Option<&'static str> {
    Some(place_at(who, at)?.room.name)
}

/// The place in the city that `who` is at when they stand at their work, or bound for when their
/// walk ends there. Another place, or a stranger's door, can be nearer.
pub(crate) fn post_of(who: &ActorId, at: Vec3) -> Option<&'static str> {
    Some(place_at(who, at)?.room.post)
}

impl Round {
    /// The place of `id` when their round has them at the post `at`, between these two bells.
    pub(super) fn work_place(
        &self,
        id: &ActorId,
        at: Vec3,
        office: Office,
        weekday: Weekday,
    ) -> Option<&'static Place> {
        let mut legs = self.people.get(id)?.legs.iter();
        let leg = legs.find(|leg| leg.at == at && !leg.is_home)?;
        place_of(id.as_str(), &leg.label, office, weekday)
    }

    /// The same, if one can stand there.
    pub(super) fn open_work_place(
        &self,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
        time: WorldTime,
    ) -> Option<Vec3> {
        let place = self.work_place(id, at, time.office, time.weekday)?.at;
        nav.segment_walkable_exact(place, place).then_some(place)
    }

    /// Whether the round has work under a roof for `id` now. Whoever is at it or on the way there
    /// needs no other roof.
    pub(super) fn works_under_a_roof(&self, id: &ActorId, time: WorldTime) -> bool {
        let person = self.people.get(id);
        let leg = person.and_then(|person| round_leg(person, time));
        let place =
            leg.and_then(|leg| place_of(id.as_str(), &leg.label, time.office, time.weekday));
        place.is_some_and(Place::is_dry)
    }

    /// Where the round wants `id` when it has them at the post `at`: their place there, or the post.
    /// A bell can change the one and not the other.
    pub(super) fn due_point(&self, id: &ActorId, at: Vec3, time: WorldTime) -> Vec3 {
        let place = self.work_place(id, at, time.office, time.weekday);
        place.map_or(at, |place| place.at)
    }

    /// The street node before the work of `id`, while they are at it or have just come or left, if
    /// it is of the `kind` that is asked for.
    pub(super) fn street_before_work(
        &self,
        id: &ActorId,
        position: Vec3,
        kind: impl Fn(&Place) -> bool,
    ) -> Option<Vec3> {
        let places = PLACES.iter().filter(|place| place.who == id.as_str());
        let mut near = places.filter(|place| place.at.distance(position) < ABOUT_WORK_M);
        let place = near.find(|place| kind(place))?;
        let mut legs = self.people.get(id)?.legs.iter();
        let leg = legs.find(|leg| leg.label == place.room.post)?;
        Some(leg.at)
    }

    /// Where `id` looks for a stall from: the street before their work while they are at it, and
    /// else where they are. Some of the houses lie nearer to a market than their street does, and
    /// the bread there is baked for those who come by.
    pub(super) fn looks_from(&self, id: &ActorId, position: Vec3) -> Vec3 {
        let street = self.street_before_work(id, position, |_| true);
        street.unwrap_or(position)
    }

    /// Who stands at their work now, each with the place.
    pub fn at_work(&self, world: &World) -> Vec<(ActorId, &'static Place)> {
        let Some(time) = world.current_time else {
            return Vec::new();
        };
        let here = |place: &'static Place| {
            let (id, person) = self.people.get_key_value(place.who)?;
            let leg = round_leg(person, time)?;
            let now = place_of(place.who, &leg.label, time.office, time.weekday)?;
            let there = now.at == place.at && self.settled(world, id, place.at, leg.at);
            there.then(|| (id.clone(), place))
        };
        PLACES.iter().filter_map(here).collect()
    }

    /// Everybody looks at their work. Whoever the player talks with turns to the player, who is
    /// at the point beside their name.
    pub(crate) fn face_work(
        &self,
        world: &mut World,
        talk: Option<(ActorId, Vec3)>,
        dt: f64,
        moved: &mut BTreeSet<ActorId>,
    ) {
        for (id, place) in self.at_work(world) {
            let listens = talk.as_ref().filter(|(who, _)| *who == id);
            let yaw = listens.map_or(place.yaw(), |(_, player)| {
                let way = *player - place.at;
                (-way.x).atan2(-way.z)
            });
            seated::turn(world, &id, yaw, dt, moved);
        }
    }
}

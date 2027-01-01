//! The guest room of the Hungry Ox, behind the lane where its people used to stand.
//!
//! A seat belongs to the room and not to anybody. Those of the house have one of their own or a
//! place to work at. Whoever else comes for the evening walks to the lane as before, and takes the
//! next that nobody is at or on the way to. When the room is full they stay in the lane. So does
//! whoever has a place where nobody can stand.
//!
//! The body stays on open ground, and only the game draws it on the seat. The places are from
//! `scripts/hungry_ox`, seven tenths of a metre apart or more.
use super::*;
use crate::{music::Company, nav::off_plane};

/// The street node of the Ox, in the lane before the bays. Every save holds it as the post of
/// those who work here, so it stays where it is.
pub const LANE: Vec3 = Vec3::new(-231.875, WALK_Y, -324.875);
/// The first corner of the house, the way along its front, and the way in.
pub const HOUSE: [[f64; 2]; 3] = [
    [-248.68213, -351.67517],
    [0.9961947, -0.08715574],
    [0.08715574, 0.9961947],
];
/// The room, from where to where along the front and into the house.
const ROOM: [[f64; 2]; 2] = [[8.9, 19.55], [18.25, 27.55]];

/// Where somebody stands in the room, which way they look, and what they sit down on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    /// In degrees.
    looks: f64,
    pub seat: Option<Seat>,
}

/// The middle of a seat, and how high it is over the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub at: Vec3,
    pub high: f64,
    /// Whether there is a table before it.
    pub table: bool,
}

impl Spot {
    pub fn yaw(&self) -> f64 {
        self.looks.to_radians()
    }
}

const fn point([x, z]: [f64; 2]) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

const fn seat(at: [f64; 2], seat: [f64; 2], looks: f64) -> Spot {
    Spot {
        at: point(at),
        looks,
        seat: Some(Seat {
            at: point(seat),
            high: 0.46,
            table: true,
        }),
    }
}

const fn by_the_fire(at: [f64; 2], seat: [f64; 2], looks: f64) -> Spot {
    Spot {
        at: point(at),
        looks,
        seat: Some(Seat {
            at: point(seat),
            high: 0.42,
            table: false,
        }),
    }
}

const fn stand(at: [f64; 2], looks: f64) -> Spot {
    Spot {
        at: point(at),
        looks,
        seat: None,
    }
}

pub const SEATS: [Spot; 23] = [
    // The long table in the middle.
    seat([-231.625, -330.625], [-231.106, -330.328], -173.0),
    seat([-230.625, -330.875], [-230.39, -330.376], -173.0),
    seat([-229.625, -331.125], [-229.595, -330.534], -173.0),
    seat([-228.875, -331.125], [-228.872, -330.562], -173.0),
    seat([-227.875, -329.375], [-228.318, -329.723], 97.0),
    seat([-230.875, -328.375], [-230.926, -328.738], 7.0),
    seat([-230.125, -328.375], [-230.305, -328.814], 7.0),
    seat([-229.375, -328.125], [-229.685, -328.89], 7.0),
    seat([-228.375, -328.625], [-229.065, -328.966], 7.0),
    // The one nearest the door to the Cut.
    seat([-231.625, -332.625], [-232.219, -332.646], -168.0),
    seat([-232.875, -332.125], [-232.638, -331.637], -78.0),
    // The one to the left of it.
    seat([-234.125, -328.875], [-234.057, -329.492], -1.0),
    seat([-233.375, -328.875], [-233.457, -329.481], -1.0),
    seat([-232.375, -329.125], [-232.857, -329.471], -1.0),
    seat([-234.375, -331.125], [-233.984, -330.791], 179.0),
    seat([-233.375, -331.125], [-232.934, -330.772], 179.0),
    // The one along the wall of the passage.
    seat([-237.125, -327.375], [-237.526, -328.108], -85.0),
    seat([-237.375, -330.875], [-237.683, -329.901], -85.0),
    seat([-236.125, -327.875], [-236.359, -328.31], 95.0),
    seat([-236.125, -328.875], [-236.437, -329.207], 95.0),
    seat([-236.125, -330.375], [-236.507, -330.004], 95.0),
    // The bench by the fire.
    by_the_fire([-232.625, -327.875], [-232.427, -327.442], -60.0),
    by_the_fire([-231.875, -328.125], [-231.901, -327.603], -57.0),
];

/// Who of the house sits, and on which: the players, and those who keep the guests company.
pub const SITTING: [(&str, usize); 15] = [
    ("p009g", 0),
    ("p009h", 1),
    ("p009f", 2),
    ("p009j", 3),
    ("p009m", 4),
    ("p009n", 5),
    ("p009o", 6),
    ("p00aj", 9),
    ("p00ak", 10),
    ("p00al", 11),
    ("p00am", 12),
    ("p00an", 14),
    ("p00ao", 16),
    ("p00ap", 18),
    ("p00aq", 19),
];

/// The others of the house. Sibbe Hobbe draws the ale at the casks, two wait on the tables, and
/// Petronel Ashe sings by the post. Bertran sells in the lane.
pub const STANDING: [(&str, Spot); 4] = [
    ("dsbhb", stand([-229.625, -333.375], 5.0)),
    ("p001e", stand([-233.625, -331.875], -123.0)),
    ("p001g", stand([-227.875, -330.125], 138.0)),
    ("p009i", stand([-231.875, -329.625], -127.0)),
];

/// Those who work behind the room, and the place that each has there, as `rooms.json` names it: the
/// three cooks at the fire and the table of the kitchen, one of the scullions at the tub and the
/// other at the hatch, and the brewers in the brewhouse.
pub const BEHIND: [(&str, &str); 8] = [
    ("p001m", "ox_kitchen_work_1"),
    ("p001k", "ox_kitchen_work_3"),
    ("p001l", "ox_kitchen_work_4"),
    ("p001d", "ox_kitchen_work_5"),
    ("p001c", "ox_kitchen_work_6"),
    ("p001w", "ox_brewhouse_work_1"),
    ("p001v", "ox_brewhouse_work_2"),
    ("p001x", "ox_brewhouse_work_3"),
];

/// The seats that are left for guests, in the order in which they are taken.
pub const FREE: [usize; 8] = [21, 7, 13, 20, 22, 8, 15, 17];

fn of_the_house(nav: &NavData, id: &ActorId) -> Option<Spot> {
    let id = id.as_str();
    let sits = SITTING.iter().find(|(who, _)| *who == id);
    let stands = || STANDING.iter().find(|(who, _)| *who == id);
    sits.map(|&(_, k)| SEATS[k])
        .or_else(|| stands().map(|&(_, spot)| spot))
        .or_else(|| behind(nav, id))
}

/// Whether they have a place of their own in the house.
fn is_of_the_house(id: &ActorId) -> bool {
    let sitting = SITTING.iter().map(|(who, _)| *who);
    let standing = STANDING.iter().map(|(who, _)| *who);
    let behind = BEHIND.iter().map(|(who, _)| *who);
    let mut house = sitting.chain(standing).chain(behind);
    house.any(|who| who == id.as_str())
}

/// Where whoever works behind the room has their place.
fn behind(nav: &NavData, id: &str) -> Option<Spot> {
    let (_, name) = BEHIND.iter().find(|(who, _)| *who == id)?;
    let node = nav.rooms().nodes.iter().find(|node| node.id == *name)?;
    Some(Spot {
        at: node.at,
        looks: node.yaw?.to_degrees(),
        seat: None,
    })
}

/// On the ground of the city, or at one of the places of the rooms.
fn can_stand(nav: &NavData, spot: &Spot) -> bool {
    off_plane(spot.at) || nav.segment_walkable_exact(spot.at, spot.at)
}

/// How far along the front and into the house that is.
fn own(at: Vec3) -> [f64; 2] {
    let [corner, along, into] = HOUSE;
    let from = [at.x - corner[0], at.z - corner[1]];
    [along, into].map(|way| from[0] * way[0] + from[1] * way[1])
}

/// In the room, which is a roof over whoever is there.
pub(crate) fn inside(at: Vec3) -> bool {
    ROOM.iter()
        .zip(own(at))
        .all(|([low, high], own)| (*low..*high).contains(&own))
}

/// Within the walls of the house: in the room, in the passage that goes in to
/// it from the Cut, or over them.
pub(crate) fn within_the_house(at: Vec3) -> bool {
    let [u, v] = own(at);
    (0.0..20.0).contains(&u) && (0.0..28.0).contains(&v)
}

impl Round {
    /// The place in the room for `id`, whose round takes them to `at`. Who keeps a stall at the
    /// Ox is at the stall.
    pub(super) fn ox_place(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
    ) -> Option<Vec3> {
        if at != LANE {
            return None;
        }
        let comes = self.people[id].legs.iter().any(|leg| leg.at == at);
        let sells = self.stalls.iter().any(|s| s.vendor.as_ref() == Some(id));
        if !comes || sells {
            return None;
        }
        let spot = of_the_house(nav, id).or_else(|| self.free_seat(world, nav, id))?;
        can_stand(nav, &spot).then_some(spot.at)
    }

    /// Whether the round has a place in the room for `id` now, which is under a roof as well.
    pub(super) fn is_called_to_the_ox(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        time: WorldTime,
    ) -> bool {
        let person = self.people.get(id);
        let leg = person.and_then(|person| round_leg(person, time));
        leg.is_some_and(|leg| self.ox_place(world, nav, id, leg.at).is_some())
    }

    /// Whoever stands still at each of the free seats. Of two at one seat it is the one who has
    /// turned to sit down there, or else the first by their ids.
    fn at_the_free_seats<'w>(&self, world: &'w World) -> [Option<&'w ActorId>; FREE.len()] {
        let mut guests = [None; FREE.len()];
        for (id, who) in &world.characters {
            let at = who.position_m();
            if !inside(at)
                || who.is_walking()
                || !self.people.contains_key(id)
                || is_of_the_house(id)
            {
                continue;
            }
            for (guest, k) in guests.iter_mut().zip(FREE) {
                let spot = SEATS[k];
                let turned =
                    |id: &ActorId| (world.characters[id].facing_yaw() - spot.yaw()).cos() > 0.999;
                if spot.at.distance(at) <= seated::AT_SEAT
                    && guest.is_none_or(|first| turned(id) && !turned(first))
                {
                    *guest = Some(id);
                }
            }
        }
        guests
    }

    /// The seat that a guest has, or else the next that nobody is at or on the way to.
    fn free_seat(&self, world: &World, nav: &NavData, id: &ActorId) -> Option<Spot> {
        const NEAR_M: f64 = 10.0;
        const ELBOW_ROOM_M: f64 = 0.5;
        if world.characters[id].position_m().distance(LANE) > NEAR_M {
            return None;
        }
        let mut guests = self.at_the_free_seats(world).into_iter().zip(FREE);
        if let Some((_, k)) = guests.find(|(guest, _)| *guest == Some(id)) {
            return Some(SEATS[k]);
        }
        let others = world.characters.iter().filter(|(other, _)| *other != id);
        let taken = others.map(|(_, who)| {
            let walk = who.state.movement.as_ref();
            let end = walk.and_then(|walk| walk.path.last());
            end.copied().unwrap_or(who.position_m())
        });
        let taken: Vec<Vec3> = taken.filter(|at| inside(*at)).collect();
        let free = |spot: &Spot| {
            can_stand(nav, spot) && taken.iter().all(|at| at.distance(spot.at) > ELBOW_ROOM_M)
        };
        FREE.iter().map(|&k| SEATS[k]).find(free)
    }

    /// Whether `id` is in the room with no place there, though their round takes them to `at`.
    pub(super) fn is_in_the_way_at_the_ox(&self, id: &ActorId, at: Vec3, position: Vec3) -> bool {
        let sells = || self.stalls.iter().any(|s| s.vendor.as_ref() == Some(id));
        at == LANE && inside(position) && !sells()
    }

    /// Who is in their place in the room now.
    fn ox_guests(&self, world: &World) -> Vec<(ActorId, Spot)> {
        let Some(time) = world.current_time else {
            return Vec::new();
        };
        let sitting = SITTING.iter().map(|&(who, k)| (who, SEATS[k]));
        let nav = world.nav.as_deref();
        let behind = |(who, _): (&'static str, &str)| Some((who, behind(nav?, who)?));
        let house = sitting
            .chain(STANDING)
            .chain(BEHIND.into_iter().filter_map(behind));
        let house = house.map(|(who, spot)| (ActorId::from_raw(who), spot));
        let guests = self.at_the_free_seats(world).into_iter().zip(FREE);
        let guests = guests.filter_map(|(guest, k)| Some((guest?.clone(), SEATS[k])));
        house
            .chain(guests)
            .filter(|(id, spot)| {
                let leg = self.people.get(id).and_then(|p| round_leg(p, time));
                leg.is_some_and(|leg| leg.at == LANE) && self.settled(world, id, spot.at, LANE)
            })
            .collect()
    }

    /// Who sits there, for the game to draw them so: whoever has turned to the table after the
    /// last step.
    pub fn ox_sitters(&self, world: &World) -> Vec<(ActorId, Spot)> {
        let mut guests = self.ox_guests(world);
        guests.retain(|(id, spot)| {
            let who = &world.characters[id];
            let turned = (who.facing_yaw() - spot.yaw()).cos() > 0.999;
            spot.seat.is_some() && turned && who.speed() == 0.0
        });
        guests
    }

    /// Who can sing along with the four and clap in time: whoever is in their place in the room and
    /// does not talk with the player (`talks`), first those who sit and then the others. With each
    /// is whether the voice is that of a grown man.
    pub fn ox_singers(&self, world: &World, talks: Option<&ActorId>) -> Vec<(ActorId, bool)> {
        let mut all = self.ox_guests(world);
        // Those behind the room have their own work, and a wall between them and the four.
        all.retain(|(_, spot)| !off_plane(spot.at));
        all.sort_by_key(|(_, spot)| spot.seat.is_none());
        let own = |(id, _): (ActorId, Spot)| {
            let lore = world.characters[&id].lore()?;
            let sings = talks != Some(&id) && Company::of(&id).is_none();
            sings.then(|| (id, lore.gender == "m" && lore.age >= 15))
        };
        all.into_iter().filter_map(own).collect()
    }

    pub(crate) fn face_ox_room(&self, world: &mut World, dt: f64, moved: &mut BTreeSet<ActorId>) {
        for (id, spot) in self.ox_guests(world) {
            seated::turn(world, &id, spot.yaw(), dt, moved);
        }
    }
}

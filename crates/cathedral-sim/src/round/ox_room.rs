//! The guest room of the Hungry Ox, behind the lane where its people used to stand.
//!
//! A seat belongs to the room and not to anybody. Those of the house have one of their own or a
//! place to work at, and whoever else comes for the evening takes the next that is free. When the
//! room is full they stand in the lane as before. So they do for as long as the streets do not
//! lead in: every place is asked whether one can stand there.
//!
//! The body stays on open ground, and only the game draws it on the seat. The places are from
//! `scripts/hungry_ox`, seven tenths of a metre apart or more.
use super::*;

/// The street node of the Ox, in the lane before the bays. Every save holds it as the post of
/// those who work here, so it stays where it is.
pub const LANE: Vec3 = Vec3::new(-231.875, WALK_Y, -324.875);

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
const SITTING: [(&str, usize); 15] = [
    ("p009g", 0),
    ("p009h", 1),
    ("p009i", 2),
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

/// The others of the house. The cooks are by the fire and the pot, the brewers before the casks,
/// four go between the tables, and one sings by the post. Bertran sells in the lane.
pub const STANDING: [(&str, Spot); 12] = [
    ("p001m", stand([-230.125, -327.625], -175.0)),
    ("p001k", stand([-231.125, -327.625], -146.0)),
    ("p001l", stand([-234.125, -326.375], -130.0)),
    ("p001w", stand([-230.375, -333.375], 7.0)),
    ("dsbhb", stand([-229.625, -333.375], 5.0)),
    ("p001v", stand([-228.875, -333.125], 2.0)),
    ("p001x", stand([-231.625, -333.625], -63.0)),
    ("p001e", stand([-233.625, -331.875], -123.0)),
    ("p001d", stand([-234.875, -330.125], -136.0)),
    ("p001g", stand([-227.875, -330.125], 138.0)),
    ("p001c", stand([-235.625, -332.375], 152.0)),
    ("p009f", stand([-231.875, -329.625], -127.0)),
];

/// The seats that are left for guests, in the order in which they are taken.
const FREE: [usize; 8] = [21, 7, 13, 20, 22, 8, 15, 17];

fn of_the_house(id: &ActorId) -> Option<Spot> {
    let id = id.as_str();
    let sits = SITTING.iter().find(|(who, _)| *who == id);
    let stands = || STANDING.iter().find(|(who, _)| *who == id);
    sits.map(|&(_, k)| SEATS[k])
        .or_else(|| stands().map(|&(_, spot)| spot))
}

impl Round {
    /// Everybody whose round takes them to the Ox at some hour, with their place in the room.
    /// Who keeps a stall there is at the stall.
    fn ox_places(&self) -> impl Iterator<Item = (&ActorId, &Townsperson, Spot)> {
        let mut free = FREE.iter();
        let comes = |person: &Townsperson| person.legs.iter().any(|leg| leg.at == LANE);
        let sells = |id: &ActorId| self.stalls.iter().any(|s| s.vendor.as_ref() == Some(id));
        self.people.iter().filter_map(move |(id, person)| {
            if !comes(person) || sells(id) {
                return None;
            }
            let spot = of_the_house(id).or_else(|| free.next().map(|&k| SEATS[k]))?;
            Some((id, person, spot))
        })
    }

    /// The place in the room that is kept for `id`, whose round takes them to `at`.
    pub(super) fn ox_place(&self, nav: &NavData, id: &ActorId, at: Vec3) -> Option<Vec3> {
        if at != LANE {
            return None;
        }
        let mut places = self.ox_places();
        let (.., spot) = places.find(|(who, ..)| *who == id)?;
        nav.segment_walkable_exact(spot.at, spot.at)
            .then_some(spot.at)
    }

    /// Who is in their place in the room now.
    fn ox_guests(&self, world: &World) -> Vec<(ActorId, Spot)> {
        let inside = |nav: &NavData| nav.is_walkable(SEATS[0].at.x, SEATS[0].at.z);
        let Some(time) = world.current_time else {
            return Vec::new();
        };
        if !world.nav.as_deref().is_some_and(inside) {
            return Vec::new();
        }
        self.ox_places()
            .filter(|(id, person, spot)| {
                round_leg(person, time).is_some_and(|leg| leg.at == LANE)
                    && self.settled(world, id, spot.at, LANE)
            })
            .map(|(id, _, spot)| (id.clone(), spot))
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

    pub(crate) fn face_ox_room(&self, world: &mut World, dt: f64, moved: &mut BTreeSet<ActorId>) {
        for (id, spot) in self.ox_guests(world) {
            seated::turn(world, &id, spot.yaw(), dt, moved);
        }
    }
}

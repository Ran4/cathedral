//! Where the players of the city play (`features/implemented/spelman.md`): four together in the room of the
//! Hungry Ox of an evening, and Colm Sedge with his hurdy-gurdy on the Wickmarket by day and at the
//! Bell and Ladle after dark, with a boy who dances to it.
//!
//! They are people of the city as before, with the same rounds, and stand at their places as those
//! do who work in the open houses ([`super::at_work`]). By day the four have their seats in the room
//! of the Ox ([`super::ox_room`]). What they play, and when, is for [`crate::music`].
use super::{
    at_work::{Craft, Place, Room, has_hands_at_it, outside, place, room},
    *,
};
use crate::evening::{Part, rooms::DANCE_PLATFORM};

const OX: Room = room("The Hungry Ox", "The Hungry Ox");
const WICKMARKET: Room = outside("The Wickmarket", "The Wickmarket");
const BELLSTAND: Room = outside("The Bellstand", "The Bellstand");

const EVENING: &[Office] = &[Office::Lamplight, Office::Snuffing];
const DAY: &[Office] = &[Office::Dayspring, Office::HighWick, Office::Waning];

/// The fiddler leads the four, and without her there is no music at the Ox.
pub const FIDDLER: &str = "p009j";
pub const PIPER: &str = "p009o";
pub const GITTERN: &str = "p009h";
pub const SINGER: &str = "p009i";
pub const WHEEL: &str = "p009k";
pub const DANCER: &str = "p009l";

/// The four stand before the hatch of the kitchen, with their faces to the room and the light of
/// its lamp on them. Colm Sedge has the wall of the pound-house behind him and the market before
/// him, and of an evening the platform of the crier, where a lantern burns, and the counter of the
/// Bell and Ladle before him.
pub static PLACES: [Place; 7] = [
    place(FIDDLER, OX, EVENING, [-235.375, -333.625], -152.0).in_hand(Craft::Fiddle),
    place(SINGER, OX, EVENING, [-234.375, -333.875], -166.0).in_hand(Craft::Timbrel),
    place(GITTERN, OX, EVENING, [-233.375, -333.625], -178.0).in_hand(Craft::Gittern),
    place(PIPER, OX, EVENING, [-232.375, -333.875], 172.0).in_hand(Craft::PipeAndTabor),
    place(WHEEL, WICKMARKET, DAY, [-5.375, 239.875], 152.0).in_hand(Craft::HurdyGurdy),
    place(DANCER, WICKMARKET, DAY, [-4.125, 241.375], 160.0).in_hand(Craft::Dance),
    place(WHEEL, BELLSTAND, EVENING, [24.875, -168.125], -33.0).in_hand(Craft::HurdyGurdy),
];

/// Where the four stand on the platform in the dance hall, for as long as they play for the ring
/// ([`crate::evening::ring`]): the fiddler at the end by the door, and the one who sings in the middle.
/// The boards are higher than the floor, and only the game knows it.
pub static PLATFORM: [Place; 4] = [
    on_the_platform(FIDDLER, 0).in_hand(Craft::Fiddle),
    on_the_platform(SINGER, 1).in_hand(Craft::Timbrel),
    on_the_platform(GITTERN, 2).in_hand(Craft::Gittern),
    on_the_platform(PIPER, 3).in_hand(Craft::PipeAndTabor),
];

const fn on_the_platform(who: &'static str, nth: usize) -> Place {
    let ox_room::Spot { at, looks, .. } = DANCE_PLATFORM[nth];
    place(who, OX, EVENING, [at.x, at.z], looks).up(at.y - WALK_Y)
}

/// The dance hall, from where to where along the front of the house and into it. Two wide openings
/// lead to it from the public room, and the music of the one is heard in the other.
const DANCE_HALL: [[f64; 2]; 2] = [[0.45, 8.45], [17.0, 27.55]];

pub fn in_the_dance_hall(at: Vec3) -> bool {
    let storey = at.y < WALK_Y + 2.0;
    let mut sides = DANCE_HALL.iter().zip(ox_room::own(at));
    storey && sides.all(|([low, high], own)| (*low..*high).contains(&own))
}

/// The boards of the platform in the same measures (`STAGE` in `scripts/hungry_ox/rooms/the_dance.py`),
/// and how high they are over the floor.
const BOARDS: [[f64; 2]; 2] = [[1.25, 5.85], [17.0, 18.66]];
const BOARDS_UP_M: f64 = 0.24;
/// So far before the edge somebody begins to step up.
const STEP_UP_M: f64 = 0.28;

/// How high over the floor of the hall somebody there stands, for whoever draws them: up on the
/// boards, or on the way up to them. On the plan of the city the floor is flat.
pub fn up_on_the_boards(at: Vec3) -> f64 {
    if !in_the_dance_hall(at) {
        return 0.0;
    }
    let past = |([low, high], own): (&[f64; 2], f64)| (low - own).max(own - high).max(0.0);
    let far = BOARDS.iter().zip(ox_room::own(at)).map(past).fold(0.0, f64::max);
    let near = (1.0 - far / STEP_UP_M).clamp(0.0, 1.0);
    BOARDS_UP_M * near * near * (3.0 - 2.0 * near)
}

/// Those who sell candles in the middle of the market, and Sibbe Rusk, who sells this and that. They
/// have no stall to mind, so by turns they come over to Colm Sedge and stand before him a while, in
/// half a ring that leaves the boy his room.
pub static LISTENERS: [(&str, [f64; 2]); 5] = [
    ("p002s", [-5.125, 243.625]),
    ("p002u", [-8.625, 239.625]),
    ("p002t", [-7.625, 243.125]),
    ("p002v", [-8.125, 241.625]),
    ("p003m", [-6.625, 242.625]),
];
/// By the clock: how many minutes each of them listens, and how long after the one before.
const LISTENS_MIN: f64 = 30.0;
const AFTER_MIN: f64 = 12.0;

/// Whether it is the turn of the `nth` of them.
fn may_listen(nth: usize, time: WorldTime) -> bool {
    let whole = AFTER_MIN * LISTENERS.len() as f64;
    let since = time.fraction * 1440.0 - AFTER_MIN * nth as f64;
    DAY.contains(&time.office) && since.rem_euclid(whole) < LISTENS_MIN
}

fn listens(world: &World, nth: usize, time: WorldTime) -> bool {
    may_listen(nth, time) && world.music.hears_the_wheel()
}

fn before_the_wheel(nth: usize) -> Vec3 {
    let [x, z] = LISTENERS[nth].1;
    Vec3::new(x, WALK_Y, z)
}

impl Round {
    /// Where one of the [`LISTENERS`] stands while their round has them at `at`, on the market: before
    /// the hurdy-gurdy, or at the place that is theirs all day, or beside it if somebody has taken it
    /// while they listened.
    pub(super) fn listening_place(
        &self,
        world: &World,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
        time: WorldTime,
    ) -> Option<Vec3> {
        let nth = LISTENERS.iter().position(|(who, _)| *who == id.as_str())?;
        let leg = round_leg(self.people.get(id)?, time)?;
        if leg.at != at || leg.label != WICKMARKET.post {
            return None;
        }
        if listens(world, nth, time) {
            return Some(before_the_wheel(nth));
        }
        let mut own = self.own_places.get(id)?.iter();
        let own = own.find(|[post, _]| *post == at).map(|[_, place]| *place)?;
        let may = |p: Vec3| p == own || self.leaves_room(world, nav, p);
        self.free_near(world, nav, id, own, standing::OWN_PLACE_M, may).or(Some(own))
    }

    /// Who stands before the hurdy-gurdy and listens now, and where.
    pub fn listeners(&self, world: &World) -> Vec<(ActorId, Vec3)> {
        let Some(time) = world.current_time else {
            return Vec::new();
        };
        let here = |(nth, (who, _)): (usize, &(&'static str, [f64; 2]))| {
            let (id, person) = self.people.get_key_value(*who)?;
            let (leg, spot) = (round_leg(person, time)?, before_the_wheel(nth));
            let listens = leg.label == WICKMARKET.post && listens(world, nth, time);
            let there = listens && self.settled(world, id, spot, leg.at);
            there.then(|| (id.clone(), spot))
        };
        LISTENERS.iter().enumerate().filter_map(here).collect()
    }

    /// Where `id` plays if their round has them at `at` now. At the Ox they have a seat for the
    /// other hours.
    pub(super) fn playing_place(
        &self,
        nav: &NavData,
        id: &ActorId,
        at: Vec3,
        time: WorldTime,
    ) -> Option<Vec3> {
        let place = self.work_place(id, at, time.office, time.weekday)?;
        let free = nav.segment_walkable_exact(place.at, place.at);
        (place.craft.is_music() && free).then_some(place.at)
    }

    /// Who stands at their place to play now, each with the place.
    pub(crate) fn players_there(&self, world: &World) -> Vec<(ActorId, &'static Place)> {
        let mut all = self.at_their(PLACES.iter(), world);
        all.extend(self.on_the_platform(world));
        all
    }

    /// Who of the four has come to their place on the platform in the dance hall.
    pub(super) fn on_the_platform(&self, world: &World) -> Vec<(ActorId, &'static Place)> {
        let there = |place: &'static Place| {
            let id = self.people.get_key_value(place.who)?.0;
            let sent = world.evening.place(id)?;
            let sent = (sent.at.distance(place.at) < 0.01).then_some(sent)?;
            let there = self.settled(world, id, sent.at, sent.at)
                && world.evening.place_by(Part::Ring, id).is_some();
            there.then(|| (id.clone(), place))
        };
        PLATFORM.iter().filter_map(there).collect()
    }

    /// Those of them who can play now: they look to the room, and it does not rain on them.
    /// `talks` is as in [`Round::busy`].
    pub fn players_ready(
        &self,
        world: &World,
        talks: Option<&ActorId>,
    ) -> Vec<(ActorId, &'static Place)> {
        let mut all = self.players_there(world);
        all.retain(|(id, place)| has_hands_at_it(world, talks, id, place));
        all
    }
}

#[cfg(test)]
mod tests;

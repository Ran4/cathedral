//! Where the players of the city play (`features/spelman.md`): four together in the room of the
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

impl Round {
    /// Where one of the [`LISTENERS`] stands while their round has them at `at`, on the market: before
    /// the hurdy-gurdy, or at the place that is theirs all day.
    pub(super) fn listening_place(
        &self,
        world: &World,
        id: &ActorId,
        at: Vec3,
        time: WorldTime,
    ) -> Option<Vec3> {
        let nth = LISTENERS.iter().position(|(who, _)| *who == id.as_str())?;
        let leg = round_leg(self.people.get(id)?, time)?;
        if leg.at != at || leg.label != WICKMARKET.post {
            return None;
        }
        if may_listen(nth, time) && world.music.hears_the_wheel() {
            let [x, z] = LISTENERS[nth].1;
            return Some(Vec3::new(x, WALK_Y, z));
        }
        let mut own = self.own_places.get(id)?.iter();
        own.find(|[post, _]| *post == at).map(|[_, place]| *place)
    }

    /// Who stands before the hurdy-gurdy and listens now, and where.
    pub fn listeners(&self, world: &World) -> Vec<(ActorId, Vec3)> {
        let Some(time) = world.current_time else {
            return Vec::new();
        };
        let here = |(who, [x, z]): &(&'static str, [f64; 2])| {
            let (id, person) = self.people.get_key_value(*who)?;
            let (leg, spot) = (round_leg(person, time)?, Vec3::new(*x, WALK_Y, *z));
            let listens = self.listening_place(world, id, leg.at, time) == Some(spot);
            let there = listens && self.settled(world, id, spot, leg.at);
            there.then(|| (id.clone(), spot))
        };
        LISTENERS.iter().filter_map(here).collect()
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
        self.at_their(PLACES.iter(), world)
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

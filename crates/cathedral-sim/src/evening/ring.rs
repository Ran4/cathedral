//! The ring dance in the dance hall: who dances, where in the ring they are, and the hand that is held out
//! to the player.
//!
//! Three times in an evening the four of the house take their instruments over to the platform there, and
//! whenever somebody has asked them for a tune that is for the feet. Some of the guests get up after them,
//! each to one of `DANCE_STANDS` in [`super::rooms`]. There they take each other by the hand and draw the
//! ring together, and when it stands the four begin. Two dances, and then everybody goes back to where
//! they sat.
//!
//! What the feet do is in [`dances`], as a function of the time in the tune. The ring as a whole turns by
//! it, and everybody in it has an angle of their own, so that it opens for whoever comes and closes after
//! whoever goes. [`step`] moves all of them in every step of the movement. The player's body is the game's,
//! which finds its place by the same numbers ([`View`]).

pub mod dances;
#[cfg(test)]
mod tests;

use std::{
    collections::BTreeSet,
    f64::consts::{PI, TAU},
};

use serde::{Deserialize, Serialize};

use super::{
    Chance, EveningAct, Key, Moment, Offer, Part, ale, guests, hours, how_far, is_there, let_go, lot,
    memory::{Happened, happened},
    night, refusal,
    rooms::{DANCE_PLATFORM, DANCE_STANDS},
    seats::{self, Room},
    send, shove, tell_player, wants_a_word,
};
use crate::{
    error::ActionError,
    ids::ActorId,
    math::Vec3,
    music::{Company, Tune},
    perception::{cap_first, identify_ids},
    round::{
        Round,
        ox_room::{self, Spot},
        players::{FIDDLER, PLATFORM},
    },
    world::World,
};

/// When they go over to the dance hall, in hours of the evening, and how much later chance can have it.
const SETS_H: [f64; 3] = [1.9, 4.6, 6.3];
const LATER_H: f64 = 0.3;
/// If there are too few to dance, they wait for more so long.
const WAITS_H: f64 = 0.8;
/// How many of the city dance at the most, and at the fewest alone and with the player.
const MOST: usize = 8;
const FEWEST: usize = 4;
const WITH_THE_PLAYER: usize = 3;
/// A seat of the public room whose storyteller gets up as well.
const STORYTELLER: &str = "p009g";
/// She minds the games and stays there.
const MINDS_THE_GAMES: &str = "p009f";

/// One tick of the movement, in seconds. The game draws a body where it was one tick ago, so the ring is
/// kept that much ahead of the music.
const TICK_S: f64 = crate::MOVEMENT_TICK_SECONDS;
/// From one in the ring to the next, in metres, and how wide it is at the least. The stands are on the
/// widest.
const APART_M: f64 = 1.2;
const NARROW_M: f64 = 1.0;
pub const WIDE_M: f64 = 1.9;
/// How fast somebody finds their place in it.
const EASE: f64 = 2.2;
const EASE_MPS: f64 = 0.8;
/// So near the ring one can step into it.
const REACH_M: f64 = 1.3;
/// And so near somebody one can take the hand that they hold out.
const HAND_M: f64 = 3.2;
const ASKS_M: f64 = 4.5;
const LOST_M: f64 = 6.0;

/// All in seconds: how long somebody holds out a hand, how long after they have gone over to dance, and
/// how long the ring waits for whoever has taken it.
const ASKS_S: f64 = 18.0;
const ASKS_AFTER_S: f64 = 3.0;
const WAITS_S: f64 = 40.0;
const WAITS_TO_ASK_S: f64 = 7.0;
/// How long those who are on their way are waited for, and when all of it comes to nothing.
const COMES_S: f64 = 45.0;
const OFF_S: f64 = 80.0;
/// From the last who came until the music begins, between two dances, and from the last until they go.
const SETTLES_S: f64 = 3.5;
const BETWEEN_S: f64 = 11.0;
const PARTS_S: f64 = 2.6;

/// A stamp of the player's is in time so near to that of the others, and they hear the music a little
/// after it is played.
const IN_TIME_S: f64 = 0.17;
const HEARS_LATE_S: f64 = 0.03;
/// So near it was meant for it.
const MEANT_S: f64 = 0.45;
/// Whoever has just come in has so long to find the steps, and they laugh no oftener than that.
const FINDS_IT_S: f64 = 2.5;
const LAUGHS_S: f64 = 7.0;
/// So much of a dance one has to have been in it for the others to remember it.
const DANCED_S: f64 = 12.0;

/// How far it has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    /// The four play their tune to the end first.
    Called,
    /// They go over, and the first get up.
    Gathering,
    /// Hand in hand, before a dance or after it.
    Hands,
    Dancing,
    /// They let go and step back.
    Parting,
}

/// Somebody in the ring. All of them are kept in order, to the left.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Dancer {
    who: ActorId,
    /// The angle from where the ring as a whole has turned to, and how far outside it they are.
    off: f64,
    out: f64,
}

/// Somebody holds out a hand to the player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Asks {
    who: ActorId,
    since: f64,
    /// The player has taken it, and is expected.
    taken: bool,
}

/// How the player keeps up with the others.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Steps {
    /// When they came into the ring, or the dance began.
    since: f64,
    /// The next stamp of the dance that is not judged yet.
    next: usize,
    hits: u32,
    misses: u32,
    /// How many they have missed one after the other.
    row: u32,
    /// How often the others have laughed, and when last.
    laughs: u32,
    laughed: f64,
}

/// One time that they go over to dance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Set {
    phase: Phase,
    since: f64,
    /// What is left to dance to.
    tunes: Vec<Tune>,
    people: Vec<Dancer>,
    /// The angle of the first place, if all have found theirs.
    lean: f64,
    /// How far the ring had turned when this dance began.
    turn: f64,
    /// How wide it is, and how far it turns for each metre that they go.
    radius: f64,
    per_m: f64,
    /// What they dance to, and since when. After a dance it is none again.
    plays: Option<(Tune, f64)>,
    /// When the four broke off.
    cut: Option<f64>,
    /// When the four were told to begin.
    struck: Option<f64>,
    asks: Option<Asks>,
    /// Somebody has asked the player this time, or nobody could.
    asked: bool,
    steps: Steps,
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ring {
    night: Option<i64>,
    /// How many of the evening's three are over or given up.
    sets: usize,
    set: Option<Set>,
    /// Who has said that they want to dance, until they are sent.
    wants: Vec<ActorId>,
    /// The seconds of the engine at the last step of the movement.
    clock: f64,
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {
    /// Take the hand that is held out.
    Take,
    /// Step into the ring.
    Join,
    Stamp,
    LetGo,
}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// The ring, from when they take each other by the hand until they let go.
    pub ring: Option<Hands>,
    /// Who holds out a hand to the player.
    pub asks: Option<ActorId>,
    /// The player's place in the ring.
    pub player: Option<usize>,
    /// How many stamps the player has come down with, and how often the others have laughed.
    pub hits: u32,
    pub laughs: u32,
}

/// The ring, for whoever has to know where everybody in it is at any moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Hands {
    pub middle: Vec3,
    pub radius: f64,
    /// How far it has turned before this dance, and turns for each metre of it.
    pub turn: f64,
    pub per_m: f64,
    /// How much of the way into the middle they go.
    pub deep: f64,
    /// What they dance to, when it began, in the seconds of the engine, and when it broke off.
    pub dance: Option<(Tune, f64)>,
    pub cut: Option<f64>,
    /// Everybody in it, to the left, with the angle that is theirs.
    pub people: Vec<(ActorId, f64)>,
}

/// The middle of the floor.
pub fn middle() -> Vec3 {
    let sum = DANCE_STANDS.iter().fold([0.0; 2], |[x, z], spot| [x + spot.at.x, z + spot.at.z]);
    let all = DANCE_STANDS.len() as f64;
    Vec3::new(sum[0] / all, DANCE_STANDS[0].at.y, sum[1] / all)
}

/// The angle from the middle, growing to the left of whoever looks there, and how far out.
fn polar(at: Vec3) -> (f64, f64) {
    let middle = middle();
    let (x, z) = (at.x - middle.x, at.z - middle.z);
    (z.atan2(x), x.hypot(z))
}

/// Somebody in the ring, with their face to the middle.
fn spot(angle: f64, out: f64) -> Spot {
    let middle = middle();
    let (sin, cos) = angle.sin_cos();
    Spot {
        at: Vec3::new(middle.x + out * cos, middle.y, middle.z + out * sin),
        looks: cos.atan2(sin).to_degrees(),
        seat: None,
    }
}

/// How wide a ring of so many is.
fn wide(count: usize) -> f64 {
    let all = count.max(3) as f64;
    (APART_M / (2.0 * (PI / all).sin())).clamp(NARROW_M, WIDE_M)
}

/// How much of the way into the middle there is room for.
fn deep(radius: f64) -> f64 {
    ((radius - 0.75) / 0.65).clamp(0.0, 1.0)
}

/// A bit of the way that is left.
fn ease(left: f64, dt: f64, most: f64) -> f64 {
    (left * (EASE * dt).min(1.0)).clamp(-most * dt, most * dt)
}

impl Hands {
    /// How far everybody has gone to the left and into the ring since the dance began. `now` is in
    /// the seconds of the engine.
    pub fn pose(&self, now: f64) -> dances::Pose {
        pose(self.dance, self.cut, now)
    }

    /// Where the ring has turned to, and how far from the middle it is.
    pub fn at(&self, now: f64) -> (f64, f64) {
        let pose = self.pose(now);
        let turn = self.turn + pose.side * self.per_m;
        (turn, self.radius - pose.inward * self.deep)
    }
}

fn pose(dance: Option<(Tune, f64)>, cut: Option<f64>, now: f64) -> dances::Pose {
    let Some((tune, began)) = dance else {
        return dances::Pose::default();
    };
    // Whoever has a foot in the air when the music breaks off puts it down.
    let until = cut.map_or(f64::INFINITY, |cut| cut + 0.4);
    dances::of(tune).map_or_else(Default::default, |dance| dance.at(now.min(until) - began))
}

impl Set {
    fn new(tunes: Vec<Tune>, now: f64) -> Self {
        Self {
            phase: Phase::Called,
            since: now,
            tunes,
            people: Vec::new(),
            lean: 0.0,
            turn: 0.0,
            radius: WIDE_M,
            per_m: 1.0 / WIDE_M,
            plays: None,
            cut: None,
            struck: None,
            asks: None,
            asked: false,
            steps: Steps::default(),
        }
    }

    fn goes_on_to(&mut self, phase: Phase, now: f64) {
        (self.phase, self.since) = (phase, now);
    }

    fn place_of(&self, who: &ActorId) -> Option<usize> {
        self.people.iter().position(|one| one.who == *who)
    }

    /// Those to the left and to the right of somebody.
    fn beside(&self, nth: usize) -> [&ActorId; 2] {
        let all = self.people.len();
        [(nth + 1) % all, (nth + all - 1) % all].map(|k| &self.people[k].who)
    }

    /// Where the ring has turned to, and how far out of the middle somebody is who is where they
    /// belong.
    fn now_at(&self, now: f64) -> (f64, f64) {
        let pose = pose(self.plays, self.cut, now);
        let turn = self.turn + pose.side * self.per_m;
        (turn, self.radius - pose.inward * deep(self.radius))
    }

    /// The places are shared out anew among those who are in it, so that they have as short a way
    /// as they can.
    fn share_out(&mut self) {
        let all = self.people.len().max(1) as f64;
        let ways = self.people.iter().enumerate();
        let sum: f64 = ways.map(|(k, one)| one.off - TAU * k as f64 / all).sum();
        self.lean = sum / all;
    }

    /// Somebody takes a hand on either side, from where they stand.
    fn enter(&mut self, who: &ActorId, at: Vec3, now: f64) {
        if self.place_of(who).is_some() {
            return;
        }
        let (turn, ring) = self.now_at(now);
        let (angle, out) = polar(at);
        let first = self.people.first().map_or(0.0, |one| one.off);
        let off = first + (angle - turn - first).rem_euclid(TAU);
        let nth = self.people.partition_point(|one| one.off < off);
        let one = Dancer {
            who: who.clone(),
            off,
            out: out - ring,
        };
        self.people.insert(nth, one);
        self.share_out();
    }

    fn leave(&mut self, who: &ActorId) {
        if let Some(nth) = self.place_of(who) {
            self.people.remove(nth);
            self.share_out();
        }
    }

    /// The angle that belongs to the `nth` of them.
    fn own(&self, nth: usize) -> f64 {
        self.lean + TAU * nth as f64 / self.people.len() as f64
    }

    /// Which of the stands each of them steps back to, all in the same order.
    fn stands(&self) -> Vec<f64> {
        let every = TAU / DANCE_STANDS.len() as f64;
        let first = polar(DANCE_STANDS[0].at).0;
        let all = self.people.len();
        let mut stands: Vec<f64> = Vec::with_capacity(all);
        for (k, one) in self.people.iter().enumerate() {
            let near = ((one.off + self.turn - first) / every).round();
            let after = stands.last().map_or(f64::NEG_INFINITY, |last| last + 1.0);
            let most = stands.first().map_or(f64::INFINITY, |first| {
                first + (DANCE_STANDS.len() + k).saturating_sub(all) as f64
            });
            stands.push(near.max(after).min(most.max(after)));
        }
        stands.iter().map(|k| first + k * every - self.turn).collect()
    }

    /// Everybody finds their place a little more.
    fn settle(&mut self, dt: f64) {
        let parting = self.phase == Phase::Parting;
        let radius = if parting { WIDE_M } else { wide(self.people.len()) };
        self.radius += ease(radius - self.radius, dt, EASE_MPS);
        let own = if parting {
            self.stands()
        } else {
            (0..self.people.len()).map(|k| self.own(k)).collect()
        };
        for (one, own) in self.people.iter_mut().zip(own) {
            one.off += ease(own - one.off, dt, EASE_MPS / self.radius);
            one.out -= ease(one.out, dt, EASE_MPS);
        }
    }
}

/// Move those who dance, for so many seconds.
pub(super) fn step(world: &mut World, _: &Round, dt: f64, moved: &mut BTreeSet<ActorId>) {
    let ring = &mut world.evening.ring;
    ring.clock += dt;
    let Some(set) = &mut ring.set else {
        return;
    };
    set.settle(dt);
    let (turn, out) = set.now_at(ring.clock + TICK_S);
    let people = set.people.iter();
    let people = people.map(|one| (one.who.clone(), spot(turn + one.off, out + one.out)));
    let people: Vec<(ActorId, Spot)> = people.collect();
    for (who, spot) in people {
        if world.is_player(&who) {
            continue;
        }
        let Some(character) = world.characters.get_mut(&who) else {
            continue;
        };
        character.state.position_m = spot.at;
        character.state.facing_yaw = spot.yaw();
        character.state.movement = None;
        send(world, Part::Ring, &who, spot);
        moved.insert(who);
    }
}

/// The three that they can dance to, in the order of this evening. Two belong to each time.
fn tunes(night: i64, nth: usize) -> Vec<Tune> {
    let mut all = dances::TUNES;
    all.rotate_left((lot(night, "the first dance") * 3.0) as usize);
    if lot(night, "the other way round") < 0.5 {
        all.reverse();
    }
    // None of them is the last of one time and the first of the next.
    [2 * nth, 2 * nth + 1].map(|k| all[k % all.len()]).into()
}

/// Who of the guests could get up now. They are where they belong, have nothing in hand, and are old
/// enough to be up so late.
fn could_dance(world: &World, round: &Round, moment: &Moment) -> Vec<ActorId> {
    let guests = world.evening.sent_by(Part::Guests);
    let guests = guests.filter(|(who, spot)| {
        who.as_str() != MINDS_THE_GAMES && world.evening.place(who) == Some(*spot) && is_there(world, who)
    });
    let mut all: Vec<ActorId> = guests.map(|(who, _)| who.clone()).collect();
    let tells = world.characters.get_key_value(STORYTELLER);
    all.extend(tells.and_then(|(who, character)| {
        let sits = ox_room::inside(character.position_m()) && !character.is_walking();
        (sits && world.evening.place(who).is_none()).then(|| who.clone())
    }));
    all.retain(|who| {
        ale::is_grown(world, who)
            && moment.talks.as_ref() != Some(who)
            && round.has_a_moment(world, who, moment.time)
    });
    all
}

/// The stand that is nearest to where somebody comes from, of those that are free.
fn free_stand(world: &World, who: &ActorId) -> Option<Spot> {
    let at = world.characters.get(who)?.position_m();
    let free = |spot: &&Spot| world.evening.kept_for(**spot).is_none();
    let far = |spot: &Spot| spot.at.distance(at);
    let stands = DANCE_STANDS.iter().filter(free);
    stands.min_by(|a, b| far(a).total_cmp(&far(b))).copied()
}

/// Whoever has been sent to dance and has not taken a hand yet.
fn coming(world: &World) -> Vec<ActorId> {
    let Some(set) = &world.evening.ring.set else {
        return Vec::new();
    };
    let asks = set.asks.as_ref().filter(|asks| !asks.taken);
    let sent = world.evening.sent_by(Part::Ring).map(|(who, _)| who);
    sent.filter(|who| {
        Company::of(who) != Some(Company::Ox)
            && set.place_of(who).is_none()
            && asks.is_none_or(|asks| asks.who != **who)
    })
    .cloned()
    .collect()
}

fn has_player(world: &World, set: &Set) -> bool {
    set.people.iter().any(|one| world.is_player(&one.who))
}

/// So many of the city are in it or on the way.
fn of_the_city(world: &World) -> usize {
    let set = world.evening.ring.set.as_ref();
    let people = set.map_or(0, |set| set.people.len() - usize::from(has_player(world, set)));
    people + coming(world).len()
}

fn get_up(world: &mut World, who: &ActorId) -> bool {
    if of_the_city(world) >= MOST {
        return false;
    }
    let Some(stand) = free_stand(world, who) else {
        return false;
    };
    send(world, Part::Ring, who, stand);
    true
}

fn name(world: &World, who: &ActorId) -> String {
    world.characters.get(who).map_or_else(|| who.to_string(), |who| who.name().to_owned())
}

/// What the player calls somebody, if they know who it is.
fn known<'w>(world: &'w World, player: &ActorId, who: &ActorId) -> Option<&'w str> {
    let knows = world.characters.get(player)?.knows().contains(who);
    knows.then(|| world.characters.get(who).map(|who| who.name()))?
}

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let now = moment.now;
    let Some(hour) = hours(moment.time) else {
        if world.evening.ring != Ring::default() {
            world.evening.ring = Ring::default();
            world.music.play_for_the_ring(false, now);
        }
        return Vec::new();
    };
    let tonight = night(moment.time);
    let ring = &mut world.evening.ring;
    // The last step of the movement was less than one of them ago.
    ring.clock = ring.clock.clamp(now - TICK_S, now);
    if ring.night != Some(tonight) {
        (ring.night, ring.sets) = (Some(tonight), 0);
    }
    if ring.set.is_none() {
        ring.wants.clear();
        return call(world, round, moment, tonight, hour).into_iter().collect();
    }
    let mut lines = fall_out(world, round, moment);
    lines.extend(ask(world, round, moment));
    lines.extend(go_on(world, round, moment));
    lines
}

/// Whether it is time for them to go over.
fn call(
    world: &mut World,
    round: &Round,
    moment: &Moment,
    tonight: i64,
    hour: f64,
) -> Option<String> {
    let asked = world.music.asked_to_dance();
    let nth = world.evening.ring.sets;
    let due = SETS_H.get(nth).map(|at| at + LATER_H * lot(tonight, &format!("ring {nth}")));
    let due = due.filter(|due| hour >= *due);
    if asked.is_none() && due.is_none() {
        return None;
    }
    if world.music.off || world.music.stage(Company::Ox).there().len() < 3 {
        return None;
    }
    let all = could_dance(world, round, moment).len();
    if let Some(tune) = asked {
        // The four play it where they stand if nobody would get up.
        if all < WITH_THE_PLAYER {
            return None;
        }
        world.music.leave_it_to_the_ring(moment.now);
        begin(world, vec![tune], moment.now);
        return Some(format!("they go over to dance to {}, as they were asked", tune.title()));
    }
    let late = hour - due?;
    if all < FEWEST {
        if late > WAITS_H {
            world.evening.ring.sets += 1;
            return Some(format!("only {all} could dance, and nothing comes of it"));
        }
        return None;
    }
    world.evening.ring.sets += 1;
    // After a load in the middle of the night the first ones are long over.
    if late > WAITS_H {
        return None;
    }
    let tunes = tunes(tonight, nth);
    let line = format!("they go over to dance to {}", tunes[0].title());
    begin(world, tunes, moment.now);
    Some(line)
}

fn begin(world: &mut World, tunes: Vec<Tune>, now: f64) {
    world.music.play_for_the_ring(true, now);
    world.music.make_ready(tunes[0]);
    world.evening.ring.set = Some(Set::new(tunes, now));
}

/// Whoever is wanted elsewhere, or has gone, or has to go home, lets go of the others.
fn fall_out(world: &mut World, round: &Round, moment: &Moment) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(set) = &world.evening.ring.set else {
        return lines;
    };
    let sent = world.evening.sent_by(Part::Ring);
    let sent: Vec<(ActorId, Spot)> = sent.map(|(who, spot)| (who.clone(), spot)).collect();
    let rests = set.phase != Phase::Dancing;
    for (who, spot) in sent {
        let taken = world.evening.place(&who) != Some(spot);
        // Those who sat with the guests go home with them, when a dance is over.
        let home = rests
            && Company::of(&who).is_none()
            && who.as_str() != STORYTELLER
            && world.evening.place_by(Part::Guests, &who).is_none();
        if taken || home || !round.has_a_moment(world, &who, moment.time) {
            drop_out(world, &who);
            lines.push(format!("{who} leaves the dance"));
        }
    }
    // The player can be carried off, or have gone by themselves.
    let Some(set) = &world.evening.ring.set else {
        return lines;
    };
    if let Some(nth) = set.place_of(&moment.player) {
        let (turn, out) = set.now_at(moment.now);
        let own = spot(turn + set.people[nth].off, out + set.people[nth].out);
        let far = how_far(world, &moment.player, own.at);
        // It takes them a moment to come there.
        let new = moment.now - set.steps.since < 3.0;
        if world.custody.is_held(&moment.player) || far.is_none_or(|far| far > 2.5 && !new) {
            player_leaves(world, moment);
            lines.push("the player has left the ring".into());
        }
    }
    lines
}

fn drop_out(world: &mut World, who: &ActorId) {
    let_go(world, Part::Ring, who);
    if let Some(set) = &mut world.evening.ring.set {
        set.leave(who);
        set.asks.take_if(|asks| asks.who == *who);
    }
}

/// Somebody near the player holds out a hand, once in each time that they dance.
fn ask(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let now = moment.now;
    let set = world.evening.ring.set.as_ref()?;
    if let Some(asks) = set.asks.clone() {
        let far = how_far(world, &moment.player, world.characters.get(&asks.who)?.position_m());
        let gone = far.is_none_or(|far| far > LOST_M);
        if asks.taken {
            // Whoever was asked comes, or has thought better of it.
            let late = now - asks.since > WAITS_S;
            let set = world.evening.ring.set.as_mut()?;
            if late || set.place_of(&moment.player).is_some() {
                set.asks = None;
            }
            return None;
        }
        if now - asks.since > ASKS_S || gone {
            world.evening.ring.set.as_mut()?.asks = None;
            let goes = get_up(world, &asks.who);
            if !goes {
                let_go(world, Part::Ring, &asks.who);
            }
            return Some(format!("{} has held out a hand for nothing", asks.who));
        }
        // They go on looking at the player.
        let (me, them) = (&world.characters[&asks.who], &world.characters[&moment.player]);
        let to = facing(me.position_m(), them.position_m());
        send(world, Part::Ring, &asks.who, to);
        return None;
    }
    let waits = matches!(set.phase, Phase::Gathering | Phase::Hands);
    if set.asked || !waits || now - set.since < ASKS_AFTER_S || has_player(world, set) {
        return None;
    }
    let who = nearest_to_ask(world, round, moment)?;
    holds_out(world, moment, &who);
    Some(format!("{who} holds out a hand to the player"))
}

/// Somebody stands where they are, with their face to somebody else.
fn facing(at: Vec3, to: Vec3) -> Spot {
    Spot {
        at,
        // To a tenth of a turn of a minute's hand, so that it does not change with every breath.
        looks: (at.x - to.x).atan2(at.z - to.z).to_degrees().round(),
        seat: None,
    }
}

fn holds_out(world: &mut World, moment: &Moment, who: &ActorId) {
    let from = world.characters[who].position_m();
    let to = world.characters[&moment.player].position_m();
    send(world, Part::Ring, who, facing(from, to));
    let asks = Asks {
        who: who.clone(),
        since: moment.now,
        taken: false,
    };
    if let Some(set) = &mut world.evening.ring.set {
        (set.asks, set.asked) = (Some(asks), true);
    }
    let name = known(world, &moment.player, who).map_or_else(
        || {
            let man = world.characters[who].lore().is_some_and(|lore| lore.gender == "m");
            if man { "A man" } else { "A woman" }.to_owned()
        },
        str::to_owned,
    );
    let sits = world.evening.seats.player.is_some();
    let gets_up = if sits { "gets up and " } else { "" };
    tell_player(world, format!("{name} {gets_up}holds out a hand to you."));
    // What they say to it is their own.
    wants_a_word(world, who);
}

/// Whether the player has their hands full with something else of the evening, which has the same key.
fn player_is_busy(world: &World, player: &ActorId) -> bool {
    let games = shove::chances(world, player);
    world.custody.is_held(player) || games.iter().any(|chance| chance.key == Key::E)
}

fn nearest_to_ask(world: &World, round: &Round, moment: &Moment) -> Option<ActorId> {
    let player = &moment.player;
    if !super::player_is_in(world, player) || player_is_busy(world, player) {
        return None;
    }
    let space = crate::neighbours::space_of(world, player);
    let far = |who: &ActorId| how_far(world, player, world.characters[who].position_m());
    // Or somebody who passes on the way to the floor.
    could_dance(world, round, moment)
        .into_iter()
        .chain(coming(world))
        .filter(|who| crate::neighbours::space_of(world, who) == space)
        .filter_map(|who| Some((far(&who).filter(|far| *far <= ASKS_M)?, who)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, who)| who)
}

/// From one thing to the next.
fn go_on(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let now = moment.now;
    let set = world.evening.ring.set.as_ref()?;
    let gone = now - set.since;
    match set.phase {
        Phase::Called => {
            if world.music.stage(Company::Ox).playing().is_some() {
                return None;
            }
            world.evening.ring.set.as_mut()?.goes_on_to(Phase::Gathering, now);
            if super::player_is_in(world, &moment.player) {
                tell_player(
                    world,
                    "The four of the house take what they play on and go over to the dance hall. People \
                     get up after them.",
                );
            }
            None
        }
        Phase::Gathering => {
            the_four(world, round, moment);
            guests_get_up(world, round, moment);
            arrive(world, moment);
            let set = world.evening.ring.set.as_mut()?;
            if set.people.len() >= 2 {
                set.goes_on_to(Phase::Hands, now);
            } else if gone > OFF_S {
                part(world, moment);
                return Some("nobody comes to dance".into());
            }
            None
        }
        Phase::Hands => {
            the_four(world, round, moment);
            guests_get_up(world, round, moment);
            arrive(world, moment);
            strike_up(world, round, moment)
        }
        Phase::Dancing => dance(world, moment),
        Phase::Parting => {
            if gone < PARTS_S {
                return None;
            }
            let sent = world.evening.sent_by(Part::Ring);
            let sent: Vec<ActorId> = sent.map(|(who, _)| who.clone()).collect();
            for who in &sent {
                let_go(world, Part::Ring, who);
            }
            world.evening.ring.set = None;
            world.music.play_for_the_ring(false, now);
            Some("the dance is over".into())
        }
    }
}

/// The four go to the platform, each as soon as they can.
fn the_four(world: &mut World, round: &Round, moment: &Moment) {
    for (place, spot) in PLATFORM.iter().zip(DANCE_PLATFORM) {
        let who = ActorId::from_raw(place.who);
        if world.characters.contains_key(&who)
            && world.evening.place_by(Part::Ring, &who).is_none()
            && moment.talks.as_ref() != Some(&who)
            && round.has_a_moment(world, &who, moment.time)
        {
            send(world, Part::Ring, &who, spot);
        }
    }
}

/// The guests get up to dance: first those who do not sit with the player, and those only when the
/// player comes along or there would be too few.
fn guests_get_up(world: &mut World, round: &Round, moment: &Moment) {
    let Some(set) = &world.evening.ring.set else {
        return;
    };
    let asked = set.asked || moment.now - set.since > WAITS_TO_ASK_S;
    let player = has_player(world, set) || set.asks.as_ref().is_some_and(|asks| asks.taken);
    let waits = set.asks.as_ref().is_some_and(|asks| !asks.taken);
    let begun = set.phase != Phase::Gathering && set.turn != 0.0;
    let wants = std::mem::take(&mut world.evening.ring.wants);
    let mut all = could_dance(world, round, moment);
    let company: Vec<ActorId> = seats::company(world).into_iter().cloned().collect();
    let middle = middle();
    all.sort_by(|a, b| {
        let far = |who| how_far(world, who, middle).unwrap_or(f64::INFINITY);
        far(a).total_cmp(&far(b))
    });
    for who in all {
        let of_the_table = company.contains(&who);
        let few = asked && !waits && of_the_city(world) < FEWEST;
        // After the first dance only those come who want to.
        let gets_up = wants.contains(&who) || !begun && (!of_the_table || player || few);
        if gets_up {
            get_up(world, &who);
        }
    }
}

/// Whoever has come to a stand takes the others by the hand.
fn arrive(world: &mut World, moment: &Moment) {
    let here = coming(world);
    let here: Vec<ActorId> = here.into_iter().filter(|who| is_there(world, who)).collect();
    for who in here {
        let at = world.characters[&who].position_m();
        if let Some(set) = &mut world.evening.ring.set {
            set.enter(&who, at, moment.now);
            set.since = moment.now;
        }
    }
}

/// How many of the four are on the platform with their hands free, the fiddler among them.
fn ready_to_play(world: &World, round: &Round, moment: &Moment) -> usize {
    let ready = round.players_ready(world, moment.talks.as_ref());
    let up = ready.iter().filter(|(_, place)| PLATFORM.iter().any(|own| std::ptr::eq(own, *place)));
    let up: Vec<&ActorId> = up.map(|(who, _)| who).collect();
    if up.iter().any(|who| who.as_str() == FIDDLER) { up.len() } else { 0 }
}

/// Before a dance, hand in hand.
fn strike_up(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let now = moment.now;
    if let Some(playing) = world.music.stage(Company::Ox).playing().cloned() {
        let set = world.evening.ring.set.as_mut()?;
        if dances::of(playing.tune).is_none() {
            part(world, moment);
            return Some("the four play something else".into());
        }
        if playing.cut.is_some() {
            return None;
        }
        set.plays = Some((playing.tune, playing.began));
        (set.cut, set.struck) = (None, None);
        set.per_m = 1.0 / wide(set.people.len());
        set.tunes.retain(|tune| *tune != playing.tune);
        let laughs = set.steps.laughs;
        set.steps = Steps {
            since: playing.began,
            laughs,
            ..Steps::default()
        };
        set.steps.next = first_stamp(set, playing.began);
        set.goes_on_to(Phase::Dancing, now);
        let count = set.people.len();
        return Some(format!("{count} dance to {}", playing.tune.title()));
    }
    let set = world.evening.ring.set.as_ref()?;
    let gone = now - set.since;
    if let Some(struck) = set.struck {
        // Somebody spoke, or the four were led away.
        if now - struck > 30.0 {
            part(world, moment);
            return Some("the four do not begin, and it is off".into());
        }
        return None;
    }
    let Some(&tune) = set.tunes.first() else {
        part(world, moment);
        return None;
    };
    let waits = match &set.asks {
        Some(_) => true,
        // Somebody may still come by who asks.
        None => !set.asked && gone < WAITS_TO_ASK_S && super::player_is_in(world, &moment.player),
    };
    let first = set.turn == 0.0;
    let late = gone > COMES_S;
    let on_the_way = coming(world);
    let settled = gone >= if first { SETTLES_S } else { BETWEEN_S };
    let count = of_the_city(world) - on_the_way.len();
    let few = count < if has_player(world, set) { WITH_THE_PLAYER } else { FEWEST };
    let four = ready_to_play(world, round, moment);
    let begins = settled && !waits && !few && (on_the_way.is_empty() || late);
    if begins && (four == PLATFORM.len() || four >= 2 && gone > 12.0) {
        for who in on_the_way {
            let_go(world, Part::Ring, &who);
        }
        world.music.strike_up(tune, now);
        world.evening.ring.set.as_mut()?.struck = Some(now);
    } else if gone > OFF_S || few && on_the_way.is_empty() && settled && !waits && gone > 20.0 {
        part(world, moment);
        return Some(format!("only {count} are there to dance, and it is off"));
    } else {
        world.music.make_ready(tune);
    }
    None
}

/// The first stamp that is asked of the player who has come in at `from`.
fn first_stamp(set: &Set, from: f64) -> usize {
    let Some((tune, began)) = set.plays else {
        return 0;
    };
    let stamps = dances::of(tune).map_or(&[][..], |dance| dance.stamps());
    stamps.partition_point(|at| began + at < from + FINDS_IT_S)
}

fn dance(world: &mut World, moment: &Moment) -> Option<String> {
    let now = moment.now;
    let set = world.evening.ring.set.as_ref()?;
    let (tune, began) = set.plays?;
    let playing = world.music.stage(Company::Ox).playing();
    let goes_on = playing.filter(|playing| (playing.tune, playing.began) == (tune, began));
    if let Some(playing) = goes_on {
        let cut = playing.cut;
        world.evening.ring.set.as_mut()?.cut = cut;
        if cut.is_none() && dances::of(tune).is_some() {
            count_what_was_missed(world, moment);
        }
        return None;
    }
    let line = format!("the dance to {} is done", tune.title());
    remember(world, moment);
    let set = world.evening.ring.set.as_mut()?;
    let pose = pose(set.plays, set.cut, now);
    set.turn += pose.side * set.per_m;
    (set.plays, set.cut) = (None, None);
    let player = set.place_of(&moment.player).is_some();
    let (hits, misses) = (set.steps.hits, set.steps.misses);
    if set.tunes.is_empty() {
        part(world, moment);
    } else {
        set.goes_on_to(Phase::Hands, now);
    }
    if player && hits + misses >= 4 {
        let said = match f64::from(hits) / f64::from(hits + misses) {
            share if share > 0.85 => "You came down with the others every time, and they shout for it.",
            share if share > 0.5 => "You stamped with the others more often than not.",
            _ => "You will have to practise. They clap you on the back all the same.",
        };
        tell_player(world, said);
    }
    Some(format!("{line}; the player stamped {hits} in time and missed {misses}"))
        .filter(|_| player)
        .or(Some(line))
}

/// They let go of each other. The four go back to the room, and the others when they have stepped back.
fn part(world: &mut World, moment: &Moment) {
    if let Some(set) = &world.evening.ring.set
        && set.place_of(&moment.player).is_some()
    {
        player_leaves(world, moment);
    }
    for place in &PLATFORM {
        let_go(world, Part::Ring, &ActorId::from_raw(place.who));
    }
    for who in coming(world) {
        let_go(world, Part::Ring, &who);
    }
    let Some(set) = &mut world.evening.ring.set else {
        return;
    };
    if let Some(asks) = set.asks.take()
        && set.place_of(&asks.who).is_none()
    {
        let_go(world, Part::Ring, &asks.who);
    }
    if let Some(set) = &mut world.evening.ring.set {
        set.goes_on_to(Phase::Parting, moment.now);
    }
}

fn player_leaves(world: &mut World, moment: &Moment) {
    remember(world, moment);
    if let Some(set) = &mut world.evening.ring.set {
        set.leave(&moment.player);
        set.steps = Steps {
            laughs: set.steps.laughs,
            ..Steps::default()
        };
    }
}

/// Those who have had the player by the hand for a while know it the next time.
fn remember(world: &mut World, moment: &Moment) {
    let Some(set) = &world.evening.ring.set else {
        return;
    };
    let Some(nth) = set.place_of(&moment.player).filter(|_| set.plays.is_some()) else {
        return;
    };
    if moment.now - set.steps.since < DANCED_S || set.people.len() < 2 {
        return;
    }
    let with: BTreeSet<ActorId> = set.beside(nth).into_iter().cloned().collect();
    for who in with {
        happened(world, &who, Happened::Danced);
    }
}

/// Whoever stands still when the others stamp has missed it too.
fn count_what_was_missed(world: &mut World, moment: &Moment) {
    let Some(set) = &mut world.evening.ring.set else {
        return;
    };
    if set.place_of(&moment.player).is_none() {
        return;
    }
    let Some((tune, began)) = set.plays else {
        return;
    };
    let stamps = dances::of(tune).map_or(&[][..], |dance| dance.stamps());
    let over = moment.now - began - IN_TIME_S - HEARS_LATE_S;
    let gone = stamps.partition_point(|at| *at < over);
    let missed = gone.saturating_sub(set.steps.next);
    if missed > 0 {
        set.steps.next = gone;
        set.steps.misses += missed as u32;
        set.steps.row += missed as u32;
        if set.steps.row >= 2 {
            laugh(world, moment.now, "Everybody stamps but you, and they laugh.");
        }
    }
}

fn laugh(world: &mut World, now: f64, line: &str) {
    let Some(set) = &mut world.evening.ring.set else {
        return;
    };
    let steps = &mut set.steps;
    if steps.laughs > 0 && (0.0..LAUGHS_S).contains(&(now - steps.laughed)) {
        return;
    }
    (steps.laughs, steps.laughed) = (steps.laughs + 1, now);
    tell_player(world, line);
}

/// The player stamps.
fn stamp(world: &mut World, moment: &Moment) -> Result<String, ActionError> {
    let said = Ok("the player stamps".to_owned());
    let Some(set) = &mut world.evening.ring.set else {
        return said;
    };
    let Some((tune, began)) = set.plays.filter(|_| set.cut.is_none()) else {
        return said;
    };
    let t = moment.now - began - HEARS_LATE_S;
    let Some((nth, late)) = dances::of(tune).and_then(|dance| dance.nearest_stamp(t)) else {
        return said;
    };
    let steps = &mut set.steps;
    if late.abs() <= IN_TIME_S {
        // Twice for one of them is once.
        if nth >= steps.next {
            (steps.next, steps.hits, steps.row) = (nth + 1, steps.hits + 1, 0);
        }
        return Ok("the player stamps in time".into());
    }
    if nth >= steps.next && late.abs() < MEANT_S {
        steps.next = nth + 1;
    }
    steps.misses += 1;
    steps.row += 1;
    let line = match late {
        late if late.abs() >= MEANT_S => "You stamp all alone, and the ring laughs.",
        late if late < 0.0 => "You stamp too soon, and they laugh.",
        _ => "You stamp too late, and they laugh.",
    };
    laugh(world, moment.now, line);
    Ok("the player stamps out of time".into())
}

/// Who would be beside the player if they stepped into the ring here.
fn way_in<'w>(world: &'w World, player: &ActorId) -> Option<&'w ActorId> {
    let ring = &world.evening.ring;
    let set = ring.set.as_ref()?;
    let may = matches!(set.phase, Phase::Hands | Phase::Dancing)
        && set.people.len() >= 2
        && set.place_of(player).is_none()
        && world.evening.seats.player.is_none()
        && !world.custody.is_held(player)
        && seats::is_in(world, player, Room::Dance);
    if !may {
        return None;
    }
    let (turn, out) = set.now_at(ring.clock);
    let at = world.characters.get(player)?.position_m();
    if (polar(at).1 - out).abs() > REACH_M {
        return None;
    }
    let far = |one: &&Dancer| spot(turn + one.off, out + one.out).at.distance(at);
    let near = set.people.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some(&near.who)
}

/// What the keys do about it where the player is.
pub fn chances(world: &World, player: &ActorId) -> Vec<Chance> {
    let Some(set) = &world.evening.ring.set else {
        return Vec::new();
    };
    if set.place_of(player).is_some() {
        let stamps = match set.plays {
            Some(_) => Chance::of(Key::E, EveningAct::Ring(Act::Stamp), "stamp when they do"),
            None => Chance::idle(Key::E, "they wait for the music"),
        };
        let lets_go = Chance::of(Key::P, EveningAct::Ring(Act::LetGo), "let go");
        return vec![stamps, lets_go];
    }
    let asks = set.asks.as_ref().filter(|asks| !asks.taken);
    let asks = asks.filter(|asks| {
        let at = world.characters.get(&asks.who).map(|who| who.position_m());
        at.and_then(|at| how_far(world, player, at)).is_some_and(|far| far <= HAND_M)
            && !world.custody.is_held(player)
    });
    if let Some(asks) = asks {
        let line = known(world, player, &asks.who).map_or_else(
            || "take the hand and dance".to_owned(),
            |name| format!("take {name}'s hand and dance"),
        );
        return vec![Chance::of(Key::E, EveningAct::Ring(Act::Take), line)];
    }
    let way = way_in(world, player);
    let way = way.map(|who| {
        let line = known(world, player, who).map_or_else(
            || "step into the ring".to_owned(),
            |name| format!("step into the ring beside {name}"),
        );
        Chance::of(Key::E, EveningAct::Ring(Act::Join), line)
    });
    way.into_iter().collect()
}

fn join(world: &mut World, moment: &Moment) -> Result<String, ActionError> {
    way_in(world, &moment.player).ok_or_else(|| refusal("the ring is too far off"))?;
    let at = world.characters[&moment.player].position_m();
    let now = world.evening.ring.clock;
    let set = world.evening.ring.set.as_mut().ok_or_else(|| refusal("nobody dances now"))?;
    set.enter(&moment.player, at, now);
    set.asked = true;
    if let Some(asks) = set.asks.take()
        && !asks.taken
    {
        // Whoever held out a hand has their way now, and comes after.
        set.asks = Some(Asks { taken: true, ..asks });
    }
    let laughs = set.steps.laughs;
    set.steps = Steps {
        since: moment.now,
        laughs,
        ..Steps::default()
    };
    set.steps.next = first_stamp(set, moment.now);
    if set.phase == Phase::Hands {
        set.since = moment.now;
    }
    Ok("the player steps into the ring".into())
}

pub(super) fn act(world: &mut World, moment: &Moment, act: Act) -> Result<String, ActionError> {
    let player = &moment.player;
    match act {
        Act::Take => {
            let ring = &mut world.evening.ring;
            let asks = ring.set.as_mut().and_then(|set| set.asks.as_mut());
            let asks = asks.filter(|asks| !asks.taken);
            let asks = asks.ok_or_else(|| refusal("nobody holds out a hand to you now"))?;
            (asks.taken, asks.since) = (true, moment.now);
            let who = asks.who.clone();
            world.evening.seats.player = None;
            // They go on ahead to the ring.
            if !get_up(world, &who) {
                let_go(world, Part::Ring, &who);
            }
            if way_in(world, player).is_some() {
                return join(world, moment);
            }
            let name = known(world, player, &who).unwrap_or("Whoever asked you").to_owned();
            tell_player(world, format!("{name} goes ahead to the dance hall, and looks round for you."));
            Ok(format!("the player takes the hand of {who}"))
        }
        Act::Join => join(world, moment),
        Act::Stamp => stamp(world, moment),
        Act::LetGo => {
            let set = world.evening.ring.set.as_ref();
            set.and_then(|set| set.place_of(player)).ok_or_else(|| refusal("you hold nobody by the hand"))?;
            player_leaves(world, moment);
            Ok("the player lets go".into())
        }
    }
}

/// Whoever dances, is about to, or plays for it knows that they do.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let set = world.evening.ring.set.as_ref()?;
    let tune = set.plays.map(|(tune, _)| tune.title());
    let player = set.people.iter().position(|one| world.is_player(&one.who));
    if Company::of(actor) == Some(Company::Ox) {
        world.evening.place_by(Part::Ring, actor)?;
        return Some(match tune {
            Some(tune) => format!(
                "You stand on the platform in the dance hall of The Hungry Ox and play {tune} for the \
                 ring that dances before you."
            ),
            None => "You have gone over to the platform in the dance hall of The Hungry Ox, and play for \
                     the ring as soon as it stands."
                .into(),
        });
    }
    if let Some(nth) = set.place_of(actor) {
        let beside = set.beside(nth).map(|who| identify_ids(world, actor, who));
        let mut says = match tune {
            Some(tune) => format!("You dance in the ring in the dance hall of The Hungry Ox, to {tune}."),
            None => "You stand in the ring in the dance hall of The Hungry Ox, and wait for the music."
                .to_owned(),
        };
        says += &format!(" You have {} by the left hand and {} by the right.", beside[0], beside[1]);
        if let Some(player) = player {
            let them = identify_ids(world, actor, &set.people[player].who);
            if !beside.contains(&them) {
                says += &format!(" {} is in the ring too.", cap_first(&them));
            }
            let (hits, misses) = (set.steps.hits, set.steps.misses);
            if hits + misses >= 3 {
                let does = if hits > 2 * misses {
                    "comes down with the stamps like somebody who has done it before"
                } else if hits >= misses {
                    "finds the stamps now and then"
                } else {
                    "misses most of the stamps, and people laugh, and mean no harm by it"
                };
                says += &format!(" {} {does}.", cap_first(&them));
            }
        }
        return Some(says);
    }
    if let Some(asks) = set.asks.as_ref().filter(|asks| asks.who == *actor) {
        let player = world.player_id()?;
        let them = identify_ids(world, actor, player);
        return Some(if asks.taken {
            format!(
                "{} has taken your hand, and you go ahead to the dance hall of The Hungry Ox to dance.",
                cap_first(&them)
            )
        } else {
            format!(
                "The four of the house are about to play for a ring dance in the dance hall of The \
                 Hungry Ox. You have got up and hold out your hand to {them}, to take them along."
            )
        });
    }
    if coming(world).contains(actor) {
        return Some("You are on your way to the dance hall of The Hungry Ox, to dance in the ring.".into());
    }
    may_come(world, actor).then(|| {
        "There is a ring dance in the dance hall of The Hungry Ox. The four of the house play for it on \
         the platform, and some of the guests have got up."
            .into()
    })
}

/// Whether somebody who sits in the house could get up and go over to it.
fn may_come(world: &World, actor: &ActorId) -> bool {
    let Some(set) = &world.evening.ring.set else {
        return false;
    };
    let left = set.phase == Phase::Dancing && set.tunes.is_empty();
    !matches!(set.phase, Phase::Called | Phase::Parting)
        && !left
        && set.place_of(actor).is_none()
        && world.evening.place_by(Part::Guests, actor).is_some()
        && world.evening.place_by(Part::Ring, actor).is_none()
        && actor.as_str() != MINDS_THE_GAMES
        && ale::is_grown(world, actor)
}

const DANCE: &str = "dance";
const ASK: &str = "ask_them_to_dance";
const LEAVE: &str = "leave_the_dance";

/// Whether somebody is so near the player that they can hold out a hand.
fn may_ask(world: &World, actor: &ActorId) -> bool {
    let Some(set) = world.evening.ring.set.as_ref().filter(|_| may_come(world, actor)) else {
        return false;
    };
    let Some(player) = world.player_id() else {
        return false;
    };
    let near = world.characters.get(actor).and_then(|who| how_far(world, player, who.position_m()));
    set.asks.is_none()
        && !has_player(world, set)
        && is_there(world, actor)
        && !player_is_busy(world, player)
        && near.is_some_and(|far| far <= HAND_M)
}

pub(super) fn offers(world: &World, actor: &ActorId) -> Vec<Offer> {
    let Some(set) = &world.evening.ring.set else {
        return Vec::new();
    };
    let offer = |what, does: &str| Offer {
        what,
        does: does.into(),
    };
    if set.place_of(actor).is_some() {
        return vec![offer(LEAVE, "let go and go back to your seat")];
    }
    let mut all = Vec::new();
    if may_come(world, actor) && of_the_city(world) < MOST {
        all.push(offer(DANCE, "get up and dance in the ring"));
    }
    if may_ask(world, actor) {
        all.push(offer(ASK, "hold out your hand to them and ask them to dance"));
    }
    all
}

pub(super) fn take_up(
    world: &mut World,
    actor: &ActorId,
    what: &str,
) -> Option<Result<String, ActionError>> {
    let name = name(world, actor);
    Some(Ok(match what {
        DANCE => {
            let wants = &mut world.evening.ring.wants;
            if !wants.contains(actor) {
                wants.push(actor.clone());
            }
            format!("{name} gets up to dance")
        }
        ASK => {
            let moment = Moment {
                player: world.player_id()?.clone(),
                time: world.current_time?,
                now: world.evening.ring.clock,
                talks: None,
            };
            holds_out(world, &moment, actor);
            format!("{name} holds out a hand to the stranger")
        }
        LEAVE => {
            drop_out(world, actor);
            format!("{name} leaves the dance")
        }
        _ => return None,
    }))
}

/// What the game has to know of it.
pub fn view(world: &World, player: &ActorId) -> View {
    let Some(set) = &world.evening.ring.set else {
        return View::default();
    };
    let joined = matches!(set.phase, Phase::Hands | Phase::Dancing) && set.people.len() >= 2;
    let radius = wide(set.people.len());
    let ring = joined.then(|| Hands {
        middle: middle(),
        radius,
        turn: set.turn,
        per_m: set.per_m,
        deep: deep(radius),
        dance: set.plays,
        cut: set.cut,
        people: (0..set.people.len())
            .map(|k| (set.people[k].who.clone(), set.own(k)))
            .collect(),
    });
    let asks = set.asks.as_ref().filter(|asks| !asks.taken);
    View {
        player: set.place_of(player).filter(|_| ring.is_some()),
        ring,
        asks: asks.map(|asks| asks.who.clone()),
        hits: set.steps.hits,
        laughs: set.steps.laughs,
    }
}

/// `evening ring now [tune]` has the four and seven of tonight's guests on their places in the dance
/// hall at once, `evening ring join` has the player in the ring, and `evening ring ask` has whoever is
/// near hold out a hand.
pub(super) fn stage(
    world: &mut World,
    round: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    hours(moment.time).ok_or("it is not evening")?;
    let (what, rest) = what.split_once(' ').unwrap_or((what, ""));
    match what {
        "now" => {
            let tune = if rest.is_empty() {
                Tune::TheButchersOx
            } else {
                Tune::named(rest)
                    .filter(|tune| dances::of(*tune).is_some())
                    .ok_or_else(|| format!("nobody dances to {rest:?}"))?
            };
            let tonight = night(moment.time);
            let guests = guests::plan(tonight);
            let guests = guests.keys().filter(|who| {
                who.as_str() != MINDS_THE_GAMES
                    && world.characters.contains_key(*who)
                    && ale::is_grown(world, who)
                    && moment.talks.as_ref() != Some(who)
            });
            let guests: Vec<ActorId> = guests.take(7).cloned().collect();
            if let Some(set) = &world.evening.ring.set {
                let sent: Vec<ActorId> = set.people.iter().map(|one| one.who.clone()).collect();
                for who in sent {
                    let_go(world, Part::Ring, &who);
                }
            }
            let mut rest = dances::TUNES.to_vec();
            rest.retain(|one| *one != tune);
            begin(world, vec![tune, rest[0]], moment.now);
            let four = PLATFORM.iter().map(|place| ActorId::from_raw(place.who));
            let four: Vec<(ActorId, Spot)> = four.zip(DANCE_PLATFORM).collect();
            let seated = guests.into_iter().zip(DANCE_STANDS);
            for (who, spot) in four.into_iter().chain(seated) {
                if let Some(character) = world.characters.get_mut(&who) {
                    character.state.position_m = spot.at;
                    character.state.facing_yaw = spot.yaw();
                    character.state.movement = None;
                    send(world, Part::Ring, &who, spot);
                }
            }
            if let Some(set) = &mut world.evening.ring.set {
                set.goes_on_to(Phase::Gathering, moment.now);
            }
            Ok(format!("they are there to dance to {}", tune.title()))
        }
        "ask" => {
            let who = nearest_to_ask(world, round, moment).ok_or("nobody is near who could")?;
            if world.evening.ring.set.is_none() {
                begin(world, tunes(night(moment.time), 0), moment.now);
            }
            holds_out(world, moment, &who);
            Ok(format!("{who} holds out a hand to the player"))
        }
        "join" => {
            let set = world.evening.ring.set.as_mut().ok_or("nobody dances now")?;
            world.evening.seats.player = None;
            // From outside the ring, wherever the player is in the city.
            let (turn, out) = set.now_at(moment.now);
            let off = set.people.first().map_or(0.0, |one| one.off) + PI / set.people.len().max(1) as f64;
            set.enter(&moment.player, spot(turn + off, out).at, moment.now);
            set.steps.since = moment.now;
            set.steps.next = first_stamp(set, moment.now);
            (set.asked, set.asks) = (true, None);
            Ok("the player is in the ring".into())
        }
        other => Err(format!("ring {other:?}? There are `ring now`, `ring ask` and `ring join`")),
    }
}

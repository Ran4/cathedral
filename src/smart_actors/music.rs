//! What those who play are at, for their hands and for the ears (`features/implemented/spelman.md`).
//!
//! The simulation says who plays which tune since when (`cathedral_sim::music`). The notes are in
//! `cathedral_music`, and here they are laid out so that a hand can ask where it is to be. The
//! sound is in `src/soundscape/players.rs`, and the poses are in `body/at_work/players.rs`. Both go
//! by the same clock.

use super::{
    SmartActorSet,
    local_engine::LocalEngine,
    model::{ActorId, actor_id_from_sim},
};
use bevy::prelude::*;
use cathedral_music::{DEEP, Event, GUESTS, Performance, Player, Stroke};
use cathedral_sim::music::{Company, Tune};
use std::{collections::HashSet, sync::Arc};

#[cfg(test)]
mod tests;

pub(super) fn install(app: &mut App) {
    app.init_resource::<NowPlaying>().add_systems(
        PostUpdate,
        follow_music.in_set(SmartActorSet::ReconcileMirror),
    );
}

/// The same company as those who wrote the notes call it.
pub(crate) fn scored(company: Company) -> cathedral_music::Company {
    match company {
        Company::Ox => cathedral_music::Company::Band,
        Company::Wheel => cathedral_music::Company::Alone,
    }
}

pub(crate) fn notes_of(tune: Tune) -> cathedral_music::Tune {
    cathedral_music::Tune::from_id(&tune.id()).expect("every tune has notes")
}

/// A tune that is being played, by the clock of the game.
#[derive(Clone)]
pub(crate) struct Piece {
    pub(crate) tune: Tune,
    /// When it began by the clock of the city, which tells it from the same tune another time.
    pub(crate) since: f64,
    pub(crate) began: f64,
    /// When they broke it off.
    pub(crate) cut: Option<f64>,
    pub(crate) score: Arc<Score>,
}

impl Piece {
    /// The notes, and how far into them it is. Whoever broke it off stays where they stopped.
    pub(crate) fn at(&self, now: f64) -> (&Score, f32) {
        let t = (now - self.began) as f32;
        let cut = self.cut.map_or(f32::MAX, |cut| (cut - self.began) as f32);
        (&self.score, t.min(self.score.round_after(cut)))
    }

    /// Whether they have their instruments up for it, from just before the first note of it.
    pub(crate) fn is_on(&self, now: f64) -> bool {
        let t = now - self.began;
        self.cut.is_none() && t > -1.0 && t < self.tune.seconds() - 0.3
    }
}

/// What both companies are at now.
#[derive(Resource, Default)]
pub(crate) struct NowPlaying {
    /// As in [`Company::ALL`].
    pub(crate) pieces: [Option<Piece>; 2],
    /// What they will play next, as far as anybody knows.
    pub(crate) coming: [Option<Tune>; 2],
    /// Who can play or sing along now and does not only stand there.
    pub(crate) ready: HashSet<ActorId>,
    /// How far the clock of the city was ahead of that of the host in the last frame.
    offset: f64,
    /// Whether the two went apart in this one: the city stands still behind the opening picture and
    /// in a dream, and in a night of sleep hours of it pass. No sound can keep step with it then.
    pub(crate) adrift: bool,
    /// Who in the room of the Ox has which voice of the guests in this tune.
    pub(crate) guests: Guests,
}

pub(crate) type Guests = [Option<ActorId>; GUESTS as usize];

/// Gives the voices of the guests to those who are `here`, each with whether it is a man. Whoever
/// `had` one keeps it, and the others go to people from all over the room.
fn give_voices(had: &Guests, here: &[(ActorId, bool)]) -> Guests {
    let mut voices = had.clone();
    for (men, range) in [(true, 0..usize::from(DEEP)), (false, usize::from(DEEP)..had.len())] {
        let voices = &mut voices[range];
        let mut others: Vec<&ActorId> = here.iter().filter(|(_, man)| *man == men).map(|(id, _)| id).collect();
        for voice in voices.iter_mut() {
            let place = others.iter().position(|id| voice.as_ref() == Some(*id));
            match place {
                Some(place) => drop(others.remove(place)),
                None => *voice = None,
            }
        }
        let free: Vec<_> = voices.iter_mut().filter(|voice| voice.is_none()).collect();
        let all = free.len().min(others.len());
        for (k, voice) in free.into_iter().take(all).enumerate() {
            *voice = Some(others[k * others.len() / all].clone());
        }
    }
    voices
}

impl NowPlaying {
    /// What to add to the clock of the game for that of the city.
    pub(crate) fn offset(&self) -> f64 {
        self.offset
    }

    pub(crate) fn piece(&self, company: Company) -> Option<&Piece> {
        self.pieces[company as usize].as_ref()
    }

    /// The tune to which the boy on the market dances, while Colm Sedge plays.
    pub(crate) fn danced_to(&self) -> Option<&Piece> {
        let wheel = ActorId(cathedral_sim::round::players::WHEEL.into());
        self.of(&wheel)
    }

    /// The tune that this one plays now.
    pub(crate) fn of(&self, id: &ActorId) -> Option<&Piece> {
        let company = Company::of(&cathedral_sim::ActorId::from_raw(&*id.0))?;
        let piece = self.piece(company)?;
        (piece.cut.is_none() && self.ready.contains(id)).then_some(piece)
    }
}

/// Reads what the city says in every frame, so that the sound and the hands are together.
pub(crate) fn follow_music(
    time: Res<Time>,
    engine: NonSend<LocalEngine>,
    mut now: ResMut<NowPlaying>,
) {
    let elapsed = time.elapsed_secs_f64();
    let Some((music, offset)) = engine.music() else {
        if now.pieces.iter().any(Option::is_some) || !now.ready.is_empty() {
            *now = NowPlaying::default();
        }
        return;
    };
    let now = &mut *now;
    now.adrift = (offset - now.offset).abs() > 1e-6;
    now.offset = offset;
    let mut begins = false;
    for (k, company) in Company::ALL.into_iter().enumerate() {
        let stage = music.stage(company);
        now.coming[k] = stage.coming().filter(|_| !stage.there().is_empty());
        let piece = &mut now.pieces[k];
        let Some(playing) = stage.playing() else {
            *piece = None;
            continue;
        };
        let (began, cut) = (playing.began - offset, playing.cut.map(|cut| cut - offset));
        match piece {
            Some(piece) if piece.tune == playing.tune && piece.since == playing.began => {
                (piece.began, piece.cut) = (began, cut);
            }
            _ => {
                let score = Arc::new(Score::new(playing.tune, company));
                let (tune, since) = (playing.tune, playing.began);
                *piece = Some(Piece { tune, since, began, cut, score });
                begins |= company == Company::Ox;
            }
        }
    }
    let ready = engine.players_ready(elapsed);
    now.ready.clear();
    now.ready.extend(ready.iter().map(actor_id_from_sim));
    if now.piece(Company::Ox).is_some() {
        let here = engine.ox_singers(elapsed).into_iter();
        let here: Vec<_> = here.map(|(id, man)| (actor_id_from_sim(&id), man)).collect();
        // Nobody takes over in the middle of a tune from somebody who has left.
        if begins {
            now.guests = give_voices(&now.guests, &here);
        }
        now.ready.extend(here.into_iter().map(|(id, _)| id));
    }
}

/// The strokes of one kind in a part, by time.
struct Strokes(Vec<Event>);

impl Strokes {
    fn of(part: &[Event], is: impl Fn(Stroke) -> bool) -> Self {
        Self(part.iter().filter(|event| is(event.stroke)).copied().collect())
    }

    /// The strings of a chord sound one after the other, but the hand goes over them once.
    fn of_the_hand(mut self) -> Self {
        const APART_S: f32 = 0.11;
        let mut last = f32::NEG_INFINITY;
        self.0.retain(|event| {
            let own = event.at - last >= APART_S;
            if own {
                last = event.at;
            }
            own
        });
        self
    }

    /// The last one that has begun, and the next.
    fn around(&self, t: f32) -> [Option<&Event>; 2] {
        let next = self.0.partition_point(|event| event.at <= t);
        [next.checked_sub(1).map(|last| &self.0[last]), self.0.get(next)]
    }

    /// How far what hits is raised, from 0 as it lands to 1. It is down for no more than an
    /// instant, and before a long rest it comes only half the way up.
    fn raised(&self, t: f32) -> f32 {
        let [last, next] = self.around(t);
        let since = last.map_or(9.0, |last| t - last.at);
        let until = next.map_or(9.0, |next| next.at - t);
        let falls = smooth(until / 0.085);
        let high = 0.45 + 0.55 * smooth(1.0 - (until - 0.35) / 0.35);
        let strong = next.map_or(0.5, |next| 0.55 + 0.6 * next.loud.min(1.0));
        smooth((since - 0.012) / 0.16) * falls * high * strong.min(1.0)
    }

    /// Whether there is nothing to do for a while, from 0 to 1.
    fn rests(&self, t: f32) -> f32 {
        let [last, next] = self.around(t);
        let since = last.map_or(9.0, |last| t - last.at - last.len.min(0.6));
        let until = next.map_or(9.0, |next| next.at - t);
        smooth((since - 0.5) / 0.7) * smooth((until - 0.3) / 0.7)
    }

    /// Which note it is, with the way from the last one to it, in semitones.
    fn note(&self, t: f32) -> f32 {
        let next = self.0.partition_point(|event| event.at - 0.03 <= t);
        let Some(now) = next.checked_sub(1) else {
            return self.0.first().map_or(69.0, |event| event.midi as f32);
        };
        let from = self.0[now.saturating_sub(1)].midi as f32;
        let to = self.0[now].midi as f32;
        from + (to - from) * smooth((t + 0.03 - self.0[now].at) / 0.07)
    }
}

/// From 0 to 1 and no further, with soft ends.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A tune as the hands of those who play it need it. All times count from its beginning.
pub(crate) struct Score {
    pub(crate) notes: Performance,
    /// Where the bow is at each of its turns, from -1 by the tip to 1 by the hand.
    bow: Vec<[f32; 2]>,
    bowed: Strokes,
    drum: Strokes,
    plucked: Strokes,
    shakes: Strokes,
    jerks: Strokes,
    sung: Strokes,
    round: f32,
}

/// So long the wheel of a hurdy-gurdy takes to go round, or nearly so: it has gone round whole
/// when the tune ends, and the next one begins where it stopped.
const ROUND_S: f32 = 0.82;

impl Score {
    pub(crate) fn new(tune: Tune, company: Company) -> Self {
        let notes = Performance::new(notes_of(tune), scored(company));
        let lead = match company {
            Company::Ox => notes.part(Player::Fiddle),
            Company::Wheel => notes.part(Player::HurdyGurdy),
        };
        let bowed = Strokes::of(lead, |stroke| matches!(stroke, Stroke::Bow { .. }));
        let drums = notes.part(Player::PipeAndTabor);
        let singer = notes.part(Player::Singer);
        let gittern = notes.part(Player::Gittern);
        Self {
            bow: bow_path(&bowed.0),
            drum: Strokes::of(drums, |stroke| stroke == Stroke::Drum),
            plucked: Strokes::of(gittern, |stroke| stroke == Stroke::Pluck).of_the_hand(),
            shakes: Strokes::of(singer, |stroke| stroke == Stroke::Shake),
            sung: Strokes::of(singer, |stroke| stroke == Stroke::Sing),
            jerks: Strokes::of(lead, |stroke| stroke == Stroke::Jerk),
            bowed,
            round: notes.seconds / (notes.seconds / ROUND_S).round(),
            notes,
        }
    }

    /// Where the bow is on the strings, from -1 by its tip to 1 by the hand.
    pub(crate) fn bow(&self, t: f32) -> f32 {
        let next = self.bow.partition_point(|[at, _]| *at <= t);
        let Some(last) = next.checked_sub(1) else {
            return self.bow.first().map_or(0.0, |[_, place]| *place);
        };
        let [from, a] = self.bow[last];
        let Some(&[to, b]) = self.bow.get(next) else {
            return a;
        };
        a + (b - a) * smooth((t - from) / (to - from).max(1e-3))
    }

    /// The note under the bow or the key, in semitones as a key is.
    pub(crate) fn fingered(&self, t: f32) -> f32 {
        self.bowed.note(t)
    }

    /// Whether the bow is off the strings for a while, or the keys are let be.
    pub(crate) fn bow_rests(&self, t: f32) -> f32 {
        self.bowed.rests(t)
    }

    /// How high the stick is over the drum.
    pub(crate) fn stick(&self, t: f32) -> f32 {
        self.drum.raised(t)
    }

    pub(crate) fn drum_rests(&self, t: f32) -> f32 {
        self.drum.rests(t)
    }

    /// Where the quill is over the strings, from -1 above them all to 1 below them, and whether it
    /// has nothing to do.
    pub(crate) fn quill(&self, t: f32) -> [f32; 2] {
        let next = self.plucked.0.partition_point(|event| event.at - 0.05 <= t);
        let side = |k: usize| if k.is_multiple_of(2) { -1.0 } else { 1.0 };
        let over = match next.checked_sub(1) {
            None => 1.0,
            Some(now) => {
                let part = smooth((t + 0.05 - self.plucked.0[now].at) / 0.10);
                side(now + 1) + (side(now) - side(now + 1)) * part
            }
        };
        [over, self.plucked.rests(t)]
    }

    pub(crate) fn chord(&self, t: f32) -> f32 {
        self.plucked.note(t)
    }

    /// How high the right hand of the singer is over the skin of the timbrel. It rings at every
    /// stroke of it.
    pub(crate) fn tap(&self, t: f32) -> f32 {
        self.shakes.raised(t).max(self.shakes.rests(t) * 0.7)
    }

    /// How the timbrel shakes from the hand, from -1 to 1.
    pub(crate) fn shake(&self, t: f32) -> f32 {
        let [last, _] = self.shakes.around(t);
        let Some(last) = last else { return 0.0 };
        let since = t - last.at;
        let dies = (-since / 0.10).exp().max(if since < last.len { 0.4 } else { 0.0 });
        dies * (since * 46.0).sin()
    }

    /// Whether she sings, from 0 to 1.
    pub(crate) fn sings(&self, t: f32) -> f32 {
        1.0 - self.sung.rests(t)
    }

    /// When the wheel has next gone round whole.
    fn round_after(&self, t: f32) -> f32 {
        (t / self.round).ceil() * self.round
    }

    /// How far the crank has gone round. It goes on all the time, a little ahead where it is jerked.
    pub(crate) fn crank(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, self.notes.seconds);
        let ahead = self.jerks.around(t)[0].map_or(0.0, |jerk| {
            let since = t - jerk.at;
            0.55 * smooth(since / 0.06) * (1.0 - smooth((since - 0.06) / 0.30))
        });
        t / self.round * std::f32::consts::TAU + ahead
    }

    /// How many bars of it have been played.
    pub(crate) fn bar(&self, t: f32) -> f32 {
        let bars = &self.notes.bars;
        let next = bars.partition_point(|at| *at <= t);
        match (next.checked_sub(1), bars.get(next)) {
            (Some(last), Some(to)) => {
                last as f32 + (t - bars[last]) / (to - bars[last]).max(1e-3)
            }
            (Some(last), None) => {
                // The last of it dies away.
                let long = bars[last] - bars[last.saturating_sub(1)];
                last as f32 + ((t - bars[last]) / long.max(0.5)).min(1.0)
            }
            (None, _) => 0.0,
        }
    }

    /// From -1 to 1 and back in two bars, for whoever moves with it.
    pub(crate) fn sway(&self, t: f32) -> f32 {
        (self.bar(t) * std::f32::consts::PI).cos()
    }
}

/// Every note that is not tied turns the bow, and two at once are one stroke over two strings. A
/// long one takes more of it, and it comes back to the middle when it can.
fn bow_path(strokes: &[Event]) -> Vec<[f32; 2]> {
    const END: f32 = 0.95;
    const AT_ONCE_S: f32 = 0.02;
    let turns = |now: &Event, before: f32| {
        now.stroke != (Stroke::Bow { tied: true }) && now.at - before > AT_ONCE_S
    };
    let mut path: Vec<[f32; 2]> = Vec::new();
    let (mut place, mut way) = (0.75, -1.0);
    for (k, event) in strokes.iter().enumerate() {
        if path.last().is_some_and(|[before, _]| !turns(event, *before)) {
            continue;
        }
        let rest = &strokes[k + 1..];
        let next = rest.iter().find(|next| turns(next, event.at));
        let long = next.map_or(event.len, |next| next.at - event.at).clamp(0.05, 2.5);
        path.push([event.at, place]);
        let travel = (0.30 + 0.85 * long).min(1.8);
        // A stroke that would leave the bow is shorter, and one from the far end is a little longer.
        place = (place + way * travel - 0.18 * place).clamp(-END, END);
        way = -way;
        if next.is_none() {
            path.push([event.at + event.len, place]);
        }
    }
    path
}

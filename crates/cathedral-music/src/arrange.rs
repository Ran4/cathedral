//! Gives a tune out among those who play it: who has the air, who holds the
//! drone, where the drum falls. What comes out is a list of strokes in
//! seconds, and both the sound and the hands of whoever plays go by it.

use crate::Tune;
use crate::score::{self, Key, STEPS, Step, Strain};
use crate::tunes;

/// Those who play. One person has one sound, whatever they do at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Player {
    Fiddle,
    /// The pipe in the left hand and the tabor under the right.
    PipeAndTabor,
    /// The gittern, and the under voice where there is one.
    Gittern,
    /// The first voice, with a timbrel.
    Singer,
    /// One of the [`GUESTS`], where they join in. All of them have the same strokes.
    Guest(u8),
    /// The hurdy-gurdy, and the voice of whoever turns it.
    HurdyGurdy,
}

/// So many of the guests have a voice and hands of their own. The first [`DEEP`] of them are men,
/// and the others women or children.
pub const GUESTS: u8 = 7;
pub const DEEP: u8 = 4;

impl Player {
    /// What sets their loose notes apart from those of the others. The voices have sung to them, so
    /// it is not to change.
    fn number(self) -> i32 {
        match self {
            Self::Fiddle => 0,
            Self::PipeAndTabor => 1,
            Self::Gittern => 2,
            Self::Singer => 3,
            Self::Guest(_) => 4,
            Self::HurdyGurdy => 5,
        }
    }
}

/// Who is there to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Company {
    /// The four of the Hungry Ox, and the room about them.
    Band,
    /// One with a hurdy-gurdy.
    Alone,
}

impl Company {
    pub fn players(self) -> &'static [Player] {
        match self {
            Self::Band => &[
                Player::Fiddle,
                Player::PipeAndTabor,
                Player::Gittern,
                Player::Singer,
                Player::Guest(0),
                Player::Guest(1),
                Player::Guest(2),
                Player::Guest(3),
                Player::Guest(4),
                Player::Guest(5),
                Player::Guest(6),
            ],
            Self::Alone => &[Player::HurdyGurdy],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    /// A note under the bow, or under the key of a hurdy-gurdy. `tied` goes on
    /// in the same stroke.
    Bow {
        tied: bool,
    },
    /// An open string that sounds along.
    Open,
    Blow,
    /// The drum: the stick, and how the skin is hit.
    Drum,
    Pluck,
    Sing,
    Shake,
    Clap,
    /// The wheel is jerked so that the loose bridge rattles.
    Jerk,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    /// Seconds from the beginning of the performance.
    pub at: f32,
    pub len: f32,
    pub stroke: Stroke,
    /// Nought where there is no pitch.
    pub midi: i32,
    pub loud: f32,
    /// The neighbour that is touched on the way in, if any.
    pub grace: Option<i32>,
    /// What is sung, in the letters of `tunes`.
    pub syllable: &'static str,
}

pub struct Performance {
    pub tune: Tune,
    pub company: Company,
    /// Until the last sound has died away.
    pub seconds: f32,
    /// When each bar begins, for whoever moves with it.
    pub bars: Vec<f32>,
    /// By time, for each of the players.
    pub parts: Vec<(Player, Vec<Event>)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Line {
    Rest,
    /// The air itself.
    Lead,
    /// Long notes a little below the air.
    Under,
    /// The root and its fifth.
    Drone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Strum {
    Rest,
    /// One string at a time.
    Light,
    Full,
    /// The air, over the root.
    Lead,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Beat {
    None,
    Light,
    Full,
}

/// Once through a strain, and what each of them does meanwhile.
#[derive(Clone, Copy)]
pub(crate) struct Pass {
    pub strain: &'static Strain,
    pub loud: f32,
    /// Times the pace of the piece.
    pub pace: f32,
    pub fiddle: Line,
    pub pipe: Line,
    pub gittern: Strum,
    pub beat: Beat,
    /// The words, if they are sung.
    pub singer: Option<&'static str>,
    /// The notes of a second voice to the same words.
    pub second: Option<&'static str>,
    /// The guests sing along, or clap where there are no words.
    pub room: bool,
    /// Sung as a round, the second voice two bars after the first and the room
    /// two bars after that.
    pub round: bool,
}

impl Pass {
    pub const fn new(strain: &'static Strain, loud: f32) -> Self {
        Self {
            strain,
            loud,
            pace: 1.0,
            fiddle: Line::Rest,
            pipe: Line::Rest,
            gittern: Strum::Rest,
            beat: Beat::None,
            singer: None,
            second: None,
            room: false,
            round: false,
        }
    }
}

/// Before the first note, for the bow to be lifted and the breath drawn.
const LIFT: f32 = 0.25;
const TAIL: f32 = 1.6;

fn hash(a: i32, b: i32) -> u32 {
    let mut x = (a as u32).wrapping_mul(0x9e37_79b9) ^ (b as u32).wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^ (x >> 13)
}

/// From -1 to 1, the same every time.
fn chance(a: i32, b: i32) -> f32 {
    (hash(a, b) % 2001) as f32 / 1000.0 - 1.0
}

/// How the sixteenths of one pass lie in time.
struct Grid {
    from: f32,
    sixteenth: f32,
    /// The three eighths of a beat lean on the first.
    lilt: bool,
}

impl Grid {
    fn at(&self, step: i32) -> f32 {
        let beat = 3 * STEPS;
        let mut steps = step as f32;
        if self.lilt {
            let within = step.rem_euclid(beat) as f32;
            let leaning = match within {
                w if w <= 2.0 => w * 1.05,
                w if w <= 4.0 => 2.1 + (w - 2.0) * 0.98,
                w => 4.06 + (w - 4.0) * 0.97,
            };
            steps += leaning - within;
        }
        self.from + steps * self.sixteenth
    }
}

struct Desk {
    tune: i32,
    parts: Vec<(Player, Vec<Event>)>,
}

impl Desk {
    fn add(&mut self, player: Player, mut event: Event) {
        let Some((_, part)) = self.parts.iter_mut().find(|(who, _)| *who == player) else {
            return;
        };
        // Nobody is a clock. The same note always falls in the same place,
        // and a tied one goes with the note before it.
        let who = player.number() * 131 + self.tune;
        let index = part.len() as i32;
        let loose = match event.stroke {
            Stroke::Drum | Stroke::Jerk => 0.004,
            Stroke::Open => 0.0,
            Stroke::Clap => 0.018,
            _ => 0.009,
        };
        event.at = (event.at + loose * chance(who, index)).max(0.0);
        event.loud *= 1.0 + 0.07 * chance(who + 7, index);
        part.push(event);
    }
}

fn plain(at: f32, len: f32, stroke: Stroke, midi: i32, loud: f32) -> Event {
    Event {
        at,
        len,
        stroke,
        midi,
        loud,
        grace: None,
        syllable: "",
    }
}

/// The next note up in the mode.
fn above(midi: i32, key: &Key) -> i32 {
    let mut scale = [0; 7];
    for (slot, c) in scale.iter_mut().zip("CDEFGAB".chars()) {
        let natural = match c {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            _ => 11,
        };
        *slot = (natural + i32::from(key.sharps.contains(c)) - i32::from(key.flats.contains(c))
            + key.shift)
            .rem_euclid(12);
    }
    (midi + 1..midi + 4)
        .find(|m| scale.contains(&m.rem_euclid(12)))
        .unwrap_or(midi + 2)
}

/// The air on one instrument, `up` semitones from where it is written.
#[allow(clippy::too_many_arguments)]
fn air(
    desk: &mut Desk,
    player: Player,
    stroke: Stroke,
    steps: &[Step],
    grid: &Grid,
    key: &Key,
    triple: bool,
    up: i32,
    loud: f32,
) {
    let group = if triple { 3 * STEPS } else { 2 * STEPS };
    for (index, step) in steps.iter().enumerate() {
        let before = index.checked_sub(1).map(|i| steps[i]);
        let again = before.is_some_and(|b| b.midi == step.midi && b.at + b.len == step.at);
        let on_beat = step.at.rem_euclid(group) == 0;
        let long = step.len >= 2 * STEPS;
        let midi = step.midi + up;
        let touched = again || (on_beat && long && hash(step.at, step.midi).is_multiple_of(3));
        let tied = !again
            && step.at.rem_euclid(group) == group - STEPS
            && before.is_some_and(|b| b.len <= STEPS && b.at + b.len == step.at);
        let stroke = match stroke {
            Stroke::Bow { .. } => Stroke::Bow { tied },
            other => other,
        };
        let at = grid.at(step.at);
        let end = grid.at(step.at + step.len);
        let accent = if on_beat { 1.0 } else { 0.86 };
        desk.add(
            player,
            Event {
                grace: touched.then(|| above(step.midi, key) + up),
                ..plain(at, end - at, stroke, midi, loud * accent)
            },
        );
    }
}

fn sing(
    desk: &mut Desk,
    player: Player,
    steps: &[Step],
    words: &'static str,
    grid: &Grid,
    (later, up): (i32, i32),
    loud: f32,
) {
    for (step, syllable) in steps.iter().zip(words.split_whitespace()) {
        let at = grid.at(step.at + later);
        let end = grid.at(step.at + step.len + later);
        desk.add(
            player,
            Event {
                syllable,
                ..plain(at, end - at, Stroke::Sing, step.midi + up, loud)
            },
        );
    }
}

/// The note of the chord next under `midi`.
fn under(midi: i32, root: i32) -> i32 {
    (0..midi - 2)
        .rev()
        .find(|m| matches!((m - root).rem_euclid(12), 0 | 7))
        .unwrap_or(root)
}

impl Performance {
    pub fn new(tune: Tune, company: Company) -> Self {
        // A test reads every strain, so what is shipped is always well formed.
        Self::read(tune, company).unwrap_or_else(|why| panic!("{}: {why}", tune.id()))
    }

    pub(crate) fn read(tune: Tune, company: Company) -> Result<Self, String> {
        let piece = tunes::piece(tune);
        let bar = piece.eighths * STEPS;
        // Three-four time goes in quarters, six-eight in two threes.
        let slow = matches!(tune, Tune::RainOnTheReeds | Tune::Lamplighter);
        let triple = piece.eighths == 6 && !slow;
        let group = if triple { 3 * STEPS } else { 2 * STEPS };
        let mut desk = Desk {
            tune: tune as i32,
            parts: company
                .players()
                .iter()
                .map(|&player| (player, Vec::new()))
                .collect(),
        };
        let mut from = LIFT;
        let mut end = LIFT;
        let mut beats = Vec::new();
        for (number, pass) in piece.passes.iter().enumerate() {
            let (mut steps, bars) = score::notes(pass.strain.bars, &piece.key, piece.eighths)?;
            let roots = score::roots(pass.strain.roots, &piece.key)?;
            if roots.len() as i32 != 2 * bars {
                return Err(format!("{} half bars of roots, {bars} bars", roots.len()));
            }
            let sixteenth = 60.0 / (piece.pace * pass.pace) / STEPS as f32;
            if number == 0 {
                from -= steps.first().map_or(0, |s| s.at.min(0)) as f32 * sixteenth;
            }
            let grid = Grid {
                from,
                sixteenth,
                lilt: triple,
            };
            if let Some(words) = pass.singer {
                let syllables = words.split_whitespace().count();
                if syllables != steps.len() {
                    return Err(format!("{syllables} syllables, {} notes", steps.len()));
                }
            }
            beats.extend((0..bars).map(|b| grid.at(b * bar)));
            let last = number + 1 == piece.passes.len();
            if last && let Some(step) = steps.last_mut() {
                // The last note of all is held.
                step.len += 3 * STEPS;
            }
            let half = bar / 2;
            let root_at = |step: i32| roots[(step.div_euclid(half) as usize).min(roots.len() - 1)];
            let loud = pass.loud;
            let sung = pass.singer.is_some();

            // The fiddle, and the open string beside the air.
            let fiddle = Player::Fiddle;
            match pass.fiddle {
                Line::Lead => {
                    let bow = Stroke::Bow { tied: false };
                    let k = if sung { 0.7 } else { 1.0 };
                    air(
                        &mut desk,
                        fiddle,
                        bow,
                        &steps,
                        &grid,
                        &piece.key,
                        triple,
                        0,
                        loud * k,
                    );
                    for b in 0..bars {
                        let at = grid.at(b * bar);
                        let len = grid.at((b + 1) * bar) - at;
                        desk.add(fiddle, plain(at, len, Stroke::Open, piece.tonic, loud * k));
                    }
                }
                Line::Under => {
                    let mut at = 0;
                    while at < bars * bar {
                        if let Some(step) = steps.iter().find(|s| s.at <= at && at < s.at + s.len) {
                            let t = grid.at(at);
                            let midi = under(step.midi, root_at(at));
                            let len = grid.at(at + group) - t;
                            let bow = Stroke::Bow { tied: false };
                            desk.add(fiddle, plain(t, len, bow, midi, loud * 0.8));
                        }
                        at += group;
                    }
                }
                Line::Drone => {
                    for b in 0..2 * bars {
                        let at = b * half;
                        let root = root_at(at);
                        if b % 2 == 1 && root == root_at(at - 1) {
                            continue;
                        }
                        let whole = b % 2 == 0 && root_at(at + half) == root;
                        let t = grid.at(at);
                        let len = grid.at(at + if whole { bar } else { half }) - t;
                        for (midi, k) in [(root, 0.55), (root + 7, 0.5)] {
                            let bow = Stroke::Bow { tied: false };
                            desk.add(fiddle, plain(t, len, bow, midi, loud * k));
                        }
                    }
                }
                Line::Rest => {}
            }

            // The pipe, an octave over everybody, and its drum.
            if pass.pipe == Line::Lead {
                let k = if sung { 0.62 } else { 1.0 };
                air(
                    &mut desk,
                    Player::PipeAndTabor,
                    Stroke::Blow,
                    &steps,
                    &grid,
                    &piece.key,
                    triple,
                    12,
                    loud * k,
                );
            }
            // Where the stick falls, in eighths, and how hard.
            let falls: &[(i32, f32)] = match (pass.beat, piece.eighths, triple) {
                (Beat::None, ..) => &[],
                (Beat::Light, 8, _) => &[(0, 0.8), (4, 0.55), (6, 0.4)],
                (Beat::Full, 8, _) => &[(0, 1.0), (3, 0.4), (4, 0.9), (6, 0.85), (7, 0.35)],
                (Beat::Light, _, true) => &[(0, 0.75), (3, 0.5)],
                (Beat::Full, _, true) => &[(0, 1.0), (2, 0.42), (3, 0.75), (5, 0.45)],
                (Beat::Light, ..) => &[(0, 0.7)],
                (Beat::Full, ..) => &[(0, 0.9), (2, 0.4), (4, 0.5)],
            };
            for b in 0..bars {
                for &(eighth, hard) in falls {
                    let at = grid.at(b * bar + eighth * STEPS);
                    let hit = plain(at, 0.12, Stroke::Drum, 0, loud * hard);
                    desk.add(Player::PipeAndTabor, hit);
                }
                // A turn of the stick into every fourth bar.
                if pass.beat == Beat::Full && b % 4 == 3 {
                    for (k, hard) in [(1, 0.3), (2, 0.38)] {
                        let at = grid.at((b + 1) * bar - 3 * STEPS / 2 + k * STEPS / 2);
                        let hit = plain(at, 0.1, Stroke::Drum, 0, loud * hard);
                        desk.add(Player::PipeAndTabor, hit);
                    }
                }
                // The timbrel keeps the beat and sparkles between.
                let mut shake = |eighth: i32, hard: f32| {
                    let at = grid.at(b * bar + eighth * STEPS);
                    desk.add(
                        Player::Singer,
                        plain(at, 0.1, Stroke::Shake, 0, loud * hard),
                    );
                };
                match pass.beat {
                    Beat::None => {}
                    Beat::Light => shake(group / STEPS, 0.45),
                    Beat::Full => {
                        for eighth in 0..piece.eighths {
                            let beat = eighth * STEPS % group == 0;
                            if beat || eighth % 2 == 0 {
                                shake(eighth, if beat { 0.7 } else { 0.35 });
                            }
                        }
                    }
                }
            }

            // The gittern.
            for b in 0..bars {
                let mut pluck = |eighth: i32, notes: &[i32], hard: f32, spread: f32| {
                    let step = b * bar + eighth * STEPS;
                    let root = root_at(step);
                    let at = grid.at(step);
                    for (n, &note) in notes.iter().enumerate() {
                        let at = at + spread * n as f32;
                        let midi = root + note;
                        desk.add(
                            Player::Gittern,
                            plain(at, 0.9, Stroke::Pluck, midi, loud * hard),
                        );
                    }
                };
                match (pass.gittern, triple, piece.eighths) {
                    (Strum::Rest, ..) => {}
                    (Strum::Light, true, _) => {
                        pluck(0, &[0], 0.8, 0.0);
                        pluck(2, &[7], 0.5, 0.0);
                        pluck(3, &[12], 0.62, 0.0);
                        pluck(5, &[7], 0.5, 0.0);
                    }
                    (Strum::Light, false, 8) => {
                        pluck(0, &[0, 7], 0.75, 0.02);
                        pluck(2, &[12], 0.5, 0.0);
                        pluck(4, &[0, 7], 0.65, 0.02);
                        pluck(6, &[12], 0.5, 0.0);
                    }
                    (Strum::Light, false, _) => {
                        pluck(0, &[0, 7], 0.8, 0.045);
                        pluck(2, &[12], 0.5, 0.0);
                        pluck(3, &[7], 0.35, 0.0);
                        pluck(4, &[12], 0.5, 0.0);
                    }
                    (Strum::Lead, ..) => {
                        pluck(0, &[0, 7], 0.5, 0.012);
                        pluck(piece.eighths / 2, &[0, 7], 0.42, 0.012);
                    }
                    (Strum::Full, true, _) => {
                        pluck(0, &[0, 7, 12], 0.85, 0.011);
                        pluck(2, &[12, 7], 0.42, 0.008);
                        pluck(3, &[0, 7, 12], 0.7, 0.011);
                        pluck(5, &[12, 7], 0.45, 0.008);
                    }
                    (Strum::Full, false, _) => {
                        for eighth in (0..piece.eighths).step_by(2) {
                            let hard = if eighth % 4 == 0 { 0.82 } else { 0.66 };
                            pluck(eighth, &[0, 7, 12], hard, 0.012);
                            if eighth % 4 == 2 {
                                pluck(eighth + 1, &[12, 7], 0.42, 0.008);
                            }
                        }
                    }
                }
            }
            if pass.gittern == Strum::Lead {
                for step in &steps {
                    let at = grid.at(step.at);
                    let len = grid.at(step.at + step.len) - at;
                    desk.add(
                        Player::Gittern,
                        plain(at, len.max(0.3), Stroke::Pluck, step.midi, loud * 0.8),
                    );
                }
            }

            // The voices.
            if let Some(words) = pass.singer {
                sing(
                    &mut desk,
                    Player::Singer,
                    &steps,
                    words,
                    &grid,
                    (0, 0),
                    loud,
                );
                if let Some(text) = pass.second {
                    let (notes, _) = score::notes(text, &piece.key, piece.eighths)?;
                    // The under voice comes in with the bar, after the pickup.
                    let words = words
                        .split_whitespace()
                        .count()
                        .eq(&notes.len())
                        .then_some(words)
                        .ok_or_else(|| format!("the second voice has {} notes", notes.len()))?;
                    sing(
                        &mut desk,
                        Player::Gittern,
                        &notes,
                        words,
                        &grid,
                        (0, 0),
                        loud * 0.8,
                    );
                }
                if pass.round {
                    sing(
                        &mut desk,
                        Player::Gittern,
                        &steps,
                        words,
                        &grid,
                        (2 * bar, 0),
                        loud,
                    );
                }
                if pass.room {
                    let later = if pass.round { 4 * bar } else { 0 };
                    for guest in (0..GUESTS).map(Player::Guest) {
                        sing(&mut desk, guest, &steps, words, &grid, (later, -12), loud);
                    }
                }
            } else if pass.room {
                for b in 0..bars {
                    // In four time the two stamps that end every other bar,
                    // else the beat.
                    let claps: &[i32] = match piece.eighths {
                        8 if b % 2 == 1 => &[4, 6],
                        8 => &[],
                        _ => &[0, 3],
                    };
                    for &eighth in claps {
                        let at = grid.at(b * bar + eighth * STEPS);
                        for guest in (0..GUESTS).map(Player::Guest) {
                            desk.add(guest, plain(at, 0.1, Stroke::Clap, 0, loud));
                        }
                    }
                }
            }

            // Everything at once, on one wheel.
            let hurdy = Player::HurdyGurdy;
            let key_down = Stroke::Bow { tied: true };
            let k = if sung { 0.6 } else { 1.0 };
            if pass.round {
                // The wheel follows the voice, two bars behind it.
                let late: Vec<Step> = steps
                    .iter()
                    .map(|s| Step {
                        at: s.at + 2 * bar,
                        ..*s
                    })
                    .collect();
                air(
                    &mut desk,
                    hurdy,
                    key_down,
                    &late,
                    &grid,
                    &piece.key,
                    triple,
                    0,
                    loud * 0.8,
                );
            } else {
                air(
                    &mut desk,
                    hurdy,
                    key_down,
                    &steps,
                    &grid,
                    &piece.key,
                    triple,
                    0,
                    loud * k,
                );
            }
            if let Some(words) = pass.singer {
                sing(&mut desk, hurdy, &steps, words, &grid, (0, -12), loud);
            }
            let jerks: &[(i32, f32)] = match (pass.beat, piece.eighths, triple) {
                _ if slow => &[(0, 0.35)],
                (_, 8, _) => &[(0, 0.9), (3, 0.4), (4, 0.8), (6, 0.8)],
                (Beat::None, ..) => &[(0, 0.5)],
                (Beat::Light, ..) => &[(0, 0.7), (3, 0.5)],
                (Beat::Full, ..) => &[(0, 0.9), (2, 0.4), (3, 0.75), (5, 0.45)],
            };
            for b in 0..bars {
                for &(eighth, hard) in jerks {
                    let at = grid.at(b * bar + eighth * STEPS);
                    let k = if sung { 0.6 } else { 1.0 };
                    desk.add(hurdy, plain(at, 0.11, Stroke::Jerk, 0, loud * hard * k));
                }
            }

            from = grid.at(bars * bar);
            end = end.max(from);
            if let Some(step) = steps.last() {
                end = end.max(grid.at(step.at + step.len));
            }
        }
        for (_, part) in &mut desk.parts {
            part.sort_by(|a, b| a.at.total_cmp(&b.at));
        }
        Ok(Self {
            tune,
            company,
            seconds: end + TAIL,
            bars: beats,
            parts: desk.parts,
        })
    }

    pub fn part(&self, player: Player) -> &[Event] {
        self.parts
            .iter()
            .find(|(who, _)| *who == player)
            .map_or(&[], |(_, part)| part)
    }

    /// Semitone of the tonic.
    pub(crate) fn tonic(&self) -> i32 {
        tunes::piece(self.tune).tonic
    }
}

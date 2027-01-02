//! What the players of the city play, and when (`features/implemented/spelman.md`).
//!
//! Four of them play together in the room of the Hungry Ox of an evening, and Colm Sedge alone,
//! with a hurdy-gurdy. They have their places from [`crate::round::players`], and this says which
//! tune they are at. A tune has a length and a beginning, and the game has the notes and the sound
//! (`crates/cathedral-music`). Whoever is at their place and looks to the room plays. The one who
//! turns to the player to talk falls silent, and the others go on.
//!
//! They rest a little between two tunes, and nobody hears the same one again before three others.
//! Somebody can ask for one, as they ask for anything, and then it is for whoever plays to decide
//! ([`play_tune`]).
//!
//! The seconds are those of the engine, and a tune takes as long whatever pace the clock has.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    error::{ActionError, ActionErrorCode},
    ids::ActorId,
    math::Vec3,
    round::{
        Round,
        at_work::Craft,
        ox_room,
        players::{DANCER, FIDDLER, GITTERN, PIPER, SINGER, WHEEL, in_the_dance_hall},
        stable_hash,
    },
    world::World,
};

/// The tunes that everybody in the taverns knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tune {
    TheWaterKnowsOne,
    TheDryRace,
    TheButchersOx,
    RainOnTheReeds,
    ThreeWentInWalking,
    OneMoreTurn,
    ThreeNotesForTheLamplighter,
}

impl Tune {
    pub const ALL: [Self; 7] = [
        Self::TheWaterKnowsOne,
        Self::TheDryRace,
        Self::TheButchersOx,
        Self::RainOnTheReeds,
        Self::ThreeWentInWalking,
        Self::OneMoreTurn,
        Self::ThreeNotesForTheLamplighter,
    ];

    /// What people call it, and with the spaces as `_` what `cathedral-music` does.
    pub fn title(self) -> &'static str {
        match self {
            Self::TheWaterKnowsOne => "The Water Knows One",
            Self::TheDryRace => "The Dry Race",
            Self::TheButchersOx => "The Butchers' Ox",
            Self::RainOnTheReeds => "Rain on the Reeds",
            Self::ThreeWentInWalking => "Three Went In Walking",
            Self::OneMoreTurn => "One More Turn",
            Self::ThreeNotesForTheLamplighter => "Three Notes for the Lamplighter",
        }
    }

    /// What sort of tune it is, for whoever is asked for something merry or something sad.
    pub fn kind(self) -> &'static str {
        match self {
            Self::TheWaterKnowsOne => "the boat-folk's song, with a refrain the whole room sings",
            Self::TheDryRace => "a quick hopping dance, about the boat race in the dry canal",
            Self::TheButchersOx => {
                "a heavy ring dance, about the ox that was roasted whole in the great frost"
            }
            Self::RainOnTheReeds => "a slow lament, sung",
            Self::ThreeWentInWalking => "a walking song, from the glaziers' skipping rhyme",
            Self::OneMoreTurn => "a swaying song, good at the end of an evening",
            Self::ThreeNotesForTheLamplighter => {
                "a quiet air, made of the three notes the lamplighters whistle"
            }
        }
    }

    /// How long it is, from the first breath to the end of the last ring.
    pub fn seconds(self) -> f64 {
        match self {
            Self::TheWaterKnowsOne => 78.7,
            Self::TheDryRace => 61.2,
            Self::TheButchersOx => 71.0,
            Self::RainOnTheReeds => 84.0,
            Self::ThreeWentInWalking => 45.4,
            Self::OneMoreTurn => 60.0,
            Self::ThreeNotesForTheLamplighter => 76.2,
        }
    }

    /// Whether it is of no use but to dance to. At the Ox they play it in the dance hall, for the ring
    /// ([`crate::evening::ring`]), and not in the room by themselves.
    pub fn is_for_the_feet(self) -> bool {
        matches!(self, Self::TheDryRace | Self::TheButchersOx)
    }

    pub fn id(self) -> String {
        plain(self.title()).replace(' ', "_")
    }

    /// The tune that somebody means by `words`: its name or its id, whatever the capitals and the
    /// marks, and without the article too.
    pub fn named(words: &str) -> Option<Self> {
        let words = plain(words);
        let bare = |text: &str| text.strip_prefix("the ").unwrap_or(text).to_owned();
        let named = |tune: &Self| bare(&plain(tune.title())) == bare(&words);
        Self::ALL.into_iter().find(named)
    }
}

/// Small letters and single spaces, and nothing else.
fn plain(text: &str) -> String {
    let text = text.replace(['\'', '’'], "").to_lowercase();
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

/// Those who play together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Company {
    /// The four of the Hungry Ox.
    Ox,
    /// Colm Sedge and his hurdy-gurdy.
    Wheel,
}

impl Company {
    pub const ALL: [Self; 2] = [Self::Ox, Self::Wheel];

    /// Whoever makes a sound in it. The boy who dances to the hurdy-gurdy makes none.
    pub fn members(self) -> &'static [&'static str] {
        match self {
            Self::Ox => &[FIDDLER, PIPER, GITTERN, SINGER],
            Self::Wheel => &[WHEEL],
        }
    }

    pub fn of(who: &ActorId) -> Option<Self> {
        let who = who.as_str();
        Self::ALL.into_iter().find(|company| company.members().contains(&who))
    }
}

/// A tune that is being played.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playing {
    pub tune: Tune,
    /// When the first note of it sounds, a moment after they begin to lift their instruments.
    pub began: f64,
    /// When they broke it off, if they did. They let the sound die away.
    pub cut: Option<f64>,
}

impl Playing {
    /// When the last of it is heard.
    pub fn until(&self) -> f64 {
        let end = self.began + self.tune.seconds();
        self.cut.map_or(end, |cut| end.min(cut + DIES_AWAY_SECONDS))
    }
}

/// What somebody of a company decided to play when they were asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Asked {
    /// `None` if they are to be quiet for a while.
    tune: Option<Tune>,
    by: ActorId,
}

/// What a company is at.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    playing: Option<Playing>,
    /// No sooner do they begin on the next.
    next_at: f64,
    /// Where they are, if they are at their place to play, and who of them is.
    at: Option<Vec3>,
    there: Vec<ActorId>,
    /// Since when none of them has played, with a tune begun.
    silent_since: Option<f64>,
    asked: Option<Asked>,
    /// What they have been asked for, until they begin on it.
    promised: Option<Tune>,
    /// What comes next if nobody asks for anything. The game makes the sound of it beforehand.
    next: Option<Tune>,
    /// Who said that they would play, and when. They turn to the room again and do it, until
    /// somebody speaks to them anew.
    plays_on: Option<(ActorId, f64)>,
    /// The last ones, for they play something else next.
    lately: Vec<Tune>,
    count: u64,
    /// They play for the ring in the dance hall. Until that is over they begin on nothing by
    /// themselves.
    #[serde(default)]
    for_the_ring: bool,
}

impl Stage {
    pub fn playing(&self) -> Option<&Playing> {
        self.playing.as_ref()
    }

    pub fn promised(&self) -> Option<Tune> {
        self.promised
    }

    /// What they will play after this, as far as they know now.
    pub fn coming(&self) -> Option<Tune> {
        self.promised.or(self.next)
    }

    /// Who of them is at their place, playing or not.
    pub fn there(&self) -> &[ActorId] {
        &self.there
    }

    pub fn at(&self) -> Option<Vec3> {
        self.at
    }
}

/// What all of them are at. It is saved with the city.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Music {
    stages: BTreeMap<Company, Stage>,
    /// Nobody plays, and nobody is told that they could. For a run without them
    /// (`CATHEDRAL_NO_MUSIC`), and not saved.
    #[serde(skip)]
    pub off: bool,
}

impl Default for Music {
    fn default() -> Self {
        let stages = Company::ALL.map(|company| (company, Stage::default()));
        Self {
            stages: stages.into(),
            off: false,
        }
    }
}

const DIES_AWAY_SECONDS: f64 = 1.2;
/// So long they take to lift what they play on before the first note.
const LEADS_IN_SECONDS: f64 = 1.2;
/// How long they rest between two tunes, at the least and at the most.
const REST_SECONDS: [f64; 2] = [20.0, 45.0];
/// So long those who are ready wait for the others.
const WAIT_SECONDS: f64 = 20.0;
/// And so long whoever comes first does before they begin to wait.
const SETTLES_SECONDS: f64 = 12.0;
/// A tune goes on though nobody plays for so long, for a body that is pushed turns back at once.
const PUSHED_SECONDS: f64 = 1.0;
/// From the word that they will play something until they lift their instruments for it.
const READY_SECONDS: f64 = 1.5;
/// And so long when somebody still speaks.
const READY_AT_LAST_SECONDS: f64 = 8.0;
/// How long they are quiet when somebody has asked them to be.
const QUIET_SECONDS: f64 = 180.0;
/// Whoever plays goes back to it so long after the last word between them and the player, which is
/// sooner than others forget a talk.
pub const BACK_TO_IT_SECONDS: f64 = 15.0;
/// A tune that broke off before this has not been heard.
const HEARD_SECONDS: f64 = 20.0;
/// How many others they play before the same again.
const LATELY: usize = 3;
/// So far off one can tell what is played. The walls of the Ox are between its room and the lane.
pub const HEARD_M: f64 = 20.0;

impl Music {
    pub fn stage(&self, company: Company) -> &Stage {
        &self.stages[&company]
    }

    /// Whether `who` has said that they will play, later than the player last `spoke` to them.
    pub fn plays_on(&self, who: &ActorId, spoke: f64) -> bool {
        let said = |stage: &Stage| {
            let on = stage.plays_on.as_ref();
            on.is_some_and(|(on, at)| on == who && *at >= spoke)
        };
        self.stages.values().any(said)
    }

    /// Whether Colm Sedge is at his place, playing or about to, so that people come to listen.
    pub(crate) fn hears_the_wheel(&self) -> bool {
        !self.off && !self.stage(Company::Wheel).there.is_empty()
    }

    /// The four play for the ring from now on, and nothing by themselves, or are done with that. What
    /// they are playing they play to the end.
    pub(crate) fn play_for_the_ring(&mut self, on: bool, now: f64) {
        let stage = self.stages.entry(Company::Ox).or_default();
        if stage.for_the_ring != on {
            stage.for_the_ring = on;
            (stage.next, stage.promised) = (None, None);
            stage.next_at = now + if on { 0.0 } else { REST_SECONDS[0] };
        }
    }

    /// What they will play for the ring next, so that the sound of it can be made meanwhile.
    pub(crate) fn make_ready(&mut self, tune: Tune) {
        self.stages.entry(Company::Ox).or_default().next = Some(tune);
    }

    /// The ring stands there, and they begin.
    pub(crate) fn strike_up(&mut self, tune: Tune, now: f64) {
        let stage = self.stages.entry(Company::Ox).or_default();
        (stage.promised, stage.next_at) = (Some(tune), now);
    }

    /// The tune for the feet that one of the four has just agreed to play, if they have. It is for
    /// the ring to take it up.
    pub(crate) fn asked_to_dance(&self) -> Option<Tune> {
        let stage = self.stage(Company::Ox);
        let tune = stage.asked.as_ref()?.tune?;
        (!stage.for_the_ring && tune.is_for_the_feet()).then_some(tune)
    }

    /// And the ring has. The four break off what they play.
    pub(crate) fn leave_it_to_the_ring(&mut self, now: f64) {
        let stage = self.stages.entry(Company::Ox).or_default();
        if let Some(asked) = stage.asked.take() {
            stage.plays_on = Some((asked.by, now));
            stage.break_off(now);
        }
    }

    /// Whether `who` is at their place to play, and can begin on a tune if they are asked.
    pub fn is_ready(&self, who: &ActorId) -> bool {
        let stage = Company::of(who).map(|company| self.stage(company));
        !self.off && stage.is_some_and(|stage| stage.there.contains(who))
    }
}

/// What somebody hears being played at `p`, if they can tell. Nobody hears it through the walls
/// of the Hungry Ox so well that they know the tune.
pub fn heard_at(world: &World, p: Vec3) -> Option<(Company, Tune)> {
    let music = &world.music;
    if music.off {
        return None;
    }
    music.stages.iter().find_map(|(company, stage)| {
        let (playing, at) = (stage.playing.as_ref()?, stage.at?);
        let room = |at: Vec3| ox_room::inside(at) || in_the_dance_hall(at);
        let near = at.distance(p) <= HEARD_M && room(at) == room(p);
        (near && playing.cut.is_none()).then_some((*company, playing.tune))
    })
}

/// Let them play on. `talks` is whoever lets their work be to talk with the player, and `floor`
/// whether somebody has words to say that the music waits for.
pub(crate) fn tick(
    world: &mut World,
    round: &Round,
    now: f64,
    talks: Option<&ActorId>,
    floor: bool,
) -> Vec<String> {
    let mut lines = Vec::new();
    if world.music.off {
        return lines;
    }
    let plays = |id: &ActorId, craft: Craft| craft.is_music() && id.as_str() != DANCER;
    let there = round.players_there(world);
    let ready = round.players_ready(world, talks);
    let day = world.current_time.map_or(0, |time| time.day);
    for company in Company::ALL {
        let of = |(id, place): &(ActorId, &'static crate::round::at_work::Place)| {
            (plays(id, place.craft) && Company::of(id) == Some(company))
                .then(|| (id.clone(), place.at))
        };
        let here: Vec<(ActorId, Vec3)> = there.iter().filter_map(of).collect();
        let ready = ready.iter().filter_map(of).count();
        let stage = world.music.stages.entry(company).or_default();
        stage.at = here.first().map(|(_, at)| *at);
        stage.there = here.into_iter().map(|(id, _)| id).collect();
        let whole = ready == company.members().len();
        if let Some(what) = stage.step(company, now, day, ready, whole, floor) {
            lines.push(what);
        }
    }
    lines
}

impl Stage {
    fn step(
        &mut self,
        company: Company,
        now: f64,
        day: i64,
        ready: usize,
        whole: bool,
        floor: bool,
    ) -> Option<String> {
        if let Some(asked) = self.asked.take() {
            self.promised = asked.tune;
            self.plays_on = Some((asked.by, now));
            self.break_off(now);
            self.next_at = now + asked.tune.map_or(QUIET_SECONDS, |_| READY_SECONDS);
        }
        if self.there.is_empty() {
            // They have gone home, and what they were asked for goes with them.
            (self.promised, self.plays_on) = (None, None);
            self.next_at = now + SETTLES_SECONDS;
        }

        if ready > 0 || self.playing.is_none() {
            self.silent_since = None;
        } else if now - *self.silent_since.get_or_insert(now) >= PUSHED_SECONDS {
            self.break_off(now);
        }
        let over = |playing: &mut Playing| now >= playing.until();
        if let Some(ended) = self.playing.take_if(over) {
            self.rest(&ended, company, day);
        }
        if self.playing.is_some() {
            return None;
        }

        if self.for_the_ring && self.promised.is_none() {
            return None;
        }
        let may = |next: Tune| self.for_the_ring || !self.lately.contains(&next);
        if !self.next.is_some_and(may) {
            self.next = Some(self.choose(company, day));
        }
        // Of four who play together nobody begins alone while the others are on their way.
        let waited = now - self.next_at;
        let asked = self.promised.is_some();
        let begins = ready > 0
            && waited >= 0.0
            && (whole || asked || waited >= WAIT_SECONDS)
            && (!floor || waited >= READY_AT_LAST_SECONDS - READY_SECONDS);
        if !begins {
            return None;
        }
        let tune = self.promised.take().or_else(|| self.next.take())?;
        self.playing = Some(Playing {
            tune,
            began: now + LEADS_IN_SECONDS,
            cut: None,
        });
        self.silent_since = None;
        Some(format!(
            "[music] {company:?}: {} of {} begin on {}{}",
            ready,
            company.members().len(),
            tune.title(),
            match (self.for_the_ring, asked) {
                (true, _) => ", for the ring",
                (false, true) => ", as they were asked",
                (false, false) => "",
            }
        ))
    }

    /// After a tune. One that was broken off leaves the next to whatever broke it.
    fn rest(&mut self, ended: &Playing, company: Company, day: i64) {
        self.silent_since = None;
        if ended.until() - ended.began >= HEARD_SECONDS {
            self.count += 1;
            self.lately.push(ended.tune);
            let old = self.lately.len().saturating_sub(LATELY);
            self.lately.drain(..old);
        }
        if ended.cut.is_none() {
            let [least, most] = REST_SECONDS;
            let part = self.draw("rest", company, day) % 1000;
            let rest = least + (most - least) * part as f64 / 999.0;
            self.next_at = ended.until() + rest - LEADS_IN_SECONDS;
        }
    }

    fn break_off(&mut self, now: f64) {
        if let Some(playing) = &mut self.playing {
            playing.cut.get_or_insert(now);
        }
    }

    fn draw(&self, what: &str, company: Company, day: i64) -> u64 {
        stable_hash(&format!("{what} {company:?} {day} {}", self.count))
    }

    /// The next one. At the Ox it is the song of the house more often than any other.
    fn choose(&self, company: Company, day: i64) -> Tune {
        let others = Tune::ALL.into_iter();
        let may = |tune: &Tune| {
            let for_the_ring = company == Company::Ox && tune.is_for_the_feet();
            !for_the_ring && !self.lately.contains(tune)
        };
        let mut others: Vec<Tune> = others.filter(may).collect();
        if company == Company::Ox && others.contains(&Tune::TheWaterKnowsOne) {
            others.push(Tune::TheWaterKnowsOne);
        }
        let drawn = self.draw("tune", company, day) % others.len() as u64;
        others[drawn as usize]
    }
}

/// `play_tune`: whoever plays has been asked for a tune, or to be quiet for a while, and agrees.
pub(crate) fn play_tune(
    world: &mut World,
    actor_id: &ActorId,
    args: &Value,
) -> Result<String, ActionError> {
    let refused = |why: String| Err(ActionError::new(ActionErrorCode::InvalidAction, why));
    let Some(company) = Company::of(actor_id).filter(|_| world.music.is_ready(actor_id)) else {
        return refused("you are not at your place to play now".into());
    };
    let tune = match args.get("tune") {
        None | Some(Value::Null) => None,
        Some(Value::String(words)) => {
            let Some(tune) = Tune::named(words) else {
                let known = Tune::ALL.map(Tune::title).join(", ");
                return refused(format!("you know no tune called \"{words}\"; you know {known}"));
            };
            Some(tune)
        }
        Some(_) => return refused("tune must be the name of a tune, or null".into()),
    };
    let stage = world.music.stages.entry(company).or_default();
    let goes_on = |playing: &Playing| playing.cut.is_none() && Some(playing.tune) == tune;
    if stage.playing.as_ref().is_some_and(goes_on) {
        return refused("that is the tune you are playing now".into());
    }
    let agreed = stage.asked.as_ref().map(|asked| asked.tune);
    if tune.is_some() && agreed.unwrap_or(stage.promised) == tune {
        return refused("you are just about to begin on that one".into());
    }
    stage.asked = Some(Asked {
        tune,
        by: actor_id.clone(),
    });
    let name = world.characters[actor_id].name();
    Ok(match tune {
        Some(tune) => format!("{name} strikes up {}", tune.title()),
        None => format!("{name} lets the music rest a while"),
    })
}

/// What the prompt of whoever plays says of it (`assets/prompts/turn.j2`).
#[derive(Debug, Serialize)]
pub(crate) struct Player {
    does: &'static str,
    /// The names of the others, as they know one another.
    with: String,
    place: &'static str,
    tunes: [(&'static str, &'static str); 7],
    /// Whether they are at their place now, and can be asked for something.
    ready: bool,
    now: Option<&'static str>,
}

/// What the prompt of anybody else says who hears it.
#[derive(Debug, Serialize)]
pub(crate) struct Heard {
    tune: &'static str,
    kind: &'static str,
    who: &'static str,
    /// The boy who dances to it.
    dances: bool,
}

pub(crate) fn player_note(world: &World, who: &ActorId) -> Option<Player> {
    let company = Company::of(who).filter(|_| !world.music.off)?;
    let does = match who.as_str() {
        FIDDLER => "play the fiddle",
        PIPER => "play the pipe with one hand and the tabor with the other",
        GITTERN => "play the gittern, a small lute",
        SINGER => "sing and shake the timbrel",
        WHEEL => "play the hurdy-gurdy between your stories",
        _ => return None,
    };
    let place = match company {
        Company::Ox => "at the Hungry Ox, every evening from Lamplight until the Watch",
        Company::Wheel => {
            "on the Wickmarket by day, and at the Bellstand, before the counter of the Bell and \
             Ladle, from Lamplight until the Watch"
        }
    };
    let others = company.members().iter().filter(|other| **other != who.as_str());
    let names = others.filter_map(|other| world.characters.get(*other));
    let names: Vec<&str> = names.map(|other| other.name()).collect();
    let playing = world.music.stage(company).playing.as_ref();
    let ready = world.music.is_ready(who);
    Some(Player {
        does,
        with: match names.as_slice() {
            [] => String::new(),
            [one] => (*one).to_owned(),
            [most @ .., last] => format!("{} and {last}", most.join(", ")),
        },
        place,
        tunes: Tune::ALL.map(|tune| (tune.title(), tune.kind())),
        ready,
        now: playing.filter(|_| ready).map(|playing| playing.tune.title()),
    })
}

pub(crate) fn heard_note(world: &World, who: &ActorId) -> Option<Heard> {
    if Company::of(who).is_some() {
        return None;
    }
    let (company, tune) = heard_at(world, world.characters[who].position_m())?;
    Some(Heard {
        tune: tune.title(),
        kind: tune.kind(),
        who: match company {
            Company::Ox => "the players of the house play",
            Company::Wheel => "an old man with a hurdy-gurdy plays",
        },
        dances: who.as_str() == DANCER,
    })
}

#[cfg(test)]
mod tests;

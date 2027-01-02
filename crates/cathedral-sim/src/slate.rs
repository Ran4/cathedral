//! Bertran's slate (`features/implemented/eget_rum.md`, R7): what people owe him for ale,
//! which he has never once asked for, and the player who goes round and asks.
//!
//! [`Slate`] has the sums. More is chalked up by itself of an evening
//! ([`tick`]), and now and then somebody pays of their own accord. At the
//! keeper's side the player asks who owes him ([`send`]), at most three at a
//! time. Each of the six has a way of their own of not paying ([`Manner`]),
//! and one thing that gets round it, which the keeper tells of when he sends
//! the player. What they pay is out of their own purse, and out of what they
//! have put by for it from their wages since ([`PUT_BY`]), so a long slate may
//! take more days than one. Of every three sparks that the player brings back,
//! one is theirs ([`hand_over`]). Whoever keeps the lot is found out, for
//! people say that they have paid.
//!
//! With a model the one who owes may pay, or not, by the verb `pay_tab`
//! ([`pay_tab`]), and has a few lines about it on their prompt ([`briefing`])
//! for as long as the player is after it and near them. Nobody else has any.
//!
//! What the player drinks of an evening without a spark to pay with stands there
//! too ([`chalk_for_the_player`]), beside the rent of the room and in no way mixed
//! with it. They pay it at his side when they like ([`pay_yours`]), and nothing
//! comes of it if they do not: he has never once asked anybody.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    arrears,
    clock::{Office, WorldTime},
    error::{ActionError, ActionErrorCode},
    ids::ActorId,
    inquiry::counted,
    knowledge::player_in_earshot,
    perception::{cap_first, identify_ids},
    tenancy::{self, Aside, Chance, HOST, LodgingAct},
    world::{World, hash01},
};

/// So many the player may be after at a time.
const AT_A_TIME: usize = 3;
/// The keeper sends nobody for less.
const WORTH_IT: u32 = 2;
/// He chalks up no more than this for anybody.
const MOST: u32 = 12;
/// And no more than this of strong drink for the player. Small ale he never
/// refuses anybody.
const MOST_OF_YOURS: u32 = 30;
/// The share of an evening on which somebody has something chalked up, and that
/// on which they pay of themselves.
const ON_THE_SLATE: f64 = 0.35;
const PAYS_HIM: f64 = 0.05;
/// What each has put by for it when the game begins, and puts by more of an
/// evening, never beyond what they owe. Their purses are their daily bread, and
/// no city this poor would pay its ale out of those alone.
const PUT_BY: u32 = 4;
const MORE: u32 = 3;
/// So much of their purse they keep, to eat by.
const KEEPS: u32 = 2;
/// An evening is over for the slate when the Snuffing rings.
const CLOSING: f64 = 21.0 / 24.0;
/// The sparks are missed after so many days, and then it is known that they
/// have been kept.
const MISSED: f64 = 2.0;
const KEPT: f64 = 4.0;
/// So long he sends nobody, once he has had back what was kept.
const SORE: f64 = 7.0;
/// How long between two lines of a story, and how near one has to stay to have
/// heard it.
const STORY_LINE: f64 = 7.0 / 3600.0;
const STORY_M: f64 = 6.0;
/// Tobin Alder's mother, and how near she has to be to hear it.
const WYN: &str = "gw4ld";
const WYN_HEARS_M: f64 = 15.0;
/// When somebody has more in their purse again, as a fraction of a day: the
/// Kindling.
const MORNING: f64 = 5.0 / 24.0;
const AN_HOUR: f64 = 1.0 / 24.0;

/// How somebody gets out of paying, and what gets round it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Manner {
    /// Says nothing when sober, and throws it at whoever asks in the evening.
    InDrink,
    /// Pays, but never where his mother hears it.
    NotBeforeWyn,
    /// Says tomorrow, and pays whoever comes back.
    Tomorrow,
    /// Pays at once, out of fright.
    Frightened,
    /// Tells a story, and pays whoever stays to the end.
    Story,
    /// Tosses for it, once a day.
    Toss,
}

/// Somebody who drinks at the Ox on trust.
struct Regular {
    who: &'static str,
    /// What stands there when the game begins.
    opening: u32,
    manner: Manner,
    /// What the keeper says of them when he sends the player, after the name
    /// and the sum.
    hint: &'static str,
    /// The same, short, for the journal.
    note: &'static str,
    /// What they say when they pay, and what they add when it is not all.
    pays: &'static str,
    rest: &'static str,
    /// For their own prompt.
    brief: &'static str,
}

const REGULARS: [Regular; 6] = [
    Regular {
        who: "g4ewt",
        opening: 9,
        manner: Manner::InDrink,
        hint: "He's at the Moorings by day, with a face on him. Don't ask him sober, he'll only \
               look at you. Ask him when he's had two, out in my lane when they've rung Lamplight.",
        note: "a bargeman of the Moorings; ask him in drink, before the Ox at Lamplight",
        pays: "Who's asking? Bertran? Take it, then. Take it! Take the yard while you're at it, \
               nobody else will have it!",
        rest: "That's what's in the purse. The rest went down the river with everything else.",
        brief: "Sober you say nothing and do not pay. In drink, of an evening before the Ox, you \
                all but throw it at whoever asks.",
    },
    Regular {
        who: "g7tbn",
        opening: 4,
        manner: Manner::NotBeforeWyn,
        hint: "A good lad, off the Moorings. He'll pay. Only not where Wyn can hear it. She thinks \
               he drinks water.",
        note: "young, off the Moorings; not where his mother Wyn hears it",
        pays: "I was going to. I was. You'll not say it to my mother?",
        rest: "That's all I have till we're paid for the run. I'll have the rest. I will.",
        brief: "You mean to pay, but not where your mother Wyn could hear of it.",
    },
    Regular {
        who: "g8rnn",
        opening: 11,
        manner: Manner::Tomorrow,
        hint: "He picks the mud along the Cut, and of an evening he's out in my lane. He'll say \
               tomorrow, and he'll say it beautifully. Go back to him the same day. Nobody ever \
               has.",
        note: "a salvage picker in the Cut; will say tomorrow, so go back the same day",
        pays: "You came back. Nobody comes back. Here. No, take it, I'd only have bought the \
               house a round with it.",
        rest: "And the rest when the tide's been kind.",
        brief: "You say tomorrow, warmly, and mean nothing by it. Whoever comes back a second \
                time you pay, because nobody ever does.",
    },
    Regular {
        who: "g3ans",
        opening: 6,
        manner: Manner::Frightened,
        hint: "He walks pilgrims up the Cut to the Old Sluice. Go gently with that one. He goes \
               white when anybody asks after him by name.",
        note: "a guide, with pilgrims about the Green, the Gradine and the Old Sluice; go gently",
        pays: "Who sent you? Who? Bertran. Only Bertran. You had me cold, then. Here, take it, \
               and say my name quieter next time.",
        rest: "That's this morning's pilgrims. The rest when I've walked some more.",
        brief: "A stranger who asks for you by name frightens you, until you hear that it is only \
                Bertran's ale. Then you pay at once.",
    },
    Regular {
        who: "p0039",
        opening: 8,
        manner: Manner::Story,
        hint: "A boatwoman off the Moorings, with nutshells round her wrist. She'll tell you a \
               story first. Hear it out, that's all it wants. People don't.",
        note: "a boatwoman of the Moorings with nutshells round her wrist; hear her story out",
        pays: "",
        rest: "That's what there is. There'll be another story with the rest of it.",
        brief: "You answer with a small story first, and pay whoever stays to hear the end.",
    },
    Regular {
        who: "hrnsk",
        opening: 10,
        manner: Manner::Toss,
        hint: "He stands at the Harne Gate. He'll toss you for it. He always does. I've never had \
               the luck.",
        note: "a guard at the Harne Gate; tosses for it, once a day",
        pays: "Heads it's yours, tails you ask me tomorrow. Heads! Well, well. You've the face \
               for it. Here.",
        rest: "That's the purse. I owe four dozen elsewhere, so don't shake me.",
        brief: "You toss a coin for it, cheerfully: heads they have it, tails they ask tomorrow.",
    },
];

/// What the one with the nutshells tells, a line at a time, and pays at the
/// end of.
const STORIES: [[&str; 3]; 2] = [
    [
        "Stand still, it's not long. There was a man owed for one pot of ale, and every night he \
         went home round by the bridge, so as not to pass the door.",
        "Nine years he went round by the bridge. He wore out four pairs of shoes, and you know \
         what shoes are.",
        "And when he died they found she'd wiped it off the first week. So. I like a short road, \
         me. Here.",
    ],
    [
        "My aunt lent a neighbour a kettle, and she never liked to ask for it. You'll know the \
         sort.",
        "So she went in every day and ate the neighbour's broth, out of her own kettle, and said \
         how good it was.",
        "Eleven winters. She ate better than any of us. But Bertran can't live on broth, can he? \
         Here.",
    ],
];

/// The slate, and what the player has done about it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Slate {
    /// Sparks, by who owes them.
    owing: BTreeMap<ActorId, u32>,
    /// What they have put by for it, which is in nobody's purse yet.
    put_by: BTreeMap<ActorId, u32>,
    /// Whom the player is after.
    errands: Vec<Errand>,
    /// What they have been paid, and have not brought him.
    taken: Vec<Taken>,
    /// The last evening that has been chalked up, by its day.
    written: Option<i64>,
    /// How often he has been brought something.
    brought: u32,
    /// He has said that he knows of the sparks.
    missed: bool,
    /// Everybody knows that they have been kept.
    kept: bool,
    /// Until then he sends nobody, in game days.
    sore: f64,
    /// What the player has drunk on it, in sparks.
    #[serde(default)]
    yours: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Errand {
    who: ActorId,
    /// How often they have been asked.
    asked: u32,
    /// Before then it is no use asking again, in game days.
    again: f64,
    /// They have paid him themselves since.
    paid_him: bool,
    /// A story is being told, since then, and so many lines of it are said.
    story: Option<(f64, usize)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Taken {
    who: ActorId,
    sparks: u32,
    at: f64,
}

impl Slate {
    /// As it hangs there when the game begins.
    pub(crate) fn opening(world: &World) -> Self {
        let all = REGULARS
            .iter()
            .map(|one| (ActorId::from_raw(one.who), one.opening));
        let owing: BTreeMap<ActorId, u32> = all
            .filter(|(who, _)| world.characters.contains_key(who))
            .collect();
        Self {
            put_by: owing.keys().map(|who| (who.clone(), PUT_BY)).collect(),
            owing,
            ..Self::default()
        }
    }

    fn held(&self) -> u32 {
        self.taken.iter().map(|taken| taken.sparks).sum()
    }

    /// What the keeper is to have of it: two sparks of three, or all of it once
    /// it has been kept from him.
    fn his(&self) -> u32 {
        let held = self.held();
        if self.kept { held } else { held - held / 3 }
    }

    fn errand(&mut self, who: &ActorId) -> Option<&mut Errand> {
        self.errands.iter_mut().find(|errand| errand.who == *who)
    }

    /// Whose tab he would send somebody for next: the longest there is.
    fn next(&self) -> Option<(&'static Regular, u32)> {
        let free = |one: &&Regular| {
            self.errands
                .iter()
                .all(|errand| errand.who.as_str() != one.who)
        };
        let worth = |one: &'static Regular| {
            let owing = self.owing.get(&ActorId::from_raw(one.who)).copied();
            owing
                .filter(|owing| *owing >= WORTH_IT)
                .map(|owing| (one, owing))
        };
        let all = REGULARS.iter().rev().filter(free).filter_map(worth);
        all.max_by_key(|(_, owing)| *owing)
    }
}

fn host() -> ActorId {
    ActorId::from_raw(HOST)
}

fn regular(who: &ActorId) -> Option<&'static Regular> {
    REGULARS.iter().find(|one| one.who == who.as_str())
}

fn slate(world: &World) -> Option<&Slate> {
    world.tenancy.as_ref().map(|tenancy| &tenancy.slate)
}

fn change(world: &mut World) -> &mut Slate {
    &mut world.tenancy.as_mut().expect("there is a slate").slate
}

fn refusal(message: impl Into<String>) -> ActionError {
    ActionError::new(ActionErrorCode::InvalidAction, message)
}

fn sparks(n: u32) -> String {
    counted(n as usize, "spark")
}

// --- At the keeper's side ---------------------------------------------------

/// What the key that pays does about the slate at the keeper's side, if the
/// player has the sparks that are his.
pub(crate) fn to_hand_over(world: &World, player: &ActorId) -> Option<Chance> {
    let slate = slate(world)?;
    let (held, his) = (slate.held(), slate.his());
    (held > 0 && world.spendable_sparks(player) >= his).then(|| {
        let line = if his < held {
            format!(
                "give Bertran the {} you collected, and keep {}",
                sparks(his),
                held - his
            )
        } else {
            format!("give Bertran the {} you collected", sparks(his))
        };
        Chance::of(LodgingAct::HandOver, line)
    })
}

/// Why it does nothing about them.
pub(crate) fn short_of(world: &World) -> Option<String> {
    let slate = slate(world)?;
    (slate.held() > 0).then(|| format!("you have not got his {} any more", sparks(slate.his())))
}

/// What the key that asks does there.
pub(crate) fn to_ask(world: &World, time: WorldTime) -> Option<Aside> {
    let slate = slate(world)?;
    let may = !slate.kept
        && time.game_days() >= slate.sore
        && slate.errands.len() < AT_A_TIME
        && slate.next().is_some();
    may.then(|| {
        let line = if slate.errands.is_empty() && slate.brought == 0 {
            "ask who owes him for ale"
        } else {
            "ask who else owes him"
        };
        (LodgingAct::AskSlate, line.to_string())
    })
}

/// He names the next, and what there is to know about getting it out of them.
pub(crate) fn send(world: &mut World, player: &ActorId) -> Result<String, ActionError> {
    let owes = tenancy::owed(world);
    let slate = change(world);
    let Some((one, owing)) = slate.next() else {
        return Err(refusal("there is nobody on the slate worth the walk"));
    };
    let first = slate.brought == 0 && slate.errands.is_empty();
    let who = ActorId::from_raw(one.who);
    slate.errands.push(Errand {
        who: who.clone(),
        asked: 0,
        again: 0.0,
        paid_him: false,
        story: None,
    });
    let name = world.characters[&who].name().to_string();
    let before = match (first, owes) {
        (true, 0) => {
            "The slate? I only keep it so as to know who was here. But if you can stand to ask, a \
             third of it's yours, for your legs. "
        }
        (true, _) => {
            "You're on that slate yourself. Well. One poor soul sent after another. A third of \
             it's yours, for your legs. "
        }
        (false, _) => "",
    };
    let words = format!("{before}{name}, {}. {}", sparks(owing), one.hint);
    tenancy::tell(world, player, &words);
    let sent = cap_first(&identify_ids(world, &host(), player));
    tenancy::remember(
        world,
        format!(
            "{sent} offered to ask {name} for the {} on your slate. You do not like it, and you \
             need it.",
            sparks(owing)
        ),
    );
    Ok(format!("{name} owes Bertran {}", sparks(owing)))
}

/// The player gives him what is his of what they have been paid.
pub(crate) fn hand_over(
    world: &mut World,
    player: &ActorId,
    time: WorldTime,
) -> Result<String, ActionError> {
    let his = slate(world).map_or(0, Slate::his);
    tenancy::hand_over(world, player, his)?;
    Ok(brought(world, player, time))
}

/// The keeper has his share in his hand.
pub(crate) fn brought(world: &mut World, player: &ActorId, time: WorldTime) -> String {
    let slate = change(world);
    let (held, his, kept) = (slate.held(), slate.his(), slate.kept);
    let from: Vec<ActorId> = slate.taken.drain(..).map(|taken| taken.who).collect();
    slate.brought += 1;
    (slate.missed, slate.kept) = (false, false);
    if kept {
        slate.sore = time.game_days() + SORE;
    }
    let last = from.last().map(|who| world.characters[who].name());
    let words = match (kept, world.tenancy.as_ref().map_or(0, |t| t.slate.brought)) {
        (true, _) => "All of it. Well. That took some doing, and I'll say no more about it. But \
                      leave the slate to me a while."
            .to_string(),
        (_, 1) => format!(
            "From {}? And nobody shouted at you? Then you did it better than I would have. That's \
             your third.",
            last.unwrap_or("all of them")
        ),
        (_, n) if n % 2 == 0 => {
            "You've a way with them. All I ever get is the stories. Your third, there.".to_string()
        }
        _ => "Good. Good. I hate it, and it's good. That's your third.".to_string(),
    };
    tenancy::tell(world, player, &words);
    let who = cap_first(&identify_ids(world, &host(), player));
    tenancy::remember(
        world,
        format!(
            "{who} brought you {} that stood on your slate.",
            sparks(his)
        ),
    );
    match held - his {
        0 => format!("you give Bertran {}", sparks(his)),
        yours => format!("you give Bertran {}, and keep {yours}", sparks(his)),
    }
}

/// Whether so many sparks held out to him are what he is to have of the slate.
pub(crate) fn is_his_share(world: &World, quantity: u32) -> bool {
    quantity > 0 && slate(world).is_some_and(|slate| slate.his() == quantity)
}

// --- What the player has drunk ----------------------------------------------

/// What stands there for what the player has drunk, in sparks.
pub fn yours(world: &World) -> u32 {
    slate(world).map_or(0, |slate| slate.yours)
}

/// Whether he would chalk up so much more of strong drink for the player.
pub(crate) fn has_room_for(world: &World, sparks: u32) -> bool {
    yours(world).saturating_add(sparks) <= MOST_OF_YOURS
}

/// The player has drunk for so much and has not paid it.
pub(crate) fn chalk_for_the_player(world: &mut World, sparks: u32) {
    if let Some(tenancy) = world.tenancy.as_mut() {
        let yours = &mut tenancy.slate.yours;
        *yours = yours.saturating_add(sparks);
    }
}

/// What the key that pays does about it at the keeper's side.
pub(crate) fn to_pay(world: &World, player: &ActorId) -> Option<Chance> {
    let (owed, purse) = (yours(world), world.spendable_sparks(player));
    (owed > 0 && purse > 0).then(|| {
        let line = if purse >= owed {
            format!("pay Bertran {} for what you have drunk", sparks(owed))
        } else {
            format!("pay Bertran {purse} of the {} that you have drunk for", sparks(owed))
        };
        Chance::of(LodgingAct::PayTab, line)
    })
}

/// The player pays what there is to pay with.
pub(crate) fn pay_yours(world: &mut World, player: &ActorId) -> Result<String, ActionError> {
    let n = yours(world).min(world.spendable_sparks(player));
    if n == 0 {
        return Err(refusal("there is nothing to pay, or nothing to pay with"));
    }
    tenancy::hand_over(world, player, n)?;
    Ok(paid_yours(world, player, n))
}

/// The keeper has `n` sparks of it in his hand.
pub(crate) fn paid_yours(world: &mut World, player: &ActorId, n: u32) -> String {
    let slate = change(world);
    slate.yours = slate.yours.saturating_sub(n);
    let left = slate.yours;
    let words = if left == 0 {
        "You needn't have. No, give it here, then. That's you wiped off, and I never had to say a \
         word. I could get used to that."
    } else {
        "That's handsome. The rest can hang there, it's in good company."
    };
    tenancy::tell(world, player, words);
    let who = cap_first(&identify_ids(world, &host(), player));
    tenancy::remember(
        world,
        format!(
            "{who} paid you {} for what they had drunk, without being asked.",
            sparks(n)
        ),
    );
    match left {
        0 => format!("you pay Bertran {} and owe him for no more drink", sparks(n)),
        left => format!("you pay Bertran {}; {left} still stand on the slate", sparks(n)),
    }
}

// --- At the side of somebody who owes him -----------------------------------

/// The nearest whom the player is after and has within a hand's reach.
fn at_their_side(world: &World) -> Option<(&Errand, ActorId, WorldTime)> {
    let slate = slate(world)?;
    let time = world.current_time?;
    let player = world.player_id()?;
    let at = world.characters[player].position_m();
    let near = |errand: &&Errand| {
        player_in_earshot(world, &errand.who).is_some() && reaches(world, &errand.who)
    };
    let errand = slate.errands.iter().filter(near).min_by(|a, b| {
        let far = |e: &Errand| world.characters[&e.who].position_m().distance(at);
        far(a).total_cmp(&far(b))
    })?;
    (!world.custody.holds(player)).then(|| (errand, player.clone(), time))
}

fn reaches(world: &World, who: &ActorId) -> bool {
    world.player_id().is_some_and(|player| {
        let (a, b) = (
            world.characters[player].position_m(),
            world.characters[who].position_m(),
        );
        crate::actions::within_hands_reach(world, a, b)
    })
}

/// What a press does at the side of somebody who owes the keeper, or `None`
/// away from all that the player is after.
pub(crate) fn chance(world: &World) -> Option<Chance> {
    let (errand, _, time) = at_their_side(world)?;
    let one = regular(&errand.who)?;
    let name = world.characters[&errand.who].name();
    let owing = slate(world)?.owing.get(&errand.who).copied().unwrap_or(0);
    let waits = |line| Some(Chance::idle(line));
    if errand.story.is_some() {
        return waits(format!("hear {name} out"));
    }
    if !errand.paid_him && time.game_days() < errand.again {
        return waits(match one.manner {
            Manner::InDrink if errand.asked == 1 => format!("{name} will not hear of it sober"),
            _ => format!("{name} has asked for time"),
        });
    }
    Some(Chance::of(
        LodgingAct::Collect,
        format!("ask {name} for the {} that Bertran is owed", sparks(owing)),
    ))
}

/// The player asks. Somebody pays, or has their own way of not paying.
pub(crate) fn collect(world: &mut World) -> Result<String, ActionError> {
    let Some((errand, player, time)) = at_their_side(world) else {
        return Err(ActionError::new(
            ActionErrorCode::OutOfRange,
            "there is nobody here who owes Bertran",
        ));
    };
    if let Some(Chance {
        act: None, line, ..
    }) = chance(world)
    {
        return Err(refusal(line));
    }
    let (who, asked, paid_him) = (errand.who.clone(), errand.asked, errand.paid_him);
    let one = regular(&who).expect("only they are on the slate");
    let name = world.characters[&who].name().to_string();
    let now = time.game_days();
    if let Some(errand) = change(world).errand(&who) {
        errand.asked += 1;
    }
    if paid_him {
        change(world).errands.retain(|errand| errand.who != who);
        say(
            world,
            &who,
            &player,
            "I've paid him. Last night, out of my own hand. Ask him.",
        );
        return Ok(format!("{name} has paid Bertran already"));
    }
    if world.custody.holds(&who) {
        later(world, &who, now + 6.0 * AN_HOUR);
        say(
            world,
            &who,
            &player,
            "Look where I am, friend. Ask me when I'm out of it.",
        );
        return Ok(format!("{name} is in no case to pay"));
    }
    let heard = match one.manner {
        Manner::InDrink if !matches!(time.office, Office::Lamplight | Office::Snuffing) => {
            later(world, &who, now.floor() + 0.75);
            say(world, &who, &player, "Not now.");
            return Ok(format!("{name} will not hear of it sober"));
        }
        Manner::NotBeforeWyn if wyn_hears(world, &who) => {
            say(world, &who, &player, "Not here. Please.");
            return Ok(format!("{name} looks over at Wyn Alder"));
        }
        Manner::Tomorrow if asked == 0 => {
            later(world, &who, now + AN_HOUR);
            let words = "For Bertran? Friend, tomorrow. First thing. I'll bring it to him myself, \
                         and stand you a pot on top.";
            say(world, &who, &player, words);
            return Ok(format!("{name} says tomorrow"));
        }
        Manner::Story if may_spend(world, &who) > 0 => {
            if let Some(errand) = change(world).errand(&who) {
                errand.story = Some((now, 0));
            }
            tell_on(world, &who, &player, time);
            return Ok(format!("hear {name} out"));
        }
        Manner::Toss if asked < 2 && hash01("ox toss", &who, now.floor() as u64) < 0.5 => {
            later(world, &who, now.ceil() + MORNING);
            let words = "Heads it's yours, tails you ask me tomorrow. Tails! Don't look at me, \
                         look at the coin.";
            say(world, &who, &player, words);
            return Ok(format!("tails: {name} pays nothing today"));
        }
        Manner::Toss if asked >= 2 => {
            "Heads it's yours, tails you ask me tomorrow. Tails. No. No, three days of it's not \
             decent. Here."
        }
        _ => one.pays,
    };
    let n = may_spend(world, &who).min(owing(world, &who));
    if n == 0 {
        later(world, &who, now.ceil() + MORNING);
        say(
            world,
            &who,
            &player,
            "There's nothing in it. Look. Tomorrow there might be.",
        );
        return Ok(format!("{name} has nothing to pay with today"));
    }
    pay(world, &who, &player, n, time)?;
    let rest = if owing(world, &who) > 0 { one.rest } else { "" };
    say(world, &who, &player, format!("{heard} {rest}").trim());
    Ok(paid(world, &name, &who, n))
}

/// What they would pay with: what they have put by, and what is in their purse
/// but for the next day's bread.
fn may_spend(world: &World, who: &ActorId) -> u32 {
    put_by(world, who) + world.spendable_sparks(who).saturating_sub(KEEPS)
}

fn put_by(world: &World, who: &ActorId) -> u32 {
    let put_by = slate(world).and_then(|slate| slate.put_by.get(who));
    put_by.copied().unwrap_or(0)
}

fn owing(world: &World, who: &ActorId) -> u32 {
    let owing = slate(world).and_then(|slate| slate.owing.get(who));
    owing.copied().unwrap_or(0)
}

fn paid(world: &World, name: &str, who: &ActorId, n: u32) -> String {
    match owing(world, who) {
        0 => format!("{name} pays you {} for Bertran", sparks(n)),
        left => format!(
            "{name} pays you {} for Bertran; {left} still to come",
            sparks(n)
        ),
    }
}

fn later(world: &mut World, who: &ActorId, until: f64) {
    if let Some(errand) = change(world).errand(who) {
        errand.again = until;
    }
}

fn say(world: &mut World, who: &ActorId, player: &ActorId, words: &str) {
    tenancy::say_to(world, who, player, words);
}

/// Whether his mother is so near that she would hear him asked.
fn wyn_hears(world: &World, who: &ActorId) -> bool {
    let wyn = ActorId::from_raw(WYN);
    let at = world.characters[who].position_m();
    world.is_present(&wyn) && world.characters[&wyn].position_m().distance(at) <= WYN_HEARS_M
}

/// `n` sparks go over to `to`, what was put by first.
fn spend(world: &mut World, who: &ActorId, to: &ActorId, n: u32) -> Result<(), ActionError> {
    let first = put_by(world, who).min(n);
    if n > first {
        tenancy::move_sparks(world, who, to, n - first)?;
    }
    if first > 0 {
        tenancy::earn(world, to, first)?;
        change(world)
            .put_by
            .entry(who.clone())
            .and_modify(|by| *by -= first);
    }
    Ok(())
}

/// `n` sparks go over to the player, off the slate.
fn pay(
    world: &mut World,
    who: &ActorId,
    player: &ActorId,
    n: u32,
    time: WorldTime,
) -> Result<(), ActionError> {
    spend(world, who, player, n)?;
    let now = time.game_days();
    let slate = change(world);
    let left = slate.owing.entry(who.clone()).or_default();
    *left = left.saturating_sub(n);
    let done = *left == 0;
    slate.taken.push(Taken {
        who: who.clone(),
        sparks: n,
        at: now,
    });
    if done {
        slate.errands.retain(|errand| errand.who != *who);
    } else {
        later(world, who, now.ceil() + MORNING);
    }
    let to = identify_ids(world, who, player);
    if let Some(body) = world.characters.get_mut(who) {
        body.notify_percept(format!(
            "You gave {to} {} towards what you owe Bertran of the Ox.",
            sparks(n)
        ));
    }
    Ok(())
}

/// The verb `pay_tab`: somebody on the slate pays the player, who has come for
/// it, out of their own purse.
pub fn pay_tab(world: &mut World, actor: &ActorId, n: u32) -> Result<String, ActionError> {
    let after = slate(world).is_some_and(|slate| {
        let mut errands = slate.errands.iter();
        errands.any(|errand| errand.who == *actor && !errand.paid_him)
    });
    let (true, Some(time)) = (after, world.current_time) else {
        return Err(refusal("nobody is here to collect what you owe Bertran"));
    };
    let player = player_in_earshot(world, actor)
        .filter(|_| reaches(world, actor))
        .cloned();
    let Some(player) = player else {
        return Err(ActionError::new(
            ActionErrorCode::OutOfRange,
            "whoever collects for Bertran is out of your reach",
        ));
    };
    let most = owing(world, actor).min(put_by(world, actor) + world.spendable_sparks(actor));
    if !(1..=most).contains(&n) {
        return Err(refusal(format!(
            "you can pay at most {} of what you owe Bertran",
            sparks(most)
        )));
    }
    pay(world, actor, &player, n, time)?;
    let name = world.characters[actor].name().to_string();
    let line = paid(world, &name, actor, n);
    tenancy::notify_player(world, line);
    let to = identify_ids(world, actor, &player);
    Ok(format!("you pay {to} {} for Bertran", sparks(n)))
}

/// Whether the verb is on their sheet: while the player is after what they owe,
/// and near.
pub fn may_pay(world: &World, actor: &ActorId) -> bool {
    regular(actor).is_some()
        && slate(world).is_some_and(|slate| {
            let mut errands = slate.errands.iter();
            errands.any(|errand| errand.who == *actor && !errand.paid_him)
        })
        && player_in_earshot(world, actor).is_some()
}

/// What their prompt says of it.
pub(crate) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    if !may_pay(world, actor) {
        return None;
    }
    let who = identify_ids(world, actor, world.player_id()?);
    Some(format!(
        "You owe Bertran of the Ox {} for ale, on his slate. {} collects it for him. {} pay_tab \
         puts it in their hand.",
        sparks(owing(world, actor)),
        cap_first(&who),
        regular(actor)?.brief
    ))
}

/// The same for the keeper, once the player has been sent for any of it.
pub(crate) fn briefing_of_the_keeper(world: &World) -> Option<String> {
    let slate = slate(world)?;
    let who = identify_ids(world, &host(), world.player_id()?);
    let after: Vec<String> = slate
        .errands
        .iter()
        .map(|errand| {
            let name = world.characters[&errand.who].name();
            format!("{name}, {}", sparks(owing(world, &errand.who)))
        })
        .collect();
    let mut lines = Vec::new();
    if !after.is_empty() {
        lines.push(format!(
            "{} collects what stands on your slate, for a third of it, and is after {}.",
            cap_first(&who),
            after.join("; ")
        ));
    }
    if slate.kept {
        lines.push(format!(
            "They have been paid {} of it and have kept the lot, and it hurts you.",
            sparks(slate.held())
        ));
    } else if slate.missed {
        lines.push("They have been paid some of it days ago, and have not brought it.".into());
    }
    if slate.yours > 0 {
        lines.push(format!(
            "{} has drunk for {} on your slate. You never ask anybody for that.",
            cap_first(&who),
            sparks(slate.yours)
        ));
    }
    (!lines.is_empty()).then(|| lines.join(" "))
}

/// The story goes on, or there is nobody left to hear it.
fn tell_on(world: &mut World, who: &ActorId, player: &ActorId, time: WorldTime) -> Option<String> {
    let now = time.game_days();
    let (asked, (since, said)) = {
        let errand = change(world).errand(who)?;
        (errand.asked, errand.story?)
    };
    if now < since + STORY_LINE * said as f64 {
        return None;
    }
    let (a, b) = (
        world.characters[who].position_m(),
        world.characters[player].position_m(),
    );
    let name = world.characters[who].name().to_string();
    if a.distance(b) > STORY_M || world.custody.holds(who) {
        if let Some(errand) = change(world).errand(who) {
            errand.story = None;
            errand.again = now + AN_HOUR;
        }
        say(
            world,
            who,
            player,
            "And off they go. It was just coming to the good part.",
        );
        return Some(format!("[lodging] {name} was not heard out"));
    }
    let story = STORIES[asked.saturating_sub(1) as usize % STORIES.len()];
    let last = said + 1 == story.len();
    if let Some(errand) = change(world).errand(who) {
        errand.story = (!last).then_some((since, said + 1));
    }
    if !last {
        say(world, who, player, story[said]);
        return None;
    }
    let n = may_spend(world, who).min(owing(world, who));
    let done =
        (n > 0 && pay(world, who, player, n, time).is_ok()).then(|| paid(world, &name, who, n));
    let rest = match owing(world, who) {
        0 => "",
        _ => regular(who).map_or("", |one| one.rest),
    };
    say(world, who, player, format!("{} {rest}", story[said]).trim());
    let done = done?;
    tenancy::notify_player(world, done.clone());
    Some(format!("[lodging] {done}"))
}

// --- As time goes by --------------------------------------------------------

/// Called on every poll. Returns what there is to log.
pub(crate) fn tick(world: &mut World, player: &ActorId, time: WorldTime) -> Vec<String> {
    let mut lines = Vec::new();
    let telling: Vec<ActorId> = slate(world).map_or_else(Vec::new, |slate| {
        let errands = slate.errands.iter().filter(|errand| errand.story.is_some());
        errands.map(|errand| errand.who.clone()).collect()
    });
    for who in telling {
        lines.extend(tell_on(world, &who, player, time));
    }
    let evening = (time.game_days() - CLOSING).floor() as i64;
    let before = *change(world).written.get_or_insert(evening);
    for day in before + 1..=evening {
        lines.extend(chalk_up(world, day));
        change(world).written = Some(day);
    }
    lines.extend(miss(world, player, time));
    lines
}

/// An evening's ale.
fn chalk_up(world: &mut World, day: i64) -> Vec<String> {
    let mut lines = Vec::new();
    let sent = slate(world).is_some_and(|s| !s.errands.is_empty() || s.brought > 0);
    let all: Vec<(ActorId, u32)> = slate(world).map_or_else(Vec::new, |slate| {
        slate
            .owing
            .iter()
            .map(|(who, n)| (who.clone(), *n))
            .collect()
    });
    for (who, owing) in all {
        if !world.is_present(&who) || world.custody.holds(&who) {
            continue;
        }
        let day = day.unsigned_abs();
        let by = (put_by(world, &who) + MORE).min(owing);
        change(world).put_by.insert(who.clone(), by);
        if hash01("ox tab", &who, day) < ON_THE_SLATE {
            let more = 2 + (hash01("ox pots", &who, day) * 3.0) as u32;
            change(world).owing.insert(who, (owing + more).min(MOST));
        } else if sent
            && owing > 0
            && may_spend(world, &who) >= owing
            && hash01("ox pays", &who, day) < PAYS_HIM
            && spend(world, &who, &host(), owing).is_ok()
        {
            let slate = change(world);
            slate.owing.insert(who.clone(), 0);
            if let Some(errand) = slate.errand(&who) {
                errand.paid_him = true;
            }
            lines.push(format!(
                "[lodging] {who} paid {} off the slate",
                sparks(owing)
            ));
        }
    }
    lines
}

/// The sparks that do not come. People say that they have paid.
fn miss(world: &mut World, player: &ActorId, time: WorldTime) -> Option<String> {
    let slate = slate(world)?;
    let (first, missed, kept) = (slate.taken.first()?, slate.missed, slate.kept);
    let days = time.game_days() - first.at;
    let name = world.characters[&first.who].name().to_string();
    if days >= KEPT && !kept {
        let slate = change(world);
        // He has something else to say to them now.
        (slate.kept, slate.missed) = (true, false);
        let words = "Whoever went round asking for what people owe Bertran of the Ox has been \
                     paid, and has kept the lot";
        arrears::word(world, player, words, time);
        tenancy::notify_player(
            world,
            "it has reached Bertran that you kept what you collected for him".to_string(),
        );
        return Some("[lodging] the sparks off the slate have been kept".to_string());
    }
    if days < MISSED || missed || !tenancy::is_by_him(world) {
        return None;
    }
    change(world).missed = true;
    let words = if kept {
        "I'd have given you a third. I'd have given you half, if you'd asked me for it.".to_string()
    } else {
        format!(
            "{name} says you've had it off them already. I said of course you have, and you'll \
             have it on you."
        )
    };
    tenancy::tell(world, player, &words);
    None
}

/// What the journal says of it.
pub(crate) fn account(world: &World) -> Vec<String> {
    let Some(slate) = slate(world) else {
        return Vec::new();
    };
    let mut lines: Vec<String> = slate
        .errands
        .iter()
        .filter_map(|errand| {
            let one = regular(&errand.who)?;
            let name = world.characters[&errand.who].name();
            let owing = sparks(owing(world, &errand.who));
            Some(format!("{name} owes Bertran {owing}: {}.", one.note))
        })
        .collect();
    let (held, his) = (slate.held(), slate.his());
    if slate.kept {
        lines.push(format!(
            "You have kept {} that you collected for Bertran, and he knows it.",
            sparks(held)
        ));
    } else if held > 0 {
        lines.push(format!(
            "Of the {} you have collected for Bertran, {his} are his.",
            sparks(held)
        ));
    }
    if slate.yours > 0 {
        lines.push(format!(
            "You have drunk for {} at the Ox, and it stands on Bertran's slate.",
            sparks(slate.yours)
        ));
    }
    lines
}

//! Whether people explain the game scratched by the Cut (`features/implemented/kvarnspelet.md`)
//! rightly, and in words of their own. COSTS MONEY: some forty answers of the
//! game's own model take about two cents.
//!
//! The shipped city stands up with its whole cast, the player asks, and the
//! people answer through the real provider, as they do in the game. Everybody
//! who has nothing to do with the game waits, and costs nothing.
//!
//! ```sh
//! cargo run -p cathedral-backends --example merels_told -- --output DIR
//! ```
//!
//! It asks whom the game asks: `LLM_PROVIDER` and the key from the environment
//! or `prompt_playgound/.env`.
//!
//! `DIR/talk.md` has what was said, and for every answer the longest run of
//! words that it has in common with the rules on the sheet. Whether a rule was
//! told rightly is for somebody to read. `--dry` asks nobody and only writes
//! the prompts.
use std::{cell::RefCell, collections::VecDeque, fmt::Write, fs, path::PathBuf, rc::Rc, sync::Arc};

use cathedral_backends::{
    BackendRuntime, BackendsConfig, BackendsOptions, Environment, LlmClient,
    world_data::load_world_seed,
};
use cathedral_sim::{
    ActorId, AreaMap, Capabilities, Cognition, CognitionBusy, Completion, Engine, EngineCommand,
    EngineConfig, EngineMessage, IdleCognitionMode, NavData, NullSight, NullTranscription, NullTts,
    Office, PromptEnv, RequestId, ShelterMap, SoundCatalog, SpatialActorUpdate, TtsBackendKind,
    Vec3, WALK_Y, WeatherConfig, WeatherKind, WeatherMode, WorldClock,
    merels::{Hand, Point, STONE_XZ},
    rooms::ROOMS_JSON,
};
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
struct Args {
    #[arg(long)]
    output: PathBuf,
    /// Only the scenes whose name has this in it.
    #[arg(long, default_value = "")]
    only: String,
    /// Other texts than the shipped ones: a directory with `turn.j2`,
    /// `night.j2` and `strings.toml`.
    #[arg(long, default_value = "assets/prompts")]
    prompts: PathBuf,
    /// Every scene so many times.
    #[arg(long, default_value_t = 1)]
    repeats: usize,
    /// Ask nobody.
    #[arg(long)]
    dry: bool,
    /// Stop asking when so many dollars are spent.
    #[arg(long, default_value_t = 0.1)]
    cap: f64,
}

/// Somebody is asked, at the stone or wherever they are.
struct Scene {
    name: &'static str,
    who: &'static str,
    at: At,
    says: &'static [&'static str],
}

enum At {
    /// Where they stand on an ordinary day, out of sight of the stone.
    Work,
    /// By the stone on day 3 at this bell, with what the player does there
    /// first. Then the street's own game lies on it: at the Kindling with a
    /// man still to lay on each side, at the Waning with a mill for the
    /// pebbles to close at A1, and the tiles on F2, F4 and F6 in one.
    Stone(Office, &'static [Hand]),
}

const ILSE: &str = "k0fb1";
const HAMEL: &str = "p000s";
const DUNSTAN: &str = "p000r";
const OSANNE: &str = "p004s";
const BERTRAN: &str = "dbskl";
const ROHESE: &str = "bnrse";
const AUBIN: &str = "bnawr";
const MILLER: &str = "e7mil";

use {At::*, Hand::*, Office::*, Point::*};
#[rustfmt::skip]
const SCENES: &[Scene] = &[
    Scene { name: "anywhere", who: ILSE, at: Work, says: &[
        "How does that game with the pebbles go, the one scratched in the stone by the Cut?",
        "And what do I get for three in a row?",
        "So how does somebody win?",
    ] },
    Scene { name: "whole_game", who: ROHESE, at: Work, says: &[
        "I have never played that game with the pebbles and the tiles. Explain the whole game to me, from the start to the end.",
        "Is there anything you left out?",
    ] },
    Scene { name: "draughts", who: MILLER, at: Work, says: &[
        "That board game by the Tallage, pebbles against tiles. What is it about?",
        "Can any of my pebbles jump over a tile and take it, like in draughts?",
        "What if I close two mills at once, do I take two?",
    ] },
    Scene { name: "three_left", who: AUBIN, at: Work, says: &[
        "In the game with the pebbles, I am down to three pebbles. What can I do now?",
        "And when I have two?",
        "And if we only move back and forth and nobody gets anywhere?",
    ] },
    Scene { name: "no_such_rule", who: BERTRAN, at: Work, says: &[
        "The game with the pebbles by the Cut: how much money do people play it for?",
        "May I pass my turn if I do not want to move?",
        "Does anybody cheat at it?",
    ] },
    Scene { name: "what_is_this", who: HAMEL, at: Stone(Waning, &[]), says: &[
        "What is this scratched in the stone here?",
        "What should I do first?",
        "Whom am I playing against?",
    ] },
    Scene { name: "slid_too_soon", who: DUNSTAN, at: Stone(Kindling, &[Move(A7, D7)]), says: &[
        "Why can I not do that?",
        "When may I?",
    ] },
    Scene { name: "out_of_turn", who: HAMEL, at: Stone(Kindling, &[Lay(D7), Lay(D1)]), says: &[
        "Why does nobody answer? It is taking so long.",
    ] },
    Scene { name: "no_line", who: OSANNE, at: Stone(Waning, &[Move(D7, G4)]), says: &[
        "What was wrong with that?",
    ] },
    Scene { name: "took_for_nothing", who: HAMEL, at: Stone(Waning, &[Take(G1)]), says: &[
        "Why may I not take that tile?",
        "And how do I make one of those?",
    ] },
    Scene { name: "mill_not_done", who: DUNSTAN, at: Stone(Waning, &[Move(D1, A1), Move(D5, D6)]), says: &[
        "Why is my turn not over?",
        "Which one may I take?",
    ] },
    Scene { name: "took_out_of_a_mill", who: OSANNE, at: Stone(Waning, &[Move(D1, A1), Take(F6)]), says: &[
        "What is wrong with taking that one?",
    ] },
];

/// What the scheduler asked for, and with how much haste.
type Asked = (RequestId, String, Option<u32>, bool);

#[derive(Clone, Default)]
struct Capture(Rc<RefCell<(u64, VecDeque<Asked>)>>);

impl Capture {
    fn push(&self, prompt: String, cap: Option<u32>, answer: bool) -> RequestId {
        let mut state = self.0.borrow_mut();
        state.0 += 1;
        let id = RequestId(state.0);
        state.1.push_back((id, prompt, cap, answer));
        id
    }
}

impl Cognition for Capture {
    fn request(&mut self, prompt: String) -> Result<RequestId, CognitionBusy> {
        Ok(self.push(prompt, None, false))
    }
    fn request_with_budget(
        &mut self,
        prompt: String,
        cap: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        Ok(self.push(prompt, cap, false))
    }
    fn request_answer(
        &mut self,
        prompt: String,
        cap: Option<u32>,
    ) -> Result<RequestId, CognitionBusy> {
        Ok(self.push(prompt, cap, true))
    }
}

struct Live {
    client: LlmClient,
    runtime: Arc<BackendRuntime>,
    cap: f64,
}

struct City {
    engine: Engine,
    /// For the next poll, be it of this run or of the next.
    commands: Vec<EngineCommand>,
    capture: Capture,
    now: f64,
    seq: i64,
}

fn prompts(from: &std::path::Path) -> PromptEnv {
    let text = |file: &str| fs::read_to_string(from.join(file)).expect("a prompt");
    PromptEnv::new(&text("turn.j2"), &text("night.j2"), &text("strings.toml")).expect("the prompts")
}

fn city(root: &std::path::Path, from: &std::path::Path, at: &At) -> City {
    let (office, day) = match at {
        Work => (HighWick, 2),
        Stone(office, _) => (*office, 3),
    };
    let read = |path: &str| fs::read_to_string(root.join("assets").join(path)).expect("an asset");
    let capture = Capture::default();
    let nav = NavData::terraced().and_then(|nav| nav.with_rooms(ROOMS_JSON));
    let config = EngineConfig {
        tts_selected: TtsBackendKind::Off,
        idle_mode: IdleCognitionMode::Stage,
        clock: WorldClock::new(3600., office, day, 0.05),
        weather: WeatherConfig {
            enabled: true,
            seed: 1,
            mode: WeatherMode::Forced(WeatherKind::Clear),
            frequency: 1.0,
        },
        shelters: Arc::new(ShelterMap::from_json_str(&read("world/shelters.json")).unwrap()),
        nav: Some(Arc::new(nav.expect("the baked nav"))),
        case_packs: vec![read("world/alibi_in_stone.json")],
        ..EngineConfig::default()
    };
    let engine = Engine::new(
        config,
        &load_world_seed(&root.join("assets"), &root.join("lore")).expect("the shipped world"),
        AreaMap::from_json_str(&read("world/areas.json")).unwrap(),
        SoundCatalog::from_toml_str(&read("sounds/catalog.toml")).unwrap(),
        prompts(from),
        Box::new(capture.clone()),
        Box::new(NullTranscription),
        Box::new(NullTts),
        Box::new(NullSight),
        Capabilities::new(true, false, false, false, false, TtsBackendKind::Off),
        (Vec3::new(2000., WALK_Y, 2000.), 0.0),
        0,
        0.0,
    );
    City {
        engine: engine.expect("the city"),
        commands: Vec::new(),
        capture,
        now: 0.,
        seq: 0,
    }
}

/// One thing said, and by whose mind.
struct Line {
    who: String,
    text: String,
}

impl City {
    /// Poll for `seconds`, or until somebody has answered the player. Only
    /// `who` is given a mind, and only with the game on their sheet.
    fn run(
        &mut self,
        who: &str,
        seconds: f64,
        until: bool,
        commands: Vec<EngineCommand>,
        live: Option<&Live>,
        asked: &mut Vec<Value>,
    ) -> Vec<Line> {
        self.commands.extend(commands);
        let end = self.now + seconds;
        let mut said = Vec::new();
        while self.now < end && !(until && !said.is_empty()) {
            self.now += 0.05;
            for message in self
                .engine
                .poll(self.now, std::mem::take(&mut self.commands))
            {
                if let EngineMessage::Speech {
                    speaker_id, text, ..
                } = message
                    && speaker_id.as_str() != "player"
                {
                    let who = self.engine.world().characters[&speaker_id]
                        .name()
                        .to_string();
                    said.push(Line { who, text });
                }
            }
            let Some((id, prompt, cap, haste)) = self.capture.0.borrow_mut().1.pop_front() else {
                continue;
            };
            let turn = self.engine.scheduler().in_flight_actor_id().cloned();
            let knows = turn.as_ref().is_some_and(|id| id.as_str() == who)
                && prompt.contains("**the_scratched_board**");
            let spent = live
                .and_then(|live| live.client.run_cost_usd())
                .unwrap_or(0.);
            let answer = match live.filter(|live| knows && spent < live.cap) {
                Some(live) => {
                    let effort = live
                        .client
                        .settings()
                        .answer_effort
                        .as_deref()
                        .filter(|_| haste);
                    let ask = live
                        .client
                        .complete_with_effort(prompt.clone(), cap, effort);
                    live.runtime
                        .block_on(ask)
                        .unwrap_or_else(|error| format!("FAILED {error}"))
                }
                None => "wait {}".to_string(),
            };
            if knows && (live.is_some() || asked.is_empty()) {
                asked.push(json!({
                    "actor": turn, "answers_player": haste, "prompt": prompt, "answer": answer,
                }));
            }
            self.commands.push(EngineCommand::LlmCompletion(Completion {
                request_id: id,
                result: Ok(answer),
                duration_seconds: 1.,
            }));
        }
        said
    }

    fn put(&mut self, who: &str, at: Vec3) {
        let id = ActorId::from_raw(who);
        let body = self
            .engine
            .world_mut()
            .characters
            .get_mut(&id)
            .expect("of the cast");
        body.state.position_m = at;
    }

    fn at(&self, who: &str) -> Vec3 {
        self.engine.world().characters[&ActorId::from_raw(who)].position_m()
    }
}

/// The longest run of words that a text has in common with the rules.
fn in_common(text: &str, rules: &[&str]) -> String {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric() && c != '\'')
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let text = words(text);
    let mut best: &[String] = &[];
    for rule in rules {
        let rule = words(rule);
        for i in 0..text.len() {
            for j in 0..rule.len() {
                let same = text[i..]
                    .iter()
                    .zip(&rule[j..])
                    .take_while(|(a, b)| a == b)
                    .count();
                if same > best.len() {
                    best = &text[i..i + same];
                }
            }
        }
    }
    best.join(" ")
}

fn play(scene: &Scene, take: usize, args: &Args, live: Option<&Live>) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let prompts = prompts(&args.prompts);
    let rules = prompts.strings().merels.rules();

    let mut city = city(&root, &args.prompts, &scene.at);
    let mut asked = Vec::new();
    city.run(scene.who, 20., false, Vec::new(), None, &mut asked);
    asked.clear();
    let mut talk = format!("## {} ({take})\n\n", scene.name);
    let stone = Vec3::new(STONE_XZ[0], WALK_Y, STONE_XZ[1]);
    let tell = |talk: &mut String, lines: &[Line]| {
        for Line { who, text } in lines {
            let same = in_common(text, &rules);
            let count = same.split_whitespace().count();
            writeln!(
                talk,
                "- **{who}:** {text}\n  - {count} words in a row: *{same}*"
            )
            .unwrap();
        }
    };
    let hands = match scene.at {
        Work => None,
        Stone(_, hands) => Some(hands),
    };
    for hand in hands.into_iter().flatten() {
        city.put(scene.who, stone + Vec3::new(1.6, 0., 1.0));
        city.seq += 1;
        let command = EngineCommand::PlayerMerels {
            request_id: format!("hand-{}", city.seq),
            hand: *hand,
            position_m: stone + Vec3::new(-0.8, 0., 0.),
            spatial_seq: city.seq,
        };
        writeln!(talk, "- *the player: {hand:?}*").unwrap();
        let lines = city.run(scene.who, 8., true, vec![command], live, &mut asked);
        tell(&mut talk, &lines);
    }
    for says in scene.says {
        let position_m = if hands.is_some() {
            city.put(scene.who, stone + Vec3::new(1.6, 0., 1.0));
            stone + Vec3::new(-0.8, 0., 0.)
        } else {
            city.at(scene.who) + Vec3::new(1.2, 0., 0.)
        };
        // Look them in the face first, so that they know who is meant.
        city.seq += 1;
        let here = SpatialActorUpdate::new(ActorId::from_raw("player"), position_m, None);
        let here = EngineCommand::SpatialUpdate {
            spatial_seq: city.seq,
            updates: vec![here],
        };
        city.run("", 0.1, false, vec![here], None, &mut asked);
        for _ in 0..12 {
            let who = Some(ActorId::from_raw(scene.who));
            let look = EngineCommand::PlayerAttention { actor_id: who };
            city.run("", 0.1, false, vec![look], None, &mut asked);
        }
        city.seq += 1;
        let say = EngineCommand::PlayerSay {
            request_id: format!("say-{}", city.seq),
            text: says.to_string(),
            position_m,
            spatial_seq: city.seq,
        };
        writeln!(talk, "- **The player:** {says}").unwrap();
        let lines = city.run(scene.who, 20., true, vec![say], live, &mut asked);
        if lines.is_empty() {
            talk.push_str("- *nobody answers*\n");
        }
        tell(&mut talk, &lines);
        // Time to have heard it out, as somebody in the game has.
        city.run("", 3., false, Vec::new(), None, &mut asked);
    }
    for (i, one) in asked.iter().enumerate() {
        let name = format!("{}-{take}-{i:02}", scene.name);
        fs::write(args.output.join(format!("{name}.json")), one.to_string()).unwrap();
        fs::write(
            args.output.join(format!("{name}.txt")),
            one["prompt"].as_str().unwrap(),
        )
        .unwrap();
    }
    talk + "\n"
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    fs::create_dir_all(&args.output)?;
    let live = if args.dry {
        None
    } else {
        let options = BackendsOptions::default();
        let environment = Environment::from_process(options.dotenv_path.as_deref());
        let config = BackendsConfig::resolve(&environment, &options);
        let client = LlmClient::new(config.llm?)?;
        Some(Live {
            client,
            runtime: BackendRuntime::new()?,
            cap: args.cap,
        })
    };
    let plays: Vec<_> = (0..args.repeats)
        .flat_map(|take| SCENES.iter().map(move |scene| (scene, take)))
        .filter(|(scene, _)| scene.name.contains(&args.only))
        .collect();
    let mut talks = vec![String::new(); plays.len()];
    for (plays, talks) in plays.chunks(4).zip(talks.chunks_mut(4)) {
        std::thread::scope(|threads| {
            for ((scene, take), talk) in plays.iter().zip(talks) {
                let (args, live) = (&args, live.as_ref());
                threads.spawn(move || *talk = play(scene, *take, args, live));
            }
        });
    }
    let mut all = talks.concat();
    if let Some(live) = &live {
        let usage = live.client.usage();
        for (model, used) in usage.per_model() {
            let (sent, got) = (used.prompt_tokens, used.completion_tokens);
            writeln!(
                all,
                "{model}: {sent} tokens in, {got} out, {:?} dollars",
                usage.run_cost_usd()
            )?;
        }
    }
    fs::write(args.output.join("talk.md"), &all)?;
    println!("{all}");
    Ok(())
}

//! What is kept in mind of an evening at the Hungry Ox, and Bertran by his casks.
use super::*;
use cathedral_sim::evening::{Part, keeper};

pub(super) const BERTRAN: &str = "g5brt";

fn id(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

/// Where somebody stands who looks at `who` from so far before them, and the yaw to do it with.
fn before_them(city: &City, who: &ActorId, far: f64) -> (Vec3, f64) {
    let body = &city.engine.world().characters[who];
    let yaw = body.facing_yaw();
    let at = body.position_m() - Vec3::new(yaw.sin(), 0.0, yaw.cos()) * far;
    (at, yaw + std::f64::consts::PI)
}

impl City {
    fn look_at(&mut self, who: &ActorId, far: f64) -> EngineCommand {
        let (at, yaw) = before_them(self, who, far);
        self.spatial_seq += 1;
        let player = ActorId::from_raw(PLAYER);
        EngineCommand::SpatialUpdate {
            spatial_seq: self.spatial_seq,
            updates: vec![SpatialActorUpdate::new(player, at, Some(yaw))],
        }
    }

    fn say(&mut self, text: &str) -> Vec<EngineMessage> {
        self.spatial_seq += 1;
        let command = EngineCommand::PlayerSay {
            request_id: format!("say-{}", self.spatial_seq),
            text: text.into(),
            position_m: self.position_of(PLAYER),
            spatial_seq: self.spatial_seq,
        };
        self.step(vec![command])
    }

    fn brief(&self, who: &ActorId) -> String {
        evening::briefing(self.engine.world(), who).unwrap_or_default()
    }
}

/// What the player has been told that answers no press.
fn notices(said: &[EngineMessage]) -> Vec<String> {
    let views = said.iter().filter_map(|message| match message {
        EngineMessage::Evening(view) => view.notice.clone(),
        _ => None,
    });
    views.map(|(_, line)| line).collect()
}

/// An hour at the long table with company: they have it in mind while it goes on, what was said
/// stays when the talk has gone on to something else, and the day after they know the player again
/// and say so to the model, in facts.
#[test]
fn who_sat_with_the_player_knows_them_the_day_after() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 2.0);
    let free = (0..9).find(|&k| seats::taken_by(city.engine.world(), k).is_none());
    let free = free.expect("there is room at the long table");
    let command = city.stand_at(seat(free).at);
    city.step(vec![command]);
    let sat = city.press(EveningAct::Seats(Act::Sit(free)), seat(free).at);
    assert!(succeeded(&sat, "evening"), "{sat:?}");
    until(&mut city, 2.6);
    city.say("I am called Aldous, and I came up the river with the salt boat from Ferrick.");
    for line in [
        "It is a good fire.",
        "This is good.",
        "Well, well.",
        "It was so wet today.",
        "Is it late?",
        "Yes, it is.",
        "I will sit a while.",
    ] {
        for _ in 0..8 {
            city.step(Vec::new());
        }
        city.say(line);
    }
    until(&mut city, 4.0);
    let world = city.engine.world();
    let company: Vec<ActorId> = seats::company(world).into_iter().cloned().collect();
    assert!(company.len() >= 2, "{company:?}");
    for who in &company {
        let brief = city.brief(who);
        println!("MEMORY: {who} at ten:\n{brief}\n");
        assert!(brief.contains("This evening you have sat"), "{brief}");
    }
    let saved = city.capture();
    let again = City::restored(&saved, city.spatial_seq).expect("restores");
    assert!(again.engine.world().evening == city.engine.world().evening);

    let up = city.press(EveningAct::Seats(Act::Rise), seat(free).at);
    assert!(succeeded(&up, "evening"), "{up:?}");
    let away = city.stand_at(FAR_CORNER);
    city.step(vec![away]);
    while time(&city).day == 1 || time(&city).fraction < 10.0 / 24.0 {
        city.step(Vec::new());
    }
    let of_the_house = |who: &&ActorId| city.position_of(who.as_str()).distance(LANE) < 40.0;
    let who = company.iter().find(|who| !of_the_house(who));
    let who = who.expect("somebody lives elsewhere").clone();
    let brief = city.brief(&who);
    println!("MEMORY: {who} at ten the day after:\n{brief}\n");
    assert!(brief.contains("Yesterday evening you sat"), "{brief}");
    assert!(brief.contains("Aldous"), "{brief}");
    assert!(!brief.contains("Well, well"), "{brief}");
    // Nobody else has any of it.
    let world = city.engine.world();
    let know = world
        .characters
        .keys()
        .filter(|who| evening::briefing(world, who).is_some());
    let know: BTreeSet<&ActorId> = know.collect();
    assert!(know.len() <= 8 && know.contains(&who), "{know:?}");

    city.step_seconds = STEP;
    let asked = city.cognition.prompts().len();
    let (mut told, mut signs) = (Vec::new(), Vec::new());
    for _ in 0..600 {
        let look = city.look_at(&who, 2.0);
        let said = city.step(vec![look]);
        told.extend(notices(&said));
        signs.extend(said.into_iter().filter_map(|message| match message {
            EngineMessage::Gesture {
                actor_id,
                kind,
                target_id,
                ..
            } if target_id == Some(id(PLAYER)) => Some((actor_id, kind)),
            _ => None,
        }));
    }
    told.dedup();
    println!("MEMORY: the player is told {told:?}, and sees {signs:?}");
    assert!(
        told.iter().any(|line| line.contains("yesterday evening")),
        "{told:?}"
    );
    assert_eq!(
        signs.iter().filter(|(by, _)| *by == who).count(),
        1,
        "{signs:?}"
    );
    let prompts = city.cognition.prompts();
    let greets = prompts[asked..]
        .iter()
        .find(|prompt| prompt.contains("is here, with whom you sat"));
    let greets = greets.expect("they are asked what they say");
    assert!(greets.contains("Yesterday evening you sat"), "{greets}");
}

/// Bertran stands at his casks when nobody wants anything of the pot, and goes out to those who do,
/// who buy there as they did before.
#[test]
fn bertran_comes_in_when_it_is_calm() {
    for nav in super::super::ox_room::cities() {
        let at = keeper::AT_THE_CASKS.at;
        assert!(nav.segment_walkable_exact(at, at), "he cannot stand there");
    }
    let mut city = before_the_bell(FAR_CORNER);
    let bertran = id(BERTRAN);
    let (mut inside, mut polls, mut sold, mut alone) = (0, 0, 0, 0);
    let (mut queue, mut wept) = (Vec::new(), 0);
    while evening::hours(time(&city)).is_some() {
        let said = city.step(Vec::new());
        wept += logged(&said, "[evening] Bertran weeps");
        let world = city.engine.world();
        polls += 1;
        let by_the_casks =
            world.evening.place(&bertran).is_some() && evening::is_there(world, &bertran);
        inside += usize::from(by_the_casks);
        let mut stalls = city.engine.round().stalls().iter();
        let pot = stalls.find(|stall| stall.site == "The Hungry Ox").unwrap();
        sold += pot.queue.iter().filter(|who| !queue.contains(*who)).count();
        // Nobody buys of a pot whose keeper stands behind a wall.
        alone += usize::from(by_the_casks && !pot.queue.is_empty());
        queue = pot.queue.clone();
    }
    let share = inside as f64 / polls as f64;
    println!(
        "KEEPER: {:.0} % of the evening by his casks, {sold} at the pot",
        share * 100.0
    );
    assert!((0.25..0.9).contains(&share), "{share}");
    assert!(sold >= 8, "{sold}");
    assert!(wept <= 1, "{wept} times");
    assert!(alone * 50 < polls, "{alone} of {polls}");
}

/// He is asked with a key whom to sit down with, points somebody out who has a free seat by them,
/// another the next time, and is asked for words of his own about it.
#[test]
fn bertran_says_whom_to_sit_down_with() {
    let mut city = before_the_bell(FAR_CORNER);
    let bertran = id(BERTRAN);
    until(&mut city, 3.2);
    city.step_seconds = STEP;
    let by_the_casks = |city: &City| {
        let world = city.engine.world();
        world.evening.place_by(Part::Keeper, &bertran).is_some()
            && evening::is_there(world, &bertran)
    };
    city.step_until(
        12_000,
        "Bertran comes in",
        |_, _| Vec::new(),
        |city, _| by_the_casks(city),
    );
    // Wyn Alder sat with the player the evening before, and he knows how it went.
    let staged = EngineCommand::DebugEvening("memory Wyn Alder".into());
    let look = city.look_at(&bertran, 1.6);
    let said = city.step(vec![staged, look]);
    let (at, _) = before_them(&city, &bertran, 1.6);
    let first = said.iter().find_map(|message| match message {
        EngineMessage::Evening(view) => {
            let mut chances = view.chances.iter();
            chances
                .find(|chance| chance.line.contains("whom to sit"))
                .cloned()
        }
        _ => None,
    });
    let first = first.expect("the line under the crosshair says it");
    println!("KEEPER: {:?}: {}", first.key, first.line);
    let brief = city.brief(&bertran);
    println!("KEEPER: {brief}");
    for so in [
        "Yesterday evening a stranger (id player) was here too, until about midnight, with Wyn Alder.",
        "They won none and lost one of the games they played, paid for a round and were merry",
    ] {
        assert!(brief.contains(so), "{so}");
    }
    let hers = city.brief(&id("gw4ld"));
    println!("KEEPER: {hers}");
    assert!(hers.contains("Of the rounds they paid for one, and you for one."));
    let act = first.act.expect("it can be done");
    let asked = city.cognition.prompts().len();
    let mut shown = Vec::new();
    for _ in 0..3 {
        let said = city.press(act, at);
        assert!(succeeded(&said, "evening"), "{said:?}");
        shown.extend(notices(&said));
        for _ in 0..60 {
            let look = city.look_at(&bertran, 1.6);
            city.step(vec![look]);
        }
    }
    println!("KEEPER: {shown:?}");
    assert_eq!(shown.iter().collect::<BTreeSet<_>>().len(), 3, "{shown:?}");
    assert!(shown[0].contains("Wyn Alder"), "{shown:?}");
    assert!(
        shown[0].ends_with("whom you sat with yesterday evening"),
        "{shown:?}"
    );
    // The player knows them by name from then on, and there is a seat.
    let world = city.engine.world();
    let knows = &world.characters[&id(PLAYER)].state.knows;
    for line in &shown {
        let who = knows
            .iter()
            .find(|who| line.contains(world.characters[*who].name()));
        let who = who.expect("somebody is named");
        assert!(evening::ale::is_grown(world, who), "{who}");
    }
    let prompts = city.cognition.prompts();
    let his = prompts[asked..]
        .iter()
        .find(|prompt| prompt.contains("asked you whom to sit down with"));
    assert!(his.is_some(), "he is not asked what he says");
    // Whoever would rather buy of the pot in the lane has him come out to it.
    let out = |city: &mut City, _: usize| vec![city.stand_at(LANE + Vec3::new(1.2, 0.0, 0.0))];
    city.step_until(1_200, "Bertran comes out", out, |city, _| {
        city.position_of(BERTRAN).distance(LANE) < 2.5
    });
}

on_level_ground![
    who_sat_with_the_player_knows_them_the_day_after,
    bertran_comes_in_when_it_is_calm,
    bertran_says_whom_to_sit_down_with
];

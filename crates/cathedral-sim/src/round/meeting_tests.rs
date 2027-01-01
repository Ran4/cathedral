//! The map in the player's hand and the meetings agreed over it (`crate::city_map`): who sees
//! what the finger rests on, who can point back, and whether they come. In both cities.

use super::*;
use crate::{
    actions::apply_action,
    city_map::{self, MeetingStage},
    clock::WorldClock,
    error::{ActionError, ActionErrorCode},
    prompt::{PromptEnv, render_prompt},
};
use serde_json::json;

type ActionOutcome = Result<String, ActionError>;

const TURN: &str = include_str!("../../../../assets/prompts/turn.j2");
const NIGHT: &str = include_str!("../../../../assets/prompts/night.j2");
const STRINGS: &str = include_str!("../../../../assets/prompts/strings.toml");

fn someone() -> ActorId {
    ActorId::from_raw("ilse1")
}

/// Ilse and the player before the Wickmarket's place, with the streets, the places and a round.
fn beside_the_player(office: Office) -> (World, Round, NavData, WorldClock) {
    let nav = nav();
    let clock = clock_on(office, 1);
    let mut world = base_world();
    world.nav = Some(std::sync::Arc::new(nav.clone()));
    world.places = PlaceRegistry::from_embedded(&nav).expect("the places load");
    let at = market(&world);
    world.add_character(person("ilse1", at, None, Significance::Major));
    let mut walker = person(
        "player",
        at + Vec3::new(1.5, 0.0, 0.0),
        None,
        Significance::Ambient,
    );
    walker.sheet.control = Control::Player;
    world.add_character(walker);
    let mut round = Round::new();
    round.seed(&mut world, &nav, 0.0, &clock);
    world
        .characters
        .get_mut(&someone())
        .unwrap()
        .state
        .places_known
        .clear();
    world.current_time = Some(clock.at(0.0));
    (world, round, nav, clock)
}

fn market(world: &World) -> Vec3 {
    let at = world.places.named("The Wickmarket").expect("a place").point;
    Vec3::new(at.x, WALK_Y, at.z)
}

fn bellstand(world: &World) -> (PlaceId, Vec3) {
    let entry = world.places.named("The Bellstand").expect("a place");
    (entry.id.clone(), entry.point)
}

fn point_at(world: &mut World, now: f64, at: Vec3) {
    city_map::hold(world, now, true);
    city_map::lay_finger(world, now, at.x, at.z);
}

fn look(world: &mut World, clock: &WorldClock, now: f64) -> city_map::Told {
    city_map::tick(world, clock, now, Some(&someone()), false)
}

fn act(world: &mut World, verb: &str, args: serde_json::Value) -> ActionOutcome {
    apply_action(world, &someone(), verb, &args)
}

fn inbox(world: &World) -> String {
    world.characters[&someone()].state.inbox.join("\n")
}

fn sheet(world: &World) -> String {
    let env = PromptEnv::new(TURN, NIGHT, STRINGS).expect("the prompts load");
    render_prompt(world, &someone(), None, &env).expect("the sheet renders")
}

#[test]
fn a_finger_waits_for_the_words_and_then_asks_by_itself() {
    let (mut world, _, _, clock) = beside_the_player(Office::Dayspring);
    let (id, at) = bellstand(&world);
    point_at(&mut world, 10.0, at);
    assert!(look(&mut world, &clock, 10.1).turns.is_empty());
    assert!(look(&mut world, &clock, 13.0).turns.is_empty(), "it waits");
    assert!(!inbox(&world).contains("map"), "and nothing is told yet");
    // Nobody is asked while the player is on the way to saying it.
    let speaking = city_map::tick(&mut world, &clock, 14.5, Some(&someone()), true);
    assert!(speaking.turns.is_empty());
    let told = look(&mut world, &clock, 15.0);
    assert_eq!(told.turns, vec![someone()]);
    let line = inbox(&world);
    assert!(
        line.contains(&format!("lays a finger on The Bellstand ({id}) on the map")),
        "{line}"
    );
    assert!(
        world.characters[&someone()]
            .state
            .places_known
            .contains(&id),
        "seeing it on the map is knowing the way"
    );
    // The same finger is no news.
    city_map::lay_finger(&mut world, 20.0, at.x + 3.0, at.z);
    assert!(look(&mut world, &clock, 30.0).turns.is_empty());
}

#[test]
fn whoever_is_not_faced_is_told_and_not_asked() {
    let (mut world, _, _, clock) = beside_the_player(Office::Dayspring);
    let (_, at) = bellstand(&world);
    point_at(&mut world, 0.0, at);
    let told = city_map::tick(&mut world, &clock, 9.0, None, false);
    assert!(told.turns.is_empty());
    assert!(inbox(&world).contains("The Bellstand"));
}

#[test]
fn nobody_out_of_reach_sees_the_map() {
    let (mut world, _, _, clock) = beside_the_player(Office::Dayspring);
    let away = world.characters[&someone()].position_m() + Vec3::new(6.0, 0.0, 0.0);
    world
        .characters
        .get_mut(&player())
        .unwrap()
        .state
        .position_m = away;
    let (_, at) = bellstand(&world);
    point_at(&mut world, 0.0, at);
    assert!(look(&mut world, &clock, 9.0).turns.is_empty());
    assert!(world.city_map.readers().is_empty());
    assert!(inbox(&world).is_empty());
    assert!(!sheet(&world).contains("map_before_you says"));
}

#[test]
fn the_sheet_has_the_map_only_while_it_is_held_out() {
    let (mut world, _, _, clock) = beside_the_player(Office::Dayspring);
    let before = sheet(&world);
    let (id, at) = bellstand(&world);
    point_at(&mut world, 0.0, at);
    look(&mut world, &clock, 0.5);
    let with = sheet(&world);
    assert!(
        with.contains(&format!("Their finger rests on The Bellstand ({id}).")),
        "{with}"
    );
    for word in ["map_before_you says", "point_on_map {", "agree_to_meet {"] {
        assert!(with.contains(word), "{word}");
        assert!(!before.contains(word), "{word}");
    }
    city_map::lift_finger(&mut world, 0.25);
    assert!(sheet(&world).contains("Their finger rests on nothing just now."));
    // Put away, it can still be talked of for an hour, and no longer pointed at.
    city_map::hold(&mut world, 0.25, false);
    let after = sheet(&world);
    assert!(!after.contains("point_on_map {"));
    assert!(after.contains("agree_to_meet {"));
    let later = 2.0 * 150.0;
    world.current_time = Some(clock.at(later));
    look(&mut world, &clock, later);
    world.current_time = Some(clock.at(0.0));
    assert_eq!(
        sheet(&world),
        before,
        "and then it is as if it had never been"
    );
}

#[test]
fn a_finger_beside_a_place_is_near_it_and_no_door_is_told_of() {
    let (mut world, _, _, _) = beside_the_player(Office::Dayspring);
    let (_, at) = bellstand(&world);
    let home = ActorId::from_raw("other");
    world
        .places
        .add_home(&home, "Other", at + Vec3::new(40.0, 0.0, 0.0));
    city_map::hold(&mut world, 0.5, true);
    city_map::lay_finger(&mut world, 0.0, at.x + 40.0, at.z);
    let finger = world.city_map.finger().expect("a finger").clone();
    let (_, name) = finger.place.expect("a place");
    assert!(!name.contains("Other"), "{name}");
    let named = world.places.named(&name).expect("a named place").point;
    let far = f64::hypot(named.x - finger.x, named.z - finger.z);
    assert_eq!(finger.on_it, far <= city_map::ON_THE_PLACE_M);
}

#[test]
fn whoever_knows_the_place_points_back_and_whoever_does_not_cannot() {
    let (mut world, _, _, clock) = beside_the_player(Office::Dayspring);
    let (id, at) = bellstand(&world);
    let args = json!({"place_id": id.as_str()});
    let refused = act(&mut world, "point_on_map", args.clone()).expect_err("no map");
    assert_eq!(refused.code, ActionErrorCode::OutOfRange);
    city_map::hold(&mut world, 0.5, true);
    look(&mut world, &clock, 0.0);
    let refused = act(&mut world, "point_on_map", args.clone()).expect_err("not known");
    assert_eq!(refused.code, ActionErrorCode::UnknownPlace);
    let character = world.characters.get_mut(&someone()).unwrap();
    character.state.places_known.insert(id.clone());
    act(&mut world, "point_on_map", args).expect("they point");
    let view = city_map::view(&world, &player());
    let answer = view.answer.expect("the host sees where");
    assert_eq!(
        (answer.place.as_str(), answer.point, answer.number),
        ("The Bellstand", at, 1)
    );
    assert_eq!(answer.who, "a stranger (id ilse1)");
}

/// Agree on the Bellstand, at a bell or at once.
fn promise(world: &mut World, clock: &WorldClock, when: &str) -> Vec3 {
    let (id, at) = bellstand(world);
    point_at(world, 0.0, at);
    look(world, clock, 5.0);
    act(
        world,
        "agree_to_meet",
        json!({"place_id": id.as_str(), "when": when}),
    )
    .expect("a promise");
    at
}

/// Walk on until `done`, and give back when that was. The player does not move.
fn walk(
    world: &mut World,
    round: &mut Round,
    nav: &NavData,
    clock: &WorldClock,
    (from, to): (f64, f64),
    talking: bool,
    done: impl Fn(&World) -> bool,
) -> (f64, Vec<ActorId>) {
    let held: BTreeSet<ActorId> = talking.then(someone).into_iter().collect();
    let (mut now, mut turns) = (from, Vec::new());
    while now < to {
        now += 0.25;
        world.current_time = Some(clock.at(now));
        // Nobody here is to die of thirst on the way.
        let needs = &mut world.characters.get_mut(&someone()).unwrap().state.needs;
        (needs.hunger, needs.thirst) = (HUNGER_MAX, THIRST_MAX);
        world.step_movement(0.25, nav, None);
        turns.extend(city_map::tick(world, clock, now, None, false).turns);
        tick(round, world, nav, clock, now, &player(), &held);
        if done(world) {
            return (now, turns);
        }
    }
    panic!(
        "it never came to that: {:?} at {:?}",
        world.city_map.meetings(),
        world.characters[&someone()].position_m()
    );
}

fn stage(world: &World) -> Option<MeetingStage> {
    world
        .city_map
        .meetings()
        .get(&someone())
        .map(|meeting| meeting.stage)
}

#[test]
fn they_are_there_at_the_bell_wait_and_greet() {
    let (mut world, mut round, nav, clock) = beside_the_player(Office::Dayspring);
    let at = promise(&mut world, &clock, "High Wick");
    assert!(sheet(&world).contains("You promised to meet a stranger (id player) at The Bellstand"));
    let bell = 5.0 * 150.0;
    let (left, _) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (5.0, bell),
        false,
        |world| stage(world) == Some(MeetingStage::Going),
    );
    assert!(left > 60.0, "there is no hurry yet: {left}");
    let waiting = |world: &World| matches!(stage(world), Some(MeetingStage::Waiting(_)));
    let (came, turns) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (left, bell),
        false,
        waiting,
    );
    assert!(turns.is_empty(), "the walk costs no turn");
    assert!(city_map::is_there(
        &world,
        world.characters[&someone()].position_m(),
        at
    ));
    assert!(
        bell - came < 150.0,
        "nor have they stood there for hours: {came}"
    );
    // They stand there though their own day would have them elsewhere.
    let (_, _) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (came, bell + 100.0),
        false,
        |world| world.current_time.unwrap().office == Office::HighWick,
    );
    assert!(waiting(&world));
    world
        .characters
        .get_mut(&player())
        .unwrap()
        .state
        .position_m = at;
    let (_, turns) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (bell + 1.0, bell + 20.0),
        false,
        |world| matches!(stage(world), Some(MeetingStage::Met(_))),
    );
    assert_eq!(turns, vec![someone()], "they are given the turn to greet");
    assert!(inbox(&world).contains("has come to The Bellstand to meet you, as you agreed."));
    assert!(city_map::view(&world, &player()).meetings.is_empty());
}

/// The way to a meeting at the first bell of the day begins while the curfew still holds, and it is no
/// curfew that the two had not reckoned with. Whoever has a home sleeps there first.
#[test]
fn a_meeting_at_the_kindling_is_kept_though_they_set_out_before_it() {
    for housed in [false, true] {
        let (mut world, mut round, nav, clock) = beside_the_player(Office::Snuffing);
        if housed {
            let bed = world.characters[&someone()].position_m();
            round.people.get_mut(&someone()).unwrap().home = Some(bed);
        }
        let at = promise(&mut world, &clock, "the Kindling");
        let bell = 8.0 * 150.0;
        let (came, _) = walk(
            &mut world,
            &mut round,
            &nav,
            &clock,
            (5.0, bell + 300.0),
            false,
            |world| !matches!(stage(world), Some(MeetingStage::Agreed | MeetingStage::Going)),
        );
        assert!(
            matches!(stage(&world), Some(MeetingStage::Waiting(_))),
            "{housed} at {came}: {:?}",
            world.characters[&someone()].memories()
        );
        assert!(city_map::is_there(
            &world,
            world.characters[&someone()].position_m(),
            at
        ));
        let player_at = &mut world.characters.get_mut(&player()).unwrap().state.position_m;
        *player_at = at;
        walk(
            &mut world,
            &mut round,
            &nav,
            &clock,
            (came, came + 20.0),
            false,
            |world| matches!(stage(world), Some(MeetingStage::Met(_))),
        );
    }
}

/// But whoever still waits in the evening goes home when the curfew rings.
#[test]
fn the_curfew_ends_a_meeting_of_the_evening() {
    let (mut world, mut round, nav, clock) = beside_the_player(Office::Lamplight);
    world.current_time = Some(clock.at(350.0));
    let (id, at) = bellstand(&world);
    point_at(&mut world, 350.0, at);
    look(&mut world, &clock, 355.0);
    let now = json!({"place_id": id.as_str(), "when": "now"});
    act(&mut world, "agree_to_meet", now).expect("a promise");
    let (gone, _) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (355.0, 600.0),
        false,
        |world| stage(world).is_none(),
    );
    assert!((450.0..452.0).contains(&gone), "{gone}");
    let memories = world.characters[&someone()].memories().join("\n");
    assert!(memories.contains("The curfew rang before"), "{memories}");
}

#[test]
fn nobody_who_waited_in_vain_forgets_it() {
    let (mut world, mut round, nav, clock) = beside_the_player(Office::Waning);
    promise(&mut world, &clock, "now");
    let start = 5.0;
    let (gone, _) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (start, 1200.0),
        true,
        |world| stage(world).is_none(),
    );
    assert!(gone > 2.0 * 150.0, "they gave it two hours: {gone}");
    let memories = world.characters[&someone()].memories().join("\n");
    assert!(memories.contains("and they never came"), "{memories}");
}

#[test]
fn said_at_once_they_go_though_the_talk_is_warm() {
    let (mut world, mut round, nav, clock) = beside_the_player(Office::Waning);
    promise(&mut world, &clock, "now");
    let from = world.characters[&someone()].position_m();
    let (_, _) = walk(
        &mut world,
        &mut round,
        &nav,
        &clock,
        (5.0, 40.0),
        true,
        |world| world.characters[&someone()].position_m().distance(from) > 8.0,
    );
}

#[test]
fn no_promise_is_made_that_cannot_be_kept() {
    let (mut world, _, _, clock) = beside_the_player(Office::Dayspring);
    let (id, at) = bellstand(&world);
    let args = |when: &str| json!({"place_id": id.as_str(), "when": when});
    let code = |outcome: ActionOutcome| outcome.expect_err("refused").code;
    assert_eq!(
        code(act(&mut world, "agree_to_meet", args("now"))),
        ActionErrorCode::OutOfRange
    );
    point_at(&mut world, 0.0, at);
    look(&mut world, &clock, 5.0);
    for when in ["the Snuffing", "the Watch", "noonish"] {
        let refused = code(act(&mut world, "agree_to_meet", args(when)));
        assert_eq!(refused, ActionErrorCode::InvalidArguments, "{when}");
    }
    let late = clock_on(Office::Snuffing, 1);
    world.current_time = Some(late.at(0.0));
    city_map::tick(&mut world, &late, 6.0, None, false);
    assert_eq!(
        code(act(&mut world, "agree_to_meet", args("now"))),
        ActionErrorCode::InvalidAction
    );
    act(&mut world, "agree_to_meet", args("the Kindling")).expect("the morning is free");
    world
        .characters
        .get_mut(&someone())
        .unwrap()
        .state
        .leaving_city = true;
    assert_eq!(
        code(act(&mut world, "agree_to_meet", args("now"))),
        ActionErrorCode::LeavingCity
    );
}

/// Everything that the player can have before them at once (`features/implemented/kvarnspelet.md`,
/// `features/implemented/fysisk_karta.md`, `features/implemented/egen_lykta.md`): at the game scratched in the stone, after dark, with
/// a lantern that has gone out and a map. The sheet has all of it, says no more than it has to, and is as
/// it was when it is gone.
#[test]
fn the_game_the_map_and_the_lantern_are_on_one_sheet_and_leave_nothing_behind() {
    use crate::{
        merels::{Hand, Point, STAND_XZ, play},
        player_lantern::LanternAct,
    };
    let (mut world, mut round, _, clock) = beside_the_player(Office::Lamplight);
    world.current_time = Some(clock.at(450.0));
    assert!(world.current_time.unwrap().is_dark());
    let before = sheet(&world);
    let came_from = world.characters.clone();
    let stand = Vec3::new(STAND_XZ[0], WALK_Y, STAND_XZ[1]);
    for (id, off) in [(someone(), 2.5), (player(), 0.0)] {
        world.characters.get_mut(&id).unwrap().state.position_m = stand + Vec3::new(off, 0.0, 0.0);
    }
    let bare = sheet(&world).chars().count();
    crate::merels::tick(&mut world, &mut round, &player(), 450.0);
    play(&mut world, &player(), Hand::Sweep, 450.0).said.unwrap();
    let game = sheet(&world).chars().count();
    // White begins, and laying a second one is no move.
    play(&mut world, &player(), Hand::Lay(Point::A7), 450.0).said.unwrap();
    assert!(play(&mut world, &player(), Hand::Lay(Point::D7), 450.0).said.is_err());
    crate::player_lantern::act(&mut world, LanternAct::TakeUp);
    let (_, at) = bellstand(&world);
    point_at(&mut world, 450.0, at);
    look(&mut world, &clock, 450.5);
    let all = sheet(&world);
    for (word, times) in [
        ("**the_scratched_board**", 1),
        ("Board: three squares, one inside the other", 1),
        ("the_scratched_board is no news and no secret", 1),
        ("It did not count.", 1),
        ("map_before_you says", 1),
        ("point_on_map {", 1),
        ("agree_to_meet {", 1),
        ("**lantern_before_you**", 1),
        ("You have a flame to light it from", 1),
        ("give_light {}", 1),
    ] {
        assert_eq!(all.matches(word).count(), times, "{word}");
    }
    let most = all.chars().count();
    eprintln!("[sheet] {bare} characters, {game} with the game, {most} with the map and the lantern too");
    // Some 1 400 tokens for the worst case there is.
    assert!(most - bare < 6_500, "{bare} {most}");

    let (merels, city_map, lantern) = Default::default();
    (world.merels, world.city_map, world.player_lantern) = (merels, city_map, lantern);
    world.characters = came_from;
    assert_eq!(sheet(&world), before);
}

/// Whoever has promised to come is not called to the stone to play.
#[test]
fn a_promise_goes_before_the_game_on_the_stone() {
    let (mut world, round, _, clock) = beside_the_player(Office::Waning);
    let time = clock.at(5.0);
    assert!(round.may_step_aside(&world, &someone(), time));
    promise(&mut world, &clock, "now");
    look(&mut world, &clock, 6.0);
    assert_eq!(stage(&world), Some(MeetingStage::Going));
    assert!(!round.may_step_aside(&world, &someone(), time));
}

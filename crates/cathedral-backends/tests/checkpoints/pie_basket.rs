//! #34. Follow both walks from the opening Highmarket. No post, route,
//! gauge, weather, position or clock changes after the town opens.
use super::*;
use cathedral_sim::{
    HEARTH_REFILL_PER_GAME_SECOND, HUNGER_DECAY_PER_GAME_SECOND, HUNGER_FAMISHED, HUNGER_HUNGRY,
    HUNGER_MAX, WALK_SPEED_MPS, WALK_Y,
    round::pie_basket::{ASHE, Basket, COVER_M, Corner, IDONEA, Stage},
};

fn opening() -> EngineConfig {
    let mut setup = config_with_case(Office::Dayspring);
    setup.clock = WorldClock::new(3600., Office::Dayspring, OPENING_DAY, 0.05);
    setup.weather.seed = 7553;
    setup
}

fn basket(city: &City) -> Option<Basket> {
    city.engine.round().pie_basket(city.engine.world())
}

fn gap(city: &City) -> f64 {
    city.position_of(IDONEA).distance(city.position_of(ASHE))
}

// An opt-in pair of real instants for the hidden camera. This never even
// resolves the host's default saves directory.
fn private_dir() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_34_EVIDENCE_DIR")?);
    assert!(parent.starts_with("/tmp") && parent != PathBuf::from("/tmp"));
    assert_eq!(parent.canonicalize().unwrap(), parent);
    let dir = parent.join(format!("pies-34-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir).unwrap();
    println!("PIES_34_FIXTURES={}", dir.display());
    Some(dir)
}

fn record(dir: &Option<PathBuf>, slot: &str, city: &City) {
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        };
        save::write_slot(dir, slot, &game).unwrap();
        println!("#34 {slot} {:.2}s, {:.2} m apart", city.now, gap(city));
    }
}

fn street(city: &City) {
    let round = city.engine.round();
    assert_eq!(
        (city.engine.world().characters.len(), round.enrolled()),
        (520, 514)
    );
    assert_eq!(
        round
            .sources()
            .iter()
            .map(|s| s.keeper.as_ref().unwrap().as_str())
            .collect::<Vec<_>>(),
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
        ]
    );
    assert!(
        round
            .stalls()
            .iter()
            .all(|s| s.vendor.as_ref().is_none_or(|v| v.as_str() != IDONEA))
    );
    for (name, who) in [
        ("The Coswald's Yard stall", "p0014"),
        ("The Wickmarket bread stall", "davqn"),
    ] {
        let stall = round.stalls().iter().find(|s| s.name == name).unwrap();
        assert_eq!(stall.vendor.as_ref().map(ActorId::as_str), Some(who));
    }
    let id = ActorId::from_raw(IDONEA);
    for office in [Office::Dayspring, Office::Waning] {
        for day in [0, 7] {
            let lead = &round.leads_of(&id, WorldTime::at_office(day, office))[0];
            assert_eq!(lead.label, "The Lanthorn");
        }
        for day in [1, 2, 5] {
            let lead = &round.leads_of(&id, WorldTime::at_office(day, office))[0];
            assert_eq!(lead.label, "The Wickmarket");
            let corner = if office == Office::Dayspring {
                Corner::NorthRow
            } else {
                Corner::Stall
            };
            assert_eq!(lead.at, corner.at());
        }
    }
    for (office, label) in [
        (Office::Dayspring, "The Wickmarket"),
        (Office::HighWick, "The Gradine"),
        (Office::Waning, "The Wickmarket"),
    ] {
        let time = WorldTime::at_office(OPENING_DAY, office);
        assert_eq!(
            round.leads_of(&ActorId::from_raw(ASHE), time)[0].label,
            label
        );
    }
    assert_eq!(
        round.leads_of(&id, WorldTime::at_office(OPENING_DAY, Office::Lamplight))[0].label,
        "their home"
    );
}

fn trace(city: &City) {
    let s = (clock(city).fraction * 86400.) as u32;
    let [a, b] = [IDONEA, ASHE].map(|id| city.position_of(id));
    println!(
        "#34 {:02}:{:02}:{:02} {:?} Idonea ({:.2},{:.2}) Ashe ({:.2},{:.2}) {:.2} m",
        s / 3600,
        s / 60 % 60,
        s % 60,
        basket(city),
        a.x,
        a.z,
        b.x,
        b.z,
        a.distance(b)
    );
}

// Record independent failures as we go. In particular a short sale must
// not hide the rest of the day, a failed turn, or a missed meal.
#[derive(Default)]
struct Review {
    failed: BTreeSet<(Office, &'static str)>,
    shelter: Option<String>,
    under_awning: bool,
    rain_cleared: bool,
    dinner_walk: bool,
    full: bool,
    minutes: f64,
    back: bool,
}

impl Review {
    fn check(&mut self, office: Office, ok: bool, what: &'static str) {
        if !ok && self.failed.insert((office, what)) {
            println!("#34 {office:?} failed: {what}");
        }
    }

    fn step(&mut self, city: &mut City) -> Vec<EngineMessage> {
        let start = clock(city).game_days();
        let hunger = city.engine.world().characters[IDONEA].needs().hunger;
        let messages = city.step(vec![]);
        let world = city.engine.world();
        let actor = &world.characters[IDONEA];
        let round = city.engine.round();
        let shelter = round.weather_shelter(world, actor.id());
        let office = clock(city).office;
        // In the city that climbs the first downpour finds the bread awning full.
        let awning = |shelter: &str| match assets().nav.is_terraced() {
            true => shelter.starts_with("wickmarket_"),
            false => shelter == "wickmarket_bread_awning",
        };
        if shelter.is_some_and(awning) {
            self.check(office, basket(city).is_none(), "stop trade for shelter");
            self.under_awning |= world
                .current_weather
                .is_some_and(|w| w.kind == WeatherKind::Downpour && w.precipitation >= 0.22)
                && world
                    .shelter_at(actor.position_m())
                    .is_some_and(|s| Some(s.id.as_str()) == shelter);
        }
        if self.shelter.as_deref() != shelter {
            trace(city);
            let weather = world.current_weather.map(|w| (w.kind, w.precipitation));
            self.rain_cleared |= self.under_awning
                && self.shelter.as_deref().is_some_and(awning)
                && shelter.is_none()
                && weather.is_some_and(|(_, wet)| wet < 0.22);
            println!(
                "#34 shelter {:?} -> {shelter:?}, weather {weather:?}",
                self.shelter
            );
            self.shelter = shelter.map(str::to_owned);
        }
        if matches!(office, Office::HighWick | Office::Waning) && !self.back {
            // A rain delay may carry a domestic walk across a bell.
            let home = world.places.home_of(actor.id()).unwrap().point;
            let duty = round.errand_debug(actor.id()).unwrap();
            let at = actor.position_m();
            if duty.walk_target == Some(home) && !self.dinner_walk {
                trace(city);
                println!("#34 dinner walk, hunger {hunger:.2}");
                self.check(
                    office,
                    (HUNGER_FAMISHED..HUNGER_HUNGRY).contains(&hunger),
                    "hungry at dinner departure",
                );
                self.dinner_walk = true;
            }
            if at.distance(home) <= 5. && !self.full {
                let tick = (clock(city).game_days() - start) * 86400.;
                let expected = ((hunger - HUNGER_DECAY_PER_GAME_SECOND * tick).max(0.)
                    + HEARTH_REFILL_PER_GAME_SECOND * tick)
                    .min(HUNGER_MAX);
                self.check(
                    office,
                    (actor.needs().hunger - expected).abs() < 1e-5,
                    "ordinary hearth rate",
                );
                if self.minutes == 0. {
                    trace(city);
                    println!("#34 at the hearth, hunger {hunger:.2}");
                }
                self.minutes += tick / 60.;
                if actor.needs().hunger == HUNGER_MAX {
                    trace(city);
                    println!(
                        "#34 full meal after {:.2} game minutes at home",
                        self.minutes
                    );
                    self.full = true;
                }
            }
            let nav = &assets().nav;
            let market = nav.node_point(nav.place("The Wickmarket").unwrap().node);
            if self.full && (at.distance(market) <= 16. || basket(city).is_some()) {
                trace(city);
                println!("#34 back at work, hunger {:.2}", actor.needs().hunger);
                self.back = true;
            }
        }
        messages
    }
}

#[derive(Default)]
struct Sale {
    total: f64,
    continuous: f64,
    longest: f64,
}

impl Sale {
    fn sample(&mut self, open: bool, step: f64) {
        if open {
            self.total += step;
            self.continuous += step;
            self.longest = self.longest.max(self.continuous);
        } else {
            self.continuous = 0.;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Meeting {
    MorningPatrol,
    GuardAlreadyPresent,
    AfternoonPatrol,
}

/// Her dinner walk ends after the guard reaches the market. That first
/// covered detour leads to the afternoon pitch. It cannot count as Ashe
/// approaching an open basket. Keep measuring both walks across the turn.
fn encounter(
    city: &mut City,
    review: &mut Review,
    meeting: Meeting,
    walked: &mut [f64; 2],
    dir: &Option<PathBuf>,
) {
    let (office, from, to) = match meeting {
        Meeting::MorningPatrol => (Office::Dayspring, Corner::NorthRow, Corner::Mouth),
        Meeting::GuardAlreadyPresent => (Office::Waning, Corner::Stall, Corner::NorthRow),
        Meeting::AfternoonPatrol => (Office::Waning, Corner::NorthRow, Corner::Mouth),
    };
    let morning = meeting == Meeting::MorningPatrol;
    let already = meeting == Meeting::GuardAlreadyPresent;
    let (mut before_sale, mut after_sale) = (Sale::default(), Sale::default());
    if meeting == Meeting::AfternoonPatrol {
        // The last poll of the detour is the first open one here.
        before_sale.sample(
            basket(city)
                == Some(Basket {
                    corner: from,
                    stage: Stage::Selling,
                }),
            city.step_seconds,
        );
    }
    let mut approach = None;
    let mut previous = gap(city);
    let mut nearest = previous;
    let mut cover = None;
    let mut walking = None;
    let mut look = None;
    let mut turned = false;
    let mut reopened = false;
    let mut restored: Option<City> = None;
    let mut last = None;
    let mut closed_hands: Option<Vec<ItemId>> = None;
    while clock(city).office == office {
        let [before, guard] = [IDONEA, ASHE].map(|id| city.position_of(id));
        let minute = clock(city).hour_minute().1;
        let messages = review.step(city);
        if clock(city).office != office {
            break;
        }
        let mut check = |ok, what| review.check(office, ok, what);
        let now = city.now;
        let display = basket(city);
        let next = clock(city).hour_minute().1;
        if last != display || (!morning && !reopened && minute != next && next % 15 == 0) {
            trace(city);
            last = display;
        }
        let world = city.engine.world();
        let seller = &world.characters[IDONEA];
        let here = seller.position_m();
        let there = world.characters[ASHE].position_m();
        let d = gap(city);
        nearest = nearest.min(d);
        let selling = display.is_some_and(|b| b.stage == Stage::Selling);
        let open = selling && !seller.is_walking() && d > COVER_M;
        check(!selling || open, "stationary sale clear of Ashe");
        if reopened {
            after_sale.sample(open, city.step_seconds);
            continue;
        }
        let was_open = before_sale.continuous > 0.;
        before_sale.sample(open && cover.is_none(), city.step_seconds);
        for (total, stride) in walked
            .iter_mut()
            .zip([before.distance(here), guard.distance(there)])
        {
            // Allow the ordinary on-stage sideways separation near the
            // player. A jump to a new route or a gate is never a stride.
            check(stride < 1.35, "ordinary strides");
            *total += stride;
        }
        if let Some(copy) = &mut restored {
            copy.step(vec![]);
            check(basket(copy) == display, "same basket after restore");
            for id in [ASHE, IDONEA] {
                check(
                    copy.position_of(id).distance(city.position_of(id)) < 1e-6,
                    "same route after restore",
                );
            }
        }
        if let Some(held) = closed_hands.as_deref() {
            check(seller.holds() == held, "unchanged hands through crossing");
        }
        if let Some(Basket { corner, stage }) = display {
            check(seller.state.you_sell.is_empty(), "no stock listing");
            check(
                seller
                    .holds()
                    .iter()
                    .all(|item| world.items[item].kind.as_str() == "spark"),
                "no pie inventory",
            );
            match stage {
                Stage::Selling if look.is_none() => {
                    check(corner == from, "initial corner");
                    if morning && approach.is_none() && d <= 41. && d < previous {
                        check(d > 39., "approach export before cover");
                        record(dir, "market34", city);
                        approach = Some(now);
                    }
                }
                Stage::Covering if cover.is_none() => {
                    check(
                        corner == from && here.distance(from.at()) < 0.13,
                        "cover at starting pitch",
                    );
                    if already {
                        check(
                            previous <= COVER_M
                                && d <= COVER_M
                                && here != before
                                && guard.distance(there) < 1e-6,
                            "Idonea reaches a pitch already watched by Ashe",
                        );
                    } else {
                        check(previous > COVER_M && d <= COVER_M, "25 m crossing");
                        check(
                            was_open && world.characters[ASHE].speed() > 0. && here == before,
                            "Ashe walks up to a stationary seller",
                        );
                    }
                    check(
                        previous - d <= city.step_seconds * WALK_SPEED_MPS + 1e-5,
                        "continuous approach",
                    );
                    println!(
                        "#34 {meeting:?} walked {:.1} m and {:.1} m, gap {previous:.2} -> {d:.2}",
                        walked[0], walked[1]
                    );
                    if morning {
                        check(
                            walked[0] > 140. && walked[1] > 650.,
                            "full morning journeys",
                        );
                    } else {
                        check(walked[1] > 70., "Ashe back from the Gradine");
                    }
                    closed_hands = Some(seller.holds().to_vec());
                    cover = Some(now);
                }
                Stage::Covering => check(!seller.is_walking(), "cover before walking"),
                Stage::Walking => {
                    check(corner == to, "destination held");
                    check(
                        seller
                            .state
                            .movement
                            .as_ref()
                            .is_some_and(|r| r.exact_local && r.path.last() == Some(&to.at())),
                        "local walk to next pitch",
                    );
                    check(
                        assets().nav.segment_walkable_exact(before, here),
                        "walkable crossing",
                    );
                    if walking.is_none() {
                        check(
                            cover.is_some_and(|start| now - start >= 1.),
                            "time to draw linen",
                        );
                        walking = Some(now);
                        if morning {
                            if let (Some(dir), Some(start), Some(near)) = (dir, cover, approach) {
                                let lead = start - near;
                                std::fs::write(dir.join("lead"), format!("{lead:.2}\n")).unwrap();
                            }
                            record(dir, "walk34", city);
                        }
                    } else if morning && restored.is_none() && here.distance(from.at()) > 2. {
                        let copy = City::restore_under(
                            serde_json::from_slice(&city.capture()).unwrap(),
                            city.spatial_seq,
                            opening(),
                        );
                        if let Ok(mut copy) = copy {
                            check(basket(&copy) == display, "restored mid-stride");
                            copy.step_seconds = city.step_seconds;
                            restored = Some(copy);
                        } else {
                            check(false, "checkpoint restore");
                        }
                    }
                }
                Stage::LookingBack => {
                    check(
                        corner == to && here.distance(to.at()) < 0.13 && !seller.is_walking(),
                        "stop at destination",
                    );
                    let since = *look.get_or_insert(now);
                    check(
                        walking.is_some_and(|start| {
                            since - start >= from.at().distance(to.at()) / WALK_SPEED_MPS
                        }),
                        "time to walk the distance",
                    );
                    let (sin, cos) = seller.facing_yaw().sin_cos();
                    let bearing = (there - here).normalize_or_zero();
                    let facing = bearing.dot(Vec3::new(-sin, 0., -cos));
                    turned |= facing > 0.98 && messages.iter().any(|message| matches!(message,
                        EngineMessage::Movement { moved } if moved.iter().any(|m| m.actor_id.as_str()==IDONEA && m.speed == 0.)));
                }
                Stage::Selling => {
                    check(corner == to, "reopen at destination");
                    check(
                        turned && look.is_some_and(|since| now - since >= 2.5) && d >= 26.,
                        "glance and clearance",
                    );
                    check(!morning || restored.is_some(), "mid-walk restore exercised");
                    reopened = true;
                    if already {
                        break;
                    }
                    after_sale.sample(open, city.step_seconds);
                }
            }
        } else {
            check(cover.is_none(), "basket visible throughout the crossing");
        }
        previous = d;
    }
    println!(
        "#34 {meeting:?} cover {cover:.2?}, walk {walking:.2?}, look {look:.2?}, turned {turned}, reopened {reopened}"
    );
    // In the afternoon it is chance whether Ashe strolls her way at all before dusk. If not, she
    // has no reason to cover her pies.
    let came = meeting != Meeting::AfternoonPatrol || nearest <= COVER_M;
    println!("#34 {meeting:?} nearest {nearest:.2} m");
    let dodged = cover.is_some() && walking.is_some() && look.is_some() && reopened;
    review.check(
        office,
        if came { dodged } else { cover.is_none() },
        match (already, came) {
            (true, _) => "detour at watched stall",
            (false, true) => "complete encounter",
            (false, false) => "no cover without Ashe",
        },
    );
    if already {
        review.check(office, before_sale.total == 0., "no sale at watched stall");
        return;
    }
    println!(
        "#34 {meeting:?} sale before/after {:.1}/{:.1}s, longest continuous {:.1}/{:.1}s",
        before_sale.total, after_sale.total, before_sale.longest, after_sale.longest
    );
    review.check(office, !morning || approach.is_some(), "open approach");
    let [before, after] = seen(meeting, &before_sale, &after_sale);
    review.check(office, before, "visible sale before Ashe");
    review.check(office, after || !came, "visible sale after Ashe");
}

/// Whether there is time to see the open pies on either side of the dodge: ten real seconds at
/// normal speed. Ordinary rain can end a shift early.
///
/// In the afternoon she has just come round the corner from the first dodge, and when Ashe next
/// strolls her way is chance: 8.4 seconds later on the shipped Highmarket. So the afternoon is
/// judged by all of it, and she has to sell for most of the five minutes until dusk.
///
/// In the city that climbs the Gradine is at the head of the great stair, and Ashe is at the
/// market again before her. She waits with the pies covered until five, and Ashe's next stroll
/// was so late that dusk came six seconds after the dodge.
fn seen(meeting: Meeting, before: &Sale, after: &Sale) -> [bool; 2] {
    let after_it = after.longest >= 10.;
    match meeting {
        Meeting::AfternoonPatrol if assets().nav.is_terraced() => {
            [before.total + after.total >= 120., after.longest > 0.]
        }
        Meeting::AfternoonPatrol => {
            let most = before.total + after.total >= 200.;
            [before.total > 0. && most, after_it]
        }
        _ => [before.longest >= 10., after_it],
    }
}

#[test]
fn an_afternoon_with_ashe_at_her_heels_is_no_sale() {
    on_level_ground(no_sale_with_ashe_at_her_heels)
}

fn no_sale_with_ashe_at_her_heels() {
    let sale = |seconds: f64| {
        let mut sale = Sale::default();
        sale.sample(true, seconds);
        sale
    };
    let afternoon =
        |before, after| seen(Meeting::AfternoonPatrol, &sale(before), &sale(after)) == [true; 2];
    assert!(afternoon(8.4, 291.2));
    assert!(!afternoon(0.0, 291.2), "Ashe never found her selling");
    assert!(!afternoon(8.4, 60.0), "she hardly sold at all");
    let morning = seen(Meeting::MorningPatrol, &sale(8.4), &sale(291.2));
    assert_eq!(morning, [false, true]);
}

#[test]
fn both_approaches_and_the_walk_home_from_the_shipped_highmarket() {
    let mut city = City::build(opening(), &assets().seed, Vec3::new(0., WALK_Y, 95.));
    city.step(vec![]);
    city.step_seconds = WALK_STEP;
    street(&city);
    let dir = private_dir();
    for id in [IDONEA, ASHE] {
        let start = assets()
            .seed
            .character(&ActorId::from_raw(id))
            .unwrap()
            .position_m;
        assert!(city.position_of(id).distance(start) < 20.);
    }
    assert!(gap(&city) > 650. && basket(&city).is_none());
    trace(&city);
    let mut review = Review::default();
    let id = ActorId::from_raw(IDONEA);
    let home = city.engine.world().places.home_of(&id).unwrap().point;
    let water = city.engine.world().characters[IDONEA].needs().thirst;
    encounter(
        &mut city,
        &mut review,
        Meeting::MorningPatrol,
        &mut [0.; 2],
        &dir,
    );
    let nav = &assets().nav;
    let gradine = nav.node_point(nav.place("The Gradine").unwrap().node);
    let mut at_gradine = false;
    while clock(&city).office == Office::HighWick {
        review.check(
            Office::HighWick,
            basket(&city).is_none(),
            "basket put away at noon",
        );
        at_gradine |= city.position_of(ASHE).distance(gradine) < 16.;
        review.step(&mut city);
    }
    review.check(Office::HighWick, at_gradine, "Ashe at the Gradine");
    review.check(
        Office::HighWick,
        review.rain_cleared,
        "downpour under the bread awning and release",
    );
    trace(&city);
    println!(
        "#34 at the Waning bell: full {}, back {}",
        review.full, review.back
    );
    let mut walked = [0.; 2];
    encounter(
        &mut city,
        &mut review,
        Meeting::GuardAlreadyPresent,
        &mut walked,
        &None,
    );
    encounter(
        &mut city,
        &mut review,
        Meeting::AfternoonPatrol,
        &mut walked,
        &None,
    );
    let dinner = review.dinner_walk && review.minutes > 10. && review.full && review.back;
    review.check(
        Office::HighWick,
        dinner,
        "walk home, finish dinner and return to work",
    );
    let actor = &city.engine.world().characters[IDONEA];
    let duty = city.engine.round().errand_debug(&id).unwrap();
    review.check(
        Office::HighWick,
        duty.well.is_none() && actor.needs().thirst == water,
        "original water assignment",
    );
    trace(&city);
    let mut home_again = false;
    while clock(&city).office == Office::Lamplight {
        review.check(
            Office::Lamplight,
            basket(&city).is_none(),
            "basket put away at dusk",
        );
        if city.position_of(IDONEA).distance(home) < 5. {
            home_again = true;
            break;
        }
        city.step(vec![]);
    }
    trace(&city);
    println!("#34 dinner {dinner}, home at Lamplight {home_again}");
    review.check(Office::Lamplight, home_again, "walk home at dusk");
    assert!(
        review.failed.is_empty(),
        "#34 failed checks: {:?}",
        review.failed
    );
}

on_level_ground![both_approaches_and_the_walk_home_from_the_shipped_highmarket];

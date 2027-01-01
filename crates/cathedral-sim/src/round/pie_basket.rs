//! Idonea's unlicensed pitch. Only the round knows when the cloth must
//! stay on. The host sees a basket on her arm, never an item or a sale.
use super::*;

pub const IDONEA: &str = "p0013";
pub const ASHE: &str = "p009x";
const MARKET: &str = "The Wickmarket";
/// Where she waits out the rain.
const AWNING: &str = "wickmarket_bread_awning";
pub const COVER_M: f64 = 25.0;
const CLEAR_M: f64 = COVER_M + 1.0;
const DRAW_SECONDS: f64 = 1.0;
const LOOK_SECONDS: f64 = 2.5;
pub(super) const AT_PITCH: f64 = 0.12;

/// The diagonal from the north row to the mouth of the Reach, then
/// round the back of Osanne's stall. The Reach's *named* node is a
/// further 85 m up the road. Only the inside corners see the whole beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Corner {
    NorthRow,
    Mouth,
    Stall,
}

impl Corner {
    const ALL: [Self; 3] = [Self::NorthRow, Self::Mouth, Self::Stall];

    pub fn at(self) -> Vec3 {
        match self {
            Self::NorthRow => Vec3::new(6.125, WALK_Y, 236.375),
            Self::Mouth => Vec3::new(20.125, WALK_Y, 240.125),
            Self::Stall => Vec3::new(4.375, WALK_Y, 248.625),
        }
    }

    fn next(self) -> Self {
        match self {
            Self::NorthRow => Self::Mouth,
            Self::Mouth => Self::Stall,
            Self::Stall => Self::NorthRow,
        }
    }

    fn selling_yaw(self) -> f64 {
        match self {
            Self::NorthRow => 116_f64.to_radians(),
            Self::Mouth => 24_f64.to_radians(),
            Self::Stall => 71_f64.to_radians(),
        }
    }
}

pub(super) fn is_pitch(id: &ActorId, target: Vec3) -> bool {
    id.as_str() == IDONEA && Corner::ALL.iter().any(|c| c.at() == target)
}

pub(super) fn from_pitch(position: Vec3) -> bool {
    Corner::ALL
        .iter()
        .any(|c| c.at().distance(position) <= AT_PITCH)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    Selling,
    Covering,
    Walking,
    LookingBack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Basket {
    pub corner: Corner,
    pub stage: Stage,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Visit {
    day: i64,
    office: Office,
    basket: Basket,
    since: f64,
}

impl Visit {
    fn current(self, time: WorldTime) -> bool {
        self.day == time.day && self.office == time.office
    }

    fn advance(&mut self, now: f64, distance: f64) {
        let age = now - self.since;
        let next = match self.basket.stage {
            Stage::Selling if distance <= COVER_M => Stage::Covering,
            Stage::Covering if age >= DRAW_SECONDS => {
                self.basket.corner = self.basket.corner.next();
                Stage::Walking
            }
            // Called only at rest at the intended corner. Passing 25 m
            // on the way there must never uncover the basket mid-stride.
            Stage::Walking => Stage::LookingBack,
            Stage::LookingBack if age >= LOOK_SECONDS && distance >= CLEAR_M => Stage::Selling,
            _ => return,
        };
        self.basket.stage = next;
        self.since = now;
    }
}

fn first_pitch(person: &Townsperson, time: WorldTime) -> Option<Corner> {
    let leg = round_leg(person, time)?;
    if leg.from != time.office || leg.doing != Arrival::Trade || leg.label != MARKET {
        return None;
    }
    match time.office {
        Office::Dayspring => Some(Corner::NorthRow),
        Office::Waning => Some(Corner::Stall),
        _ => None,
    }
}

fn sergeant(world: &World) -> Option<Vec3> {
    let actor = world.characters.get(ASHE)?;
    (world.is_present(actor.id()) && !world.custody.holds(actor.id())).then(|| actor.position_m())
}

impl Round {
    // At the normal clock, waiting until she is famished puts Idonea at
    // her door just as Ashe sets out again. Take the dinner break when
    // hungry at High Wick, after the usual food, water and duty rungs.
    // The existing domestic walk survives a save. Let the hearth finish
    // feeding her before the long return, even if the Waning bell rings.
    pub(super) fn pie_dinner(
        &self,
        seller: &Character,
        person: &Townsperson,
        leg: &RoundLeg,
        time: WorldTime,
    ) -> Option<Decision> {
        if seller.id().as_str() != IDONEA
            || !matches!(time.office, Office::HighWick | Office::Waning)
            || leg.doing != Arrival::Trade
            || leg.label != MARKET
            || self.owed_at_hold.contains_key(seller.id())
        {
            return None;
        }
        let home = person.home?;
        let hunger = seller.needs().hunger;
        let due = time.office == Office::HighWick && hunger < HUNGER_HUNGRY;
        let finishing = person.motion_cause == motion::MotionCause::Domestic
            && person.travel_target == Some(home)
            && !person.travel_for_intent
            && hunger < HUNGER_MAX;
        if !due && !finishing {
            return None;
        }
        Some(
            if seller.position_m().distance(home) <= CENSUS_HOME_RADIUS_M {
                Decision::Stay
            } else {
                Decision::Travel(home)
            },
        )
    }

    pub(super) fn pie_post(&self, id: &ActorId, time: WorldTime) -> Option<(Vec3, &'static str)> {
        if id.as_str() != IDONEA {
            return None;
        }
        let first = first_pitch(self.people.get(id)?, time)?;
        let pitch = self
            .pies
            .filter(|p| p.current(time))
            .map_or(first, |p| p.basket.corner);
        Some((pitch.at(), MARKET))
    }

    // These duties may interrupt even a covered walk. A conversation
    // pauses it in the usual ladder, leaving the same corner to walk to.
    fn peddling<'a>(&self, world: &'a World, time: WorldTime) -> Option<&'a Character> {
        let seller = world.characters.get(IDONEA)?;
        let id = seller.id();
        let person = self.people.get(id)?;
        (world.is_present(id)
            && !world.custody.holds(id)
            && !world.custody.is_escorting(id)
            && seller.state.intent.is_none()
            && person.food.is_none()
            && (person.phase == Phase::Idle
                || person.phase == Phase::Travelling
                    && !person.travel_for_intent
                    && person.travel_target.is_some_and(|at| is_pitch(id, at)))
            && !self.market_errands.contains_key(id)
            && !self.weather_shelter_intents.contains_key(id)
            && crate::orders::lead_point(world, id).is_none()
            && !things::examining(world, id)
            && things::errand_live(world, id, time.game_days()).is_none())
        .then_some(seller)
    }

    pub fn pie_basket(&self, world: &World) -> Option<Basket> {
        let visit = self.pies?;
        let time = world.current_time?;
        if !visit.current(time) {
            return None;
        }
        let seller = self.peddling(world, time)?;
        let here = visit.basket.corner.at();
        let crossing = visit.basket.stage == Stage::Walking;
        (crossing || seller.position_m().distance(here) <= AT_PITCH).then_some(visit.basket)
    }

    /// Whether `shelter` keeps a place for her: the bread awning, while she is out with the
    /// basket in rain that she would come in from, and has not come in yet. All her pitches
    /// are farther from it than the market folk stand, and they fill it in the first second.
    pub(super) fn keeps_dry(&self, world: &World, shelter: &str) -> bool {
        let comes_in = |seller: &Character| {
            let weather = world.current_weather;
            !world.is_sheltered(seller.position_m())
                && weather_shelter_threshold(seller, seller.id(), weather).is_some()
        };
        let out = |time| {
            self.pies.is_some_and(|visit| visit.current(time))
                && self.peddling(world, time).is_some_and(comes_in)
        };
        shelter == AWNING && world.current_time.is_some_and(out)
    }

    pub(super) fn tick_pies(&mut self, world: &World, time: WorldTime, now: f64, talking: bool) {
        let Some(first) = self.people.get(IDONEA).and_then(|p| first_pitch(p, time)) else {
            self.pies = None;
            return;
        };
        self.pies = self.pies.filter(|p| p.current(time));
        let Some(seller) = self.peddling(world, time) else {
            return;
        };
        let corner = self.pies.map_or(first, |p| p.basket.corner);
        let at = seller.position_m();
        if seller.is_walking() || at.distance(corner.at()) > AT_PITCH {
            return;
        }
        let visit = self.pies.get_or_insert(Visit {
            day: time.day,
            office: time.office,
            basket: Basket {
                corner,
                stage: Stage::Selling,
            },
            since: now,
        });
        if talking {
            match visit.basket.stage {
                Stage::Covering => return,
                Stage::LookingBack => {
                    // Finish the exchange before turning to check the lane.
                    visit.since = now;
                    return;
                }
                _ => {}
            }
        }
        let distance = sergeant(world).map_or(f64::INFINITY, |p| at.distance(p));
        visit.advance(now, distance);
        if visit.basket.corner != corner {
            // The cloth is down. Let the usual priorities and route
            // planner decide this step immediately, even between polls.
            self.people.get_mut(IDONEA).unwrap().next_decision = now;
        }
    }

    /// The turn at the far corner happens after the last footfall.
    /// Publish that bearing on the same channel as the walk.
    pub(crate) fn face_pies(&self, world: &mut World, dt: f64, moved: &mut BTreeSet<ActorId>) {
        let Some(basket) = self.pie_basket(world) else {
            return;
        };
        if basket.stage == Stage::Walking || self.owed_at_hold.contains_key(IDONEA) {
            return;
        }
        let watch = sergeant(world);
        let seller = world.characters.get_mut(IDONEA).unwrap();
        if seller.is_walking() {
            return;
        }
        let yaw = match (basket.stage, watch) {
            (Stage::LookingBack, Some(there)) => {
                let to = there - seller.position_m();
                (-to.x).atan2(-to.z)
            }
            _ => basket.corner.selling_yaw(),
        };
        let delta = yaw - seller.facing_yaw();
        let delta = delta.sin().atan2(delta.cos());
        if delta.abs() > 1e-6 {
            let turn = 3.8 * dt;
            seller.state.facing_yaw += delta.clamp(-turn, turn);
            moved.insert(seller.id().clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Significance,
        nav::LocalPathBudget,
        round::tests::{person, test_weather, weather_person},
    };

    #[test]
    fn another_sergeant_or_another_ashe_at_the_stall_is_not_havise() {
        // Identity lookup only. No rounds are seeded and nobody moves.
        let mut world = World::new();
        for (id, job) in [("p009z", "bailiff_and_gaoler"), ("fg2sh", "salt_trader")] {
            world.add_character(person(
                id,
                Corner::Stall.at(),
                Some(job),
                Significance::Minor,
            ));
        }
        assert_eq!(sergeant(&world), None);
    }

    #[test]
    fn cloth_has_a_threshold_a_committed_destination_and_a_clear_margin() {
        let mut visit = Visit {
            day: 2,
            office: Office::Dayspring,
            basket: Basket {
                corner: Corner::NorthRow,
                stage: Stage::Selling,
            },
            since: 0.,
        };
        visit.advance(12., 25.001);
        assert_eq!(visit.basket.stage, Stage::Selling);
        visit.advance(13., 25.);
        visit.advance(13.99, 30.);
        assert_eq!(visit.basket.stage, Stage::Covering);
        assert_eq!(visit.basket.corner, Corner::NorthRow);
        visit.advance(14., 30.);
        assert_eq!(visit.basket.stage, Stage::Walking);
        assert_eq!(visit.basket.corner, Corner::Mouth);
        visit.advance(21., 32.);
        visit.advance(23.49, 32.);
        assert_eq!(visit.basket.stage, Stage::LookingBack);
        visit.advance(24., 24.);
        visit.advance(25., 25.1);
        assert_eq!(visit.basket.stage, Stage::LookingBack);
        visit.advance(26., 26.);
        assert_eq!(visit.basket.stage, Stage::Selling);
        visit.advance(27., 23.);
        visit.advance(28., 21.);
        assert_eq!(visit.basket.corner, Corner::Stall);
        assert!(!visit.current(WorldTime::at_office(2, Office::Waning)));
        assert!(!visit.current(WorldTime::at_office(3, Office::Dayspring)));
    }

    /// Nine merchants stand at the edge of the bread awning when the rain comes, and they
    /// decide before her. Four of them get in, and the fifth place is hers. They take all
    /// five without the basket, and in a drizzle that she does not mind. When they were there
    /// before the basket, she does not come in as the sixth.
    #[test]
    fn the_bread_awning_keeps_a_place_while_the_basket_is_out() {
        let shelters = include_str!("../../../../assets/world/shelters.json");
        let shelters = crate::ShelterMap::from_json_str(shelters).expect("shelters.json parses");
        let shelters = std::sync::Arc::new(shelters);
        let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05);
        let time = clock.at(0.0);
        let seller = ActorId::from_raw(IDONEA);
        for nav in [NavData::level(), NavData::terraced().unwrap()] {
            let under_it = |kind, precipitation, basket_is_out: [bool; 2]| {
                let mut world = World::new();
                world.shelters = shelters.clone();
                world.current_time = Some(time);
                world.current_weather = Some(test_weather(kind, precipitation));
                let mut round = Round::default();
                let edge = nav.node_point(631);
                let market = (0..9).map(|n| (format!("wet{n}"), edge));
                for (id, at) in market.chain([(IDONEA.to_owned(), Corner::Mouth.at())]) {
                    assert!(!world.shelters.is_sheltered(at), "{id}");
                    let trade = if id == IDONEA {
                        "market_seller"
                    } else {
                        "merchant"
                    };
                    world.add_character(person(&id, at, Some(trade), Significance::Minor));
                    round
                        .people
                        .insert(ActorId::from_raw(id), weather_person(at));
                }
                round.people.get_mut(&seller).unwrap().next_decision = 1.0;
                let visit = Visit {
                    day: time.day,
                    office: time.office,
                    basket: Basket {
                        corner: Corner::Mouth,
                        stage: Stage::Selling,
                    },
                    since: 0.0,
                };
                let held = BTreeSet::new();
                let mut nudges = Vec::new();
                for (now, out) in [0.0, 1.0].into_iter().zip(basket_is_out) {
                    round.pies = out.then_some(visit);
                    run_ladder(
                        &mut round,
                        &mut world,
                        &nav,
                        &clock,
                        now,
                        &held,
                        &mut nudges,
                    );
                }
                let dry = |id: &ActorId| round.weather_shelter(&world, id) == Some(AWNING);
                let others = round.people.keys().filter(|id| **id != seller);
                (dry(&seller), others.filter(|id| dry(id)).count())
            };
            let (rain, drizzle) = (WeatherKind::Downpour, WeatherKind::Drizzle);
            assert_eq!(under_it(rain, 0.9, [true, true]), (true, 4));
            assert_eq!(under_it(rain, 0.9, [false, false]), (false, 5));
            assert_eq!(under_it(drizzle, 0.15, [true, true]), (false, 5));
            assert_eq!(under_it(rain, 0.9, [false, true]), (false, 5));
        }
    }

    #[test]
    fn three_exact_walks_loop_round_the_stall_at_the_mouth() {
        for nav in [NavData::level(), NavData::terraced().unwrap()] {
            let mouth = Corner::Mouth.at();
            assert!(mouth.distance(nav.node_point(54)) < 2.5);
            let name = nav.place("The Draper's Reach").unwrap();
            assert!(mouth.distance(nav.node_point(name.node)) > 80.);
            // A straight cut through Osanne's pitch here would be visible.
            assert!(!nav.segment_walkable_exact(mouth, Corner::Stall.at()));
            for corner in Corner::ALL {
                let (a, b) = (corner.at(), corner.next().at());
                let walk = nav.local_route(a, b, LocalPathBudget::VISIT).unwrap();
                assert_eq!(walk.points.first(), Some(&a));
                assert_eq!(walk.points.last(), Some(&b));
                assert!((12.0..=30.0).contains(&walk.length_m));
                for step in walk.points.windows(2) {
                    assert!(nav.segment_walkable_exact(step[0], step[1]), "{step:?}");
                }
            }
        }
        assert_eq!(Corner::Stall.next(), Corner::NorthRow);
    }
}

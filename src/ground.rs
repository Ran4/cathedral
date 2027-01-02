//! Which city a run plays in, and the height of its ground.
//!
//! The sim is level in both cities: its Y is the height over the street. This is the
//! one place that turns such a place into one of the drawn city, and back.

use std::{ops::Deref, sync::Arc};

use bevy::{ecs::system::SystemParam, math::DVec2, prelude::*};
#[cfg(test)]
use cathedral_sim::terrain::{Profile, Terrain};
use cathedral_sim::{
    EngineMessage, Vec3 as SimVec3, WALK_Y, off_plane,
    terrain::{Shoulder, Stair, shoulders, stairs},
};

/// The two cities have the same houses and streets on the same plan. A run plays in
/// one of them from its first frame to its last, so ask this resource and keep no
/// choice of your own. A test world without it is on level ground, as it is without
/// [`Ground`].
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum City {
    /// The city on level ground, at Y = 0.
    Level,
    /// The city that climbs from the river to the cathedral at 30 m.
    Terraces,
}

impl City {
    fn named(name: &str) -> Option<Self> {
        match name.trim() {
            "level" => Some(Self::Level),
            "terraces" => Some(Self::Terraces),
            _ => None,
        }
    }

    /// The city of this run: the one that `CATHEDRAL_CITY` names, or else the one in
    /// `config.ron`, or else the one that climbs. A name that is neither is worth a word,
    /// and then it is not used.
    pub fn for_this_run(file: &str, run: Option<&str>) -> Self {
        let known = |name: &str| {
            let city = Self::named(name);
            if city.is_none() {
                eprintln!("There is no city {name:?}, only \"level\" and \"terraces\".");
            }
            city
        };
        run.and_then(known)
            .or_else(|| known(file))
            .unwrap_or(Self::Terraces)
    }

    /// The ground that this city stands on.
    #[cfg(test)]
    pub fn profile(self) -> Profile {
        match self {
            Self::Level => Profile::Flat,
            Self::Terraces => Profile::City,
        }
    }
}

/// The height of the street at `[x, z]`, with its kerbs and steps.
type Street = dyn Fn(Vec2) -> f32 + Send + Sync;

/// The ground of the city that this run plays in, as `City` chose it. Every place in
/// the game is one of the drawn city, and every place in the sim a level one. What
/// passes between them passes here.
#[derive(Resource, Clone, Default)]
pub(crate) struct Ground(Option<Arc<Hill>>);

struct Hill {
    street: Box<Street>,
    /// The stairs, each in the box around it.
    stairs: Vec<(Rect, &'static Stair)>,
    /// The rows of stone beside them, in the same way.
    shoulders: Vec<(Rect, &'static Shoulder)>,
    floors: [Floor; HOUSES.len() + OX_FLOORS.len()],
    /// The floor that the loft over the Hungry Ox counts from, as far as the house goes.
    loft: Floor,
    /// The stones of each open house, in the box around it.
    laid: Vec<(Rect, Vec<Stone>)>,
    /// The way along the top of the wall and its stairs, in the same way.
    slopes: Vec<(Rect, Floor)>,
}

/// A floor high over the street that climbs from one end to the other. The sim is level up there too.
pub(crate) struct Slope {
    /// The middle of both ends, and half as broad as it is.
    pub ends: [Vec2; 2],
    pub half: f32,
    /// How high the level ground of the sim is at either end.
    pub y: [f32; 2],
}

/// A flat stone of the floor of an open house: its outline, which is convex, and its top.
pub(crate) struct Stone {
    pub ring: Vec<Vec2>,
    pub top: f32,
}

/// What somebody stands on in a house.
struct Under {
    y: f32,
    /// As `Floor::low`.
    low: bool,
    /// There are steps here.
    steps: bool,
}

/// The floor of a house, whatever the ground does under it.
struct Floor {
    /// A corner of the plan and the way along one side, and how far the floor goes that way
    /// and square to it.
    corner: Vec2,
    along: Vec2,
    size: Vec2,
    /// How high it is at that side and at the one across from it. Where the two differ there
    /// are steps between, and those are a slope to a body, as every stair is.
    y: [f32; 2],
    /// The room is as low as the street outside. Otherwise only who is up in the
    /// house stands on its floor, or up on the wall.
    low: bool,
    /// Whoever climbs it is on the walk plane, as on a stair in the street.
    steps: bool,
}

/// The houses that people walk about in: the plan from corner to corner, the point of
/// the street outside that the floor is level with, and `Floor::low`.
const HOUSES: [([f32; 4], [f32; 2], bool); 3] = [
    // The Stone House, by its door to the court.
    ([39.0, -211.2, 50.0, -203.2], [39.0, -206.8], true),
    // The pawnshop with its stair down to the court, by the street door.
    ([-196.3, 25.9, -179.5, 46.6], [-198.2, 35.0], false),
    // The dev building with its stair and gallery, by the foot of the stair.
    ([171.5, -462.0, 184.5, -452.5], [171.0, -453.3], false),
];

/// The Hungry Ox stands askew, and its floors are level with nothing outside. They count along
/// its front and into it, from the corner by the lane of the painted ox.
const OX: ([f32; 2], [f32; 2]) = ([-248.682_13, -351.675_17], [0.996_194_7, -0.087_155_74]);
/// From where to where along the front and into the house, and how high at either end: the
/// passage, its four steps, those from the store up to the larder door, the store with the stair to
/// the loft, the kitchen, the public room with the walls that one goes in through, the two rooms west
/// of the passage, and the dancing floor. Those steps in the store are off the walk plane, as its
/// floor is, and no steps to `Ground::lower`.
const OX_FLOORS: [([f32; 4], [f32; 2]); 8] = [
    ([9.06, 0.0, 10.92, 16.35], [OX_HOUSE_M; 2]),
    ([9.06, 16.35, 10.92, 17.55], [OX_HOUSE_M, OX_LANE_M]),
    ([13.05, 9.70, 14.65, 10.90], [OX_HOUSE_M, OX_LANE_M]),
    ([10.92, 0.0, 20.0, 10.90], [OX_HOUSE_M; 2]),
    ([10.92, 10.90, 20.0, 17.55], [OX_LANE_M; 2]),
    ([8.90, 17.55, 20.0, 28.0], [OX_LANE_M; 2]),
    ([0.0, 0.0, 9.06, 16.90], [OX_HOUSE_M; 2]),
    ([0.0, 16.90, 9.06, 28.0], [OX_LANE_M; 2]),
];
const OX_LARDER_STEPS: usize = 2;
const OX_HOUSE_M: f32 = 4.757;
/// The public room is as high as the lane behind the house.
const OX_LANE_M: f32 = 5.357;
/// Whoever is this high over that floor is in the loft, which is as high over it in both cities. The
/// room under it is not.
const OX_LOFT_M: f32 = crate::city::hungry_ox::loft::UP;

impl Ground {
    /// A city's ground for a test, without its landings, level places and kerbs.
    #[cfg(test)]
    pub fn of(city: City) -> Self {
        match city {
            City::Level => Self::default(),
            City::Terraces => {
                let land = Terrain::new(city.profile()).expect("the ground of the city");
                Self::on(move |at| {
                    // Beyond its edge the land goes on level.
                    let [x, z] = at.to_array().map(f64::from);
                    let edge = [x.clamp(-402.5, 385.0), z.clamp(-500.0, 390.0)];
                    land.sample(edge).unwrap_or_default()[0] as f32
                })
            }
        }
    }

    /// The city of the terraces, with its stairs, on these streets.
    pub fn on(street: impl Fn(Vec2) -> f32 + Send + Sync + 'static) -> Self {
        let houses = HOUSES.map(|([x0, z0, x1, z1], door, low)| Floor {
            corner: vec2(x0, z0),
            along: Vec2::X,
            size: vec2(x1 - x0, z1 - z0),
            y: [street(door.into()); 2],
            low,
            steps: false,
        });
        let (corner, along) = (Vec2::from(OX.0), Vec2::from(OX.1));
        let askew = |([u0, v0, u1, v1], y): ([f32; 4], [f32; 2])| Floor {
            corner: corner + along * u0 + along.perp() * v0,
            along,
            size: vec2(u1 - u0, v1 - v0),
            steps: y[0] != y[1],
            y,
            low: true,
        };
        let mut ox = OX_FLOORS.map(askew);
        ox[OX_LARDER_STEPS].steps = false;
        let mut floors = houses.into_iter().chain(ox);
        let floors = std::array::from_fn(|_| floors.next().expect("as many as there are"));
        let around = |outline: [[f64; 2]; 4]| {
            let [a, b, c, d] = outline.map(|p| DVec2::from(p).as_vec2());
            let plan = Rect::from_corners(a, b).union(Rect::from_corners(c, d));
            plan.inflate(0.1)
        };
        let stairs = stairs().iter().map(|s| (around(s.outline()), s));
        let shoulders = shoulders().iter().map(|row| (around(row.outline), row));
        Self(Some(Arc::new(Hill {
            street: Box::new(street),
            stairs: stairs.collect(),
            shoulders: shoulders.collect(),
            floors,
            loft: askew(([0.0, 0.0, 20.0, 28.0], [OX_HOUSE_M; 2])),
            laid: Vec::new(),
            slopes: Vec::new(),
        })))
    }

    /// The same with these stones in it, a house at a time. Where a house is open the land goes
    /// on under its floor, which is as low as the street.
    pub fn with_floors(mut self, houses: Vec<Vec<Stone>>) -> Self {
        let hill = self.0.as_mut().and_then(Arc::get_mut);
        let hill = hill.expect("a city that climbs, and nobody has its ground yet");
        let around = |stones: Vec<Stone>| {
            let mut corners = stones.iter().flat_map(|stone| &stone.ring);
            let first = *corners.next().expect("a stone with corners");
            let bounds = corners.fold((first, first), |(low, high), &at| {
                (low.min(at), high.max(at))
            });
            (
                Rect::from_corners(bounds.0, bounds.1).inflate(SEAM_M),
                stones,
            )
        };
        hill.laid = houses.into_iter().map(around).collect();
        self
    }

    /// The same with the way up on the wall of the city. It is over the street, or over the place of the wall itself.
    pub fn with_slopes(mut self, slopes: Vec<Slope>) -> Self {
        let hill = self.0.as_mut().and_then(Arc::get_mut);
        let hill = hill.expect("a city that climbs, and nobody has its ground yet");
        let floor = |Slope { ends: [from, to], half, y }: Slope| {
            let (way, long) = (to - from).normalize_and_length();
            // Square to it is the way.
            let along = -way.perp();
            let corner = from - along * half;
            let size = vec2(2.0 * half, long);
            let around = Rect::from_corners(corner, corner + along * size.x)
                .union(Rect::from_corners(to - along * half, to + along * half));
            let floor = Floor { corner, along, size, y, low: false, steps: false };
            (around.inflate(0.1), floor)
        };
        hill.slopes = slopes.into_iter().map(floor).collect();
        self
    }

    /// The height of the street at a point of the plan. In a room as low as the street
    /// it is that of the floor, and on a stair that of the slope through its treads. The
    /// level city has none anywhere: there the kerb of the Cut is still
    /// `CutMarginProfile`'s to add.
    pub fn y(&self, plan: Vec2) -> f32 {
        self.0.as_ref().map_or(0.0, |hill| match hill.floor(plan) {
            Some(floor) if floor.low => floor.y,
            _ => hill.walk(plan),
        })
    }

    /// The top of the tread at a point, for what lies on a stair. A body walks at `y`.
    pub fn tread(&self, plan: Vec2) -> Option<f32> {
        let hill = self.0.as_ref()?;
        let (stair, p) = (hill.stair(plan)?, plan.as_dvec2().to_array());
        // The treads follow the street at both ends, but never another stair.
        let [along, side] = stair.local(p);
        let slope = f64::from(hill.slope(stair, plan, false));
        let over = slope - stair.at(along / stair.length(), side);
        Some((stair.tread(p) + over) as f32)
    }

    /// A place in the game that is written down by its height over the street.
    pub fn over(&self, place: Vec3) -> Vec3 {
        let hill = self.0.as_ref();
        let loft = hill.and_then(|hill| hill.loft(place.xz(), place.y));
        place.with_y(place.y + loft.unwrap_or_else(|| self.y(place.xz())))
    }

    /// A place of the sim, in the drawn city.
    pub fn raise(&self, at: SimVec3) -> SimVec3 {
        let Some(hill) = &self.0 else { return at };
        let plan = at.as_vec3().xz();
        if let Some(floor) = hill.loft(plan, at.y as f32) {
            return at.with_y(at.y + f64::from(floor));
        }
        let street = || f64::from(hill.walk(plan));
        let y = match hill.floor(plan) {
            Some(floor) if floor.low => at.y + f64::from(floor.y),
            // The lowest treads of a stair can lie under the street that they meet.
            Some(floor) if off_plane(at) => (at.y + f64::from(floor.y)).max(street() + WALK_Y),
            _ => at.y + street(),
        };
        SimVec3 { y, ..at }
    }

    /// The same for the player, who can have got up on the stones beside a stair.
    pub fn raise_player(&self, at: SimVec3) -> SimVec3 {
        let up = self.raise(at);
        let hill = self.0.as_ref();
        match hill.and_then(|hill| hill.stone(at.as_vec3().xz())) {
            Some(stone) => up.with_y(up.y.max(stone + WALK_Y)),
            None => up,
        }
    }

    /// A place of the drawn city, for the sim.
    pub fn lower(&self, at: SimVec3) -> SimVec3 {
        let Some(hill) = &self.0 else { return at };
        let plan = at.as_vec3().xz();
        let over = |y: f32| SimVec3 {
            y: at.y - f64::from(y),
            ..at
        };
        let on = |y: f64| (at.y - y - WALK_Y).abs() < 0.35;
        if let Some(floor) = hill.loft(plan, at.y as f32 - OX_HOUSE_M) {
            return over(floor);
        }
        match hill.floor(plan) {
            // Who climbs a stair is up to a step and a half off its slope, and is on the
            // plane all the same. So is who stands on the stones beside it.
            Some(floor) if floor.steps && on(floor.y.into()) => at.with_y(WALK_Y),
            Some(floor) if floor.low || off_plane(over(floor.y)) => over(floor.y),
            _ => match hill.stone(plan) {
                Some(stone) if on(stone) => at.with_y(WALK_Y),
                _ => over(hill.walk(plan)),
            },
        }
    }

    /// How a place of the drawn city lies over its street or its floor. What asks for
    /// somebody "on the ground", or asks the rooms or the areas, asks with this.
    pub fn level(&self, place: Vec3) -> Vec3 {
        self.lower(place.as_dvec3()).as_vec3()
    }

    /// Raise every place in a message from the sim.
    pub fn raise_all(&self, message: &mut EngineMessage) {
        if self.0.is_none() {
            return;
        }
        let raise = |at: &mut SimVec3| *at = self.raise(*at);
        match message {
            // The first word of a city, after a start or a load, has everybody in it.
            EngineMessage::Ready { snapshot: city, .. } | EngineMessage::Snapshot(city) => {
                for actor in &mut city.actors {
                    raise(&mut actor.position_m);
                }
                for mark in &mut city.marks {
                    mark.point = self.raise(mark.point.into()).into();
                }
                for cart in &mut city.road_carts {
                    cart.walk.iter_mut().for_each(raise);
                }
            }
            EngineMessage::Movement { moved } => {
                for actor in moved {
                    raise(&mut actor.position_m);
                }
            }
            EngineMessage::Lamps { lamps } => {
                for lamp in lamps {
                    raise(&mut lamp.position_m);
                }
            }
            EngineMessage::Dogs { dogs } => {
                for dog in dogs {
                    raise(&mut dog.position_m);
                }
            }
            EngineMessage::Speech {
                speaker_position_m, ..
            } => raise(speaker_position_m),
            EngineMessage::Sound { position_m, .. } => raise(position_m),
            EngineMessage::LawStanding { custody, .. } => {
                if let Some(custody) = custody {
                    raise(&mut custody.anchor_m);
                }
            }
            // The map reads a ward's place in the plan, and lightning has one in the
            // sky. The others have none.
            EngineMessage::WardHeat { .. }
            | EngineMessage::CityMap(_)
            // The lantern raises the one place it has itself, for it knows a better one
            // as long as nobody loads a city.
            | EngineMessage::PlayerLantern(_)
            | EngineMessage::Lightning(_)
            | EngineMessage::Clock { .. }
            | EngineMessage::Weather(_)
            | EngineMessage::ResidentStates { .. }
            | EngineMessage::WorldEvent { .. }
            | EngineMessage::Gesture { .. }
            | EngineMessage::CommandResult { .. }
            | EngineMessage::TranscriptionResult { .. }
            | EngineMessage::Status(_)
            | EngineMessage::TtsReady { .. }
            | EngineMessage::TtsChunk { .. }
            | EngineMessage::TtsStreamEnd { .. }
            | EngineMessage::TtsFailed { .. }
            | EngineMessage::PromptExchange { .. }
            | EngineMessage::Journal { .. }
            | EngineMessage::ChalkStanding { .. }
            | EngineMessage::Merels(_)
            | EngineMessage::Case { .. }
            | EngineMessage::Things { .. }
            | EngineMessage::Lodging(_)
            // The places in it are the sim's own, and who draws them asks the ground.
            | EngineMessage::Evening(_)
            // It counts as `rooms.json` does, and so does who draws it.
            | EngineMessage::Room(_)
            | EngineMessage::Asleep(_)
            | EngineMessage::Woke { .. }
            | EngineMessage::Diagnostic(_) => {}
        }
    }
}

/// The ground, for a system. It is level where nobody has laid any.
#[derive(SystemParam)]
pub(crate) struct Land<'w>(Option<Res<'w, Ground>>);

impl Deref for Land<'_> {
    type Target = Ground;

    fn deref(&self) -> &Ground {
        static LEVEL: Ground = Ground(None);
        self.0.as_deref().unwrap_or(&LEVEL)
    }
}

impl Floor {
    /// How far a point is along the first side, and square to it.
    fn local(&self, plan: Vec2) -> Vec2 {
        let from = plan - self.corner;
        vec2(from.dot(self.along), from.dot(self.along.perp()))
    }

    fn holds(&self, plan: Vec2) -> bool {
        Rect::from_corners(Vec2::ZERO, self.size).contains(self.local(plan))
    }

    fn y(&self, plan: Vec2) -> f32 {
        let [near, far] = self.y;
        near + (far - near) * self.local(plan).y / self.size.y
    }
}

/// The stones of a floor lie this near to each other.
const SEAM_M: f32 = 0.08;

impl Stone {
    fn holds(&self, plan: Vec2) -> bool {
        let sides = self.ring.iter().zip(self.ring.iter().cycle().skip(1));
        // How far to the left of each side the point is. The outline can go round either way.
        let mut left = sides.map(|(&a, &b)| (b - a).normalize_or_zero().perp_dot(plan - a));
        left.clone().all(|off| off >= -SEAM_M) || left.all(|off| off <= SEAM_M)
    }
}

impl Hill {
    /// The floor that somebody counts from who is so high up over the room of the Hungry Ox that
    /// they are in the loft.
    fn loft(&self, plan: Vec2, up: f32) -> Option<f32> {
        (up > OX_LOFT_M && self.loft.holds(plan)).then(|| self.loft.y(plan))
    }

    fn floor(&self, plan: Vec2) -> Option<Under> {
        let open = self.laid.iter().filter(|(around, _)| around.contains(plan));
        let mut stones = open.flat_map(|(_, stones)| stones);
        if let Some(stone) = stones.find(|stone| stone.holds(plan)) {
            return Some(Under {
                y: stone.top,
                low: true,
                steps: false,
            });
        }
        let slopes = self.slopes.iter().filter(|(around, _)| around.contains(plan));
        // A stair on the wall is no street: from its first step on one is off the plane there, as the guard is.
        let mut floors = self.floors.iter().chain(slopes.map(|(_, floor)| floor));
        let floor = floors.find(|floor| floor.holds(plan))?;
        Some(Under {
            y: floor.y(plan),
            low: floor.low,
            steps: floor.steps,
        })
    }

    /// The stair at a point. A landing reaches a little farther than its own edge, over
    /// the crack between it and its flight.
    fn stair(&self, plan: Vec2) -> Option<&'static Stair> {
        const CRACK_M: f64 = 0.05;
        let p = plan.as_dvec2().to_array();
        let near = self
            .stairs
            .iter()
            .filter(|(around, _)| around.contains(plan));
        near.map(|&(_, stair)| stair).find(|stair| {
            if stair.steps > 0 {
                return stair.holds(p);
            }
            let ([along, side], [left, right]) = (stair.local(p), stair.sides[0]);
            (-CRACK_M..stair.length() + CRACK_M).contains(&along)
                && (left - CRACK_M..right + CRACK_M).contains(&side)
        })
    }

    /// The stone that somebody can stand on at a point: the slope of a stair, or the top of
    /// a row beside one. Only the player gets up on those, so `walk` leaves them out.
    fn stone(&self, plan: Vec2) -> Option<f64> {
        if let Some(stair) = self.stair(plan) {
            return Some(f64::from(self.slope(stair, plan, true)));
        }
        let p = plan.as_dvec2().to_array();
        let mut rows = self.shoulders.iter();
        let row = rows.find(|(around, row)| around.contains(plan) && row.holds(p));
        row.map(|(_, row)| row.height(p))
    }

    /// The height that a body walks at.
    fn walk(&self, plan: Vec2) -> f32 {
        match self.stair(plan) {
            Some(stair) => self.slope(stair, plan, true),
            None => (self.street)(plan),
        }
    }

    /// A stair is a slope to a body, from the street below to the street above, so that
    /// nobody jerks from tread to tread or at the ends. One can end at the side of another,
    /// and then it `joins` the slope of that one. Two can meet so at their corners, so the
    /// other one asks for the street alone.
    fn slope(&self, stair: &Stair, plan: Vec2, joins: bool) -> f32 {
        let [along, side] = stair.local(plan.as_dvec2().to_array());
        let share = along / stair.length();
        if stair.steps == 0 {
            return stair.at(share, side) as f32;
        }
        let [left, right] = stair.reach(share);
        let across = (side - left) / (right - left);
        // The street can meet a stair askew. Where it is farther off there is a wall.
        let end = |share: f64, past: f64| {
            let [left, right] = stair.reach(share);
            let side = left + (right - left) * across;
            let own = stair.at(share, side);
            let next = DVec2::from(stair.place(stair.length() * share + past, side)).as_vec2();
            let street = match self.stair(next) {
                Some(landing) if landing.steps == 0 => landing.heights[0][0],
                Some(other) if joins && !std::ptr::eq(other, stair) => {
                    f64::from(self.slope(other, next, false))
                }
                _ => f64::from((self.street)(next)),
            };
            if (street - own).abs() < 0.4 {
                street
            } else {
                own
            }
        };
        let (foot, head) = (end(0.0, -0.02), end(1.0, 0.02));
        (foot + (head - foot) * share) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use cathedral_sim::{
        NavData,
        rooms::{ROOMS_JSON, Rooms},
    };

    #[test]
    fn a_player_who_has_not_chosen_gets_the_city_that_climbs() {
        let shipped = AppConfig::default().city;
        assert_eq!(City::for_this_run(&shipped, None), City::Terraces);
        assert_eq!(City::Terraces.profile(), Profile::City);
        // A file from before there were two, and the one that is committed.
        let old: AppConfig = ron::from_str("(fullscreen: false)").unwrap();
        assert_eq!(old.city, shipped);
        let committed = std::fs::read_to_string(crate::config::DEFAULT_CONFIG_PATH).unwrap();
        let committed: AppConfig = ron::from_str(&committed).unwrap();
        assert_eq!(committed.city, shipped);
    }

    #[test]
    fn the_level_city_is_there_for_who_asks_for_it() {
        let asked: AppConfig = ron::from_str("(city: \"level\")").unwrap();
        assert_eq!(City::for_this_run(&asked.city, None), City::Level);
        let shipped = AppConfig::default().city;
        assert_eq!(City::for_this_run(&shipped, Some("level")), City::Level);
        assert_eq!(City::Level.profile(), Profile::Flat);
        // A change of voice writes the whole file anew, and the city stays in it.
        let written = ron::to_string(&asked).unwrap();
        let read: AppConfig = ron::from_str(&written).unwrap();
        assert_eq!(City::for_this_run(&read.city, None), City::Level);
    }

    #[test]
    fn the_run_has_the_last_word_and_a_wrong_name_has_none() {
        for (file, run, wanted) in [
            ("terraces", None, City::Terraces),
            ("level", Some("terraces"), City::Terraces),
            ("terraces", Some("level"), City::Level),
            ("terraces", Some("terrace"), City::Terraces),
            ("level", Some("terrace"), City::Level),
            ("hills", None, City::Terraces),
            ("hills", Some(""), City::Terraces),
        ] {
            assert_eq!(City::for_this_run(file, run), wanted, "{file:?} {run:?}");
        }
    }

    /// One wrong word must not cost the player the rest of the file.
    #[test]
    fn a_wrong_name_leaves_the_other_settings_alone() {
        let config: AppConfig = ron::from_str("(width: 1280, city: \"hills\")").unwrap();
        assert_eq!(config.width, 1280);
        assert_eq!(City::for_this_run(&config.city, None), City::Terraces);
    }

    fn streets() -> NavData {
        crate::city::terrain_trial::navigation()
    }

    fn at(x: f64, y: f64, z: f64) -> SimVec3 {
        SimVec3::new(x, y, z)
    }

    /// The level city hands every place on, to the last bit.
    #[test]
    fn the_level_city_changes_no_place() {
        let ground = Ground::of(City::Level);
        for place in [
            at(0.1, 0.902, 95.3),
            at(44.5, WALK_Y, -207.2),
            at(-1e9, -0.0, 7.7),
        ] {
            let bits = |p: SimVec3| p.to_array().map(f64::to_bits);
            assert_eq!(bits(ground.raise(place)), bits(place));
            assert_eq!(bits(ground.lower(place)), bits(place));
            assert_eq!(ground.over(place.as_vec3()), place.as_vec3());
            assert_eq!(ground.level(place.as_vec3()), place.as_vec3());
        }
    }

    /// Squares of the design, each at its height, and the way back from there.
    #[test]
    fn a_body_stands_on_the_street_and_comes_back_level() {
        let (ground, nav) = (Ground::of(City::Terraces), streets());
        for (name, wanted) in [
            ("The River Gate", 0.8),
            ("Maren's Green", 9.0),
            ("The Tallage", 13.0),
            ("The Wickmarket", 14.0),
            ("The Bellstand", 21.0),
            ("The Gradine", 30.0),
        ] {
            let level = nav.node_point(nav.place(name).unwrap().node);
            let y = ground.raise(level).y - WALK_Y;
            assert!((y - wanted).abs() < 0.05, "{name}: {y:.3}, not {wanted}");
        }
        let mut worst = (0.0, 0);
        for node in 0..nav.node_count() {
            for lift in [0.0, 1.2, 9.0] {
                let level = nav.node_point(node) + SimVec3::Y * lift;
                // Through the f32 of the game, as a player goes.
                let drawn = ground.raise(level).as_vec3().as_dvec3();
                let off = (ground.lower(drawn).y - level.y).abs();
                if off > worst.0 {
                    worst = (off, node);
                }
            }
        }
        println!("LIV_GROUND nodes={} worst={worst:?}", nav.node_count());
        assert!(worst.0 < 1e-4, "{worst:?}");
    }

    /// From the street before a stair to the street or the landing after it a body rises
    /// evenly. It keeps near the stone, and who stands on the stone itself is in the street.
    #[test]
    fn nobody_jerks_on_the_stairs() {
        let ground = Ground::of(City::Terraces);
        let (mut jerks, mut off) = (Vec::new(), Vec::new());
        for stair in stairs().iter().filter(|stair| stair.steps > 0) {
            let long = stair.length();
            let step = (stair.heights[1][0] - stair.heights[0][0]) / f64::from(stair.steps);
            let middle = |along: f64| {
                let [left, right] = stair.reach((along / long).clamp(0.0, 1.0));
                stair.place(along, (left + right) / 2.0)
            };
            let height = |along: f64| {
                let [x, z] = middle(along);
                ground.raise(at(x, 0.0, z)).y
            };
            // Two centimetres at a time, as somebody walks in a hundredth of a second.
            let dots = ((long + 0.4) / 0.02) as usize;
            let heights = (0..=dots).map(|i| height(i as f64 * 0.02 - 0.2));
            let heights: Vec<f64> = heights.collect();
            let jerk = heights.windows(2).map(|y| (y[1] - y[0]).abs());
            jerks.push((jerk.fold(0.0, f64::max), stair.foot));

            for share in [0.02, 0.3, 0.55, 0.98] {
                let [x, z] = middle(long * share);
                let stone = stair.tread([x, z]);
                off.push(((height(long * share) - stone).abs(), stair.foot));
                for lift in [0.0, step] {
                    let body = at(x, stone + lift + WALK_Y, z);
                    assert_eq!(ground.lower(body).y, WALK_Y, "{:?} at {share}", stair.foot);
                }
            }
        }
        let worst = |mut of: Vec<(f64, [f64; 2])>| {
            of.sort_by(|a, b| b.0.total_cmp(&a.0));
            of[0]
        };
        let (jerk, off) = (worst(jerks), worst(off));
        println!("LIV_STAIRS jerk={jerk:.3?} off the stone={off:.3?}");
        assert!(jerk.0 < 0.03, "{jerk:?}");
        assert!(off.0 < 0.35, "{off:?}");
    }

    /// Who stands on a stone beside a stair is in the street, and a load puts them back on
    /// top of it.
    #[test]
    fn the_stones_beside_a_stair_are_street_too() {
        let ground = Ground::of(City::Terraces);
        let mut asked = 0;
        for row in shoulders() {
            let [a, b, c, d] = row.outline.map(DVec2::from);
            for stone in 0..row.stones {
                let share = (f64::from(stone) + 0.5) / f64::from(row.stones);
                let middle = a.lerp(b, share).midpoint(d.lerp(c, share));
                if ground.tread(middle.as_vec2()).is_some() {
                    continue;
                }
                let body = at(middle.x, row.top(stone) + WALK_Y, middle.y);
                let level = ground.lower(body);
                assert_eq!(level.y, WALK_Y, "{body:?}");
                let back = ground.raise_player(level);
                assert!((back.y - body.y).abs() < 1e-4, "{body:?}");
                asked += 1;
            }
        }
        let all: u32 = shoulders().iter().map(|row| row.stones).sum();
        println!(
            "LIV_SHOULDERS rows={} stones={asked} of {all}",
            shoulders().len()
        );
        assert!(all > 50 && asked * 10 > all * 9, "{asked} of {all}");
    }

    /// Everybody up in a house is on its own floor, and on the stairs down from it
    /// nobody sinks into the street.
    #[test]
    fn the_rooms_keep_their_level_floors() {
        let ground = Ground::of(City::Terraces);
        let rooms = Rooms::parse(ROOMS_JSON).unwrap();
        let mut faults = Vec::new();
        // Those on the wall are in `city::wall_walk`, which knows how that climbs.
        for node in rooms.nodes.iter().filter(|node| !node.is_on_the_wall()) {
            let drawn = ground.raise(node.at);
            let street = ground.raise(node.at.with_y(0.0)).y;
            let door = |x, z| ground.raise(at(x, 0.0, z)).y;
            let foot = rooms
                .nodes
                .iter()
                .find(|node| node.id == "ox_foot")
                .unwrap()
                .at;
            let floor = match node.at.x {
                // Whoever is low in the Hungry Ox is over the floor there, and `city::hungry_ox::loft` has how high
                // that is. Its loft is over the floor of its passage, where the stair starts.
                _ if node.id.starts_with("ox_") && node.at.y < f64::from(OX_LOFT_M) => street,
                _ if node.id.starts_with("ox_") => door(foot.x, foot.z),
                x if x < -170.0 => door(-198.2, 35.0),
                x if x < 200.0 => door(171.0, -453.3),
                _ => street,
            };
            let wanted = if off_plane(node.at) {
                (floor + node.at.y).max(street + WALK_Y)
            } else {
                street + node.at.y
            };
            if (drawn.y - wanted).abs() > 1e-6 {
                faults.push(format!("{:?}: {:.3}, not {wanted:.3}", node.at, drawn.y));
            }
        }
        assert!(faults.is_empty(), "{faults:#?}");

        // The cells of the Stone House, over ground that falls by 1.6 m.
        let door = ground.y(vec2(38.9, -206.8));
        for plan in [vec2(39.8, -206.8), vec2(44.5, -207.2), vec2(49.2, -210.4)] {
            let y = ground.y(plan);
            assert!((y - door).abs() < 0.03, "{plan}: {y:.3} by {door:.3}");
            let level = at(plan.x.into(), WALK_Y, plan.y.into());
            assert!((ground.raise(level).y - WALK_Y - f64::from(y)).abs() < 1e-5);
        }
    }

    /// The game stands on the street that is drawn. Its landings, level places and
    /// kerbs differ from the bare land by a step at most, and the pawnshop's floor is
    /// the one that the house was built on.
    #[test]
    fn the_game_stands_on_the_street_that_is_drawn() {
        let view = crate::city::terrain_trial::View::terraces();
        let (drawn, land) = (Ground::on(view.feet()), Ground::of(City::Terraces));
        let shop = drawn.raise(at(-192.5, 1.085, 41.0)).y - 1.085;
        let built = f64::from(view.town_lift("named_copp_shop"));
        assert!((shop - built).abs() < 0.01, "{shop:.3} on {built:.3}");

        let nav = streets();
        let mut off: Vec<_> = (0..nav.node_count())
            .map(|node| {
                let [x, z] = nav.node_xz(node).map(|v| v as f32);
                ((drawn.y(vec2(x, z)) - land.y(vec2(x, z))).abs(), node)
            })
            .collect();
        off.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (half, most) = (off[off.len() / 2], off[off.len() - 1]);
        println!("LIV_FEET nodes={} median={half:?} most={most:?}", off.len());
        assert!(half.0 < 0.02, "{half:?}");
    }

    /// Along the passage of the Hungry Ox, up its steps and out through a bay to the lane. The
    /// land under the house rises evenly, and is a quarter of a metre over the passage.
    #[test]
    fn whoever_goes_through_the_hungry_ox_keeps_to_its_floors() {
        let view = crate::city::terrain_trial::View::terraces();
        let ground = Ground::on(view.feet());
        let lift = view.town_lift("named_hungry_ox");
        let (corner, along) = (Vec2::from(OX.0), Vec2::from(OX.1));
        let at = |u: f32, v: f32| corner + along * u + along.perp() * v;
        for (v, over) in [
            (1.0, 0.0),
            (16.0, 0.0),
            (17.6, 0.6),
            (22.0, 0.6),
            (27.9, 0.6),
        ] {
            let y = ground.y(at(10.0, v));
            assert!((y - lift - over).abs() < 0.005, "{y:.3} at {v}, {lift:.3}");
        }
        // Without its rows people would walk on the land.
        let land = (view.feet())(at(10.0, 10.0));
        assert!(land - lift > 0.2, "{land:.3}");
        // In through the ox door and out through the bay that is farthest in, and from the
        // room out to the Cut.
        let passage = (-29..=220).map(|v| at(10.0, v as f32 * 0.1));
        let room = (220..=290).map(|v| at(12.3, v as f32 * 0.1));
        let way: Vec<f32> = passage.chain(room).map(|p| ground.y(p)).collect();
        let steps = way.windows(2).map(|y| (y[1] - y[0]).abs());
        let worst = steps.fold(0.0, f32::max);
        let door = (ground.y(at(19.9, 22.25)) - ground.y(at(20.1, 22.25))).abs();
        println!("LIV_OX lift={lift:.3} worst={worst:.3} door={door:.3}");
        assert!(worst < 0.2 && door < 0.2, "{worst:.3} {door:.3}");
        // The treads lie up to a step over the slope, and who climbs them is on the plane.
        let step = at(10.0, 16.5);
        let body = self::at(step.x.into(), 0.0, step.y.into());
        let body = body.with_y(f64::from(ground.y(step)) + 0.15 + WALK_Y);
        assert_eq!(ground.lower(body).y, WALK_Y);
        // The sim stays level, and the way back is the same.
        for (u, v) in [(10.0, 5.0), (10.0, 17.0), (14.0, 22.0)] {
            let p = at(u, v);
            let level = self::at(p.x.into(), WALK_Y, p.y.into());
            let drawn = ground.raise(level);
            assert!((drawn.y - WALK_Y - f64::from(ground.y(p))).abs() < 1e-5);
            assert!((ground.lower(drawn).y - WALK_Y).abs() < 1e-5);
        }
    }

    /// In the cloth halls and in the workshops of the glaziers people walk on the stones, and not
    /// on the land, which has steps of its own there.
    #[test]
    fn whoever_goes_into_an_open_house_walks_on_its_stones() {
        let view = crate::city::terrain_trial::View::terraces();
        let houses = crate::city::laid_floors(&view);
        assert_eq!(houses.len(), 9);
        let land = Ground::on(view.feet());
        let ground = Ground::on(view.feet()).with_floors(crate::city::laid_floors(&view));
        let mut deepest = 0.0_f32;
        for stone in houses.iter().flatten() {
            let middle = stone.ring.iter().sum::<Vec2>() / stone.ring.len() as f32;
            let off = ground.y(middle) - stone.top;
            // Two can meet at a corner.
            assert!(off.abs() < 0.06, "{off:.3} at {middle}");
            deepest = deepest.max((land.y(middle) - stone.top).abs());
            let level = at(middle.x.into(), WALK_Y, middle.y.into());
            let drawn = ground.raise(level);
            assert!((ground.lower(drawn).y - WALK_Y).abs() < 1e-5);
        }
        println!("LIV_STONES deepest={deepest:.3}");
        assert!(deepest > 0.15, "{deepest:.3}");
        // Nothing else has moved: a street, the room of the Ox and the Stone House.
        for plan in [vec2(60.75, 233.6), vec2(-232.0, -330.0), vec2(44.5, -207.2)] {
            assert_eq!(ground.y(plan), land.y(plan), "{plan}");
        }
    }

    /// The land has an edge, and the mill stands beyond it.
    #[test]
    fn beyond_the_plan_the_land_goes_on_level() {
        let ground = Ground::of(City::Terraces);
        let edge = ground.raise(at(-33.0, 0.0, 390.0)).y;
        assert!(edge > 5.0);
        assert_eq!(ground.raise(at(-33.0, 0.0, 432.0)).y, edge);
    }

    /// What a message says about a place is raised, and on the level city it is not.
    #[test]
    fn a_line_is_heard_from_where_its_speaker_stands() {
        let line = || EngineMessage::Sound {
            event_id: "sound-1".into(),
            sound_id: "fart".into(),
            sound_class: "body".into(),
            actor_id: None,
            position_m: at(0.0, WALK_Y, 100.0),
            audible_distance: 10.0,
            recipient_ids: Vec::new(),
            witness_ids: Vec::new(),
            text_for_player: None,
        };
        for (city, wanted) in [(City::Level, 0.0), (City::Terraces, 30.0)] {
            let mut message = line();
            Ground::of(city).raise_all(&mut message);
            let EngineMessage::Sound { position_m, .. } = message else {
                unreachable!()
            };
            assert!((position_m.y - WALK_Y - wanted).abs() < 0.05, "{city:?}");
        }
    }
}

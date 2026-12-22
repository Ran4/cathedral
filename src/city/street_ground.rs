//! The street ground of the whole city, read from the cadastral plan.
//!
//! One support carries the streets, the raised banks of the Cut and the level
//! ground under five monuments and wells. Houses and kerbstones are holes in it. The
//! seven kerb breaks are ramps with a support and four links each. The owner
//! of the river side supplies the edges along it.
//!
//! `StreetGround::build` adds the patches, edges, pads and links of the other
//! owners and makes the one surface of them all. The raised bank is part of
//! that surface. Whoever draws on it, or stands on it, adds no height again.
//!
//! `StreetGround::with_steps` is the same city with steps in one street, to
//! look at the two side by side. `StreetGround::terraced` is the city between
//! its terrace walls.

mod cut;
mod east_cut;
mod stair;
mod steps;
mod terraces;
#[cfg(test)]
mod tests;

use terraces::Opening;
#[allow(unused_imports)] // The private city calls them from `build_city`.
pub(super) use {cut::build_cut, stair::build_stair, steps::build_steps};

use std::ops::Range;

use cathedral_sim::street_surface::{
    Boundary, CutRamp, EdgeKind, Margin, Pad, Platform, Profile, StreetInput, StreetSurface,
    SupportId, SurfaceError, Xz,
    city::{self, CityGround, CityInput, Cut, House, Shore},
};

use super::crew::Threads;
use super::plan::{Building, CityPlan};
use super::{
    CUT_FURNITURE, CUT_KERB_BREAK_M, CUT_KERB_WIDTH_M, CUT_LAID_REACHES, CUT_MARGIN_LANE_M,
    CUT_STEP_M, CutBank, CutKerbRun, CutProp, cut_kerb_plan, cut_side_gaps, subtract_gaps,
};

/// The rectangle of the regional terrain. The river side replaces its low X.
pub(super) const LIMITS: [Xz; 2] = [[-402.5, -500.0], [385.0, 390.0]];
pub(super) const SPACING_M: f64 = 2.0;
/// Each ramp has eight numbers from here for its patch, edges and links. The
/// numbers of the ground itself are below this or from `city::LIMIT_ID`.
pub(super) const RAMP_ID: u32 = 0x0100_0000;
/// Pads under the monuments.
pub(super) const LEVEL_ID: u32 = 0x0100_0100;
/// Eight numbers for each flight of steps, like those of a ramp.
pub(super) const STAIR_ID: u32 = 0x0100_0200;
const RAMP_CUT: u32 = 0x1000;
const STAIR_CUT: u32 = 0x2000;
const WALL_CUT: u32 = 0x3000;
const STEP_CUT: u32 = 0x4000;
/// One kerb break climbs the way the hill does. Its ramp goes four centimetres
/// farther, in under the flags of the next lane. It then stays below the
/// agreed slope of 0.16 with A.
type LongerRamp = (CutBank, f32, f32);
const LONGER_RAMPS: &[LongerRamp] = &[(CutBank::East, -198.3, 0.04)];

/// The street continues below these four.
const PASSABLE: [&str; 4] = [
    "named_malt_house",
    "named_chain_bridge",
    "named_tally_bridge",
    "named_eel_bridge",
];

/// How far the bank slopes down to an opening. The crown of a water stair is
/// 1.15 m behind the kerb line, so its slope starts 1.5125 m in front of it.
const BANK_RUN_M: f64 = 2.6625;
const STAIR_FOOT_M: f32 = 1.5125;
/// A straight side stays in one patch, so a longer kerb is cut up.
const KERB_PIECE_M: f64 = 24.0;
/// A pad is done with its blend this far before a flight of steps.
const PAD_CLEAR_M: f64 = 0.05;

/// Level ground under a monument or a well: centre and size, X and Z, how far
/// it is sunk below the ground at its centre, and how far around it the ground
/// comes back to its own slope.
type Level = ([f32; 2], [f64; 2], f64, f64);
const LEVELS: [Level; 5] = [
    // The Three-Curb. A door stands three metres from its low side.
    ([-91.7, 116.2], [9.0, 9.0], 0.04, 8.0),
    // The Chain Well
    ([-123.8, 63.1], [7.0, 7.0], 0.0, 8.0),
    // The Dawn Bearer
    ([-72.0, 190.0], [10.0, 8.4], 0.0, 8.0),
    // The Shambles well: the apron with the trough and the drain west of it.
    ([-240.1, 219.6], [10.0, 7.2], 0.0, 8.0),
    // The Seven Lofts tanks. The ground at the loft door, 5.2 metres away, stays.
    ([277.0, 288.3], [9.4, 4.2], 0.0, 5.0),
];

type Quad = [Xz; 4];

fn quad([x0, x1]: [f32; 2], [z0, z1]: [f32; 2]) -> Quad {
    let [x0, z0, x1, z1] = [x0, z0, x1, z1].map(f64::from);
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

fn bounds(ring: &Quad) -> [Xz; 2] {
    let pick = |f: fn(f64, f64) -> f64| {
        [0, 1].map(|k| ring.iter().map(|p| p[k]).reduce(f).unwrap_or(f64::NAN))
    };
    [pick(f64::min), pick(f64::max)]
}

/// The edges of the lanes of a bank, from low X to high X.
fn lanes(bank: CutBank) -> Vec<f32> {
    let (a, b) = (bank.kerb_x(), bank.facade_x());
    let (lo, hi) = (a.min(b), a.max(b));
    let n = ((hi - lo) / CUT_MARGIN_LANE_M).ceil().max(1.0) as usize;
    let width = (hi - lo) / n as f32;
    let mut edges: Vec<_> = (0..n).map(|i| lo + width * i as f32).collect();
    edges.push(hi);
    edges
}

/// The laid kerb. A bollard stands in the line, so it is no opening, and the
/// kerb goes on where one is shut.
fn kerb_lines(plan: &CityPlan, shut: &[Opening]) -> Vec<CutKerbRun> {
    let posts = furniture(CutProp::Bollard).map(|(bank, z)| (CutProp::Bollard, bank, z));
    let whole: Vec<Opening> = posts.chain(shut.iter().copied()).collect();
    let mut lines: Vec<CutKerbRun> = Vec::new();
    for run in cut_kerb_plan(plan).into_iter().filter(|run| run.laid) {
        let goes_on = |last: &CutKerbRun| {
            whole.iter().any(|&(prop, bank, z)| {
                let slot = prop.kerb_gap().map_or(0.0, |(a, b)| b - a);
                [last.bank, run.bank] == [bank; 2]
                    && run.z0 - last.z1 < slot + 0.01
                    && last.z1 < z
                    && z < run.z0
            })
        };
        match lines.last_mut() {
            Some(last) if goes_on(last) => last.z1 = run.z1,
            _ => lines.push(run),
        }
    }
    lines
}

/// Kerbstones with what the ground meets along each side. The stones stand
/// between a street and a bank a quarter of a metre higher.
fn kerbs(plan: &CityPlan, shut: &[Opening]) -> Vec<(Quad, [EdgeKind; 4])> {
    let mut list = Vec::new();
    for run in kerb_lines(plan, shut) {
        let x = [-0.5, 0.5].map(|side| run.x + CUT_KERB_WIDTH_M * side);
        let [z0, z1] = [run.z0, run.z1].map(f64::from);
        let n = ((z1 - z0) / KERB_PIECE_M).ceil().max(1.0) as usize;
        let at = |i: usize| {
            if i == n {
                run.z1
            } else {
                (z0 + (z1 - z0) * i as f64 / n as f64) as f32
            }
        };
        let mut kinds = [EdgeKind::Wall; 4];
        kinds[match run.bank {
            CutBank::West => 3,
            CutBank::East => 1,
        }] = EdgeKind::Drop;
        list.extend((0..n).map(|i| (quad(x, [at(i), at(i + 1)]), kinds)));
    }
    list
}

fn furniture(wanted: CutProp) -> impl Iterator<Item = (CutBank, f32)> {
    CUT_FURNITURE
        .into_iter()
        .filter(move |(prop, ..)| *prop == wanted)
        .map(|(_, bank, z)| (bank, z))
}

/// What the ramp of a kerb break runs beyond the two lanes of the others.
fn longer(ramps: &[LongerRamp], bank: CutBank, z: f32) -> f32 {
    let found = ramps.iter().find(|ramp| (ramp.0, ramp.1) == (bank, z));
    found.map_or(0.0, |ramp| ramp.2)
}

/// The kerb breaks that are open, each with its place among all of them. A
/// ramp goes from its foot at the street to its head two lanes in.
fn ramps(shut: &[Opening], long: &[LongerRamp]) -> Vec<(u32, Quad)> {
    (0..)
        .zip(furniture(CutProp::KerbBreak))
        .filter(|&(_, (bank, z))| !shut.contains(&(CutProp::KerbBreak, bank, z)))
        .map(|(place, (bank, z))| {
            let edges = lanes(bank);
            let head = match bank {
                CutBank::West => edges[edges.len() - 3],
                CutBank::East => edges[2],
            };
            let head = head + bank.outward() * longer(long, bank, z);
            let foot = bank.kerb_x() - bank.outward() * CUT_KERB_WIDTH_M * 0.5;
            let half = CUT_KERB_BREAK_M * 0.5;
            let [x0, x1, z0, z1] = [foot, head, z - half, z + half].map(f64::from);
            (place, [[x0, z1], [x0, z0], [x1, z0], [x1, z1]])
        })
        .collect()
}

/// The raised ground: every lane of the banks, open where a street comes in,
/// and the slope in front of each water stair.
fn raised(plan: &CityPlan, shut: &[Opening]) -> Vec<[Xz; 2]> {
    let mut list = Vec::new();
    for bank in [CutBank::West, CutBank::East] {
        for x in lanes(bank).windows(2) {
            let x = [x[0], x[1]];
            let gaps = cut_side_gaps(plan, x[0], x[1]);
            for reach in CUT_LAID_REACHES {
                let spans = subtract_gaps(reach, &gaps);
                list.extend(spans.iter().map(|&(a, b)| bounds(&quad(x, [a, b]))));
            }
        }
    }
    let stairs = furniture(CutProp::WaterStair);
    for (bank, z) in stairs.filter(|&(bank, z)| !shut.contains(&(CutProp::WaterStair, bank, z))) {
        let line = bank.kerb_x();
        let front = line - bank.outward() * STAIR_FOOT_M;
        if let Some((a, b)) = CutProp::WaterStair.kerb_gap() {
            list.push(bounds(&quad(
                [front.min(line), front.max(line)],
                [z + a, z + b],
            )));
        }
    }
    list
}

/// The streets that can have steps for a trial. A city has steps in one of them
/// or in none, and for a profile with a hill. A level city has no climb.
#[allow(dead_code)] // The private city chooses between them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Stairs {
    /// One flight between two walls, up from the Wickmarket.
    WestApproach,
    /// Three short flights from house to house, up from the Cut to the Bell.
    EastCut,
}

impl Stairs {
    /// What is taken out of the ground, with what the ground meets along each
    /// side of it.
    fn holes(self) -> Vec<(Quad, [EdgeKind; 4])> {
        match self {
            Self::WestApproach => stair::holes().to_vec(),
            Self::EastCut => east_cut::holes().to_vec(),
        }
    }

    /// The places of the flights among the holes.
    fn flights(self) -> Range<u32> {
        match self {
            Self::WestApproach => stair::FLIGHT..stair::FLIGHT + 1,
            Self::EastCut => 0..east_cut::FLIGHTS.len() as u32,
        }
    }

    /// The regional ground with the slope of the steps in it.
    fn ground_y(self, terrain: impl Fn(Xz) -> Option<f64>, p: Xz) -> Option<f64> {
        match self {
            Self::WestApproach => stair::ground_y(terrain, p),
            Self::EastCut => east_cut::ground_y(terrain, p),
        }
    }
}

/// From a point to a line between two others.
fn apart(p: Xz, [a, b]: [Xz; 2]) -> f64 {
    let v = [b[0] - a[0], b[1] - a[1]];
    let w = [p[0] - a[0], p[1] - a[1]];
    let t = (w[0] * v[0] + w[1] * v[1]) / (v[0] * v[0] + v[1] * v[1]);
    let t = t.clamp(0.0, 1.0);
    (w[0] - v[0] * t).hypot(w[1] - v[1] * t)
}

fn outline(building: &Building) -> Vec<Xz> {
    let point = |p: &[f32; 2]| p.map(f64::from);
    building.polygon.iter().map(point).collect()
}

/// The division of the city and the shape of its raised ground. No height is
/// part of it, so it holds for every profile without walls.
#[derive(Clone)]
pub(super) struct StreetGround {
    city: CityGround,
    margin: Margin,
    ramps: Vec<CutRamp>,
    breaks: Vec<Quad>,
    levels: [Platform; LEVELS.len()],
    stairs: Option<Stairs>,
    flights: Vec<CutRamp>,
    /// The terrace walls, and the openings in the kerb they leave no room for.
    walls: Vec<Quad>,
    shut: Vec<Opening>,
    longer: &'static [LongerRamp],
    kerbs: Vec<Quad>,
}

impl StreetGround {
    /// Give one support for the ground and one for each kerb break, in the
    /// order of the plan. `shore` is the river side, towards high Z.
    ///
    /// The number of a house is its place in the plan, counted from one.
    pub fn new(
        plan: &CityPlan,
        land: SupportId,
        ramp_supports: [SupportId; 7],
        shore: &[Shore],
    ) -> Result<Self, SurfaceError> {
        Self::divide(plan, land, ramp_supports, shore, None, false)
    }

    /// The same between the walls of the terraced city, for its ground alone.
    /// The street ends at both faces of each wall. Whoever builds the walls
    /// uses the lines of `terrain::walls` and the same houses. A ramp without
    /// room has no part in it, so `ramps` can be fewer than the supports.
    #[allow(dead_code)] // The private city asks for it.
    pub fn terraced(
        plan: &CityPlan,
        land: SupportId,
        ramp_supports: [SupportId; 7],
        shore: &[Shore],
    ) -> Result<Self, SurfaceError> {
        Self::divide(plan, land, ramp_supports, shore, None, true)
    }

    /// The same with steps in one street. All its flights share one support.
    /// Only the ground of that street differs.
    #[allow(dead_code)] // The private city chooses between them.
    pub fn with_steps(
        plan: &CityPlan,
        land: SupportId,
        ramp_supports: [SupportId; 7],
        shore: &[Shore],
        which: Stairs,
        support: SupportId,
    ) -> Result<Self, SurfaceError> {
        let steps = Some((which, support));
        Self::divide(plan, land, ramp_supports, shore, steps, false)
    }

    /// `with_steps` for the street up from the Wickmarket.
    #[allow(dead_code)] // Until the private city asks for `with_steps`.
    pub fn with_stair(
        plan: &CityPlan,
        land: SupportId,
        ramp_supports: [SupportId; 7],
        shore: &[Shore],
        stair: SupportId,
    ) -> Result<Self, SurfaceError> {
        Self::with_steps(
            plan,
            land,
            ramp_supports,
            shore,
            Stairs::WestApproach,
            stair,
        )
    }

    fn divide(
        plan: &CityPlan,
        land: SupportId,
        ramp_supports: [SupportId; 7],
        shore: &[Shore],
        steps: Option<(Stairs, SupportId)>,
        walled: bool,
    ) -> Result<Self, SurfaceError> {
        let outlines: Vec<_> = plan.buildings.iter().map(outline).collect();
        let houses: Vec<_> = plan
            .buildings
            .iter()
            .zip(&outlines)
            .zip(1..)
            .filter(|((building, _), _)| !PASSABLE.contains(&building.id.as_str()))
            .map(|((_, xz), id)| House { id, xz })
            .collect();
        let (walls, flights, levels, longer) = if walled {
            let (walls, flights) = (terraces::holes(&houses), steps::holes());
            (walls, flights, terraces::levels(), terraces::LONGER_RAMPS)
        } else {
            (Vec::new(), Vec::new(), LEVELS, LONGER_RAMPS)
        };
        let lines: Vec<Quad> = walls.iter().map(|&(xz, _)| xz).collect();
        let shut = terraces::shut(&lines);
        let (kerbs, breaks) = (kerbs(plan, &shut), ramps(&shut, longer));
        let open = [
            EdgeKind::Ramp,
            EdgeKind::Drop,
            EdgeKind::Ramp,
            EdgeKind::Drop,
        ];
        let holes = steps.map_or_else(Vec::new, |(stairs, _)| stairs.holes());
        let stones = kerbs.iter().zip(1..);
        let mut cuts: Vec<_> = stones
            .map(|((xz, kinds), id)| Cut { id, xz, kinds })
            .collect();
        cuts.extend(breaks.iter().map(|(place, xz)| Cut {
            id: RAMP_CUT + place,
            xz,
            kinds: &open,
        }));
        let holes = holes.iter().zip(STAIR_CUT..);
        let holes = holes.chain(walls.iter().zip(WALL_CUT..));
        let holes = holes.chain(flights.iter().zip(STEP_CUT..));
        cuts.extend(holes.map(|((xz, kinds), id)| Cut { id, xz, kinds }));
        let input = CityInput {
            houses: &houses,
            cuts: &cuts,
            shore,
        };
        let city = city::divide_city(land, LIMITS, &input)?;

        let mut solids: Vec<&[Xz]> = houses.iter().map(|house| house.xz).collect();
        solids.extend(cuts.iter().map(|cut| cut.xz));
        let margin = Margin::new(
            f64::from(CUT_STEP_M),
            BANK_RUN_M,
            &raised(plan, &shut),
            &solids,
        )?;
        let ramps = breaks
            .iter()
            .map(|&(place, _)| {
                let support = ramp_supports[place as usize];
                CutRamp::new(&city, RAMP_CUT + place, support, RAMP_ID + 8 * place)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut flights = Vec::new();
        if let Some((stairs, support)) = steps {
            for (place, first) in stairs.flights().zip((STAIR_ID..).step_by(8)) {
                flights.push(CutRamp::new(&city, STAIR_CUT + place, support, first)?);
            }
        }
        let levels = levels.map(|(centre, size, drop_m, reach_m)| {
            let edge = |side: f64| {
                [0, 1].map(|k| f64::from((f64::from(centre[k]) + side * size[k]) as f32))
            };
            Platform {
                lo: edge(-0.5),
                hi: edge(0.5),
                drop_m,
                reach_m,
            }
        });
        Ok(Self {
            city,
            margin,
            ramps,
            breaks: breaks.into_iter().map(|(_, ring)| ring).collect(),
            levels,
            stairs: steps.map(|(stairs, _)| stairs),
            flights,
            walls: lines,
            shut,
            longer,
            kerbs: kerbs.into_iter().map(|(ring, _)| ring).collect(),
        })
    }

    /// The height of the street: the regional ground with the five levels
    /// and the steps, if there are any, without the bank of the Cut and
    /// without any pad of the other owners.
    pub fn street_y(&self, terrain: impl Fn(Xz) -> Option<f64>, p: Xz) -> Option<f64> {
        let levels = self.levels.iter();
        let shifts = levels.map(|level| level.shift_between(&self.walls, p, &terrain));
        let y = match self.stairs {
            Some(stairs) => stairs.ground_y(&terrain, p),
            None => terrain(p),
        };
        Some(y? + shifts.sum::<Option<f64>>()?)
    }

    /// What the bank and the ramps through its kerb add to the street. The two
    /// sides of a ramp are drops, and the line itself belongs to the bank.
    pub fn bank_y(&self, p: Xz) -> f64 {
        for ring in &self.breaks {
            let [lo, hi] = bounds(ring);
            let along = lo[0] <= p[0] && p[0] <= hi[0];
            if along && lo[1] < p[1] && p[1] < hi[1] {
                let (foot, head) = (ring[0][0], ring[2][0]);
                let climbed = (p[0] - foot) / (head - foot);
                return self.margin.rise([head, p[1]]) * climbed;
            }
        }
        self.margin.rise(p)
    }

    /// How far a kerbstone or a ramp of the Cut stands above the street. Both are
    /// holes in the ground, so nothing else has an answer there.
    #[allow(dead_code)] // The private city asks what a foot stands on.
    pub fn stone_y(&self, p: Xz) -> Option<f64> {
        let within = |ring: &Quad| {
            let [lo, hi] = bounds(ring);
            (0..2).all(|k| lo[k] <= p[k] && p[k] <= hi[k])
        };
        if self.kerbs.iter().any(within) {
            return Some(f64::from(CUT_STEP_M));
        }
        self.breaks.iter().any(within).then(|| self.bank_y(p))
    }

    /// Patches and walls by number, for example for a foundation.
    pub fn city(&self) -> &CityGround {
        &self.city
    }

    /// The holes of the terrace walls. No blend goes through one of them, see
    /// `street_surface::goes_through`.
    #[allow(dead_code)] // The foundations of the terraced city ask for them.
    pub fn walls(&self) -> &[Quad] {
        &self.walls
    }

    pub fn margin(&self) -> &Margin {
        &self.margin
    }

    pub fn ramps(&self) -> &[CutRamp] {
        &self.ramps
    }

    /// The slopes that carry bodies up the steps, through the middle of each
    /// tread, from the lowest flight. None in the city without them.
    /// `build_stair` draws stone in their place, so draw no ground on their
    /// support. The ground of the street has no wall along a flight: the wall
    /// of a house beside it follows `lines()[1]` to the right of the way up
    /// and `lines()[3]` to the left.
    #[allow(dead_code)] // The private city asks for them.
    pub fn flights(&self) -> &[CutRamp] {
        &self.flights
    }

    /// The first of `flights`.
    #[allow(dead_code)] // Until the private city asks for `flights`.
    pub fn stair(&self) -> Option<&CutRamp> {
        self.flights.first()
    }

    /// How far a pad with this outline can blend into the street, at most as
    /// far as wanted. The street and a flight have the same heights where they
    /// meet, so a pad beside one has to be done before it. `build` holds the
    /// pads of others to this.
    pub fn blend_m(&self, outline: &[Xz], wanted: f64) -> f64 {
        let mut free = wanted;
        for end in self.flights.iter().flat_map(|flight| {
            let lines = flight.lines();
            [&lines[0].xz, &lines[2].xz]
        }) {
            let end = [end[0], end[1]];
            for (i, &corner) in outline.iter().enumerate() {
                let side = [corner, outline[(i + 1) % outline.len()]];
                let nearest = end.map(|p| apart(p, side));
                let nearest = nearest.into_iter().fold(apart(corner, end), f64::min);
                free = free.min(nearest - PAD_CLEAR_M);
            }
        }
        free
    }

    /// Level ground under the monuments and wells. `build` makes a pad of each, with its
    /// `reach_m` as the blend, and weighs it together with the other pads.
    pub fn levels(&self) -> &[Platform; LEVELS.len()] {
        &self.levels
    }

    /// Put the stations of a foundation on a wall, as in
    /// `CityGround::refine_wall`. The bank and the ramps stay as they are.
    pub fn refine_wall(&mut self, id: u32, stations: &[Xz]) -> Result<(), SurfaceError> {
        self.city.refine_wall(id, stations)
    }

    /// The one surface of the city. `terrain` gives the regional ground as
    /// height and slopes. `others` has the rest: the edges of the river side
    /// with its own patches and links, and the pads of the houses and gates.
    pub fn build(
        &self,
        terrain: impl Fn(Xz) -> Option<[f64; 3]>,
        others: &StreetInput<'_>,
    ) -> Result<StreetSurface, SurfaceError> {
        let height = |p: Xz| terrain(p).map(|ground| ground[0]);
        let outlines = self.levels.each_ref().map(Platform::outline);
        let levels = self.levels.iter().zip(&outlines).zip(LEVEL_ID..);
        let mut pads: Vec<_> = levels
            .map(|((level, xz), id)| Pad {
                id,
                support: self.city.support(),
                xz,
                // The builder refuses a pad without a height.
                world_y: level.world_y(height).unwrap_or(f64::NAN),
                blend_m: level.reach_m,
            })
            .collect();
        pads.extend(others.pads.iter().map(|pad| Pad {
            blend_m: self.blend_m(pad.xz, pad.blend_m),
            ..*pad
        }));

        let ground = |p: Xz| {
            let mut ground = terrain(p)?;
            if let Some(stairs) = self.stairs {
                // The gentle blend reads the height alone, never the slopes.
                ground[0] = stairs.ground_y(height, p)?;
            }
            Some(ground)
        };
        let mut patches: Vec<_> = self
            .ramps
            .iter()
            .map(|ramp| ramp.patch(&self.margin, SPACING_M))
            .collect();
        let flights = self.flights.iter();
        patches.extend(flights.map(|flight| flight.ground_patch(SPACING_M)));
        patches.extend_from_slice(others.patches);
        let ramps: Vec<&CutRamp> = self.ramps.iter().chain(&self.flights).collect();
        let mut edges: Vec<_> = ramps
            .iter()
            .copied()
            .flat_map(CutRamp::lines)
            .map(|line| Boundary {
                id: line.id,
                xz: &line.xz,
                kind: line.kind,
            })
            .collect();
        edges.extend_from_slice(others.edges);
        let mut links: Vec<_> = ramps
            .iter()
            .copied()
            .flat_map(CutRamp::links)
            .copied()
            .collect();
        links.extend_from_slice(others.links);

        let parts = StreetInput {
            patches: &patches,
            edges: &edges,
            pads: &pads,
            links: &links,
        };
        let bank = Profile::Raised {
            margin: &self.margin,
        };
        self.city.with_parts(SPACING_M, bank, &parts, |all| {
            StreetSurface::build_with(&Threads, all, &self.walls, &ground)
        })
    }
}

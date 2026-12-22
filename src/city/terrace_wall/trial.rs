//! The first terrace wall to look at. It is only there when
//! `CATHEDRAL_TERRAIN_WALL=yes` asks for it. With `open` instead of `yes` it has
//! an oak rail along the Cut, to look down from.
//!
//! It stands at the place chosen for it, on the low bank of the Cut, with a lane
//! at its foot. The hill has the lane and the Cut on one level there, so the
//! trial brings its own upper ground: a street five metres wide, up a stair
//! from the lane. The terraces would end that street at the houses beyond the
//! Cut. Here it has a second wall instead, which is what the steps on the other
//! side of the Cut look down on.
//!
//! The stair has an oak rail towards the lane, in line with the wall of the
//! landing. The ground of the city and all that stands on it goes on unchanged
//! below.

use super::*;
use crate::city::CityMaterials;

/// The fronts of the houses along the lane.
pub(super) const HOUSE_X: f64 = -225.2;
/// The middle of the walls: along the lane, on the landing and along the Cut.
pub(super) const LANE_X: f64 = -220.0;
const SIDE_X: f64 = -223.1;
const CUT_X: f64 = -214.5;
/// The way across to the houses. It leaves the cellar hatch at -155.4 in the
/// lane.
pub(super) const CORNER_Z: f64 = -153.9;
pub(super) const END_Z: f64 = -151.0;
pub(super) const LANDING_Z: f64 = -183.8;

pub(super) const STEPS: usize = 19;
pub(super) const TREAD_M: f64 = 0.36;
pub(super) const HEAD_Z: f64 = -180.3;
pub(super) const FOOT_Z: f64 = HEAD_Z + TREAD_M * STEPS as f64;
/// The upper ground over the lane, at the stair and at the corner.
const RISE_M: [f32; 2] = [2.8, 2.6];

/// The floor stops a body in level strips this long. On a street that falls 5 %
/// they would have to be shorter: half the fall of a strip is lost to the
/// parapet. This one falls 0.4 %.
const STRIP_M: f64 = 2.0;
const PAVING_M: f32 = 4.0;
/// More than a riser, so that nothing shows between two steps.
const STEP_THICK_M: f32 = 0.3;
/// The treads go on under the rail as far as its outer side.
pub(super) const STAIR_X: f64 = SIDE_X + RAIL[0];
/// The post at the foot is so much higher than the rail there, which comes down
/// to it.
const FOOT_POST_M: f32 = 0.05;

/// From the low corner to the high one.
type Area = [Xz; 2];
/// The upper ground, as far as the middle of the walls.
const UPPER: [Area; 3] = [
    [[LANE_X, LANDING_Z], [CUT_X, END_Z]],
    [[HOUSE_X - 1.0, CORNER_Z], [LANE_X, END_Z]],
    [[SIDE_X, LANDING_Z], [LANE_X, HEAD_Z]],
];
const STAIR: Area = [[STAIR_X, HEAD_Z], [LANE_X, FOOT_Z]];
/// What is seen of the upper ground between the walls.
const FLOOR: [Area; 3] = [
    [
        [LANE_X + HALF_M, LANDING_Z + HALF_M],
        [CUT_X - HALF_M, END_Z - HALF_M],
    ],
    [
        [HOUSE_X - 0.1, CORNER_Z + HALF_M],
        [LANE_X + HALF_M, END_Z - HALF_M],
    ],
    [
        [SIDE_X + HALF_M, LANDING_Z + HALF_M],
        [LANE_X + HALF_M, HEAD_Z],
    ],
];

/// Closes the slit between the two houses at the end of the upper street, for the
/// eye. A body is too wide for it. It goes a little into both houses, and stands
/// back from their fronts.
pub(super) const SLIT: Area = [[HOUSE_X - 0.4, -152.9], [HOUSE_X - 0.05, -152.05]];

/// What the upper street has along the Cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edge {
    Stone,
    Rail,
}

pub(super) fn walls(edge: Edge) -> [TerraceWall; 2] {
    let front = End::House([[HOUSE_X, -170.0], [HOUSE_X, -140.0]]);
    [
        TerraceWall {
            line: vec![[HOUSE_X, CORNER_Z], [LANE_X, CORNER_Z], [LANE_X, HEAD_Z]],
            ends: [front, End::Post],
            buttresses: vec![(1, 4.7), (1, 10.4), (1, 17.1)],
            open: Vec::new(),
        },
        TerraceWall {
            line: vec![
                [SIDE_X, HEAD_Z],
                [SIDE_X, LANDING_Z],
                [CUT_X, LANDING_Z],
                [CUT_X, END_Z],
                [HOUSE_X, END_Z],
            ],
            ends: [End::Post, front],
            buttresses: (0..5).map(|i| (2, 3.4 + 6.5 * f64::from(i))).collect(),
            open: if edge == Edge::Rail {
                vec![2]
            } else {
                Vec::new()
            },
        },
    ]
}

/// The heights of the trial over the ground that is there without it.
pub(super) struct Heights<'a> {
    below: Ground<'a>,
    foot: f32,
    /// The upper ground at the head of the stair and at the corner.
    upper: [f32; 2],
}

impl<'a> Heights<'a> {
    pub fn new(below: Ground<'a>) -> Self {
        let at = |x: f64, z: f64| below(DVec2::new(x, z).as_vec2());
        let foot = at((SIDE_X + LANE_X) * 0.5, FOOT_Z);
        let corner = at((HOUSE_X + LANE_X) * 0.5, CORNER_Z - 1.0);
        Self {
            below,
            foot,
            upper: [foot + RISE_M[0], corner + RISE_M[1]],
        }
    }

    pub fn upper(&self, z: f64) -> f32 {
        let share = (z - HEAD_Z) / (CORNER_Z - HEAD_Z);
        self.upper[0] + (self.upper[1] - self.upper[0]) * share as f32
    }

    /// After so many steps.
    pub fn tread(&self, step: usize) -> f32 {
        self.foot + RISE_M[0] * step as f32 / STEPS as f32
    }

    /// The top of the rail along the stair at so many steps up. It goes from
    /// parapet height over the lane to the same over the landing, and is nowhere
    /// less than 1.15 m over a tread.
    pub fn rail(&self, steps: f64) -> f32 {
        self.foot + RISE_M[0] * (steps / STEPS as f64) as f32 + PARAPET_M
    }

    /// The ground with the trial in it.
    pub fn ground(&self, at: Vec2) -> f32 {
        let [x, z] = at.as_dvec2().to_array();
        let within = |[lo, hi]: &Area| (lo[0]..=hi[0]).contains(&x) && (lo[1]..=hi[1]).contains(&z);
        if UPPER.iter().any(within) {
            self.upper(z)
        } else if within(&STAIR) {
            self.tread((((FOOT_Z - z) / TREAD_M) as usize + 1).min(STEPS))
        } else {
            (self.below)(at)
        }
    }
}

pub(super) struct Trial {
    pub walls: [Stone; 2],
    pub steps: MeshData,
    pub paving: MeshData,
    /// The floor in strips and the treads, all to be walked on.
    pub floors: Vec<Solid>,
}

impl Trial {
    /// All that stops a body, and whether that is a floor. The floors come
    /// first. The controller for sloping ground goes up a step only when it is
    /// the first of the things met at once, so a body that leans on a wall would
    /// be held at every step that came after the wall.
    pub fn solids(&self) -> impl Iterator<Item = (Solid, bool)> {
        let floors = self.floors.iter().map(|&solid| (solid, true));
        let walls = self.walls.iter().flat_map(|stone| &stone.solids);
        floors.chain(walls.map(|&solid| (solid, false)))
    }
}

pub(super) fn corners([[x0, z0], [x1, z1]]: Area) -> [Vec2; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|p| DVec2::from_array(p).as_vec2())
}

/// The open side of the stair from its foot to the wall of the landing, as one part
/// of a wall that has the treads on its upper side.
fn stair_side() -> Leg {
    let ends = [FOOT_Z, HEAD_Z].map(|z| Joint {
        at: DVec2::new(SIDE_X, z),
        across: DVec2::X,
    });
    Leg(ends)
}

/// An oak rail along the stair, with a post or a rod on every tread but the lowest.
/// That one has the stone post at its side.
fn stair_rail(stone: &mut Stone, heights: &Heights, deep: f32) {
    let side = stair_side();
    let last = STEPS as f64;
    let ends = [heights.rail(0.0), heights.rail(last)];
    stone.grip(&side, [0.0, 1.0], ends, 5900);
    for i in 0..STEPS {
        let middle = i as f64 + 0.5;
        let top = heights.rail(middle);
        if i > 0 {
            let [rod, post, _] = UPRIGHTS.map(|(_, thick)| thick);
            let thick = if i % 3 == 2 { post } else { rod };
            let y = [heights.tread(i + 1), top - RAIL_THICK_M];
            stone.upright(&side, middle / last, thick, y);
        }
        // A level piece to each tread, half a riser off the rail at most.
        let span = [i as f64 / last, (i + 1) as f64 / last];
        let bottom = heights.rail(i as f64) - RAIL_THICK_M;
        stone.solids.push((side.solid(span, RAIL), [bottom, top]));
    }
    let middle = side.0[0].at - side.way() * HALF_M;
    let y = [deep, heights.rail(0.0) + FOOT_POST_M];
    let solid = post(&mut stone.copings, middle, side.way(), y, 1900);
    stone.solids.push(solid);
}

fn solid(area: Area, y: [f32; 2]) -> Solid {
    (corners(area).map(|p| p.to_array()), y)
}

pub(super) fn raise(below: Ground, edge: Edge) -> Trial {
    let heights = Heights::new(below);
    let ground = |at: Vec2| heights.ground(at);
    let mut trial = Trial {
        walls: walls(edge).map(|wall| wall.raise(&ground)),
        steps: MeshData::default(),
        paving: MeshData::default(),
        floors: Vec::new(),
    };
    let deep = UPPER.into_iter().flat_map(corners).map(below);
    let deep = deep.fold(heights.foot, f32::min) - FOOT_M;

    for area in FLOOR {
        let [[x0, z0], [x1, z1]] = area;
        let count = ((z1 - z0) / STRIP_M).ceil() as usize;
        let z = |i: usize| z0 + (z1 - z0) * i as f64 / count as f64;
        for i in 0..count {
            let top = heights.upper((z(i) + z(i + 1)) * 0.5);
            let strip = [[x0, z(i)], [x1, z(i + 1)]];
            trial.floors.push(solid(strip, [deep, top]));
        }
        let [a, b, c, d] = corners(area);
        let seen = [d, c, b, a].map(|p| Vec3::new(p.x, heights.upper(f64::from(p.y)), p.y));
        let shift = DVec2::new(x0, -z1).as_vec2();
        flat(&mut trial.paving, seen, PAVING_M, shift);
    }

    let lane = &mut trial.walls[0];
    stair_rail(lane, &heights, deep);
    let [left, right] = [STAIR_X, LANE_X - HALF_M];
    for i in 0..STEPS {
        let z = [i + 1, i].map(|k| FOOT_Z - TREAD_M * k as f64);
        let top = heights.tread(i + 1);
        let bed = top - STEP_THICK_M;
        let tread = [[left, z[0]], [right, z[1]]];
        trial.floors.push(solid(tread, [deep, top]));
        // The side towards the lane.
        let side = [(z[0], deep), (z[1], deep), (z[1], bed), (z[0], bed)]
            .map(|(z, y)| Vec3::new(left as f32, y, z as f32));
        let shift = Vec2::new(z[0] as f32, deep);
        flat(&mut lane.faces, side, FIELDSTONE_M, shift);
        // Two stones to a step, with the joints of the next one elsewhere.
        let hash = stable_hash(&format!("terrace step {i}"));
        let part = if i % 2 == 0 { 0.32 } else { 0.56 } + f64::from(hash % 13) * 0.01;
        let joint = left + (right - left) * part;
        for (k, [from, to]) in [
            [left - LIP_M, joint - JOINT_M * 0.5],
            [joint + JOINT_M * 0.5, right],
        ]
        .into_iter()
        .enumerate()
        {
            let plan = corners([[from, z[0]], [to, z[1]]]);
            let y = [[bed, top]; 4];
            block(&mut trial.steps, plan, y, DRESSED_M, 3000 + 2 * i + k);
        }
    }

    let top = heights.upper(SLIT[1][1]) + PARAPET_M;
    let bed = top - COPING_M;
    let plan = corners(SLIT);
    block(&mut lane.faces, plan, [[deep, bed]; 4], FIELDSTONE_M, 4000);
    block(&mut lane.copings, plan, [[bed, top]; 4], DRESSED_M, 4000);
    lane.solids.push(solid(SLIT, [deep, top]));
    trial
}

/// A process has the wall in every view of the town or in none.
fn wanted() -> Option<Edge> {
    let wanted = std::env::var_os("CATHEDRAL_TERRAIN_WALL")?;
    if wanted == "yes" {
        Some(Edge::Stone)
    } else if wanted == "open" {
        Some(Edge::Rail)
    } else {
        panic!("no wall {wanted:?}, leave it out for a town without");
    }
}

/// `below` is the ground of the city with the bank of the Cut on it.
pub(in crate::city) fn build(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    materials: &CityMaterials,
    collision: &mut CollisionWorld,
    below: &dyn Fn(Vec2) -> f32,
) {
    let Some(edge) = wanted() else {
        return;
    };
    let trial = raise(below, edge);
    let mut count = 0;
    for (solid, _) in trial.solids() {
        count += 1;
        match as_box(&solid) {
            Some([lo, hi]) => collision.add_box(lo, hi),
            None => collision.add_convex_prism(&solid.0, solid.1[0], solid.1[1]),
        }
    }
    // For whoever has to know from the log which town a picture shows.
    let word = if edge == Edge::Rail { "open" } else { "yes" };
    eprintln!("TERRACE_WALL {word} solids={count}");
    let mut spawn = |material: &Handle<StandardMaterial>, data: MeshData, part: &str| {
        spawn_batch(
            commands,
            assets,
            material,
            data,
            format!("Trial terrace {part}"),
        );
    };
    for stone in trial.walls {
        spawn(&materials.fieldstone, stone.faces, "wall");
        spawn(&materials.paving, stone.copings, "coping");
        spawn(&materials.timber, stone.oak, "rail");
    }
    spawn(&materials.paving, trial.steps, "stair");
    spawn(&materials.paving, trial.paving, "street");
}

//! The sim walks at WALK_Y. The visible street is several different meshes
//! below that plane. Sample the one under a spill only when it lands.

use super::{BatchScratch, CityPlan, CobbleRoadNetwork, CutMarginProfile, Drop};
use crate::{
    city::{
        CUT_MARGIN_Y, point_in_polygon, segment_distance_squared,
        water::{APRON_TOP, CHAIN_APRON, FORD_APRON},
    },
    ground::Ground,
};
use bevy::{math::vec2, prelude::*};

/// How far the paving of a street or a stair lies over its ground.
const COBBLES: f32 = 0.024;

pub(super) struct Paving {
    aprons: [Rect; 2],
    sites: Vec<Vec<[f32; 2]>>,
    cut: Vec<(Vec2, Vec2, f32)>,
}

impl Paving {
    pub(super) fn new(plan: &CityPlan) -> Self {
        let aprons = [("ford_well", FORD_APRON), ("chain_well", CHAIN_APRON)].map(|(id, size)| {
            let fixture = plan
                .fixtures
                .iter()
                .find(|f| f.id == id)
                .expect("planned well");
            Rect::from_center_size(Vec2::from_array(fixture.position), size)
        });
        let sites = plan
            .sites
            .iter()
            .filter(|s| s.id != "lanthorn_precinct")
            .map(|s| s.polygon.clone())
            .collect();
        // The dry Cut explicitly isn't a cobble road. It still has a ribbon.
        let cut = plan
            .roads
            .iter()
            .filter(|r| r.tier == "cut")
            .flat_map(|r| {
                r.points.windows(2).map(|p| {
                    (
                        Vec2::from_array(p[0]),
                        Vec2::from_array(p[1]),
                        r.width_m * 0.5,
                    )
                })
            })
            .collect();
        Self { aprons, sites, cut }
    }

    /// The height of the stone at a point, with its street, and the lean of the street
    /// there. A kerb or a wall beside a spill is no lean, and a tread has none.
    pub(super) fn under(
        &self,
        at: Vec2,
        roads: &CobbleRoadNetwork,
        margin: &CutMarginProfile,
        land: &Ground,
    ) -> (f32, Vec2) {
        if let Some(tread) = land.tread(at) {
            return (tread + COBBLES, Vec2::ZERO);
        }
        let rise = |half: Vec2| (land.y(at + half) - land.y(at - half)) / 0.2;
        let lean = vec2(rise(vec2(0.1, 0.0)), rise(vec2(0.0, 0.1)));
        let height = self.height(at, roads, margin) + land.y(at);
        (height, lean.clamp_length_max(0.3))
    }

    fn height(&self, at: Vec2, roads: &CobbleRoadNetwork, margin: &CutMarginProfile) -> f32 {
        let lift = margin.ground_lift(at.x, at.y);
        if self.aprons.iter().any(|a| a.contains(at)) {
            APRON_TOP
        } else if lift > 0.0 {
            CUT_MARGIN_Y + lift
        } else if roads.contains(at)
            || self
                .cut
                .iter()
                .any(|&(a, b, r)| segment_distance_squared(at, a, b) <= r * r)
        {
            COBBLES
        } else if self
            .sites
            .iter()
            .any(|polygon| point_in_polygon(at, polygon))
        {
            0.012
        } else {
            -0.035
        }
    }
}

/// A dark centre, an uneven lip that soaks into the stone and, for the
/// larger splashes near the well, one small detached bead. Vertex colours
/// modulate the same translucent water that fills the troughs.
pub(super) fn blot(batch: &mut BatchScratch, drop: &Drop, strength: f32) {
    const EDGE: [Vec2; 8] = [
        vec2(1.20, 0.04),
        vec2(0.73, 0.61),
        vec2(-0.02, 0.84),
        vec2(-0.81, 0.54),
        vec2(-1.04, -0.08),
        vec2(-0.69, -0.55),
        vec2(0.14, -0.87),
        vec2(0.72, -0.52),
    ];
    let start = batch.positions.len() as u32;
    let radius = drop.radius * (0.76 + 0.24 * strength);
    let mut vertex = |offset: Vec2, opacity| {
        let p = drop.at.xz() + drop.along.rotate(offset) * radius;
        let y = drop.at.y + drop.lean.dot(p - drop.at.xz());
        batch.positions.push([p.x, y, p.y]);
        batch.normals.push(Vec3::Y.to_array());
        batch.colors.push([0.60, 0.44, 0.51, opacity * strength]);
        batch.uvs.push([0.0; 2]);
    };
    vertex(Vec2::ZERO, 0.98);
    for (i, offset) in EDGE.into_iter().enumerate() {
        vertex(offset * 0.72, 0.80);
        vertex(offset, 0.0);
        let a = start + 1 + 2 * i as u32;
        let b = start + 1 + 2 * ((i + 1) % EDGE.len()) as u32;
        batch
            .indices
            .extend([start, b, a, a, b, b + 1, a, b + 1, a + 1]);
    }
    if drop.radius > 0.128 {
        let centre = start + 1 + 2 * EDGE.len() as u32;
        let side = if drop.radius > 0.14 { -1.0 } else { 1.0 };
        let bead = vec2(-0.41, side * 1.23);
        vertex(bead, 0.93);
        for (i, offset) in EDGE.into_iter().enumerate() {
            vertex(bead + offset * 0.28, 0.26);
            batch.indices.extend([
                centre,
                centre + 1 + ((i + 1) % EDGE.len()) as u32,
                centre + 1 + i as u32,
            ]);
        }
    }
}

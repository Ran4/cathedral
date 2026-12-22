//! The bed of the whole Serle, with the stone slope down to it along the
//! open shore on either side of the quay. A player who falls in can wade,
//! and can walk ashore anywhere on those slopes. Along the quay the bed is
//! a bench, high enough to jump from it to the wharf again.
//!
//! This is one more support in the host's single build. The land reaches it
//! over the `Ramp` edges in `Bed::shore`, both ways. The host lends
//! `Bed::sample` to the builder, draws the tops with the finish of each
//! patch and treats every triangle as the top of solid earth. The ground
//! covers all that the old level floor did west of the city, so nobody
//! falls out of the world there.

use super::*;
use crate::city::terrain_mesh::FinishMaterial;
use crate::city::{GROUND_MAX_Z, GROUND_MIN_X, GROUND_MIN_Z};

pub(super) const FIELD: Rect = Rect {
    min: [GROUND_MIN_X as f64, GROUND_MIN_Z as f64],
    max: [BANK_X, GROUND_MAX_Z as f64],
};
/// Wading depth: the eyes stay 0.43 m above the water.
pub(super) const BED_Y: f64 = -1.1;
/// At the foot of the quay. An ordinary jump rises 1.08 m.
pub(super) const BENCH_Y: f64 = -0.5;
/// Both shores slope over 9.25 m, less than 0.16.
pub(super) const TOE_X: f64 = -411.75;
pub(super) const FAR_TOE_X: f64 = -473.75;
/// The foot of the quay, clear of the bank by 16 mm. A sample at the bank
/// itself is always one of the land.
pub(super) const WALL_X: f64 = BANK_X - 1. / 64.;
/// Where the terrain of the city ends along the shore.
pub(super) const SHORE_Z: [f64; 2] = [-500., 390.];

/// The first of consecutive numbers in the host's tables: 10 patches,
/// 61 edges and 32 links.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BedKeys {
    pub support: SupportId,
    pub land: SupportId,
    pub patch: u32,
    pub edge: u32,
    pub link: u32,
}

#[derive(Clone, Debug)]
struct Strip {
    id: u32,
    ring: Vec<EdgeRef>,
    spacing_m: f64,
    finish: FinishMaterial,
}

#[derive(Clone, Debug)]
pub(crate) struct Bed {
    keys: BedKeys,
    edges: Vec<(EdgeKind, Vec<Xz>)>,
    strips: Vec<Strip>,
    links: Vec<Link>,
    shore: [Vec<EdgeRef>; 2],
    seat: [Xz; 4],
}

/// The outer ends of the quay, with the nearest corner of a shed between.
pub(super) fn quay_z() -> [f64; 4] {
    let [lo, hi] = [deck_z(11), deck_z(1)];
    [lo - 19., lo - 13.5, hi + 13.5, hi + 19.]
}

/// Pieces of at most about 32 m with ends on whole half metres.
fn pieces(lo: f64, hi: f64) -> Vec<f64> {
    let n = ((hi - lo) / 32.).ceil();
    (0..=n as usize)
        .map(|i| ((lo + (hi - lo) * i as f64 / n) * 2.).round_ties_even() / 2.)
        .collect()
}

/// Value and slope at v on the straight line between two points.
fn along(v: f64, [p, q]: [f64; 2], [a, b]: [f64; 2]) -> [f64; 2] {
    let t = (v - p) / (q - p);
    [a * (1. - t) + b * t, (b - a) / (q - p)]
}

/// The height and its two slopes. One profile across the river, except that
/// its upper end sinks from the bank to the bench beside the quay.
pub(super) fn height([x, z]: Xz) -> [f64; 3] {
    let top = WaterRef::SERLE.deck_y();
    let far = WaterRef::SERLE.bounds.min[0];
    if x > TOE_X {
        let [lo, a, b, hi] = quay_z();
        let [crest, dz] = if z <= lo || z >= hi {
            [top, 0.]
        } else if z < a {
            along(z, [lo, a], [top, BENCH_Y])
        } else if z <= b {
            [BENCH_Y, 0.]
        } else {
            along(z, [b, hi], [BENCH_Y, top])
        };
        let [y, dx] = along(x, [TOE_X, BANK_X], [BED_Y, crest]);
        [y, dx, dz * (x - TOE_X) / (BANK_X - TOE_X)]
    } else {
        let [y, dx] = if x >= FAR_TOE_X {
            [BED_Y, 0.]
        } else if x >= far {
            along(x, [far, FAR_TOE_X], [top, BED_Y])
        } else {
            // Down again to the level country beyond the old floor.
            along(x, [FIELD.min[0], far], [0., top])
        };
        [y, dx, 0.]
    }
}

impl Bed {
    pub fn new(keys: BedKeys) -> Self {
        let [lo, a, b, hi] = quay_z();
        let mut bed = Self {
            keys,
            edges: Vec::new(),
            strips: Vec::new(),
            links: Vec::new(),
            shore: [Vec::new(), Vec::new()],
            seat: Rect {
                min: [BANK_X, SHORE_Z[0]],
                max: [BANK_X + 0.25, SHORE_Z[1]],
            }
            .corners(),
        };
        let [z0, z1] = [FIELD.min[1], FIELD.max[1]];
        let sides = [
            (vec![z0, SHORE_Z[0]], EdgeKind::Limit),
            (pieces(SHORE_Z[0], lo), EdgeKind::Ramp),
            (vec![lo, a, b, hi], EdgeKind::Wall),
            (pieces(hi, SHORE_Z[1]), EdgeKind::Ramp),
            (vec![SHORE_Z[1], z1], EdgeKind::Limit),
        ];
        let bank = |z: f64| [if z == a || z == b { WALL_X } else { BANK_X }, z];

        // Every ring runs along its low Z, up the near side and back.
        let mut low = bed.line(EdgeKind::Limit, vec![[TOE_X, z0], bank(z0)]);
        let mut east = Vec::new();
        let mut ashore = 0;
        for (stops, kind) in sides {
            // The quay has three strips, a shore only one.
            let strips: Vec<&[f64]> = if kind == EdgeKind::Wall {
                stops.windows(2).collect()
            } else {
                vec![stops.as_slice()]
            };
            for stops in strips {
                let mut ring = vec![low];
                for w in stops.windows(2) {
                    let points = vec![bank(w[0]), bank(w[1])];
                    if kind == EdgeKind::Ramp {
                        let land = bed.line(kind, points.clone());
                        let edge = bed.line(kind, points);
                        bed.join(edge, land);
                        bed.shore[ashore].push(land);
                        ring.push(edge);
                    } else {
                        ring.push(bed.line(kind, points));
                    }
                }
                let [from, to] = [stops[0], stops[stops.len() - 1]];
                let end = if to == z1 {
                    EdgeKind::Limit
                } else {
                    EdgeKind::Seam
                };
                low = bed.line(end, vec![[TOE_X, to], bank(to)]);
                let toe = bed.line(EdgeKind::Seam, vec![[TOE_X, from], [TOE_X, to]]);
                ring.push(EdgeRef::reversed(low.id));
                ring.push(EdgeRef::reversed(toe.id));
                bed.strip(ring, 2., FinishMaterial::Fieldstone);
                east.push(toe);
            }
            ashore += usize::from(kind == EdgeKind::Ramp);
        }

        let far = WaterRef::SERLE.bounds.min[0];
        for (near, west, spacing_m) in [
            (TOE_X, FAR_TOE_X, 8.),
            (FAR_TOE_X, far, 4.),
            (far, FIELD.min[0], 4.),
        ] {
            let kind = if west == FIELD.min[0] {
                EdgeKind::Limit
            } else {
                EdgeKind::Seam
            };
            let mut ring = vec![bed.line(EdgeKind::Limit, vec![[west, z0], [near, z0]])];
            ring.append(&mut east);
            ring.push(bed.line(EdgeKind::Limit, vec![[near, z1], [west, z1]]));
            let side = bed.line(kind, vec![[west, z0], [west, z1]]);
            ring.push(EdgeRef::reversed(side.id));
            bed.strip(ring, spacing_m, FinishMaterial::Ground);
            east.push(side);
        }
        bed
    }

    fn line(&mut self, kind: EdgeKind, points: Vec<Xz>) -> EdgeRef {
        let id = self.keys.edge + self.edges.len() as u32;
        self.edges.push((kind, points));
        EdgeRef::forward(id)
    }

    fn strip(&mut self, ring: Vec<EdgeRef>, spacing_m: f64, finish: FinishMaterial) {
        self.strips.push(Strip {
            id: self.keys.patch + self.strips.len() as u32,
            ring,
            spacing_m,
            finish,
        });
    }

    fn join(&mut self, water: EdgeRef, land: EdgeRef) {
        let BedKeys {
            support,
            land: dry,
            link,
            ..
        } = self.keys;
        for (from, from_edge, to, to_edge) in
            [(support, water, dry, land), (dry, land, support, water)]
        {
            let id = LinkId(link + self.links.len() as u32);
            self.links.push(Link {
                id,
                from,
                from_edge,
                to,
                to_edge,
            });
        }
    }

    /// The land's edges in increasing Z: up to the quay, then beyond it.
    /// `Landing::shore` holds those between. Refer to them, do not add them.
    pub fn shore(&self) -> &[Vec<EdgeRef>; 2] {
        &self.shore
    }

    /// The top of each patch. All of them belong to the terrain's own mesh.
    pub(in crate::city) fn finishes(
        &self,
    ) -> impl Iterator<Item = (SupportId, u32, FinishMaterial)> + '_ {
        self.strips
            .iter()
            .map(|s| (self.keys.support, s.id, s.finish))
    }

    /// Lift level ground to the bank, for the land and for the slopes. Use
    /// them instead of `QuayPlan::flat_pads`, never as well.
    pub fn flat_pads(&self, ids: [u32; 2]) -> [Pad<'_>; 2] {
        let pad = |id, support, blend_m| Pad {
            id,
            support,
            xz: &self.seat,
            world_y: WaterRef::SERLE.deck_y(),
            blend_m,
        };
        [
            pad(ids[0], self.keys.land, 12.),
            pad(ids[1], self.keys.support, 0.),
        ]
    }

    /// The land answers from the bank eastwards, this module west of it and
    /// at the bank beyond both ends of the terrain.
    pub fn sample(xz: Xz, land: impl FnOnce(Xz) -> Option<[f64; 3]>) -> Option<[f64; 3]> {
        if xz[0] > BANK_X {
            return land(xz);
        }
        if xz[0] == BANK_X && (SHORE_Z[0]..=SHORE_Z[1]).contains(&xz[1]) {
            return land(xz);
        }
        FIELD.covers(xz).then(|| height(xz))
    }

    /// Add these three to the records of the single build.
    pub fn patches(&self) -> impl Iterator<Item = Patch<'_>> + '_ {
        self.strips.iter().map(|s| Patch {
            id: s.id,
            support: self.keys.support,
            outer: &s.ring,
            holes: &[],
            profile: Profile::Ground,
            spacing_m: s.spacing_m,
        })
    }

    pub fn edges(&self) -> impl Iterator<Item = Boundary<'_>> + '_ {
        (self.keys.edge..)
            .zip(&self.edges)
            .map(|(id, (kind, xz))| Boundary {
                id,
                kind: *kind,
                xz,
            })
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }
}

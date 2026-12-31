//! Inventory in the same f32 XZ as build_fortifications. The visual wall,
//! overhanging walk and pre-existing axis-aligned collision chunks have
//! different footprints. Keep all three and retain the original tower seeds.

use std::f32::consts::SQRT_2;

use bevy::prelude::Vec2;

use super::super::{
    WALL_OPENINGS, WALL_THICKNESS, bays_in_a_gate, gate_arches, gates::postern::beside_the_way,
    segment_distance_squared, stable_hash, wall_ranges_around_gates,
};
use super::{Face, GatePlan, Part, Rect, SolidId, WallFault, Xz};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Form {
    Curtain { ends: [bool; 2], walk: [Xz; 4] },
    Tower { shaft: f32 },
    Flank { eave: f32, ridge: f32 },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Masonry {
    pub part: Part,
    pub solid: SolidId,
    /// Positive winding in XZ. A side runs from i to (i + 1) modulo four.
    pub outline: [Xz; 4],
    pub footprint: [Xz; 4],
    pub datum: [f64; 4],
    pub form: Form,
}

impl Masonry {
    pub fn faces(&self) -> impl Iterator<Item = Face> + '_ {
        (0..4).filter_map(move |edge| {
            if let Form::Curtain { ends, .. } = self.form
                && (edge == 3 && !ends[0] || edge == 1 && !ends[1])
            {
                return None;
            }
            Some(Face {
                part: self.part,
                edge,
            })
        })
    }

    /// Signed separating-axis margin against the *collision* outline.
    /// Useful for a complete straight swept box or a measured hub at rest.
    /// This does not resolve a movement or select the support underneath.
    pub fn margin(&self, area: Rect) -> Result<f64, WallFault> {
        margin(self.footprint, area)
    }
}

pub(super) fn margin(footprint: [Xz; 4], area: Rect) -> Result<f64, WallFault> {
    if !area.valid() {
        return Err(WallFault::InvalidMotion);
    }
    let project = |points: [Xz; 4], [x, z]: Xz| {
        let d = points.map(|p| p[0] * x + p[1] * z);
        (
            d.into_iter().fold(f64::INFINITY, f64::min),
            d.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let separation = |axis| {
        let (a, b) = project(footprint, axis);
        let (u, v) = project(area.corners(), axis);
        (u - b).max(a - v)
    };
    let mut margin = separation([1., 0.]).max(separation([0., 1.]));
    for i in 0..4 {
        let [x, z] = footprint[i];
        let [u, v] = footprint[(i + 1) % 4];
        let len = (u - x).hypot(v - z);
        if len == 0.0 {
            return Err(WallFault::InvalidPlan);
        }
        margin = margin.max(separation([(v - z) / len, (x - u) / len]));
    }
    Ok(margin)
}

struct Bay {
    part: Part,
    line: [Xz; 2],
    outline: [Xz; 4],
    walk: [Xz; 4],
    bounds: Rect,
    ends: [bool; 2],
}

struct Tower {
    part: Part,
    center: Xz,
    diamond: [Xz; 4],
    shaft: f32,
}

pub(super) struct Layout {
    bays: Vec<Bay>,
    towers: Vec<Tower>,
}

impl Layout {
    pub fn obstacles(&self) -> impl Iterator<Item = (Part, Rect)> + '_ {
        self.bays.iter().map(|b| (b.part, b.bounds)).chain(
            self.towers
                .iter()
                .map(|t| (t.part, Rect::bounds(&t.diamond))),
        )
    }
}

fn xz(p: Vec2) -> Xz {
    p.as_dvec2().to_array()
}

pub(super) fn layout(polygon: &[[f32; 2]]) -> Result<Layout, WallFault> {
    if polygon.len() < 3 || polygon.iter().flatten().any(|v| !v.is_finite()) {
        return Err(WallFault::InvalidPlan);
    }
    let mut points = polygon
        .iter()
        .copied()
        .map(Vec2::from_array)
        .collect::<Vec<_>>();
    let mut bays = Vec::new();
    for (edge, (&a, &b)) in polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .enumerate()
    {
        let start = Vec2::from_array(a);
        let end = Vec2::from_array(b);
        let length = start.distance(end);
        if !length.is_finite() || length < 0.2 || (length / 8.0).ceil() >= u32::MAX as f32 {
            return Err(WallFault::InvalidPlan);
        }
        let divisions = (length / 115.0).floor() as usize + 1;
        for i in 1..divisions {
            points.push(start.lerp(end, i as f32 / divisions as f32));
        }
        let surviving = wall_ranges_around_gates(start, end, &WALL_OPENINGS);
        for (run, (p, q)) in surviving.into_iter().enumerate() {
            let span = q - p;
            let length = span.length();
            if length < 0.2 {
                continue;
            }
            let side = span.normalize().perp();
            let count = (length / 8.0).ceil() as usize;
            let at = |i| p.lerp(q, i as f32 / count as f32);
            // Those that are left out keep their numbers.
            let first = bays_in_a_gate(polygon, edge, p, q);
            for bay in first..count {
                let (u, v) = (at(bay), at(bay + 1));
                let strip = |width: f32| {
                    let h = side * (0.5 * width);
                    [u - h, v - h, v + h, u + h].map(xz)
                };
                let pad = Vec2::splat(0.65 * WALL_THICKNESS);
                let [min, max] = beside_the_way([u.min(v) - pad, u.max(v) + pad]);
                let bounds = Rect {
                    min: xz(min),
                    max: xz(max),
                };
                bays.push(Bay {
                    part: Part::Curtain {
                        edge: edge as u32,
                        run: run as u32,
                        bay: bay as u32,
                    },
                    line: [xz(u), xz(v)],
                    outline: strip(WALL_THICKNESS),
                    walk: strip(WALL_THICKNESS + 1.5),
                    bounds,
                    ends: [bay == first, bay + 1 == count],
                });
            }
        }
    }

    let reach = 12.0 * SQRT_2 * 0.5;
    let arches = gate_arches(polygon, &WALL_OPENINGS);
    let mut towers = Vec::new();
    for (index, p) in points.into_iter().enumerate() {
        if arches
            .iter()
            .any(|&(a, b)| segment_distance_squared(p, a, b) < reach * reach)
        {
            continue;
        }
        let dx = Vec2::X * reach;
        let dz = Vec2::Y * reach;
        towers.push(Tower {
            part: Part::Tower(index as u32 + 1),
            center: xz(p),
            diamond: [p + dx, p + dz, p - dx, p - dz].map(xz),
            shaft: 18.0 + (stable_hash(&format!("wall-tower-{index}")) % 500) as f32 / 100.0,
        });
    }
    Ok(Layout { bays, towers })
}

pub(super) fn prepare(
    layout: Layout,
    gates: &[GatePlan],
    bind: &mut impl FnMut(Part) -> Result<SolidId, WallFault>,
    height: &mut impl FnMut(Part, Xz) -> Result<f64, WallFault>,
    masonry: &mut Vec<Masonry>,
) -> Result<(), WallFault> {
    let mut seat = |part, p| {
        if let Some(gate) = gates
            .iter()
            .find(|g| Rect::bounds(&g.seat.ring_xz).contains(p))
        {
            return Ok(gate.seat.world_y);
        }
        height(part, p)
    };
    let mut previous = None;
    for bay in layout.bays {
        let [a, b] = bay.line;
        let y0 = match previous {
            Some((p, y)) if p == a => y,
            _ => seat(bay.part, a)?,
        };
        let y1 = seat(bay.part, b)?;
        previous = Some((b, y1));
        masonry.push(Masonry {
            part: bay.part,
            solid: bind(bay.part)?,
            outline: bay.outline,
            footprint: bay.bounds.corners(),
            datum: [y0, y1, y1, y0],
            form: Form::Curtain {
                ends: bay.ends,
                walk: bay.walk,
            },
        });
    }
    for tower in layout.towers {
        let y = seat(tower.part, tower.center)?;
        masonry.push(Masonry {
            part: tower.part,
            solid: bind(tower.part)?,
            outline: tower.diamond,
            footprint: tower.diamond,
            datum: [y; 4],
            form: Form::Tower { shaft: tower.shaft },
        });
    }
    Ok(())
}

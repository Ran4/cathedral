//! The old eleven reaches live in build_ground_context, outside the
//! building inventory. One set of plan footprints feeds both solids and
//! visible fittings. There is deliberately no solid under open water.

use bevy::prelude::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::*;
use layout::{Owner, Plate};

pub(super) const BEAM_DEPTH: f32 = 0.28;
const CRANES: [(u8, u8, f32); 3] = [(1, 2, 36.4), (2, 6, -123.2), (3, 10, -282.8)];

/// Axis-aligned boxes and genuine convex prisms. Widened box coordinates
/// are exact f32. An arm is never an axis-aligned wall under its shadow.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Footprint {
    Box(Rect),
    Prism(Vec<[f32; 2]>),
}

impl Footprint {
    pub fn outline(&self) -> impl ExactSizeIterator<Item = [f32; 2]> + '_ {
        let n = match self {
            Self::Box(_) => 4,
            Self::Prism(p) => p.len(),
        };
        (0..n).map(move |i| match self {
            Self::Box(r) => r.corners()[i].map(|x| x as f32),
            Self::Prism(p) => p[i],
        })
    }
}

/// Surface lids already belong to T1B. Use the volume for side/underside
/// contact; registering its top as a second floor would bridge holes and
/// lose the identity of the surface at a landing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Lid {
    Timber {
        support: SupportId,
        patch: u32,
    },
    Bank(SupportId),
    /// Clear of the deck it belongs to. An ordinary jump can end there.
    Pier(SupportId),
    Solid,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Solid {
    pub part: Part,
    pub id: SolidId,
    pub footprint: Footprint,
    pub bottom_y: f32,
    pub top_y: f32,
    pub lid: Lid,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Anchor {
    /// The common datum of the walls, roof, cap and sockets.
    Shed(u8),
    Roof(u8),
    Post(u8, u8),
    /// At the foot of the mast on its own pier, outside the deck.
    Crane(u8),
    ChainEnd(u8),
    Gulls,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fixture {
    pub anchor: Anchor,
    pub owner: SolidId,
    /// World height of the bearing part before the local mount offset.
    pub datum_y: f32,
    /// Final world point. Do not apply the datum a second time.
    pub at: [f32; 3],
    /// Present only on an actual walk surface. The gull source has a
    /// deck-relative offset, whereas the crane has a foundation of its own.
    pub support: Option<SupportId>,
}

fn crane_rotation() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2 - 0.2)
}

impl Fixture {
    /// Local +X of the sheds and booms, up a post or down the chain.
    /// The original ambient sound has no directional axis.
    pub fn direction(&self) -> Option<[f32; 3]> {
        Some(
            match self.anchor {
                Anchor::Shed(_) | Anchor::Roof(_) => Vec3::X,
                Anchor::Crane(_) => crane_rotation() * Vec3::X,
                Anchor::Post(..) => Vec3::Y,
                Anchor::ChainEnd(_) => Vec3::NEG_Y,
                Anchor::Gulls => return None,
            }
            .to_array(),
        )
    }
}

#[derive(Clone, Debug)]
pub(super) struct Member {
    pub part: Part,
    pub footprint: Footprint,
}

impl Member {
    fn block(part: Part, r: Rect) -> Self {
        Self {
            part,
            footprint: Footprint::Box(r.rounded()),
        }
    }
    fn square(part: Part, x: f64, z: f64, r: f64) -> Self {
        Self::block(
            part,
            Rect {
                min: [x - r, z - r],
                max: [x + r, z + r],
            },
        )
    }
}

fn clear(p: &Plate, part: Part, rect: Rect) -> Result<(), QuayFault> {
    for h in &p.openings {
        if rect.intersects(h.bounds) {
            return Err(QuayFault::BlockedOpening {
                boundary: h.boundary,
                part,
            });
        }
    }
    Ok(())
}

fn frame(p: &Plate, out: &mut Vec<Member>) -> Result<(), QuayFault> {
    for &(part, panel) in &p.panels {
        out.push(Member::block(part, panel));
    }

    // Transverse stringers on rows of piles, leaving the space between
    // them genuinely open. The last row is inset from the land connection.
    let arm = matches!(p.platform, Platform::Arm(_));
    let axis = usize::from(!arm);
    let at = |s, v| if arm { [s, v] } else { [v, s] };
    let [a, b] = [p.bounds.min[axis] + 0.6, p.bounds.max[axis] - 0.6];
    let [l, r] = [p.bounds.min[1 - axis], p.bounds.max[1 - axis]];
    let intervals = ((b - a) / 5.5).ceil() as u8;
    let across = if r - l > 5. { 3u8 } else { 1u8 };
    for i in 0..=intervals {
        let s = a + (b - a) * f64::from(i) / f64::from(intervals);
        let beam = Part::Beam(p.platform, i);
        let rect = Rect {
            min: at(s - 0.18, l + 0.06),
            max: at(s + 0.18, r - 0.06),
        }
        .rounded();
        clear(p, beam, rect)?;
        out.push(Member::block(beam, rect));
        for j in 0..=across {
            let v = l + 0.45 + (r - l - 0.9) * f64::from(j) / f64::from(across);
            let [x, z] = at(s, v);
            let pile = Part::Pile(p.platform, i, j);
            out.push(Member::square(pile, x, z, 0.16));
        }
    }

    if let Platform::Arm(reach) = p.platform {
        let rect = Rect {
            min: [BANK_X - 0.30, p.bounds.min[1]],
            max: p.bounds.max,
        }
        .rounded();
        let part = Part::Abutment(reach);
        clear(p, part, rect)?;
        out.push(Member::block(part, rect));
    }

    if let Platform::Deck(n) = p.platform {
        let x = p.bounds.min[0];
        for (end, offset) in [(0, -12.), (1, 12.)] {
            let z = deck_z(n) + offset;
            let part = Part::Post(n, end);
            clear(
                p,
                part,
                Rect {
                    min: [x - 0.35, z - 0.35],
                    max: [x + 0.35, z + 0.35],
                },
            )?;
            let points = (0..16)
                .map(|j| {
                    let (s, c) = (j as f32 * TAU / 16.).sin_cos();
                    [x as f32 + 0.35 * c, z as f32 + 0.35 * s]
                })
                .collect();
            out.push(Member {
                part,
                footprint: Footprint::Prism(points),
            });
        }
    }
    Ok(())
}

fn crane(i: u8, z: f32, out: &mut Vec<Member>) {
    let x = -430.6_f32;
    let [u, v] = [x, z].map(f64::from);
    out.push(Member::square(Part::CraneBase(i), u, v, 0.52));
    out.push(Member::square(Part::Mast(i), u, v, 0.375));
    let turn = crane_rotation();
    let point = |dx, dz| {
        let d = turn * Vec3::new(dx, 0., dz);
        [x + d.x, z + d.z]
    };
    let corners = [[-4., -0.275], [4., -0.275], [4., 0.275], [-4., 0.275]];
    let arm = corners.map(|[a, b]| point(a, b));
    out.push(Member {
        part: Part::Arm(i),
        footprint: Footprint::Prism(arm.to_vec()),
    });
    let tip = turn * Vec3::X * 3.7;
    let [a, b] = [x + tip.x, z + tip.z].map(f64::from);
    out.push(Member::square(Part::Chain(i), a, b, 0.04));
}

pub(super) fn members(plan: &QuayPlan) -> Result<Vec<Member>, QuayFault> {
    let mut out = Vec::new();
    for plate in &plan.plates {
        frame(plate, &mut out)?;
    }
    for line in &plan.lines {
        if let Some(Owner::Fixed(part)) = line.owner {
            let a = line.points[0];
            let b = *line.points.last().unwrap();
            let footprint = match part {
                // The back spans the whole box. The two ends add nothing.
                Part::Shed(_) if a[1] == b[1] => continue,
                Part::Shed(_) => Rect {
                    min: [SHED_X - 12., a[1]],
                    max: b,
                },
                Part::Bank(..) => Rect {
                    min: a,
                    max: [BANK_X + 0.18, b[1]],
                },
                _ => unreachable!("only banks and shed walls touch dry land"),
            };
            out.push(Member::block(part, footprint));
        }
    }
    for (i, n, z) in CRANES {
        if plan.plates.iter().any(|p| p.platform == Platform::Deck(n)) {
            crane(i, z, &mut out);
        }
    }
    out.sort_by_key(|m| m.part);
    for m in &out {
        if matches!(
            m.part,
            Part::CraneBase(_) | Part::Mast(_) | Part::Arm(_) | Part::Chain(_) | Part::Post(..)
        ) && !m
            .footprint
            .outline()
            .all(|p| plan.water.bounds.covers(p.map(f64::from)))
        {
            return Err(QuayFault::Obstruction(m.part));
        }
    }
    Ok(out)
}

fn centre(r: Rect) -> [f32; 2] {
    [0, 1].map(|i| ((r.min[i] + r.max[i]) * 0.5) as f32)
}

/// One rigid shift per shed. The highest *delivered* dry contact seats a
/// horizontal sill, and shorter or longer foundation faces meet the rest.
pub(super) fn place(
    plan: &QuayPlan,
    surface: &StreetSurface,
    top: f32,
    sheds: &BTreeMap<u8, f32>,
    fit: &mut QuayFit,
) -> Result<(), QuayFault> {
    let underside = (plan.water.deck_y() - THICKNESS) as f32;
    let beam = underside - BEAM_DEPTH;
    let bottom = plan.footing_y;
    for m in &plan.members {
        let part = m.part;
        let id = plan.solids[&part];
        let centre_xz = || match &m.footprint {
            Footprint::Box(r) => centre(*r),
            Footprint::Prism(_) => unreachable!("expected a rectangular mount"),
        };
        let mut fixture = |anchor, datum_y, at, support| {
            fit.fixtures.push(Fixture {
                anchor,
                datum_y,
                at,
                support,
                owner: id,
            })
        };
        let (bottom_y, top_y, lid) = match part {
            Part::Slab(platform, _) => {
                let p = plan.plate(platform);
                (
                    underside,
                    top,
                    Lid::Timber {
                        support: p.support,
                        patch: p.patch,
                    },
                )
            }
            Part::Beam(..) => (beam, underside, Lid::Solid),
            Part::Pile(..) => (bottom, beam, Lid::Solid),
            Part::Abutment(_) => (bottom, underside, Lid::Solid),
            Part::Bank(..) => (bottom, top, Lid::Bank(plan.landings[0].keys.land)),
            Part::Shed(n) => {
                let [x, z] = centre_xz();
                let base = sheds.get(&n).copied().ok_or(QuayFault::Obstruction(part))?;
                fixture(Anchor::Shed(n), base, [x, base, z], None);
                fixture(Anchor::Roof(n), base, [x, base + 7.3, z], None);
                // Keep the original coarse 8.5 m collision cap. The actual
                // roof is the four-sided cone, not the top of this box.
                (bottom, base + 8.5, Lid::Solid)
            }
            Part::Post(n, end) => {
                let p = plan.plate(Platform::Deck(n));
                let [x, z] = [
                    p.bounds.min[0],
                    deck_z(n) + if end == 0 { -12. } else { 12. },
                ];
                if surface
                    .point_on(p.support, [x, z])
                    .is_none_or(|hit| hit.world_y as f32 != top)
                {
                    return Err(QuayFault::Obstruction(part));
                }
                let base = top - 0.355;
                fixture(
                    Anchor::Post(n, end),
                    top,
                    [x as f32, base + 1.5, z as f32],
                    Some(p.support),
                );
                (base, base + 3., Lid::Solid)
            }
            Part::CraneBase(i) => {
                let (_, n, _) = CRANES.into_iter().find(|c| c.0 == i).unwrap();
                let deck = plan.plate(Platform::Deck(n));
                (bottom, top, Lid::Pier(deck.support))
            }
            Part::Mast(i) => {
                let [x, z] = centre_xz();
                fixture(Anchor::Crane(i), top, [x, top, z], None);
                (top, top + 9., Lid::Solid)
            }
            Part::Arm(_) => (top + 8. - 0.275, top + 8. + 0.275, Lid::Solid),
            Part::Chain(i) => {
                let [x, z] = centre_xz();
                let end = top + 6.3 - 1.7;
                fixture(Anchor::ChainEnd(i), top, [x, end, z], None);
                (end, top + 6.3 + 1.7, Lid::Solid)
            }
        };
        if !bottom_y.is_finite() || !top_y.is_finite() || bottom_y >= top_y {
            return Err(QuayFault::Obstruction(part));
        }
        fit.solids.push(Solid {
            part,
            id,
            footprint: m.footprint.clone(),
            bottom_y,
            top_y,
            lid,
        });
    }
    // Preserve the actual fish-wharf emitter. It is not on the axis of its
    // crane and must not be lifted a second time with the dry city.
    if let Some(p) = plan
        .plates
        .iter()
        .find(|p| p.platform == Platform::Deck(10))
    {
        let xz = [-415.8_f32, -282.8].map(f64::from);
        let missing = QuayFault::UnsupportedFixture {
            anchor: Anchor::Gulls,
            support: p.support,
            xz,
        };
        let hit = surface
            .point_on(p.support, xz)
            .filter(|h| h.world_y as f32 == top)
            .ok_or(missing)?;
        let part = p
            .panels
            .iter()
            .find(|(_, r)| r.covers(xz))
            .ok_or(missing)?
            .0;
        fit.fixtures.push(Fixture {
            anchor: Anchor::Gulls,
            owner: plan.solids[&part],
            datum_y: hit.world_y as f32,
            at: [xz[0] as f32, hit.world_y as f32 + 12.645, xz[1] as f32],
            support: Some(p.support),
        });
    }
    fit.fixtures.sort_by_key(|f| f.anchor);
    fit.stats.solid_count = fit.solids.len();
    Ok(())
}

//! Seat every house of a town together. Each house stays one rigid, upright
//! body on its own plot. Only its height is chosen here.
//!
//! First the landings. Each wants the natural height of its own door and
//! must keep to the change allowed over its core, to the grade of its street
//! links and to its neighbours' landings. Where these exclude each other the
//! street must stay walkable, so the change over the core gives way. Then the
//! houses. A house wants the level its facade was drawn for. The door may
//! stand a little higher or lower in its wall, so the shell can yield to the
//! slope while the step at the threshold stays the same and the street is
//! left alone.
//!
//! The ground must already include kerbs, steps and other paving, but no
//! landing and none of the level places that are given beside it. Around both
//! it is shaped as by `StreetSurface::build_gentle`. The result is a proposal
//! and [fit] still judges the final triangles.

use std::collections::{BTreeMap, BTreeSet};

use cathedral_sim::street_surface::Pad as StreetPad;

use super::{geometry::*, levels::*, limits::survey, *};

#[derive(Clone, Copy, Debug)]
pub struct TownRules<'a> {
    /// Ground relative to the shell base that every wall should keep to.
    pub wall: [f64; 2],
    /// Largest regrading anywhere on the edge of a landing, unless the grades
    /// of its street links ask for more. See [TownSeat::regraded].
    pub pad_change: f64,
    pub street_grade: f64,
    pub ramp_grade: f64,
    /// How far a door may move up or down in its own wall.
    pub door: f64,
    /// Tallest exposed base where the band in `wall` cannot be met.
    pub plinth: f64,
    /// Houses with a taller base agreed by name. No other house gets it.
    pub cellars: &'a [(&'a str, f64)],
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Verdict {
    /// Every wall keeps to the band in [TownRules::wall].
    Compared,
    /// Outside that band, but the ground stays below every opening and the
    /// exposed base below the plinth limit. Listed for the owner.
    Openings,
    /// No height of the rigid house works. The plot or facade must change.
    Rebuild,
}

/// Two landings whose own limits exclude each other, and the missing metres.
/// Both names are the same when one landing contradicts itself. These limits
/// include [TownRules::pad_change].
#[derive(Clone, Debug, PartialEq)]
pub struct TownClash {
    pub low: String,
    pub high: String,
    pub short: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TownSeat {
    pub building: String,
    /// For [Datum::Fixed].
    pub datum_y: f64,
    pub landing_y: f64,
    /// For [StreetDoor::local_rise]. Includes the paving already there.
    pub local_rise: f32,
    pub verdict: Verdict,
    /// Original edge with its lowest and highest ground above the shell base.
    pub walls: Vec<(usize, [f64; 2])>,
    /// Largest step between the landing and the ground on its edge.
    pub regraded: f64,
    /// Number of landings settled together with this one.
    pub row: usize,
    /// The landing then keeps to its street links and neighbours alone. If
    /// these also exclude each other, it keeps its natural height.
    pub clash: Option<TownClash>,
}

struct Site<'a> {
    plan: &'a FoundationPlan,
    pad: &'a Pad,
    door: DoorSeat,
    /// Around the landing, and around the walls.
    pad_box: [Xz; 2],
    wall_box: [Xz; 2],
}

fn bounds<'a>(points: impl Iterator<Item = &'a Xz>) -> [Xz; 2] {
    let mut around = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    for p in points {
        for i in 0..2 {
            around[0][i] = around[0][i].min(p[i]);
            around[1][i] = around[1][i].max(p[i]);
        }
    }
    around
}

fn within(a: [Xz; 2], b: [Xz; 2], margin: f64) -> bool {
    (0..2).all(|i| a[0][i] <= b[1][i] + margin && b[0][i] <= a[1][i] + margin)
}

fn away(ring: &[Xz], p: Xz) -> f64 {
    len(sub(p, nearest(ring, p)))
}

/// Shortest distance between two convex cores. Zero if they touch.
fn apart(a: &[Xz], b: &[Xz]) -> f64 {
    if touches(a, b) {
        return 0.;
    }
    let one = a.iter().map(|&p| away(b, p));
    one.chain(b.iter().map(|&p| away(a, p)))
        .fold(f64::INFINITY, f64::min)
}

/// The street builder's own blend. Every level moves the ground by the step at
/// its nearest edge, less and less over its blend. Between two of them the
/// nearer one counts the more.
fn paved(
    p: Xz,
    levels: &[StreetPad<'_>],
    mut ground: impl FnMut(Xz) -> Result<f64, FoundationError>,
) -> Result<f64, FoundationError> {
    let y = ground(p)?;
    let (mut sum, mut weight) = (0., 0.);
    for level in levels {
        let edge = nearest(level.xz, p);
        let run = len(sub(p, edge));
        if run <= 1e-10 {
            return Ok(level.world_y);
        }
        if run < level.blend_m {
            let share = 1. - run / level.blend_m;
            sum += share * share / run * (level.world_y - ground(edge)?);
            weight += share / run;
        }
    }
    Ok(if weight > 0. { y + sum / weight } else { y })
}

/// One seat per plan, in the order given. The order never affects a height.
/// Every plan needs a street door. Its datum and wall limits are read as
/// local heights, so any provisional datum will do. `levels` are the level
/// places of the street itself, with convex outlines.
pub fn seat_town(
    plans: &[FoundationPlan],
    rules: &TownRules<'_>,
    levels: &[StreetPad<'_>],
    mut ground: impl FnMut(Xz) -> Option<f64>,
) -> Result<Vec<TownSeat>, FoundationError> {
    let mut sites = BTreeMap::new();
    for plan in plans {
        let fail = |fault| FoundationError::new(&plan.building, fault);
        let (pad, door) = plan
            .pads
            .iter()
            .find_map(|p| Some((p, p.door?)))
            .ok_or_else(|| fail(Fault::InvalidAccess))?;
        let site = Site {
            plan,
            pad,
            door,
            pad_box: bounds(pad.outline.iter()),
            wall_box: bounds(plan.boundaries.iter().flat_map(|b| &b.xz)),
        };
        if sites.insert(plan.building.as_str(), site).is_some() {
            return Err(fail(Fault::InvalidHouse));
        }
    }
    let sites: Vec<_> = sites.into_values().collect();
    let mut height = |building: &str, p: Xz| {
        ground(p)
            .filter(|&y| finite(y))
            .ok_or_else(|| FoundationError::new(building, Fault::UnknownHeight).at(p))
    };

    let (landings, notes) = settle_landings(&sites, rules, &mut |building: &str, p: Xz| {
        paved(p, levels, |q| height(building, q))
    })?;

    let mut seats = BTreeMap::new();
    for (i, site) in sites.iter().enumerate() {
        let near = sites
            .iter()
            .zip(&landings)
            .filter(|(s, _)| within(s.pad_box, site.wall_box, s.pad.blend_m))
            .map(|(s, &y)| StreetPad {
                id: s.pad.id,
                support: s.pad.support,
                xz: &s.pad.outline,
                world_y: metres(y),
                blend_m: s.pad.blend_m,
            });
        let near: Vec<_> = levels.iter().copied().chain(near).collect();
        let base = site.plan.shell_world[0] - site.plan.datum_y;
        let mut walls = Vec::new();
        // The lowest datum that keeps the ground below every opening.
        let mut clear = f64::NEG_INFINITY;
        for line in &site.plan.boundaries {
            let (Some(edge), Role::Wall { highest, .. }) = (line.edge, line.role) else {
                continue;
            };
            let mut span = [f64::INFINITY, f64::NEG_INFINITY];
            let mut under = vec![f64::NEG_INFINITY; line.low.len()];
            let runs = line.xz.windows(2).map(|p| (p[0], p[1]));
            survey(&site.plan.building, runs, |p| {
                let y = paved(p, &near, |q| height(&site.plan.building, q))?;
                span = [span[0].min(y), span[1].max(y)];
                // One survey step beyond both ends, so neither is missed.
                let along = line.start + len(sub(p, line.xz[0]));
                for (top, low) in under.iter_mut().zip(&line.low) {
                    if (low.along[0] - 0.1..=low.along[1] + 0.1).contains(&along) {
                        *top = top.max(y);
                    }
                }
                Ok(())
            })?;
            walls.push((edge, span));
            let limits = line.low.iter().map(|low| low.highest);
            for (top, limit) in under.into_iter().zip(limits).chain([(span[1], highest)]) {
                clear = clear.max(top - (limit - site.plan.datum_y));
            }
        }
        let (datum, verdict) = seat(site, rules, landings[i], base, &walls, clear);
        let datum_y = metres(datum);
        for (_, span) in &mut walls {
            *span = span.map(|y| y - datum_y - base);
        }
        let Note {
            row,
            regraded,
            clash,
        } = notes[i].clone();
        let bottom = f64::from(site.door.opening.bottom);
        seats.insert(
            site.plan.building.as_str(),
            TownSeat {
                building: site.plan.building.clone(),
                datum_y,
                landing_y: metres(landings[i]),
                local_rise: (metres(landings[i] - datum) - bottom) as f32,
                verdict,
                walls,
                regraded,
                row,
                clash,
            },
        );
    }
    Ok(plans
        .iter()
        .filter_map(|p| seats.remove(p.building.as_str()))
        .collect())
}

/// What [TownSeat] tells about a landing beside its height.
#[derive(Clone)]
struct Note {
    row: usize,
    regraded: f64,
    clash: Option<TownClash>,
}

fn settle_landings(
    sites: &[Site<'_>],
    rules: &TownRules<'_>,
    height: &mut impl FnMut(&str, Xz) -> Result<f64, FoundationError>,
) -> Result<(Vec<i64>, Vec<Note>), FoundationError> {
    let stops: BTreeMap<usize, usize> = sites
        .iter()
        .enumerate()
        .filter_map(|(i, s)| Some((s.pad.stop?.node, i)))
        .collect();
    let mut wants = Vec::with_capacity(sites.len());
    // The same without the limit over the core.
    let mut looser = Vec::with_capacity(sites.len());
    let mut cores = Vec::with_capacity(sites.len());
    let mut pairs = BTreeSet::new();
    for (i, site) in sites.iter().enumerate() {
        let mut core = [f64::INFINITY, f64::NEG_INFINITY];
        survey(&site.plan.building, edges(&site.pad.outline), |p| {
            let y = height(&site.plan.building, p)?;
            core = [core[0].min(y), core[1].max(y)];
            Ok(())
        })?;
        cores.push(core);
        let (mut low, mut high) = (f64::NEG_INFINITY, f64::INFINITY);
        for leg in &site.pad.approaches {
            // The far end is itself a landing, so its height is not given.
            if let Some(&j) = stops.get(&leg.target.node) {
                if i != j {
                    pairs.insert([i.min(j), i.max(j)]);
                }
                continue;
            }
            // A target on the core gets the height of the core.
            if leg.run <= 0. {
                continue;
            }
            let y = height(&site.plan.building, leg.target.xz)?;
            let rise = leg.run
                * match leg.way {
                    Way::Street => rules.street_grade,
                    Way::Ramp => rules.ramp_grade,
                };
            low = low.max(y - rise);
            high = high.min(y + rise);
        }
        let want = closest(height(&site.plan.building, site.door.probe)?);
        looser.push(Want {
            low: at_least(low),
            high: at_most(high),
            want,
        });
        wants.push(Want {
            low: at_least(low.max(core[1] - rules.pad_change)),
            high: at_most(high.min(core[0] + rules.pad_change)),
            want,
        });
        for (j, other) in sites.iter().enumerate().skip(i + 1) {
            let reach = site.pad.blend_m + other.pad.blend_m;
            if within(site.pad_box, other.pad_box, reach)
                && apart(&site.pad.outline, &other.pad.outline) < reach
            {
                pairs.insert([i, j]);
            }
        }
    }
    let ties: Vec<_> = pairs
        .into_iter()
        .map(|ends| {
            let [a, b] = ends.map(|i| &sites[i].pad.outline);
            Tie {
                ends,
                most: at_most(rules.street_grade * apart(a, b)),
            }
        })
        .collect();
    let mut landings: Vec<_> = wants.iter().map(|w| w.want).collect();
    let mut notes = vec![None; sites.len()];
    // The same ties give the same groups in the same order.
    for (group, loose) in settle(&wants, &ties).iter().zip(settle(&looser, &ties)) {
        let clash = group.levels.as_ref().err().map(|c| TownClash {
            low: sites[c.low].plan.building.clone(),
            high: sites[c.high].plan.building.clone(),
            short: metres(c.short),
        });
        let levels = group.levels.as_ref().or(loose.levels.as_ref());
        for (k, &i) in group.members.iter().enumerate() {
            if let Ok(levels) = levels {
                landings[i] = levels[k];
            }
            let y = metres(landings[i]);
            notes[i] = Some(Note {
                row: group.members.len(),
                regraded: f64::max(cores[i][1] - y, y - cores[i][0]),
                clash: clash.clone(),
            });
        }
    }
    // Every site is a member of one group.
    Ok((landings, notes.into_iter().flatten().collect()))
}

/// The nearest level to the drawn facade that meets the first possible band.
fn seat(
    site: &Site<'_>,
    rules: &TownRules<'_>,
    landing: i64,
    base: f64,
    walls: &[(usize, [f64; 2])],
    clear: f64,
) -> (i64, Verdict) {
    let bottom = f64::from(site.door.opening.bottom);
    let wish = landing - closest(bottom + f64::from(site.door.opening.local_rise));
    let most = at_most(rules.door);
    let sill = landing - closest(bottom);
    let door = [sill - most, sill + most];

    let lowest = walls.iter().map(|w| w.1[0]).fold(f64::INFINITY, f64::min);
    let highest = walls
        .iter()
        .map(|w| w.1[1])
        .fold(f64::NEG_INFINITY, f64::max);
    let compared = [
        at_least(highest - rules.wall[1] - base),
        at_most(lowest - rules.wall[0] - base),
    ];
    let cellar = rules.cellars.iter().find(|c| c.0 == site.plan.building);
    let plinth = cellar.map_or(rules.plinth, |c| c.1);
    let openings = [at_least(clear), at_most(lowest + plinth - base)];
    for (band, verdict) in [(compared, Verdict::Compared), (openings, Verdict::Openings)] {
        let (low, high) = (band[0].max(door[0]), band[1].min(door[1]));
        if low <= high {
            return (wish.clamp(low, high), verdict);
        }
    }
    // Keep the ground out of the openings first, then the door usable.
    let nearest = wish.min(openings[1]).max(openings[0]);
    (nearest.clamp(door[0], door[1]), Verdict::Rebuild)
}

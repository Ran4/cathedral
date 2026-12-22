//! Split a local arrangement at actual contacts. Classify both open sides
//! of each interval by source winding, without probing a fixed distance
//! away from the interval (which could jump across a narrow stone).

use super::geom::{self, Bounds, Hit, Index, Location, Point, point};
use super::plan::{Line, Parent};
use super::{
    BTreeMap, BTreeSet, FinishMaterial, FinishOutline, FinishSource, FinishSplit, ParentKey,
    Result, SplitClaim, SplitFault as Fault, SplitPart, SplitSource as Source, SplitStats,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Group {
    pub key: ParentKey,
    pub material: FinishMaterial,
    // Preserve a physical break even if both treads use the same stone.
    feature: Option<usize>,
}

pub(super) type Sides = [Option<Group>; 2];

pub(super) struct Piece {
    pub a: Point,
    pub b: Point,
    /// Occupants on the positive and negative determinant sides of a -> b.
    pub sides: Sides,
    pub parts: Vec<SplitPart>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Contribution {
    line: usize,
    reverse: bool,
}

impl Contribution {
    fn side(self, lines: &[Line]) -> usize {
        usize::from((lines[self.line].side < 0) != self.reverse)
    }
}

type Atoms = BTreeMap<(Point, Point), Vec<Contribution>>;

fn split_lines(
    lines: &[Line],
    locked: &mut BTreeSet<Point>,
    stats: &mut SplitStats,
    key: ParentKey,
) -> Result<Atoms> {
    let mut cuts: Vec<_> = lines.iter().map(|l| vec![point(l.a), point(l.b)]).collect();
    let index = Index::new(lines.iter().map(|l| l.bounds()).collect());
    index.pairs(|i, j| {
        let (l, r) = (lines[i], lines[j]);
        if l.source == r.source
            || (l.side == 0 && r.side == 0)
            || matches!(
                (l.source, r.source),
                (Source::Boundary(_), Source::Boundary(_))
            )
        {
            return Ok(());
        }
        stats.segment_pairs += 1;
        let mut cut = |p| {
            let pt = point(p);
            cuts[i].push(pt);
            cuts[j].push(pt);
            // A covered finish can still end on a wall or a neighbour's
            // seam. The host needs that exact interval for its solids.
            if l.side == 0
                || r.side == 0
                || matches!(l.source, Source::Boundary(_))
                || matches!(r.source, Source::Boundary(_))
            {
                locked.insert(pt);
            }
        };
        match geom::hit(l.a, l.b, r.a, r.b) {
            Hit::None => return Ok(()),
            Hit::Touch(p) => cut(p),
            Hit::Cross(p) => {
                if !geom::valid(p) || p == l.a || p == l.b || p == r.a || p == r.b {
                    return Err(l.error(Fault::PrecisionLoss, key).at(p));
                }
                cut(p);
            }
            Hit::Overlap(a, b) => {
                cut(a);
                cut(b);
            }
        }
        stats.intersections += 1;
        Ok(())
    })?;
    let mut atoms = Atoms::new();
    for (i, (l, mut points)) in lines.iter().zip(cuts).enumerate() {
        points.sort_unstable_by(|a, b| {
            geom::fraction(a.0, l.a, l.b)
                .total_cmp(&geom::fraction(b.0, l.a, l.b))
                .then(a.cmp(b))
        });
        points.dedup();
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            atoms
                .entry((a.min(b), a.max(b)))
                .or_default()
                .push(Contribution {
                    line: i,
                    reverse: a > b,
                });
        }
    }
    Ok(atoms)
}

struct Cell {
    a: Point,
    b: Point,
    sides: Sides,
    uses: Vec<Contribution>,
}

struct Classifier<'a> {
    parent: &'a Parent,
    lines: &'a [Line],
    outlines: &'a [FinishOutline<'a>],
    rows: Index,
    found: Vec<usize>,
    claims: BTreeMap<usize, bool>,
}

impl Classifier<'_> {
    fn group(&self, row: Option<usize>) -> Group {
        let mut group = Group {
            key: self.parent.key(),
            material: self.parent.base.material,
            feature: None,
        };
        if let Some(id) = row {
            let outline = &self.outlines[id];
            group.material = outline.material;
            if matches!(
                outline.source,
                FinishSource::Kerb { .. } | FinishSource::Ramp { .. } | FinishSource::Stair { .. }
            ) {
                group.feature = Some(id);
            }
        }
        group
    }

    fn classify(
        &mut self,
        a: Point,
        b: Point,
        mut uses: Vec<Contribution>,
        stats: &mut SplitStats,
    ) -> Option<Cell> {
        let lines = self.lines;
        if uses.iter().all(|u| lines[u.line].side == 0) {
            return None;
        }
        let p = geom::midpoint(a.0, b.0);
        let boundary = uses
            .iter()
            .find(|u| matches!(lines[u.line].source, Source::Boundary(_)));
        let allowed = if let Some(u) = boundary {
            let side = u.side(lines);
            [side == 0, side == 1]
        } else if self.parent.contains(p) {
            [true, true]
        } else {
            return None;
        };

        let mut wins = [None; 2];
        self.rows.query(Bounds::of(&[p]), &mut self.found);
        for &idx in &self.found {
            let id = self.parent.rows[idx].id;
            let source = uses
                .iter()
                .find(|u| lines[u.line].source == Source::Outline(id));
            if let Some(u) = source {
                let k = u.side(lines);
                if !allowed[k] {
                    continue;
                }
                wins[k] = Some(id);
            } else if geom::locate(&self.outlines[id].xz, p) == Location::Inside {
                wins = allowed.map(|inside| inside.then_some(id));
            } else {
                continue;
            }
            self.claims.entry(id).or_insert(false);
        }
        for &id in wins.iter().flatten() {
            self.claims.insert(id, true);
        }
        let sides: Sides = std::array::from_fn(|k| allowed[k].then(|| self.group(wins[k])));
        if sides[0] == sides[1] {
            stats.hidden_intervals += 1;
            return None;
        }
        uses.retain(|u| {
            !matches!(lines[u.line].source, Source::Outline(_)) || allowed[u.side(lines)]
        });
        Some(Cell { a, b, sides, uses })
    }
}

// A tangency or a fully covered side may have intersected another contour.
// Drop the extra cut only across the very same source segments, with no
// guide or branch there. Never coalesce endpoints by distance.
fn compact(mut cells: Vec<Cell>, locked: &BTreeSet<Point>) -> Vec<Cell> {
    let mut degree = BTreeMap::new();
    for c in &cells {
        for p in [c.a, c.b] {
            *degree.entry(p).or_insert(0usize) += 1;
        }
    }
    cells.sort_unstable_by_key(|c| (c.uses[0].line, c.a, c.b));
    let mut kept: Vec<Cell> = Vec::new();
    for c in cells {
        if let Some(prev) = kept.last_mut()
            && prev.b == c.a
            && prev.uses == c.uses
            && prev.sides == c.sides
            && degree[&c.a] == 2
            && !locked.contains(&c.a)
        {
            prev.b = c.b;
        } else {
            kept.push(c);
        }
    }
    kept
}

fn describe(cell: Cell, lines: &[Line], key: ParentKey) -> Result<Piece> {
    let mut parts = Vec::with_capacity(cell.uses.len());
    for u in cell.uses {
        let l = lines[u.line];
        let (a, b) = if u.reverse {
            (cell.b, cell.a)
        } else {
            (cell.a, cell.b)
        };
        let t0 = geom::fraction(a.0, l.a, l.b);
        let t1 = geom::fraction(b.0, l.a, l.b);
        if !(0.0 <= t0 && t0 < t1 && t1 <= 1.0) {
            return Err(l.error(Fault::PrecisionLoss, key).pair(a.0, b.0));
        }
        parts.push(SplitPart {
            source: l.source,
            segment: l.segment,
            t0,
            t1,
            reverse: u.reverse,
        });
    }
    Ok(Piece {
        a: cell.a,
        b: cell.b,
        sides: cell.sides,
        parts,
    })
}

pub(super) fn clip(
    parent: &Parent,
    outlines: &[FinishOutline<'_>],
    result: &mut FinishSplit,
) -> Result<Vec<Piece>> {
    let mut lines = parent.lines.clone();
    for row in &parent.rows {
        for (i, (a, b)) in geom::sides(&outlines[row.id].xz).enumerate() {
            let line = Line {
                a,
                b,
                source: Source::Outline(row.id),
                segment: i as u32,
                side: row.side,
            };
            if parent.bounds.meets(line.bounds()) {
                lines.push(line);
            }
        }
    }
    let stats = &mut result.stats;
    stats.max_local_segments = stats.max_local_segments.max(lines.len());
    let mut locked = BTreeSet::new();
    let atoms = split_lines(&lines, &mut locked, stats, parent.key())?;
    stats.max_local_intervals = stats.max_local_intervals.max(atoms.len());
    let mut classifier = Classifier {
        parent,
        lines: &lines,
        outlines,
        rows: Index::new(parent.rows.iter().map(|r| r.bounds).collect()),
        found: Vec::new(),
        claims: BTreeMap::new(),
    };
    let cells = atoms
        .into_iter()
        .filter_map(|((a, b), uses)| classifier.classify(a, b, uses, stats))
        .collect();
    for (row, wins) in classifier.claims {
        result.claims.push(SplitClaim {
            support: parent.base.support,
            patch: parent.base.patch,
            row,
            wins,
        });
    }
    compact(cells, &locked)
        .into_iter()
        .map(|cell| describe(cell, &lines, parent.key()))
        .collect()
}

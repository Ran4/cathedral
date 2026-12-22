//! Construction in plan. No height field is required offshore.

use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub(crate) struct Landing {
    pub keys: LandingKeys,
    /// Shore in increasing Z, turning around each of the actual shed boxes.
    /// Each edge is one straight line, so a dry patch can end at any corner.
    /// These edge IDs are already in with_input. Reference them once in
    /// the host's adjacent dry patches, including the reversed land ramp.
    /// A ring that runs towards lower Z reverses the order and each edge.
    pub shore: Vec<EdgeRef>,
    pub ends: [Xz; 2],
    pub cut: [Xz; 2],
}

impl Landing {
    /// Reservation centreline to the outside of the host's gate seat.
    /// No graph edge, route permission, collision decision or new NPC goal.
    pub fn approach(&self, deck: u8, outside: [Xz; 2]) -> Result<Vec<Xz>, QuayFault> {
        let reach = self.keys.reach;
        let [[x, z0], [_, z1]] = outside;
        let landing_z = reach.landing_z();
        let back = SHED_X + 12.;
        // Check the agreed River section. In particular its inside seat
        // and Stone's outside can both be four metres wide as well.
        if !reach.decks().contains(&deck) || outside != [[-366., -96.625], [-366., -92.625]] {
            return Err(QuayFault::InvalidLanding(reach));
        }
        let mut path = vec![
            [DECK_X, deck_z(deck)],
            [DECK_X, landing_z],
            [BANK_X, landing_z],
        ];
        let z = (z0 + z1) * 0.5;
        let direct = Reach::FiveSix.landing_z();
        if reach == Reach::FiveSix {
            path.push([back, landing_z]);
        } else {
            path.push([-383., landing_z]);
            path.push([-383., direct + (z - direct) * (-383. - back) / (x - back)]);
        }
        path.push([x, z]);
        Ok(path)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Owner {
    Timber(Platform),
    Fixed(Part),
}

#[derive(Clone, Debug)]
pub(super) struct Line {
    pub id: u32,
    pub support: SupportId,
    pub kind: EdgeKind,
    pub points: Vec<Xz>,
    pub owner: Option<Owner>,
}

#[derive(Clone, Debug)]
pub(super) struct Plate {
    pub platform: Platform,
    pub patch: u32,
    pub support: SupportId,
    pub bounds: Rect,
    pub panels: Vec<(Part, Rect)>,
    pub outer: Vec<EdgeRef>,
    pub holes: Vec<[EdgeRef; 1]>,
    pub openings: Vec<Opening>,
}

#[derive(Clone, Debug)]
pub(crate) struct QuayPlan {
    pub(super) water: WaterRef,
    pub(super) footing_y: f32,
    pub(super) lines: Vec<Line>,
    pub(super) plates: Vec<Plate>,
    pub(super) landings: Vec<Landing>,
    pub(super) links: Vec<Link>,
    pub(super) solids: BTreeMap<Part, SolidId>,
    pub(super) members: Vec<structure::Member>,
    seats: Vec<(Reach, [Xz; 4])>,
    spacing_m: f64,
}

impl QuayPlan {
    /// Vector capacities only, excluding BTreeMap nodes, allocator metadata
    /// and all buffers borrowed from the host or StreetSurface.
    pub fn buffer_bytes(&self) -> usize {
        self.plates.capacity() * size_of::<Plate>()
            + self.lines.capacity() * size_of::<Line>()
            + self.landings.capacity() * size_of::<Landing>()
            + self.links.capacity() * size_of::<Link>()
            + self.members.capacity() * size_of::<structure::Member>()
            + self.seats.capacity() * size_of::<(Reach, [Xz; 4])>()
            + self
                .lines
                .iter()
                .map(|e| e.points.capacity() * size_of::<Xz>())
                .sum::<usize>()
            + self
                .plates
                .iter()
                .map(|p| {
                    p.panels.capacity() * size_of::<(Part, Rect)>()
                        + p.outer.capacity() * size_of::<EdgeRef>()
                        + p.holes.capacity() * size_of::<[EdgeRef; 1]>()
                        + p.openings.capacity() * size_of::<Opening>()
                })
                .sum::<usize>()
            + self
                .landings
                .iter()
                .map(|r| r.shore.capacity() * size_of::<EdgeRef>())
                .sum::<usize>()
            + self
                .members
                .iter()
                .map(|m| match &m.footprint {
                    Footprint::Box(_) => 0,
                    Footprint::Prism(p) => p.capacity() * size_of::<[f32; 2]>(),
                })
                .sum::<usize>()
    }

    pub fn landings(&self) -> &[Landing] {
        &self.landings
    }

    /// N only. Merge touching seats before blending, otherwise a shared
    /// endpoint would influence the bank twice. ID by the first reach in
    /// increasing Z. The host chooses whether to include these in its build.
    pub fn flat_pads(&self, id: impl Fn(Reach) -> u32) -> Vec<Pad<'_>> {
        self.seats
            .iter()
            .map(|(reach, xz)| Pad {
                id: id(*reach),
                support: self.landings[0].keys.land,
                xz,
                world_y: self.water.deck_y(),
                blend_m: 12.,
            })
            .collect()
    }

    pub fn platforms(&self) -> impl Iterator<Item = (Platform, SupportId, u32)> + '_ {
        self.plates.iter().map(|p| (p.platform, p.support, p.patch))
    }

    /// All wood patches, both ends of each link, and the dry bank outlines.
    /// The host adds the actual forecourt and street before calling build.
    /// The short-lived slice-of-slices for holes never borrows itself.
    pub fn with_input<T>(&self, consume: impl FnOnce(StreetInput<'_>) -> T) -> T {
        let rings: Vec<Vec<&[EdgeRef]>> = self
            .plates
            .iter()
            .map(|p| p.holes.iter().map(|r| r.as_slice()).collect())
            .collect();
        let patches: Vec<_> = self
            .plates
            .iter()
            .zip(&rings)
            .map(|(p, holes)| Patch {
                id: p.patch,
                support: p.support,
                outer: &p.outer,
                holes,
                profile: Profile::Level {
                    world_y: self.water.deck_y(),
                },
                spacing_m: self.spacing_m,
            })
            .collect();
        let edges: Vec<_> = self
            .lines
            .iter()
            .map(|line| Boundary {
                id: line.id,
                kind: line.kind,
                xz: &line.points,
            })
            .collect();
        consume(StreetInput {
            patches: &patches,
            edges: &edges,
            links: &self.links,
            pads: &[],
        })
    }

    pub(super) fn plate(&self, platform: Platform) -> &Plate {
        self.plates
            .iter()
            .find(|p| p.platform == platform)
            .expect("planned platform")
    }
}

struct Builder<'a> {
    input: &'a QuayInput<'a>,
    plan: QuayPlan,
    patch_ids: BTreeSet<u32>,
    edge_ids: BTreeSet<u32>,
    link_ids: BTreeSet<LinkId>,
    openings: BTreeMap<Platform, Vec<Opening>>,
}

impl Builder<'_> {
    fn line(
        &mut self,
        id: u32,
        support: SupportId,
        kind: EdgeKind,
        points: Vec<Xz>,
        owner: Option<Owner>,
    ) -> Result<EdgeRef, QuayFault> {
        if !self.edge_ids.insert(id) {
            return Err(QuayFault::DuplicateBoundary(id));
        }
        self.plan.lines.push(Line {
            id,
            support,
            kind,
            points,
            owner,
        });
        Ok(EdgeRef::forward(id))
    }

    fn edge(
        &mut self,
        name: Border,
        support: SupportId,
        points: Vec<Xz>,
    ) -> Result<EdgeRef, QuayFault> {
        let id = (self.input.edge_id)(name).ok_or(QuayFault::MissingBorder(name))?;
        let (kind, owner) = match name {
            Border::Neck(_) | Border::Elbow(_) => (EdgeKind::Seam, None),
            Border::Rim(p, _) => (EdgeKind::Water, Some(Owner::Timber(p))),
            Border::Berth(n) => (EdgeKind::Wall, Some(Owner::Timber(Platform::Deck(n)))),
            Border::Bank(r, i) => (EdgeKind::Water, Some(Owner::Fixed(Part::Bank(r, i)))),
            Border::Shed(n, _) => (EdgeKind::Wall, Some(Owner::Fixed(Part::Shed(n)))),
        };
        self.line(id, support, kind, points, owner)
    }

    fn plate(
        &mut self,
        platform: Platform,
        support: SupportId,
        bounds: Rect,
        outer: Vec<EdgeRef>,
    ) -> Result<(), QuayFault> {
        let patch = (self.input.patch_id)(platform).ok_or(QuayFault::MissingPatch(platform))?;
        if !self.patch_ids.insert(patch) {
            return Err(QuayFault::DuplicatePatch(patch));
        }
        let openings = self.openings.remove(&platform).unwrap_or_default();
        let mut holes = Vec::new();
        for (i, h) in openings.iter().enumerate() {
            if !h.bounds.valid()
                || !h.bounds.inside(bounds)
                || openings[..i].iter().any(|other| {
                    (0..2).all(|k| {
                        h.bounds.min[k] <= other.bounds.max[k]
                            && other.bounds.min[k] <= h.bounds.max[k]
                    })
                })
            {
                return Err(QuayFault::InvalidOpening(h.boundary));
            }
            let [a, b, c, d] = h.bounds.corners();
            let edge = self.line(
                h.boundary,
                support,
                EdgeKind::Hole,
                vec![a, d, c, b, a],
                Some(Owner::Timber(platform)),
            )?;
            holes.push([edge]);
        }
        let panels = panels(platform, bounds, &openings);
        // Every fascia interval stays on a single physical box, even when
        // an opening elsewhere on the plate introduced another X column.
        if !holes.is_empty() {
            for line in &mut self.plan.lines {
                if matches!(line.owner, Some(Owner::Timber(p)) if p==platform) {
                    subdivide(&mut line.points, &panels);
                }
            }
        }
        self.plan.plates.push(Plate {
            platform,
            patch,
            support,
            bounds,
            panels,
            outer,
            holes,
            openings,
        });
        Ok(())
    }

    fn deck(&mut self, n: u8, wood: SupportId, joint: EdgeRef) -> Result<(), QuayFault> {
        let p = Platform::Deck(n);
        let z = deck_z(n);
        let bounds = Rect {
            min: [DECK_X - 8., z - 13.5],
            // As far as the shed. The old boxes stop 2 m short of it, which
            // was harmless only as long as there was a floor under the river.
            max: [SHED_X - 12., z + 13.5],
        };
        let [a, b, c, d] = bounds.corners();
        let [l, r] = [DECK_X - HALF, DECK_X + HALF];
        let (neck, before, after) = if n % 2 == 1 && n != 11 {
            (joint, vec![[r, a[1]], b], vec![c, d, a, [l, a[1]]])
        } else {
            (
                EdgeRef::reversed(joint.id),
                vec![[l, c[1]], d, a, b],
                vec![c, [r, c[1]]],
            )
        };
        let ring = vec![
            neck,
            self.edge(Border::Rim(p, 0), wood, before)?,
            self.edge(Border::Berth(n), wood, vec![b, c])?,
            self.edge(Border::Rim(p, 1), wood, after)?,
        ];
        self.plate(p, wood, bounds, ring)
    }

    fn timber(&mut self, keys: LandingKeys) -> Result<(), QuayFault> {
        let LandingKeys { reach, wood, .. } = keys;
        let z = reach.landing_z();
        let [a, b] = [z - HALF, z + HALF];
        let [l, r] = [DECK_X - HALF, DECK_X + HALF];
        let low = z - 5.5;
        let high = if reach == Reach::Eleven { b } else { z + 5.5 };
        let lower = *reach.decks().last().unwrap();
        let neck = self.edge(Border::Neck(lower), wood, vec![[l, low], [r, low]])?;
        self.deck(lower, wood, neck)?;
        let p = Platform::Cross(reach);
        let side = self.edge(Border::Rim(p, 0), wood, vec![[r, low], [r, a]])?;
        let elbow = self.edge(Border::Elbow(reach), wood, vec![[r, a], [r, b]])?;
        let mut ring = vec![neck, side, elbow];
        if reach == Reach::Eleven {
            ring.push(self.edge(Border::Rim(p, 1), wood, vec![[r, b], [l, b], [l, low]])?);
        } else {
            let upper = reach.decks()[0];
            let top = self.edge(Border::Neck(upper), wood, vec![[l, high], [r, high]])?;
            self.deck(upper, wood, top)?;
            ring.push(self.edge(Border::Rim(p, 1), wood, vec![[r, b], [r, high]])?);
            ring.push(EdgeRef::reversed(top.id));
            ring.push(self.edge(Border::Rim(p, 2), wood, vec![[l, high], [l, low]])?);
        }
        self.plate(
            p,
            wood,
            Rect {
                min: [l, low],
                max: [r, high],
            },
            ring,
        )?;

        let p = Platform::Arm(reach);
        let first = self.edge(Border::Rim(p, 0), wood, vec![[r, a], [BANK_X, a]])?;
        let cut = self.line(
            keys.wood_edge,
            wood,
            EdgeKind::Ramp,
            vec![[BANK_X, a], [BANK_X, b]],
            None,
        )?;
        let last = self.edge(Border::Rim(p, 1), wood, vec![[BANK_X, b], [r, b]])?;
        self.plate(
            p,
            wood,
            Rect {
                min: [r, a],
                max: [BANK_X, b],
            },
            vec![first, cut, last, EdgeRef::reversed(elbow.id)],
        )
    }

    fn landing(&mut self, keys: LandingKeys) -> Result<(), QuayFault> {
        let LandingKeys {
            reach, wood, land, ..
        } = keys;
        let z = reach.landing_z();
        let cut = [[BANK_X, z - HALF], [BANK_X, z + HALF]];
        // Meet neighbouring groups in the middle of unclaimed shoreline.
        // Leave the last 3.5 m of water intact between deck 10 and arm 11.
        let lo = match reach {
            Reach::Eleven => deck_z(11) - 19.,
            Reach::NineTen => -290.75,
            _ => z - 38.,
        };
        let hi = if reach == Reach::Eleven {
            -290.75
        } else {
            z + 38.
        };
        let ends = [[BANK_X, lo], [BANK_X, hi]];
        let mut spans = Vec::new();
        for &n in reach.decks() {
            let back = SHED_X + 12.;
            let s = deck_z(n) - 13.5;
            let t = deck_z(n) + 13.5;
            let corners = [[BANK_X, s], [back, s], [back, t], [BANK_X, t]];
            let mut faces = Vec::new();
            for (i, face) in (0..).zip(corners.windows(2)) {
                faces.push(self.edge(Border::Shed(n, i), land, face.to_vec())?);
            }
            spans.push((corners[0], corners[3], faces));
        }
        self.line(
            keys.land_edge,
            land,
            EdgeKind::Ramp,
            vec![cut[1], cut[0]],
            None,
        )?;
        let from = EdgeRef::forward(keys.wood_edge);
        let to = EdgeRef::reversed(keys.land_edge);
        spans.push((cut[0], cut[1], vec![to]));
        spans.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
        let mut here = ends[0];
        let mut shore = Vec::new();
        for (i, (a, b, edges)) in spans.into_iter().enumerate() {
            shore.push(self.edge(Border::Bank(reach, i as u8), land, vec![here, a])?);
            shore.extend(edges);
            here = b;
        }
        let last = reach.decks().len() as u8 + 1;
        shore.push(self.edge(Border::Bank(reach, last), land, vec![here, ends[1]])?);

        for link in [
            Link {
                id: keys.ashore,
                from: wood,
                to: land,
                from_edge: from,
                to_edge: to,
            },
            Link {
                id: keys.aboard,
                from: land,
                to: wood,
                from_edge: to,
                to_edge: from,
            },
        ] {
            if !self.link_ids.insert(link.id) {
                return Err(QuayFault::DuplicateLink(link.id));
            }
            self.plan.links.push(link);
        }
        if let Some((_, seat)) = self.plan.seats.last_mut().filter(|(_, r)| r[3] == ends[0]) {
            seat[2][1] = hi;
            seat[3] = ends[1];
        } else {
            let seat = Rect {
                min: ends[0],
                max: [BANK_X + 0.25, hi],
            }
            .corners();
            self.plan.seats.push((reach, seat));
        }
        self.plan.landings.push(Landing {
            keys,
            shore,
            ends,
            cut,
        });
        Ok(())
    }
}

// Rectangular subtraction is for the volume, never a second triangulation
// of the top. An opening in the wood also cuts the soffit and the collision
// boxes. Distinct slots remain stable when host input order changes.
fn panels(platform: Platform, bounds: Rect, holes: &[Opening]) -> Vec<(Part, Rect)> {
    let mut xs = vec![(bounds.min[0], None), (bounds.max[0], None)];
    for h in holes {
        xs.push((h.bounds.min[0], Some((h.boundary, false))));
        xs.push((h.bounds.max[0], Some((h.boundary, true))));
    }
    xs.sort_by(|a, b| a.0.total_cmp(&b.0));
    xs.dedup_by(|a, b| a.0 == b.0);
    let mut panels = Vec::new();
    for x in xs.windows(2) {
        let ((lo, start_x), (hi, _)) = (x[0], x[1]);
        let mut cuts: Vec<_> = holes
            .iter()
            .filter(|h| h.bounds.min[0] < hi && h.bounds.max[0] > lo)
            .collect();
        cuts.sort_by(|a, b| a.bounds.min[1].total_cmp(&b.bounds.min[1]));
        let make = |z, t, after_z| {
            (
                Part::Slab(platform, Panel { start_x, after_z }),
                Rect {
                    min: [lo, z],
                    max: [hi, t],
                },
            )
        };
        let mut z = bounds.min[1];
        let mut after = None;
        for h in cuts {
            panels.push(make(z, h.bounds.min[1], after));
            z = h.bounds.max[1];
            after = Some(h.boundary);
        }
        panels.push(make(z, bounds.max[1], after));
    }
    panels
}

fn subdivide(points: &mut Vec<Xz>, panels: &[(Part, Rect)]) {
    let mut out = Vec::new();
    for w in points.windows(2) {
        let [a, b] = [w[0], w[1]];
        let k = usize::from(a[0] == b[0]);
        let mut cuts = Vec::new();
        for &(_, r) in panels {
            for s in [r.min[k], r.max[k]] {
                if a[k].min(b[k]) < s && s < a[k].max(b[k]) {
                    cuts.push(s);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        if a[k] > b[k] {
            cuts.reverse();
        }
        out.push(a);
        for s in cuts {
            let mut p = a;
            p[k] = s;
            out.push(p);
        }
    }
    out.push(*points.last().unwrap());
    *points = out;
}

pub(crate) fn plan(input: &QuayInput<'_>) -> Result<QuayPlan, QuayFault> {
    let water = input.water;
    let top = water.deck_y() as f32;
    let low = (water.deck_y() - THICKNESS) as f32;
    if input.landings.is_empty()
        || !input.spacing_m.is_finite()
        || input.spacing_m <= 0.
        || !input.footing_y.is_finite()
        || input.footing_y >= low - structure::BEAM_DEPTH
        || !water.bounds.valid()
        || water.bounds.max[0] != BANK_X
        || !top.is_finite()
        || !(low < water.world_y as f32 && (water.world_y as f32) < top)
        || top + 0.01 <= top
    {
        return Err(QuayFault::InvalidInput);
    }

    let mut builder = Builder {
        input,
        plan: QuayPlan {
            water,
            footing_y: input.footing_y,
            spacing_m: input.spacing_m,
            lines: Vec::new(),
            plates: Vec::new(),
            landings: Vec::new(),
            links: Vec::new(),
            solids: BTreeMap::new(),
            members: Vec::new(),
            seats: Vec::new(),
        },
        patch_ids: BTreeSet::new(),
        edge_ids: BTreeSet::new(),
        link_ids: BTreeSet::new(),
        openings: BTreeMap::new(),
    };
    for mut h in input.openings.iter().copied() {
        h.bounds = h.bounds.rounded();
        builder.openings.entry(h.platform).or_default().push(h);
    }
    for v in builder.openings.values_mut() {
        v.sort_by_key(|h| h.boundary);
    }
    let mut ordered = BTreeMap::new();
    let mut wood = BTreeSet::new();
    for &keys in input.landings {
        if ordered.insert(keys.reach, keys).is_some()
            || !wood.insert(keys.wood)
            || keys.land != input.landings[0].land
            || keys.wood == keys.land
        {
            return Err(QuayFault::InvalidLanding(keys.reach));
        }
    }
    for keys in ordered.into_values().rev() {
        builder.timber(keys)?;
        builder.landing(keys)?;
        let landing = builder.plan.landings.last().unwrap();
        if !landing.ends.into_iter().all(|p| water.bounds.covers(p))
            || water.bounds.min[0] > DECK_X - 8.
        {
            return Err(QuayFault::InvalidLanding(keys.reach));
        }
    }
    if let Some(h) = builder.openings.values().flatten().next() {
        return Err(QuayFault::InvalidOpening(h.boundary));
    }
    let mut plan = builder.plan;
    plan.plates.sort_by_key(|p| p.patch);
    plan.lines.sort_by_key(|e| e.id);
    plan.links.sort_by_key(|l| l.id);
    plan.members = structure::members(&plan)?;
    let mut taken = BTreeSet::new();
    for m in &plan.members {
        let id = (input.solid_id)(m.part).ok_or(QuayFault::MissingSolid(m.part))?;
        if !taken.insert(id) || plan.solids.insert(m.part, id).is_some() {
            return Err(QuayFault::DuplicateSolid(id));
        }
    }
    Ok(plan)
}

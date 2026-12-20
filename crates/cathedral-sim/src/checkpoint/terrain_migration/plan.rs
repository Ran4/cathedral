//! Pass one resolves every occurrence in the original coordinate system.
//! Only a complete plan can run the second, key-checked application pass.

mod height;

use super::fields::{self, PrivateFields, Visit};
use super::*;
use crate::{Vec3, rooms::DoorState};

pub(super) fn convert<S: Copy + Eq, L: Copy + Eq>(
    world: &mut World,
    round: &mut Round,
    pose: HostPose,
    ctx: &MigrationContext<'_, S, L>,
    mode: Mode,
    model: Model,
) -> Result<(Bindings<S, L>, Report), MigrationError> {
    if !pose.pitch.is_finite() {
        return Err(MigrationError::InvalidState("invalid camera pitch".into()));
    }
    let saved = match (mode, ctx.origin) {
        (Mode::VerifyOnly, Origin::Marked(saved)) => Some(saved),
        (Mode::UpgradeV8, Origin::Frozen(_)) => None,
        _ => return Err(MigrationError::UnknownOrigin),
    };
    let side = if saved.is_some() {
        Side::Target
    } else {
        Side::Frozen
    };
    let scene = ctx.scene;
    scene.audit(side, world, round, saved)?;
    let carts = round.road_carts(world);
    check_carts(scene, &carts, world, round, mode, saved)?;
    let doors = world.door_states.clone();
    let mut plan = Plan::new(scene, model, pose, &doors, saved);
    fields::visit(world, round, ctx.player, ctx.access.fields, &mut plan)?;
    if let Some(saved) = saved {
        if saved != &plan.bindings {
            return Err(MigrationError::IncompleteFields);
        }
    } else {
        plan.patch
            .apply(world, round, ctx.player, ctx.access.fields)?;
        scene.audit(Side::Target, world, round, Some(&plan.bindings))?;
        if round.road_carts(world) != carts {
            return Err(MigrationError::InvalidState(
                "cart membership or load changed".into(),
            ));
        }
        check_carts(scene, &carts, world, round, mode, Some(&plan.bindings))?;
    }
    if scene.model() != model || doors != world.door_states {
        return Err(MigrationError::WrongModel);
    }
    Ok((plan.bindings, plan.report))
}

fn check_carts<S, L>(
    scene: &dyn Scene<S, L>,
    carts: &[crate::RoadCart],
    world: &World,
    round: &Round,
    mode: Mode,
    bindings: Option<&Bindings<S, L>>,
) -> Result<(), MigrationError> {
    for team in carts {
        let (side, leader) = if let Some(bindings) = bindings {
            let key = Field::new(Role::Body, &team.leader_id, 0);
            let track = bindings
                .tracks
                .get(&key)
                .ok_or(MigrationError::IncompleteFields)?;
            (Side::Target, Some(track))
        } else {
            (Side::Frozen, None)
        };
        scene
            .cart(Cart {
                side,
                mode,
                team,
                world,
                round,
                leader,
            })
            .map_err(|fault| MigrationError::At {
                side,
                field: Field::new(Role::Cart, &team.party_id, 0),
                waypoint: None,
                fault,
            })?;
    }
    Ok(())
}

pub(super) struct Plan<'a, S, L> {
    scene: &'a dyn Scene<S, L>,
    pose: HostPose,
    side: Side,
    doors: &'a BTreeMap<String, DoorState>,
    saved: Option<&'a Bindings<S, L>>,
    pub(super) bindings: Bindings<S, L>,
    pub(super) patch: Patch,
    report: Report,
}

impl<'a, S, L> Plan<'a, S, L> {
    pub(super) fn new(
        scene: &'a dyn Scene<S, L>,
        model: Model,
        pose: HostPose,
        doors: &'a BTreeMap<String, DoorState>,
        saved: Option<&'a Bindings<S, L>>,
    ) -> Self {
        let (mode, side) = if saved.is_some() {
            (Mode::VerifyOnly, Side::Target)
        } else {
            (Mode::UpgradeV8, Side::Frozen)
        };
        Self {
            scene,
            pose,
            side,
            doors,
            saved,
            bindings: Bindings {
                model,
                tracks: BTreeMap::new(),
                indices: BTreeMap::new(),
            },
            patch: Patch::default(),
            report: Report {
                mode,
                points: 0,
                legs: 0,
                dormant: 0,
                changed_heights: 0,
                changed_indices: 0,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Pose<S> {
    at: Vec3,
    binding: Binding<S>,
}

impl<S> Pose<S> {
    fn supported(self) -> Result<Supported<S>, Fault> {
        match self.binding {
            Binding::On(surface) => Ok(Supported {
                at: self.at,
                surface,
            }),
            _ => Err(Fault::MissingSupport),
        }
    }
}

#[derive(Clone, Copy)]
struct Pair<S> {
    source: Pose<S>,
    target: Pose<S>,
}

impl Point<'_> {
    fn error(self, side: Side, fault: Fault) -> MigrationError {
        MigrationError::At {
            side,
            field: self.field.clone(),
            waypoint: self.waypoint,
            fault,
        }
    }
}

impl<S: Copy + Eq, L: Copy + Eq> Plan<'_, S, L> {
    fn locate(
        &self,
        point: Point<'_>,
        hint: Option<Binding<S>>,
    ) -> Result<Pair<S>, MigrationError> {
        let role = point.field.role;
        let at = point.at;
        let source_error = |fault| point.error(self.side, fault);
        if !at.is_finite()
            || (role == Role::Player && !at.to_array().iter().all(|n| (*n as f32).is_finite()))
        {
            return Err(source_error(Fault::InvalidSample));
        }
        let fixed = match role {
            Role::Dormant | Role::RoadOrigin => Some(Binding::Dormant),
            Role::Player if self.pose.flying => Some(Binding::Flying),
            _ => None,
        };
        let (binding, sample) = if let Some(binding) = fixed {
            (binding, None)
        } else {
            let lookup = hint.map_or(Lookup::Frozen, Lookup::Stored);
            let sample = self.scene.sample(point, lookup).map_err(source_error)?;
            let binding = height::validate(role, at.y, sample).map_err(source_error)?;
            (binding, Some(sample))
        };
        if hint.is_some_and(|stored| stored != binding) {
            return Err(source_error(Fault::StaleBinding));
        }
        let source = Pose { at, binding };
        if binding == Binding::Dormant {
            return Ok(Pair {
                source,
                target: source,
            });
        }
        self.scene
            .check(self.side, point, binding)
            .map_err(source_error)?;
        if self.side == Side::Target {
            return Ok(Pair {
                source,
                target: source,
            });
        }

        let target_error = |fault| point.error(Side::Target, fault);
        let target = if let Some(old) = sample {
            let new = self
                .scene
                .sample(point, Lookup::Map(binding))
                .map_err(target_error)?;
            let mut at = at;
            at.y = height::project(at.y, old.height, new.height).map_err(target_error)?;
            let binding = height::validate(role, at.y, new).map_err(target_error)?;
            Pose { at, binding }
        } else {
            // Free flight keeps the full world pose. Never try to land it.
            source
        };
        self.scene
            .check(
                Side::Target,
                Point {
                    at: target.at,
                    ..point
                },
                target.binding,
            )
            .map_err(target_error)?;
        Ok(Pair { source, target })
    }

    fn passage(&self, leg: Leg<'_, S, L>) -> Result<Via<L>, Fault> {
        let same = leg.from.surface == leg.to.surface;
        match self.scene.passage(leg)? {
            Passage::Street if same => Ok(Via::Street),
            Passage::Local if same => Ok(Via::Local),
            Passage::Link { id, from, to }
                if from == leg.from.surface.id && to == leg.to.surface.id =>
            {
                Ok(Via::Link(id))
            }
            _ => Err(Fault::WrongDirection),
        }
    }

    fn step(
        &self,
        end: Point<'_>,
        from: Pair<S>,
        to: Pair<S>,
        exact_local: bool,
        stored: Option<Step<S, L>>,
    ) -> Result<Step<S, L>, MigrationError> {
        let probe = |side, a: Pose<S>, b: Pose<S>, prior| {
            let error = |fault| end.error(side, fault);
            let leg = Leg {
                side,
                end: Point { at: b.at, ..end },
                from: a.supported().map_err(error)?,
                to: b.supported().map_err(error)?,
                exact_local,
                prior,
            };
            let via = self.passage(leg).map_err(error)?;
            Ok(Step {
                to: leg.to.surface,
                via,
            })
        };
        let prior = stored.map_or(Lookup::Frozen, |step| Lookup::Stored(step.via));
        let original = probe(self.side, from.source, to.source, prior)?;
        if let Some(stored) = stored {
            if stored != original {
                return Err(end.error(self.side, Fault::StaleBinding));
            }
            Ok(original)
        } else {
            probe(
                Side::Target,
                from.target,
                to.target,
                Lookup::Map(original.via),
            )
        }
    }
}

impl<S: Copy + Eq, L: Copy + Eq> Visit for Plan<'_, S, L> {
    fn track(
        &mut self,
        field: Field,
        body: &mut Vec3,
        path: &mut [Vec3],
        exact_local: bool,
    ) -> Result<(), MigrationError> {
        if matches!(field.role, Role::Index(_)) || self.bindings.tracks.contains_key(&field) {
            return Err(MigrationError::IncompleteFields);
        }
        let start = Point {
            field: &field,
            waypoint: None,
            at: *body,
            doors: self.doors,
        };
        let saved = if let Some(bindings) = self.saved {
            Some(
                bindings
                    .tracks
                    .get(&field)
                    .filter(|track| track.steps.len() == path.len())
                    .ok_or_else(|| start.error(self.side, Fault::StaleBinding))?,
            )
        } else {
            None
        };
        let mut last = self.locate(start, saved.map(|s| s.start))?;
        let mut track = Track {
            start: last.target.binding,
            steps: Vec::with_capacity(path.len()),
        };
        let mut edits = Vec::new();
        if saved.is_none() {
            edits.reserve_exact(path.len() + 1);
            edits.push(Edit::new(last));
        }
        for (i, &at) in path.iter().enumerate() {
            let end = Point {
                at,
                waypoint: Some(i),
                ..start
            };
            let previous = saved.map(|s| s.steps[i]);
            let next = self.locate(end, previous.map(|s| Binding::On(s.to)))?;
            track
                .steps
                .push(self.step(end, last, next, exact_local, previous)?);
            if saved.is_none() {
                edits.push(Edit::new(next));
            }
            last = next;
        }
        if field.role == Role::Dormant {
            self.report.dormant += 1;
        }
        self.report.legs += path.len();
        self.report.points += path.len() + 1;
        if saved.is_none() {
            self.report.changed_heights += edits
                .iter()
                .filter(|e| e.before.y.to_bits() != e.y.to_bits())
                .count();
            self.patch.tracks.insert(field.clone(), edits);
        }
        self.bindings.tracks.insert(field, track);
        Ok(())
    }
}

impl<S: Copy + Eq, L: Copy + Eq> Fields for Plan<'_, S, L> {
    fn applying(&self) -> bool {
        false
    }

    fn point(&mut self, field: Field, at: &mut Vec3) -> Result<(), MigrationError> {
        self.track(field, at, &mut [], false)
    }

    fn index(&mut self, field: Field, slot: &mut usize) -> Result<(), MigrationError> {
        let slot = *slot;
        if !matches!(field.role, Role::Index(_)) || self.bindings.indices.contains_key(&field) {
            return Err(MigrationError::IncompleteFields);
        }
        let error = |fault| MigrationError::At {
            side: self.side,
            field: field.clone(),
            waypoint: None,
            fault,
        };
        let pair = self.scene.index(self.side, &field, slot).map_err(error)?;
        if pair.source.slot != slot
            || pair.source.stable_id.is_empty()
            || pair.source.stable_id != pair.target.stable_id
        {
            return Err(error(Fault::MissingIndex));
        }
        if let Some(saved) = self.saved {
            if pair.source != pair.target || saved.indices.get(&field) != Some(&pair.source) {
                return Err(error(Fault::StaleBinding));
            }
        } else {
            if slot != pair.target.slot {
                self.report.changed_indices += 1;
            }
            self.patch
                .indices
                .insert(field.clone(), (slot, pair.target.slot));
        }
        self.bindings.indices.insert(field, pair.target);
        Ok(())
    }
}

struct Edit {
    before: Vec3,
    y: f64,
}

impl Edit {
    fn new<S>(pair: Pair<S>) -> Self {
        Self {
            before: pair.source.at,
            y: pair.target.at.y,
        }
    }
}

#[derive(Default)]
pub(super) struct Patch {
    tracks: BTreeMap<Field, Vec<Edit>>,
    indices: BTreeMap<Field, (usize, usize)>,
}

impl Patch {
    fn apply(
        mut self,
        world: &mut World,
        round: &mut Round,
        player: &ActorId,
        private: PrivateFields,
    ) -> Result<(), MigrationError> {
        fields::visit(world, round, player, private, &mut self)?;
        if !self.tracks.is_empty() || !self.indices.is_empty() {
            return Err(MigrationError::IncompleteFields);
        }
        Ok(())
    }
}

impl Visit for Patch {
    fn track(
        &mut self,
        field: Field,
        body: &mut Vec3,
        path: &mut [Vec3],
        _: bool,
    ) -> Result<(), MigrationError> {
        let edits = self
            .tracks
            .remove(&field)
            .ok_or(MigrationError::IncompleteFields)?;
        if edits.len() != path.len() + 1 {
            return Err(MigrationError::IncompleteFields);
        }
        for (point, edit) in std::iter::once(body).chain(path.iter_mut()).zip(edits) {
            if point.to_array().map(f64::to_bits) != edit.before.to_array().map(f64::to_bits) {
                return Err(MigrationError::IncompleteFields);
            }
            point.y = edit.y;
        }
        Ok(())
    }
}

impl Fields for Patch {
    fn applying(&self) -> bool {
        true
    }

    fn point(&mut self, field: Field, at: &mut Vec3) -> Result<(), MigrationError> {
        self.track(field, at, &mut [], false)
    }

    fn index(&mut self, field: Field, slot: &mut usize) -> Result<(), MigrationError> {
        let (before, after) = self
            .indices
            .remove(&field)
            .ok_or(MigrationError::IncompleteFields)?;
        if *slot != before {
            return Err(MigrationError::IncompleteFields);
        }
        *slot = after;
        Ok(())
    }
}

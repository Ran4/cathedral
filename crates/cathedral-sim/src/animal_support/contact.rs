//! Ground and named contacts in a single displayed pose. The rig owns
//! its phase and retained locks. Heights in a rig are local before scale.
//! The simulation's walk offset, when needed, is in world metres.

use super::geometry::{Axes, normal, sub, valid};
use super::{
    Fault, Hit, Mark, Problem, SampleKey, Stats, Surface, Transition, WorldPoint, Xyz, Xz, point,
};

mod feet;
pub use feet::*;

/// A solved fixture outlet. Two outlets on one prop can have completely
/// different roles, e.g. a perch on a tower and the voice at the nests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnchorKey {
    pub owner: u32,
    pub part: u32,
    pub outlet: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Step,
    Sill,
    Lid,
    Crate,
    Platform,
    Ridge,
    Roof,
    Rail,
    Sound,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub key: AnchorKey,
    pub kind: Kind,
    pub at: WorldPoint,
    pub normal: Xyz,
}

impl Anchor {
    pub fn sound(self, expected: AnchorKey) -> Result<WorldPoint, Problem> {
        if self.key != expected || self.kind != Kind::Sound {
            return Err(Problem::WrongAnchor);
        }
        if !self.at.valid() {
            return Err(Problem::InvalidValue);
        }
        Ok(self.at)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Site<S> {
    Ground(Mark<S>),
    Fixed(Anchor),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source<S> {
    Surface { support: S, triangle: u32 },
    Fixed { key: AnchorKey, kind: Kind },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearing<S> {
    pub source: Source<S>,
    pub at: WorldPoint,
    pub normal: Xyz,
}

impl<S> From<Hit<S>> for Bearing<S> {
    fn from(hit: Hit<S>) -> Self {
        Self {
            source: Source::Surface {
                support: hit.support,
                triangle: hit.triangle,
            },
            at: hit.at,
            normal: hit.normal,
        }
    }
}

impl<S: Copy + Eq> Site<S> {
    pub(super) fn anchor_key(self) -> Option<AnchorKey> {
        match self {
            Self::Ground(_) => None,
            Self::Fixed(a) => Some(a.key),
        }
    }

    pub fn xz(self) -> Xz {
        match self {
            Self::Ground(mark) => mark.xz,
            Self::Fixed(anchor) => anchor.at.xz,
        }
    }

    pub fn resolve(self, surface: &impl Surface<S>) -> Result<Bearing<S>, Problem> {
        self.read(surface, &mut Stats::default())
    }

    pub(super) fn read(
        self,
        surface: &impl Surface<S>,
        stats: &mut Stats,
    ) -> Result<Bearing<S>, Problem> {
        match self {
            Self::Ground(m) => point(surface, m.support, m.xz, stats).map(Bearing::from),
            Self::Fixed(anchor) => {
                if anchor.kind == Kind::Sound {
                    return Err(Problem::WrongAnchor);
                }
                if !anchor.at.valid() {
                    return Err(Problem::InvalidValue);
                }
                normal(anchor.normal)?;
                Ok(Bearing {
                    source: Source::Fixed {
                        key: anchor.key,
                        kind: anchor.kind,
                    },
                    at: anchor.at,
                    normal: anchor.normal,
                })
            }
        }
    }
}

/// No world height or building lift enters the original address selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Address {
    pub owner: u32,
    pub edge: usize,
    /// Ordinal after filtering on this wall.
    pub index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub owner: u32,
    pub edge: usize,
    pub id: u32,
    pub local_min_y: f32,
    pub window: bool,
    pub shutters: bool,
}

/// Keep facade order. The returned id identifies the actual board to fit.
pub fn sill(openings: &[Opening], address: Address) -> Result<u32, Problem> {
    let mut remaining = address.index;
    for o in openings {
        if (o.owner, o.edge) != (address.owner, address.edge) {
            continue;
        }
        if !o.local_min_y.is_finite() {
            return Err(Problem::InvalidValue);
        }
        if o.local_min_y < 2. && o.window && !o.shutters {
            if remaining == 0 {
                return Ok(o.id);
            }
            remaining -= 1;
        }
    }
    Err(Problem::MissingOpening)
}

#[derive(Clone, Copy, Debug)]
pub struct PoseInput<'a, S> {
    pub key: SampleKey,
    pub root: Site<S>,
    pub forward: Xz,
    pub scale: f64,
    pub feet: &'a [Foot<S>],
}

#[derive(Clone, Copy, Debug)]
pub struct Pose<S> {
    pub root: Bearing<S>,
    pub stats: Stats,
    /// Contact with the least remaining reach in this pose.
    pub shortest: Option<ReachCheck>,
    axes: Axes,
    scale: f64,
}

impl<S> Pose<S> {
    /// A rig point, including a snout or a head. No independent sampling
    /// at the translated XZ and no second material or fixture offset.
    pub fn world(&self, local: Xyz) -> Result<WorldPoint, Problem> {
        let p = self.axes.place(self.root.at, local, self.scale);
        if !p.valid() {
            return Err(Problem::InvalidValue);
        }
        Ok(p)
    }

    pub fn local(&self, at: WorldPoint) -> Result<Xyz, Problem> {
        let p = self.axes.local(self.root.at, at, self.scale);
        if !valid(p) {
            return Err(Problem::InvalidValue);
        }
        Ok(p)
    }

    /// The dog simulation uses a world offset independent of build scale.
    pub fn dog_position(&self) -> WorldPoint {
        WorldPoint::new(self.root.at.xz, self.root.at.world_y + crate::nav::WALK_Y)
    }
}

/// Resolve the root once and each new contact at most once. Held contacts
/// retain their world targets. On failure discard every output for this
/// pose. A negative reach margin is returned intact for the rig to resolve
/// before accepting a stance, never disguised by clamping a joint.
pub fn place<S: Copy + Eq>(
    input: &PoseInput<'_, S>,
    surface: &impl Surface<S>,
    out: &mut [Option<PlacedFoot<S>>],
) -> Result<Pose<S>, Fault> {
    out.fill(None);
    let error = |why| Fault {
        anchor: input.root.anchor_key(),
        ..Fault::new(input.key, input.root.xz(), why)
    };
    if out.len() < input.feet.len() || !valid([input.scale]) || input.scale <= 0. {
        return Err(error(Problem::InvalidValue));
    }
    let mut stats = Stats::default();
    let root = input.root.read(surface, &mut stats).map_err(error)?;
    let mut pose = Pose {
        root,
        stats,
        shortest: None,
        axes: Axes::new(input.forward).map_err(error)?,
        scale: input.scale,
    };
    for (i, &foot) in input.feet.iter().enumerate() {
        let placed = if input.feet[..i].iter().any(|f| f.id == foot.id) {
            Err(error(Problem::InvalidContact))
        } else {
            pose.fit(input.key, foot, surface)
        };
        match placed {
            Ok(p) => {
                if let Some(reach) = p.reach
                    && pose
                        .shortest
                        .is_none_or(|old| reach.margin_m < old.margin_m)
                {
                    pose.shortest = Some(reach);
                }
                out[i] = Some(p);
            }
            Err(f) => {
                out.fill(None);
                return Err(Fault {
                    contact: Some(foot.id),
                    anchor: match foot.on {
                        Footing::Fixed(a) => Some(a.key),
                        _ => input.root.anchor_key(),
                    },
                    ..f
                });
            }
        }
    }
    Ok(pose)
}

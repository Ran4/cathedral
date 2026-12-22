//! Only the final strides belong to the host. The pavement part follows
//! checked navigation. Only the short, aligned walk through the cut leaves it.

use super::{Contact, Threshold};
use crate::{city::CutMarginProfile, ground::Ground};
use bevy::prelude::*;
use cathedral_sim::{
    NavData, Vec3 as Point, WALK_Y, nav::LocalPathBudget, round::home_doors::HomeRest,
};
use std::collections::VecDeque;

const PACE: f32 = 1.65;
const STEP_IN: f32 = 1.13;
const CLEAR: f32 = 0.88;
// The sim's gait advances by 0.67 cycles per adult metre. Stature scales
// the result exactly once, in animate_body_pose.
const CADENCE: f32 = 0.67;

#[derive(Clone, Copy, Default)]
pub(super) struct Stride {
    pub phase: f32,
    pub speed: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stage {
    Approach,
    Enter,
    Inside,
    Exit,
    Rejoin,
    Done,
}

pub(super) struct Passage {
    pub door: Threshold,
    pub stage: Stage,
    pub stride: Stride,
    pub position: Vec2,
    pub facing: Quat,
    pub hidden: bool,
    patch: Option<usize>,
    // At most the frontage connector, never the character's city route.
    path: VecDeque<Vec2>,
}

fn flat(xz: Vec2) -> Point {
    Point::new(xz.x as f64, WALK_Y, xz.y as f64)
}

fn xz(point: Point) -> Vec2 {
    Vec2::new(point.x as f32, point.z as f32)
}

/// Includes both endpoints. A resident may rest well around the corner
/// from the door. The bake proves spot -> anchor -> home in at most 30 m.
pub(super) fn connector(
    nav: &NavData,
    at: Point,
    node: usize,
    patch: Option<usize>,
) -> Option<VecDeque<Vec2>> {
    let end = nav.node_point(node);
    if at.distance(end) > 30.15 {
        return None;
    }
    let frontage = if let Some(patch) = patch {
        let p = nav.resident_places().patches.get(patch)?;
        if nav.door(p.home_building.as_deref()?)?.node != node {
            return None;
        }
        Some(p)
    } else {
        None
    };
    if nav.segment_walkable_exact(at, end) {
        return Some(VecDeque::from([xz(at), xz(end)]));
    }
    if let Some(p) = frontage {
        let anchor = p.spots.first()?.position();
        let mut path = VecDeque::from([xz(at)]);
        if !nav.segment_walkable_exact(at, anchor) {
            let spot = p.spots.iter().find(|s| s.contains(at))?.position();
            if !nav.segment_walkable_exact(at, spot) {
                return None;
            }
            path.push_back(xz(spot));
        }
        path.extend(
            p.home_path
                .iter()
                .map(|&[x, z]| Vec2::new(x as f32, z as f32)),
        );
        return Some(path);
    }
    let route = nav.local_route(at, end, LocalPathBudget::VISIT)?;
    Some(route.points.into_iter().map(xz).collect())
}

impl Passage {
    pub fn arrive(
        door: Threshold,
        rest: HomeRest,
        nav: &NavData,
        position: Point,
        root: &Transform,
        settled: bool,
    ) -> Option<Self> {
        let patch = match rest {
            HomeRest::Frontage { patch } => Some(patch),
            HomeRest::AtDoor => None,
            HomeRest::Continuing => return None,
        };
        let mut passage = Self {
            door,
            stage: Stage::Approach,
            stride: Stride::default(),
            position: xz(position),
            facing: root.rotation,
            hidden: false,
            path: connector(nav, position, door.node, patch)?,
            patch,
        };
        if settled {
            passage.sleep();
        } else {
            // The puppet can trail the last hot sample by one walk tick.
            if root.translation.xz().distance(passage.position) < 0.22 {
                passage.position = root.translation.xz();
            }
        }
        Some(passage)
    }

    fn sleep(&mut self) {
        self.stage = Stage::Inside;
        self.hidden = true;
        self.stride = Stride::default();
        self.path.clear();
        self.position = self.inside();
    }

    fn inside(&self) -> Vec2 {
        self.middle() - self.door.out.xz() * STEP_IN
    }

    fn middle(&self) -> Vec2 {
        // A little space on the hinge side for the ring and the inside arm.
        self.door.sill.xz() + Vec3::Y.cross(self.door.out).xz() * 0.055
    }

    fn turn(&mut self, heading: Vec2, dt: f32) {
        let yaw = (-heading.x).atan2(-heading.y);
        self.facing = self
            .facing
            .slerp(Quat::from_rotation_y(yaw), (dt * 10.).min(1.));
    }

    /// The live world has other business for this person. Reverse an
    /// unfinished entrance without sending a body through a shut leaf.
    pub fn leave(&mut self, nav: &NavData, live: Point) {
        match self.stage {
            Stage::Enter if self.position.distance(xz(nav.node_point(self.door.node))) < 0.01 => {
                self.rejoin(nav, live);
            }
            Stage::Inside | Stage::Enter => {
                let crossing = self.stage == Stage::Enter && !self.hidden;
                self.stage = Stage::Exit;
                self.path.clear();
                if (self.position - self.middle()).dot(self.door.out.xz()) < 0.0 {
                    self.path.push_back(self.middle());
                }
                self.path.push_back(xz(nav.node_point(self.door.node)));
                if !crossing {
                    self.turn(self.door.out.xz(), 1.);
                }
            }
            Stage::Approach => self.rejoin(nav, live),
            Stage::Exit | Stage::Rejoin | Stage::Done => {}
        }
    }

    fn rejoin(&mut self, nav: &NavData, live: Point) {
        self.stage = Stage::Rejoin;
        self.hidden = false;
        self.path.clear();
        let start = flat(self.position);
        if start.distance(live) > 30.15 {
            self.stage = Stage::Done; // A teleport or a world replacement.
        } else if nav.segment_walkable_exact(start, live) {
            self.path.push_back(xz(live));
        } else if let Some(path) = self
            .patch
            .filter(|_| start.distance(nav.node_point(self.door.node)) < 0.1)
            .and_then(|patch| connector(nav, live, self.door.node, Some(patch)))
        {
            self.path = path;
            self.path.make_contiguous().reverse();
        } else if let Some(route) = nav.local_route(start, live, LocalPathBudget::VISIT) {
            self.path.extend(route.points.into_iter().map(xz));
        } else {
            self.stage = Stage::Done;
        }
    }

    pub fn needs_leaf(&self) -> bool {
        matches!(self.stage, Stage::Enter | Stage::Exit)
            || (self.stage == Stage::Approach
                && self
                    .path
                    .back()
                    .is_some_and(|p| p.distance(self.position) < 1.25))
    }

    pub fn advance(&mut self, nav: &NavData, live: Point, swing: f32, dt: f32) {
        self.stride.speed = 0.;
        let pace = match self.stage {
            Stage::Inside | Stage::Done => return,
            Stage::Approach => PACE,
            Stage::Enter | Stage::Exit => {
                if swing < CLEAR {
                    if self.stage == Stage::Enter {
                        self.turn(-self.door.out.xz(), dt);
                    }
                    return;
                }
                self.hidden = false;
                PACE
            }
            Stage::Rejoin => {
                // Pick up the *moving* route, including the turns made as
                // the door opened. Never blend across a building corner.
                if self
                    .path
                    .back()
                    .is_none_or(|end| end.distance(xz(live)) > 0.18)
                {
                    self.rejoin(nav, live);
                }
                if self.stage == Stage::Done {
                    return;
                }
                if self.patch.is_some() { PACE } else { 2.85 }
            }
        };

        let mut remaining = pace * dt;
        let mut heading = None;
        while let Some(&next) = self.path.front() {
            let delta = next - self.position;
            let distance = delta.length();
            if distance > 0.001 {
                heading = Some(delta);
                if distance > remaining {
                    self.position += delta * (remaining / distance);
                    remaining = 0.;
                    break;
                }
                remaining -= distance;
            }
            self.position = next;
            self.path.pop_front();
        }
        if let Some(dir) = heading {
            self.turn(dir, dt);
        }
        let moved = pace * dt - remaining;
        self.stride.phase += moved * CADENCE;
        if moved > 0.001 {
            self.stride.speed = pace;
        }
        if self.path.is_empty() {
            match self.stage {
                Stage::Approach => {
                    self.stage = Stage::Enter;
                    self.path.extend([self.middle(), self.inside()]);
                }
                Stage::Enter => self.sleep(),
                Stage::Exit => self.rejoin(nav, live),
                Stage::Rejoin => self.stage = Stage::Done,
                _ => {}
            }
        }
    }

    pub fn body(&self, margin: Option<&CutMarginProfile>, ground: &Ground) -> Transform {
        let p = self.position;
        let kerb = margin.map_or(0., |profile| profile.ground_lift(p.x, p.y));
        let lift = ground.y(p) + kerb;
        let offset = p - self.door.sill.xz();
        let front = offset.dot(self.door.out.xz());
        let side = offset.perp_dot(self.door.out.xz()).abs();
        let tread = if side < 0.77 && front > -1.3 {
            ((0.57 - front) / 0.24).clamp(0., 1.)
        } else {
            0.
        };
        let ground = lift + (self.door.sill.y - lift) * tread;
        Transform::from_xyz(p.x, WALK_Y as f32 + ground, p.y).with_rotation(self.facing)
    }

    pub fn footfall(&self, before: f32, stature: f32, root: &Transform) -> Option<Contact> {
        let beat = |phase: f32| (2. * phase / stature + 0.5).floor() as i32;
        let step = beat(self.stride.phase);
        if self.hidden
            || step <= beat(before)
            || (self.position - self.middle()).dot(self.door.out.xz()) < -0.5
        {
            return None;
        }
        let left = step % 2 == 0;
        let offset = Vec3::new(if left { -0.1 } else { 0.1 }, 0., -0.15) * stature;
        Some(Contact::Step {
            at: root.translation + root.rotation * offset - Vec3::Y * (WALK_Y as f32 - 0.06),
            left,
        })
    }
}

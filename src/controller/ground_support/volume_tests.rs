//! Separate filter for the volume addition. These fixtures use delivered
//! geometry, exact historical f32 coordinates and small analytical controls.
use super::probe::Standing;
use super::probe::ask::{bearing, headroom, probe};
use super::*;
use bevy::math::{vec2, vec3};
use cathedral_sim::street_surface::{Boundary, EdgeRef, Patch, Profile, StreetInput};

mod corner;
mod lean;
mod pose;
mod slide;
mod terrain;

const ROAD: SupportId = SupportId(10);
const DECK: SupportId = SupportId(11);

struct Host {
    street: StreetSurface,
    world: CollisionWorld,
    bindings: Bindings,
}

impl Host {
    fn new(street: StreetSurface, world: CollisionWorld) -> Self {
        let bindings = Bindings::new(&street, &world, |_| Below::Open).unwrap();
        Self {
            street,
            world,
            bindings,
        }
    }

    fn boxes(data: &[(Vec3, Vec3, Option<SupportId>)]) -> Self {
        let mut world = CollisionWorld::default();
        for &(lo, hi, _) in data {
            world.add_box(lo, hi);
        }
        let mut host = Self::new(StreetSurface::default(), world);
        for (i, &(_, _, support)) in data.iter().enumerate() {
            host.bind(Collider::Box(i), i as u32, support);
        }
        host
    }

    fn bind(&mut self, key: Collider, id: u32, support: Option<SupportId>) {
        self.bindings
            .bind(
                key,
                Owner {
                    id: SolidId(id),
                    support,
                },
            )
            .unwrap();
    }

    fn classify(&mut self, below: impl Fn(SupportId) -> Below) {
        let faces = self.street.triangles().iter();
        self.bindings.below = faces.map(|face| below(face.support)).collect();
    }

    fn scene(&self) -> Scene<'_> {
        Scene {
            street: &self.street,
            world: &self.world,
            active: &[],
            bindings: &self.bindings,
        }
    }
}

fn centre(xz: Vec2, y: f32) -> Vec3 {
    vec3(xz.x, y, xz.y)
}

#[track_caller]
fn near(y: f32, expected: f32, tolerance: f32) {
    assert!(
        (y - expected).abs() <= tolerance,
        "{y:.9} vs {expected:.9} ± {tolerance:.9}"
    );
}

#[track_caller]
fn go(scene: &Scene<'_>, at: Vec3, delta: Vec3, mode: Mode) -> Outcome {
    let motion = Motion { at, delta, mode };
    solve(scene, motion, &mut Scratch::default()).unwrap_or_else(|e| panic!("{motion:?} {e:?}"))
}

#[track_caller]
fn contact(scene: &Scene<'_>, at: Vec3, support: SupportId) -> Standing {
    let found = probe(scene, at, support, &mut Scratch::default()).unwrap();
    found.unwrap_or_else(|| panic!("no contact with {support:?} at {at:?}"))
}

/// Where a body rests on one support, whatever its height.
#[track_caller]
fn rest(scene: &Scene<'_>, xz: Vec2, support: SupportId) -> Standing {
    let found = bearing(scene, xz, support, &mut Scratch::default()).unwrap();
    found.unwrap_or_else(|| panic!("no {support:?} at {xz:?}"))
}

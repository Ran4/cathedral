//! The tenter loft, over the fifth hall and the sixth. Whoever plays goes up to it by a few steps in
//! the gallery, through a door in the stone wall and on between two walls of boards. Wet cloth hangs
//! there behind the louvres, and a bridge over the lane joins the two halves. Nobody else comes up:
//! the walking net has no way there.
//!
//! `scripts/drapers/loft.py` makes it. The way up, the louvres and the bridge are seen from the street
//! and are with the halls. All the rest is drawn only for whoever is up there or on the way.

#[cfg(test)]
mod tests;

use super::{HALLS, Place, Stuff, pack};
use crate::{
    city::{terrain_trial::View, wickmarket},
    controller::PlayerCamera,
};
use bevy::{
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use pack::{Batch, Lamp};

/// The floor of the loft over that of the hall, and the eaves.
const FLOOR_M: f32 = 6.46;
const EAVE_M: f32 = 9.75;
/// The bridge from the front of the sixth hall to the end of the fifth: how far in from the wall of
/// the plan it comes to each, half its breadth with the tiles, and how high these are.
const BRIDGE: [f32; 2] = [-5.6, -6.3];
const BRIDGE_HALF_M: f32 = 1.4;
const BRIDGE_TOP_M: f32 = 8.7;
/// Before a door one sees in as far as up the stair only from its landing.
const DOOR_M: f32 = 3.0;

struct Loft {
    hall: &'static Place,
    /// Where the house stands behind its gallery, from the wall of the plan.
    front: f32,
    back: f32,
    /// How high the ridge is over the eaves.
    rise: f32,
    /// The middle of the door, along the hall.
    door: f32,
}

const LOFTS: [Loft; 2] = [
    Loft {
        hall: &HALLS[4],
        front: -3.0,
        back: -16.0,
        rise: 4.9,
        door: 2.92,
    },
    Loft {
        hall: &HALLS[5],
        front: -4.4,
        back: -15.0,
        rise: 4.6,
        door: 20.22,
    },
];

impl Loft {
    fn floor(&self, climbs: bool) -> f32 {
        if climbs { self.hall.floor } else { 0.0 }
    }

    /// Is the eye in the house, or at the door?
    fn seen_from(&self, eye: Vec3, climbs: bool) -> bool {
        let at = self.hall.of(eye.xz());
        let up = eye.y - self.floor(climbs);
        let within = (0.0..self.hall.long).contains(&at.x)
            && (self.back..self.front).contains(&at.y)
            && (0.0..EAVE_M + self.rise).contains(&up);
        within || (up < EAVE_M && at.distance(vec2(self.door, self.front)) < DOOR_M)
    }
}

/// How far a place is along the bridge from the fifth hall, how far beside its middle, and its
/// length.
fn on_the_bridge(at: Vec2) -> [f32; 3] {
    let [fifth, sixth] = &LOFTS;
    let from = fifth.hall.along * fifth.hall.long + fifth.hall.out() * BRIDGE[0];
    let from = fifth.hall.corner + from;
    let to = sixth.hall.corner + sixth.hall.out() * BRIDGE[1];
    let (way, long) = (to - from).normalize_and_length();
    [(at - from).dot(way), (at - from).perp_dot(way), long]
}

/// Whether what is within is drawn for this eye. Both halves are, for one looks over the bridge.
fn seen_from(eye: Vec3, climbs: bool) -> bool {
    let [along, aside, long] = on_the_bridge(eye.xz());
    let up = eye.y - LOFTS[1].floor(climbs);
    let bridge = (0.0..long).contains(&along)
        && aside.abs() < BRIDGE_HALF_M
        && (FLOOR_M..BRIDGE_TOP_M).contains(&up);
    bridge || LOFTS.iter().any(|loft| loft.seen_from(eye, climbs))
}

/// How high the rain ends over the two houses and the bridge.
pub(super) fn roof(at: Vec2, climbs: bool) -> Option<f32> {
    let house = LOFTS.iter().find_map(|loft| {
        let own = loft.hall.of(at);
        let half = (loft.front - loft.back) * 0.5;
        let fall = 1.0 - ((own.y - loft.back) / half - 1.0).abs();
        let under = (0.0..loft.hall.long).contains(&own.x) && fall >= 0.0;
        under.then(|| loft.floor(climbs) + EAVE_M + loft.rise * fall)
    });
    house.or_else(|| {
        let [along, aside, long] = on_the_bridge(at);
        let under = (0.0..long).contains(&along) && aside.abs() < BRIDGE_HALF_M;
        under.then(|| LOFTS[1].floor(climbs) + BRIDGE_TOP_M)
    })
}

/// What only those see who are up there.
#[derive(Component)]
pub(crate) struct UpThere;

#[derive(Resource)]
struct Climbs(bool);

pub(in crate::city) fn install(app: &mut App) {
    app.add_systems(Update, draw_for_whoever_is_there);
}

/// `false` if it is left out.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    stuff: &Stuff,
    chandlery: &wickmarket::Stuff,
    trial: Option<&View>,
) -> bool {
    // For measuring only: what stops a body is there all the same.
    if std::env::var_os("CATHEDRAL_NO_LOFT").is_some() {
        info!("[loft] CATHEDRAL_NO_LOFT: the tenter loft and its louvres are not drawn");
        return false;
    }
    commands.insert_resource(Climbs(trial.is_some()));
    for loft in pack::lofts(true) {
        let floor = trial.map_or(0.0, |view| view.town_lift(loft.house));
        let place = vec3(loft.place.x, floor, loft.place.y);
        for batch in loft.batches {
            let Batch {
                name,
                mesh,
                tangents,
                ..
            } = batch;
            let (material, title, shadow) = match name {
                "oak" => (&stuff.oak, "Tenter loft timbers", true),
                "plaster" => (&chandlery.plaster, "Tenter loft walls", true),
                "wool" => (&stuff.cloth, "Cloth on the tenters", true),
                "small" => (&stuff.small, "Tenter loft ropes and hooks", false),
                "lit" => (&chandlery.lit, "Tenter loft lanterns", false),
                other => panic!("no material for {other}"),
            };
            let mesh = mesh.into_mesh();
            let mut part = commands.spawn((
                Name::new(title),
                Mesh3d(meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(place),
                Visibility::Hidden,
                UpThere,
            ));
            if !shadow {
                part.insert(NotShadowCaster);
            }
        }
        for Lamp { at, reach, strong } in loft.lamps {
            let light = wickmarket::lantern(place + at, reach, strong);
            commands.spawn((light, Visibility::Hidden, UpThere));
        }
    }
    true
}

fn draw_for_whoever_is_there(
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    climbs: Option<Res<Climbs>>,
    mut loft: Query<&mut Visibility, With<UpThere>>,
) {
    let (Ok(camera), Some(climbs)) = (camera.single(), climbs) else {
        return;
    };
    let seen = if seen_from(camera.translation(), climbs.0) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut loft {
        visibility.set_if_neq(seen);
    }
}

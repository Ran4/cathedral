//! Banners on tall poles along the great stair, on Bellday and on no other day.
//!
//! The old picture of the Gradine has them: narrow, as long as two people are high, each from a bar
//! across a pole that stands in the wall beside the steps. `scripts/tally/banners.py` makes the
//! meshes, and `stair_banners.tsv` says where they stand. The level city has no such stair.
//!
//! They hang there from midnight to midnight, so nobody sees them come and go. Then the wind moves them.
//! They are over the heads of all who pass, and the poles stand in the walls, where the net has no way. Some
//! of these are no more than a kerb that the player steps over, so on that day a pole stops them.

use super::{CityMaterials, pack};
use crate::{
    controller::DynamicBarrier, smart_actors::WorldClockState, weather::SmoothedWeather,
};
use bevy::{camera::visibility::VisibilitySystems, math::vec3, prelude::*};
use cathedral_sim::{Weekday, terrain};
use std::{collections::BTreeMap, f64::consts::TAU};

#[cfg(test)]
mod tests;

static PACK: &[u8] = include_bytes!("../../assets/places/stair_banners.bin");
/// Where each pole stands on the map, how many degrees it is turned from the west, and which cloth it has.
const LIST: &str = include_str!("../../assets/places/stair_banners.tsv");
const MAGIC: &[u8] = b"BANNER01";

/// Where the bar is that a cloth hangs from: over the step beside the pole, and before the pole.
const BAR: Vec3 = vec3(0.0, 5.78, 0.085);
/// How far the wind lifts a cloth from its pole, at the least and at the most. It never presses it back,
/// for there the pole is.
const SWING: [f32; 2] = [0.0, 0.22];
/// Half of what stops a body at a pole, from as deep below the step as it goes over it.
const STOP: Vec3 = vec3(0.05, 3.0, 0.05);
/// From this wind on it does not lift them farther, in metres a second.
const STRONG: f32 = 11.0;

/// What is there on Bellday alone.
#[derive(Component)]
struct Festive;

/// A cloth: how it hangs when the air is still, and where in its swing it begins.
#[derive(Component)]
struct Cloth {
    rest: Quat,
    phase: f32,
}

struct Told {
    at: Vec2,
    turn: f32,
    cloth: &'static str,
}

fn told() -> impl Iterator<Item = Told> {
    LIST.lines().map(|line| {
        let words: Vec<&str> = line.split('\t').collect();
        let [x, z, turn, cloth] = words[..] else {
            panic!("{line} in stair_banners.tsv")
        };
        let number = |word: &str| -> f32 { word.parse().expect("a number in stair_banners.tsv") };
        Told {
            at: Vec2::new(number(x), number(z)),
            turn: number(turn).to_radians(),
            cloth,
        }
    })
}

/// How high the stair is beside a place, and how far that is from its side.
fn step(at: Vec2) -> (f32, f32) {
    let place = at.as_dvec2().to_array();
    let beside = terrain::stairs().iter().filter_map(|stair| {
        let [along, side] = stair.local(place);
        let share = along / stair.length();
        (0.0..=1.0).contains(&share).then(|| {
            let [left, right] = stair.reach(share);
            let off = (left - side).max(side - right).max(0.0);
            let high = stair.at(share, side.clamp(left, right));
            (high as f32, off as f32)
        })
    });
    beside
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a stair beside the banner")
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (
            show.before(VisibilitySystems::VisibilityPropagate),
            swing.before(TransformSystems::Propagate),
        ),
    );
}

pub(super) fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, city: &CityMaterials) {
    let pack = pack::read(PACK, MAGIC, "stair_banners.bin");
    let made = pack.batches.into_iter();
    let made: BTreeMap<_, _> = made
        .map(|batch| (batch.name, meshes.add(batch.mesh.into_mesh())))
        .collect();
    for (k, Told { at, turn, cloth }) in told().enumerate() {
        let (foot, _) = step(at);
        let pole = Transform::from_xyz(at.x, foot, at.y).with_rotation(Quat::from_rotation_y(turn));
        commands.spawn((
            Name::new("Terrace stair banner pole"),
            Festive,
            Mesh3d(made["pole"].clone()),
            MeshMaterial3d(city.timber.clone()),
            pole,
            DynamicBarrier {
                half_size: STOP,
                active: false,
            },
            Visibility::Hidden,
        ));
        commands.spawn((
            Name::new("Terrace stair banner cloth"),
            Festive,
            Cloth {
                rest: pole.rotation,
                phase: k as f32 * 2.4,
            },
            Mesh3d(made[cloth].clone()),
            MeshMaterial3d(city.canvas.clone()),
            Transform::from_translation(pole.transform_point(BAR)).with_rotation(pole.rotation),
            Visibility::Hidden,
        ));
    }
}

fn show(
    clock: Option<Res<WorldClockState>>,
    mut banners: Query<(&mut Visibility, Option<&mut DynamicBarrier>), With<Festive>>,
    mut last: Local<Option<bool>>,
) {
    // Before the clock is known it says Bellday.
    let clock = clock.filter(|clock| clock.present);
    let today = clock.is_some_and(|clock| clock.weekday == Weekday::Bellday);
    if *last == Some(today) {
        return;
    }
    *last = Some(today);
    for (mut visibility, barrier) in &mut banners {
        *visibility = if today {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(mut barrier) = barrier {
            barrier.active = today;
        }
    }
}

/// How far a cloth is lifted that looks out along `front`: by the wind that comes from behind it, and to
/// and fro in that. In still air it hangs straight down.
fn lifted(wind: Vec2, front: Vec2, seconds: f32, phase: f32) -> f32 {
    let strong = (wind.length() / STRONG).min(1.0);
    let from_behind = wind.dot(front) / STRONG;
    let sway = 0.6 * (seconds * 1.3 + phase).sin() + 0.4 * (seconds * 2.9 + 1.7 * phase).sin();
    (0.16 * from_behind + 0.07 * strong * (1.0 + sway)).clamp(SWING[0], SWING[1])
}

fn swing(
    time: Res<Time>,
    sky: Res<SmoothedWeather>,
    mut cloths: Query<(&Cloth, &Visibility, &mut Transform)>,
) {
    for (cloth, visibility, mut transform) in &mut cloths {
        if *visibility == Visibility::Hidden {
            continue;
        }
        let front = (cloth.rest * Vec3::Z).xz();
        // Both waves come round together then, so nothing jumps.
        let seconds = (time.elapsed_secs_f64() % (10.0 * TAU)) as f32;
        let angle = lifted(sky.wind, front, seconds, cloth.phase);
        // Its foot goes out over the steps: about its own X that is backwards.
        transform.rotation = cloth.rest * Quat::from_rotation_x(-angle);
    }
}

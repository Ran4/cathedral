//! Bertran's post mill beyond the Wool Gate. The trestle stands fast.
//! The buck (the whole boarded house) turns on the post and carries
//! the horizontal windshaft in its front gable, facing local -Z.

#[cfg(test)]
mod tests;
mod woodwork;

use super::{CityMaterials, MeshData};
use crate::{
    controller::DynamicBarrier,
    smart_actors::{WorldClockState, saving::WorldLoaded},
    weather::SmoothedWeather,
};
use bevy::{math::vec3, prelude::*};
use cathedral_sim::Weekday;
use std::f32::consts::{FRAC_PI_2, TAU};

const SITE: Vec3 = vec3(-33., 0., 432.);
const SHAFT: Vec3 = vec3(0., 9., -3.65);
const CALM: f32 = 0.35; // m/s, as on the washing lines
const YAW_RATE: f32 = TAU / 24.;

#[derive(Component)]
struct Buck;

#[derive(Component)]
struct Sails;

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    m: &CityMaterials,
    #[cfg(test)] trial: Option<&super::terrain_trial::View>,
) {
    let site = SITE;
    #[cfg(test)]
    let site = site + Vec3::Y * trial.map_or(0., |view| view.ground(site.xz()));
    let (piers, trestle) = woodwork::trestle();
    let (house, roof) = woodwork::house();
    let (stocks, cloth) = woodwork::sails();
    let mut part = |name: &'static str, data: MeshData, material: &Handle<StandardMaterial>| {
        (
            Name::new(name),
            Mesh3d(meshes.add(data.into_mesh())),
            MeshMaterial3d(material.clone()),
        )
    };
    commands.spawn((
        part("Mill trestle", trestle, &m.timber),
        Transform::from_translation(site),
        children![
            part("Mill piers", piers, &m.limestone),
            (
                Buck,
                part("Wool Gate post mill", house, &m.timber),
                children![
                    part("Mill roof", roof, &m.slate),
                    (
                        Sails,
                        part("Mill stocks", stocks, &m.timber),
                        Transform::from_translation(SHAFT),
                        children![part("Patched mill sails", cloth, &m.canvas)],
                    ),
                ],
            ),
        ],
    ));

    // As with the ricks, use a world-space player barrier outside the
    // cadastral city. It stays on the trestle whatever the wind does.
    commands.spawn((
        Name::new("Mill trestle core"),
        DynamicBarrier {
            active: true,
            half_size: vec3(2.52, 4.9, 2.52),
        },
        Transform::from_translation(site + Vec3::Y * 4.9),
    ));
}

pub(super) fn install(app: &mut App) {
    app.add_message::<WorldLoaded>()
        .add_systems(PostUpdate, turn.before(TransformSystems::Propagate));
}

#[derive(Default)]
struct Motion {
    heading: Option<Quat>,
    phase: f32,
}

impl Motion {
    fn advance(&mut self, wind: Vec2, day: Weekday, dt: f32) {
        // Wind is where the air travels. Put the sails upstream of
        // the post. The first reading also sets a newly loaded mill.
        let speed = wind.length();
        let target = Quat::from_rotation_y(wind.x.atan2(wind.y));
        let heading =
            self.heading
                .get_or_insert(if speed > CALM { target } else { Quat::IDENTITY });
        if day == Weekday::Bellday {
            // Brake at the nearest upright cross. Keep the four different
            // patches on their own arms and leave the tail chocked too.
            self.phase = (self.phase / FRAC_PI_2).round() * FRAC_PI_2;
        } else if speed > CALM {
            *heading = heading.rotate_towards(target, YAW_RATE * dt);
            // Integrate the speed, never the town's accelerated clock.
            // Limit the mill to sixteen revolutions a minute in a gale.
            let rate = ((speed - CALM) * 0.34).min(16. * TAU / 60.);
            self.phase = (self.phase + rate * dt).rem_euclid(TAU);
        }
    }
}

fn turn(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    sky: Res<SmoothedWeather>,
    mut loads: MessageReader<WorldLoaded>,
    mut motion: Local<Motion>,
    mut buck: Single<&mut Transform, With<Buck>>,
    mut sails: Single<&mut Transform, (With<Sails>, Without<Buck>)>,
) {
    if loads.read().count() > 0 {
        *motion = Motion::default();
    }
    let Some(clock) = clock.filter(|c| c.present) else {
        return;
    };
    motion.advance(sky.wind, clock.weekday, time.delta_secs());
    let heading = motion.heading.unwrap_or_default();
    let spin = Quat::from_rotation_z(motion.phase);
    if buck.rotation != heading {
        buck.rotation = heading;
    }
    if sails.rotation != spin {
        sails.rotation = spin;
    }
}

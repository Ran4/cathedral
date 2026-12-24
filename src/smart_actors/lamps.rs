//! Street lamps (M7): the render mirror of the sim's lamp set.
//!
//! The sim owns the lamps — positions seeded from the nav graph, lit state
//! flipped by the lamplighter's dusk round (`cathedral-sim/src/round.rs`) — and
//! republishes the whole set on `EngineMessage::Lamps` whenever anything
//! changes. This module stands the posts up once and, on each update, swaps the
//! head glass between its dark and burning materials and gates each post's
//! point light. The lamp that each square leaves dark for Saint Belwyn has his closed eye on
//! its glass. Nothing here decides when a lamp burns; delaying the
//! lamplighter in conversation visibly delays these lights, which is the
//! feature (`features/50_cool_suggestions.md` #21).

use bevy::prelude::*;

use crate::{
    city::street_lantern::{self, Ring},
    ground::Land,
};

/// From the street, or a little under it where that slopes, up to the lantern.
const POST: [Ring; 11] = [
    [0.10, -0.3],
    [0.10, 0.2],
    [0.082, 0.24],
    [0.082, 0.32],
    [0.06, 0.4],
    [0.05, 1.0],
    [0.042, 2.72],
    [0.062, 2.76],
    [0.062, 2.8],
    [0.042, 2.84],
    [0.045, 3.045],
];
/// The middle of the glass over the street.
const GLASS_M: f32 = 3.28;

/// Lamp glow reaches this far; well under the chandelier's 23 m so the light
/// budget stays sane with four posts to a square, and hardly to the far side of
/// a house: no wall holds it back.
const LAMP_LIGHT_RANGE_M: f32 = 10.0;
/// A burning wick behind horn panes, seen at daylight exposure: from three metres up it
/// takes this much to lay a pool of warmth four metres wide on the paving. The squares
/// stay dark between the posts.
const LAMP_LIGHT_INTENSITY: f32 = 2_500_000.0;

/// The projected lamp set, written by the bridge drain and consumed by
/// [`sync_lamp_props`]. `revision` bumps per received message so the sync does
/// nothing on quiet frames.
#[derive(Resource, Default)]
pub struct CityLamps {
    pub lamps: Vec<LampState>,
    pub revision: u64,
}

pub struct LampState {
    pub position: Vec3,
    pub lit: bool,
    /// Left dark tonight for Saint Belwyn, one in each square, from the Lamplight bell to
    /// the Kindling. It is drawn anew every night, and there is none by day.
    pub belwyn: bool,
    pub square: String,
}

/// A spawned post's four panes, indexed into [`CityLamps::lamps`].
#[derive(Component)]
pub struct LampHead(usize);

/// A spawned post's point light, same index.
#[derive(Component)]
pub struct LampGlow(usize);

/// Shared handles, built on the first spawn.
pub struct LampAssets {
    dark_glass: Handle<StandardMaterial>,
    lit_glass: Handle<StandardMaterial>,
    /// Horn with a closed eye on it, for the lamp that stays dark all night.
    belwyns_glass: Handle<StandardMaterial>,
}

impl LampAssets {
    fn glass(&self, lamp: &LampState) -> &Handle<StandardMaterial> {
        match lamp {
            LampState { lit: true, .. } => &self.lit_glass,
            LampState { belwyn: true, .. } => &self.belwyns_glass,
            _ => &self.dark_glass,
        }
    }
}

/// Stand the posts up on the first (dark) set, then mirror lit-state changes
/// into the head materials and the point lights.
#[allow(clippy::too_many_arguments)]
pub fn sync_lamp_props(
    mut commands: Commands,
    land: Land,
    lamps: Res<CityLamps>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut heads: Query<(&LampHead, &mut MeshMaterial3d<StandardMaterial>)>,
    mut glows: Query<(&LampGlow, &mut PointLight)>,
    mut assets: Local<Option<LampAssets>>,
    mut synced: Local<u64>,
) {
    let _span = crate::perf::span(crate::perf::Probe::Lamps);
    if lamps.revision == *synced || lamps.lamps.is_empty() {
        return;
    }
    *synced = lamps.revision;

    let shared = assets.get_or_insert_with(|| {
        let horn = StandardMaterial {
            base_color_texture: Some(images.add(street_lantern::horn())),
            perceptual_roughness: 0.4,
            ..default()
        };
        LampAssets {
            dark_glass: materials.add(horn.clone()),
            belwyns_glass: materials.add(StandardMaterial {
                base_color_texture: Some(images.add(street_lantern::horn_with_an_eye())),
                ..horn.clone()
            }),
            lit_glass: materials.add(StandardMaterial {
                emissive: street_lantern::GLOW,
                emissive_texture: Some(images.add(street_lantern::flame())),
                ..horn
            }),
        }
    });

    // First non-empty set: spawn the rigs. The set's size and positions are
    // fixed for the session (the sim seeds them once), so later messages only
    // flip lit-state.
    if heads.is_empty() {
        let iron = materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.10, 0.10),
            perceptual_roughness: 0.7,
            ..default()
        });
        let iron_mesh = meshes.add(street_lantern::iron(&POST, GLASS_M));
        let glass_mesh = meshes.add(street_lantern::panes());
        for (index, lamp) in lamps.lamps.iter().enumerate() {
            let base = land.over(lamp.position.with_y(0.0));
            commands
                .spawn((
                    Name::new(format!("Street lamp: {}", lamp.square)),
                    Transform::from_translation(base),
                    Visibility::default(),
                ))
                .with_children(|rig| {
                    rig.spawn((
                        Mesh3d(iron_mesh.clone()),
                        MeshMaterial3d(iron.clone()),
                        Transform::default(),
                    ));
                    rig.spawn((
                        LampHead(index),
                        Mesh3d(glass_mesh.clone()),
                        MeshMaterial3d(shared.glass(lamp).clone()),
                        Transform::from_xyz(0.0, GLASS_M, 0.0),
                    ));
                    rig.spawn((
                        LampGlow(index),
                        PointLight {
                            color: Color::srgb(1.0, 0.62, 0.28),
                            intensity: if lamp.lit { LAMP_LIGHT_INTENSITY } else { 0.0 },
                            range: LAMP_LIGHT_RANGE_M,
                            radius: 0.15,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 3.2, 0.0),
                    ));
                });
        }
        return;
    }

    for (head, mut material) in heads.iter_mut() {
        if let Some(lamp) = lamps.lamps.get(head.0) {
            let wanted = shared.glass(lamp);
            if material.0 != *wanted {
                material.0 = wanted.clone();
            }
        }
    }
    for (glow, mut light) in glows.iter_mut() {
        if let Some(lamp) = lamps.lamps.get(glow.0) {
            light.intensity = if lamp.lit { LAMP_LIGHT_INTENSITY } else { 0.0 };
        }
    }
}

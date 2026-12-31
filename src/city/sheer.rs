//! Light goes through thin cloth.
//!
//! An awning was black from below also where the sun lay on it. Now what falls on the one side of a
//! sheet comes out on the other in the colour of the cloth. The renderer can do that by itself:
//! `diffuse_transmission` lights a face from behind too. It is only asked for where a cloth hangs in
//! one layer. Sacks and bales are of the same canvas, and keep the plain material.

#[cfg(test)]
mod tests;

use super::afar;
use bevy::{light::TransmittedShadowReceiver, prelude::*};
use std::sync::OnceLock;

/// How much of the light of the cloth comes from behind it. With this an awning in the sun is three
/// times as light from below as before, and one in the shade of a house a fourth lighter.
const THROUGH: f32 = 0.4;
/// So many metres behind a face the shader asks whether the sun is there. The files of
/// `assets/places` have a cloth as two sheets, one for each side, and the most that lies between
/// them is 12 mm. Nearer than that, the one would lie in the shadow of the other.
const BEHIND_M: f32 = 0.05;

pub(super) fn install(app: &mut App) {
    if through() == 0.0 {
        info!("[sheer] no light goes through the cloth");
        return;
    }
    // All stands, also the simple shapes for far away.
    app.add_systems(
        PreUpdate,
        shade_the_other_side.after(afar::stand_in).run_if(run_once),
    );
}

/// `CATHEDRAL_NO_SHEER=1` lets no light through, as before, and `CATHEDRAL_SHEER=0.3` so much.
fn through() -> f32 {
    static ASKED: OnceLock<f32> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let off = std::env::var_os("CATHEDRAL_NO_SHEER").is_some();
        asked(off, std::env::var("CATHEDRAL_SHEER").ok().as_deref())
    })
}

fn asked(off: bool, share: Option<&str>) -> f32 {
    if off {
        return 0.0;
    }
    let share = share.and_then(|share| share.parse().ok());
    share.map_or(THROUGH, |share: f32| share.clamp(0.0, 0.7))
}

/// The same cloth where it hangs in one layer.
pub(super) fn of(
    cloth: &Handle<StandardMaterial>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    if through() == 0.0 {
        return cloth.clone();
    }
    let thin = thin(materials.get(cloth).unwrap().clone());
    materials.add(thin)
}

pub(super) fn thin(cloth: StandardMaterial) -> StandardMaterial {
    let_through(cloth, through())
}

fn let_through(cloth: StandardMaterial, share: f32) -> StandardMaterial {
    if share == 0.0 {
        return cloth;
    }
    // What goes through is not thrown back. The side of the sun pays half of it, and the rest is
    // light that the cloth took before.
    let lighter = cloth.base_color.to_linear() * ((1.0 - share / 2.0) / (1.0 - share));
    StandardMaterial {
        base_color: lighter.with_alpha(1.0).into(),
        diffuse_transmission: share,
        thickness: BEHIND_M,
        ..cloth
    }
}

/// Without this a cloth shines also where a house keeps the sun from it.
fn shade_the_other_side(
    mut commands: Commands,
    materials: Res<Assets<StandardMaterial>>,
    things: Query<(Entity, &MeshMaterial3d<StandardMaterial>)>,
) {
    let mut count = 0;
    for (thing, material) in &things {
        let material = materials.get(&material.0);
        if material.is_some_and(|material| material.diffuse_transmission > 0.0) {
            commands.entity(thing).insert(TransmittedShadowReceiver);
            count += 1;
        }
    }
    info!(
        "[sheer] light goes through {count} meshes of thin cloth: {}",
        through()
    );
}

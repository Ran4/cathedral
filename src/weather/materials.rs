//! Shared wet-material response. The city contributes a small registry of
//! semantic handles once; rain never clones a material per building.

use bevy::prelude::*;

use super::{SmoothedWeather, render::daylight};
use crate::smart_actors::WorldClockState;

/// How much a smooth surface mirrors, as the `reflectance` of its material. It shows the
/// sky, but also the light in the shade (`render.rs`), which comes from everywhere. By day
/// the sky is about as light. By night it is not: with as much as by day a wet street looked
/// snowed over, and the river shone.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mirrors {
    pub by_day: f32,
    pub by_night: f32,
}

impl Mirrors {
    pub(super) fn at(self, lit: f32) -> f32 {
        self.by_night + (self.by_day - self.by_night) * lit
    }
}

const WATER_BY_NIGHT: f32 = 0.1;

#[derive(Debug, Clone, Copy)]
pub(crate) struct WetResponse {
    pub darken: f32,
    pub smooth_to: f32,
    /// None if it goes on mirroring as little as when it is dry, and looks the same wet by
    /// night as by day.
    pub mirrors: Option<Mirrors>,
}

/// Wet stone and earth.
const STREET: Option<Mirrors> = Some(Mirrors {
    by_day: 0.14,
    by_night: 0.07,
});

impl WetResponse {
    pub const GROUND: Self = Self {
        darken: 0.31,
        smooth_to: 0.34,
        mirrors: STREET,
    };
    pub const PAVING: Self = Self {
        darken: 0.24,
        smooth_to: 0.28,
        mirrors: STREET,
    };
    /// The tiles lie every which way, so that a wet roof glints here and there. As smooth as a
    /// flag it threw the whole sun back from one white spot.
    pub const ROOF: Self = Self {
        darken: 0.27,
        smooth_to: 0.5,
        mirrors: Some(Mirrors {
            by_day: 0.1,
            by_night: 0.07,
        }),
    };
    pub const TIMBER: Self = Self {
        darken: 0.16,
        smooth_to: 0.62,
        mirrors: Some(Mirrors {
            by_day: 0.28,
            by_night: 0.12,
        }),
    };
    pub const THATCH: Self = Self {
        mirrors: None,
        ..Self::TIMBER
    };
    pub const CANVAS: Self = Self {
        darken: 0.14,
        smooth_to: 0.72,
        mirrors: None,
    };
}

#[derive(Debug, Clone)]
struct ReactiveMaterial {
    handle: Handle<StandardMaterial>,
    dry_color: Color,
    dry_roughness: f32,
    dry_reflectance: f32,
    response: WetResponse,
}

#[derive(Resource, Debug, Default)]
pub(crate) struct WeatherReactiveMaterials {
    entries: Vec<ReactiveMaterial>,
    /// The river and the wells.
    water: Vec<(Handle<StandardMaterial>, Mirrors)>,
    last_wetness: Option<f32>,
    last_lit: Option<f32>,
    next_update_at: f64,
}

impl WeatherReactiveMaterials {
    pub(crate) fn capture(
        assets: &Assets<StandardMaterial>,
        handles: impl IntoIterator<Item = (Handle<StandardMaterial>, WetResponse)>,
    ) -> Self {
        let entries = handles
            .into_iter()
            .filter_map(|(handle, response)| {
                let material = assets.get(&handle)?;
                Some(ReactiveMaterial {
                    handle,
                    dry_color: material.base_color,
                    dry_roughness: material.perceptual_roughness,
                    dry_reflectance: material.reflectance,
                    response,
                })
            })
            .collect();
        Self {
            entries,
            ..default()
        }
    }

    /// What is as smooth as water in any weather, mirrors as much as it does now by day and
    /// little by night.
    pub(crate) fn mirror_by_day(
        &mut self,
        assets: &Assets<StandardMaterial>,
        water: &Handle<StandardMaterial>,
    ) {
        if let Some(material) = assets.get(water) {
            let mirrors = Mirrors {
                by_day: material.reflectance,
                by_night: WATER_BY_NIGHT,
            };
            self.water.push((water.clone(), mirrors));
            self.last_lit = None;
        }
    }
}

/// How light the day is, in steps: each of them touches the materials that mirror.
pub(super) fn daylight_in_steps(clock: Option<&WorldClockState>) -> f32 {
    let brightness = clock
        .filter(|clock| clock.present)
        .map_or(1.0, |clock| clock.brightness as f32);
    (daylight(brightness) * 32.0).round() / 32.0
}

pub(super) fn update_wet_materials(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    weather: Res<SmoothedWeather>,
    registry: Option<ResMut<WeatherReactiveMaterials>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(mut registry), Some(mut materials)) = (registry, materials) else {
        return;
    };
    // The visual smoothing approaches zero asymptotically. Snap the final
    // sub-byte step so a fully dry city restores the exact authored material
    // values instead of retaining an invisible floating-point residue forever.
    let wetness = displayed_wetness(weather.surface_wetness);
    let wetted = registry
        .last_wetness
        .is_none_or(|last| (last - wetness).abs() >= 1.0 / 255.0);
    let lit = daylight_in_steps(clock.as_deref());
    let darkened = registry.last_lit != Some(lit);
    // Touch the shared city materials only when one of the two truly moved, and at
    // most 10×/s: every `get_mut` marks the material Modified, which
    // re-prepares it and re-bins every batched mesh bound to it. (An earlier
    // `&&` here made the steady state fall through every 100 ms forever — the
    // single largest stutter source the 2026-07 profiling night found.)
    if !(wetted || darkened) || time.elapsed_secs_f64() < registry.next_update_at {
        return;
    }
    if wetted {
        registry.last_wetness = Some(wetness);
    }
    registry.last_lit = Some(lit);
    registry.next_update_at = time.elapsed_secs_f64() + 0.1;

    if darkened {
        for (handle, mirrors) in &registry.water {
            if let Some(mut material) = materials.get_mut(handle) {
                material.reflectance = mirrors.at(lit);
            }
        }
    }
    if !wetted && wetness == 0.0 {
        return;
    }
    for entry in &registry.entries {
        if !wetted && entry.response.mirrors.is_none() {
            continue;
        }
        let Some(mut material) = materials.get_mut(&entry.handle) else {
            continue;
        };
        let mut darken = entry.response.darken;
        if let Some(mirrors) = entry.response.mirrors {
            // In the dark half as much, or one does not see where one steps.
            darken *= 0.5 + 0.5 * lit;
            material.reflectance =
                entry.dry_reflectance + (mirrors.at(lit) - entry.dry_reflectance) * wetness;
        }
        material.base_color = wet_color(entry.dry_color, darken, wetness);
        material.perceptual_roughness =
            entry.dry_roughness + (entry.response.smooth_to - entry.dry_roughness) * wetness;
    }
}

fn displayed_wetness(wetness: f32) -> f32 {
    if wetness <= 1.0 / 255.0 {
        0.0
    } else {
        wetness.clamp(0.0, 1.0)
    }
}

fn wet_color(dry: Color, darken: f32, wetness: f32) -> Color {
    if wetness <= 0.0 {
        return dry;
    }
    let dry = dry.to_srgba();
    let multiplier = 1.0 - darken * wetness.clamp(0.0, 1.0);
    Color::srgba(
        dry.red * multiplier,
        dry.green * multiplier,
        dry.blue * multiplier,
        dry.alpha,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_wetness_returns_the_exact_dry_color() {
        let dry = Color::srgb(0.72, 0.70, 0.66);
        assert_eq!(wet_color(dry, 0.31, 0.0), dry);
        assert_eq!(displayed_wetness(1.0 / 512.0), 0.0);
    }
}

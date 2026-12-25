//! Shared wet-material response. The city contributes a small registry of
//! semantic handles once; rain never clones a material per building.

use bevy::prelude::*;

use super::{
    SmoothedWeather,
    render::{DAY_SHADE, closed, daylight},
};
use crate::{materials::WindowGlassMaterial, smart_actors::WorldClockState};

/// How much a smooth surface mirrors, as the `reflectance` of its material. It shows the
/// sky, but also the light in the shade (`render.rs`), which comes from everywhere. By day
/// the sky is about as light. By night it is not: with as much as by day a wet street looked
/// snowed over, and the river shone. Nor is a closed sky as light as what its clouds throw
/// into the street, and the river was lighter than the sky over it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mirrors {
    pub by_day: f32,
    pub by_night: f32,
}

impl Mirrors {
    fn at(self, lit: f32) -> f32 {
        self.by_night + (self.by_day - self.by_night) * lit
    }

    /// Wet stone shows too little of the sky for the clouds to matter.
    pub(super) fn of_water(self, sky: Overhead) -> f32 {
        let share = seen_along(self.by_day);
        let clear = (share * CHOSEN_IN_A_SHADE_OF / DAY_SHADE / SHARE).sqrt();
        let closed = clear.min(UNDER_CLOUDS);
        let by_day = clear + (closed - clear) * sky.clouds;
        Self { by_day, ..self }.at(sky.lit)
    }
}

/// So much of what shines from everywhere comes back from a surface seen along it, as Bevy
/// reckons it, but never more than all.
fn seen_along(reflectance: f32) -> f32 {
    (SHARE * reflectance.powi(2)).min(1.0)
}
const SHARE: f32 = 3.0 * 50.0 * 0.33 * 0.16;

/// How much of the light in the shade a window is to mirror by day, so that it shows no more
/// of it than water that is as smooth. The shader takes it out of that light alone, and the
/// window goes on showing all of the sky. By night it takes out the rest as well.
fn in_a_window(reflectance: f32, sky: Overhead) -> f32 {
    let as_water = Mirrors {
        by_day: reflectance,
        by_night: reflectance,
    };
    let by_day = Overhead { lit: 1.0, ..sky };
    seen_along(as_water.of_water(by_day)) / seen_along(reflectance)
}

/// How light the day is and how closed the sky, in steps: each of them touches the materials
/// that mirror.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Overhead {
    pub lit: f32,
    clouds: f32,
}

impl Overhead {
    pub(super) fn now(clock: Option<&WorldClockState>, weather: &SmoothedWeather) -> Self {
        let brightness = clock
            .filter(|clock| clock.present)
            .map_or(1.0, |clock| clock.brightness as f32);
        let step = |share: f32| (share * 32.0).round() / 32.0;
        Self {
            lit: step(daylight(brightness)),
            clouds: step(closed(weather.cloud_cover)),
        }
    }
}

/// The numbers for the river, the wells and the puddles were chosen by eye beside a shade as
/// light as this, in candela per square metre. The sky did not grow lighter with the shade, so
/// they are to show as much light as they did then.
const CHOSEN_IN_A_SHADE_OF: f32 = 6_400.0;
/// The most that water mirrors under a closed sky.
const UNDER_CLOUDS: f32 = 0.17;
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
    windows: Option<Handle<WindowGlassMaterial>>,
    last_wetness: Option<f32>,
    last_sky: Option<Overhead>,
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
            self.last_sky = None;
        }
    }

    /// The windows of the houses.
    pub(crate) fn mirror_in_windows(&mut self, windows: &Handle<WindowGlassMaterial>) {
        self.windows = Some(windows.clone());
        self.last_sky = None;
    }
}

pub(super) fn update_wet_materials(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    weather: Res<SmoothedWeather>,
    registry: Option<ResMut<WeatherReactiveMaterials>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    glass: Option<ResMut<Assets<WindowGlassMaterial>>>,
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
    let sky = Overhead::now(clock.as_deref(), &weather);
    let lit = sky.lit;
    let turned = registry.last_sky != Some(sky);
    let darkened = registry.last_sky.is_none_or(|last| last.lit != lit);
    // Touch the shared city materials only when what they show truly moved, and at
    // most 10×/s: every `get_mut` marks the material Modified, which
    // re-prepares it and re-bins every batched mesh bound to it. (An earlier
    // `&&` here made the steady state fall through every 100 ms forever — the
    // single largest stutter source the 2026-07 profiling night found.)
    if !(wetted || turned) || time.elapsed_secs_f64() < registry.next_update_at {
        return;
    }
    if wetted {
        registry.last_wetness = Some(wetness);
    }
    registry.last_sky = Some(sky);
    registry.next_update_at = time.elapsed_secs_f64() + 0.1;

    if turned {
        for (handle, mirrors) in &registry.water {
            let mirrored = mirrors.of_water(sky);
            if materials
                .get(handle)
                .is_some_and(|water| water.reflectance != mirrored)
                && let Some(mut water) = materials.get_mut(handle)
            {
                water.reflectance = mirrored;
            }
        }
        if let (Some(windows), Some(mut glass)) = (&registry.windows, glass)
            && let Some(pane) = glass.get(windows)
        {
            let shade = in_a_window(pane.base.reflectance, sky);
            if pane.extension.fade.w != shade
                && let Some(mut pane) = glass.get_mut(windows)
            {
                pane.extension.fade.w = shade;
            }
        }
    }
    if !wetted && (wetness == 0.0 || !darkened) {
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

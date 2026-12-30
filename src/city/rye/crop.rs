//! A broad, uneven mass of grain under the individual ears. Only the
//! crossed sprays fade early. Stooks, ricks and fields take the same
//! distance fog as the road and keep their silhouettes from the wall.

use super::{Crop, MeshData, Road, Strip};
use crate::{controller::DynamicBarrier, materials::load_repeating_texture};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::TAU;

mod stacks;
use stacks::{ricks, stooks};

pub(super) fn plant(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    trial: Option<Res<crate::city::terrain_trial::View>>,
) {
    let trial = trial.as_deref();
    let straw = materials.add(StandardMaterial {
        base_color_texture: Some(load_repeating_texture(
            &server,
            "textures/ombreval_thatch.png",
        )),
        perceptual_roughness: 0.96,
        reflectance: 0.24,
        ..default()
    });
    let ears = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(stalks())),
        alpha_mode: AlphaMode::Mask(0.42),
        cull_mode: None,
        perceptual_roughness: 0.96,
        reflectance: 0.18,
        ..default()
    });
    for road in Road::ALL {
        ricks(&mut commands, &mut meshes, &straw, road, trial);
        for strip in Strip::along(road) {
            let mid = strip.at((strip.start + strip.end) * 0.5, 0.5);
            let mid = mid + Vec3::Y * trial.map_or(0., |view| view.ground(mid.xz()));
            for cut in [false, true] {
                let rank = strip.rank;
                let mut body = MeshData::default();
                bed(&mut body, strip, cut);
                if let Some(view) = trial {
                    super::follow(view, &mut body);
                }
                if cut {
                    stooks(&mut body, strip, trial);
                }
                let mut detail = MeshData::default();
                sprays(&mut detail, strip, cut);
                if let Some(view) = trial {
                    super::follow(view, &mut detail);
                }
                let state = if cut {
                    "stubble and stooks"
                } else {
                    "standing rye"
                };
                for (mut data, material, fine) in [(body, &straw, false), (detail, &ears, true)] {
                    // The GPU distance fade measures from the entity origin.
                    for p in &mut data.positions {
                        *p = (Vec3::from_array(*p) - mid).to_array();
                    }
                    let crop = Crop { rank, cut };
                    let mut batch = commands.spawn((
                        Name::new(format!("{road:?} strip {rank} {state}")),
                        Mesh3d(meshes.add(data.into_mesh())),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(mid),
                        crop.visibility(2),
                        crop,
                    ));
                    if fine {
                        batch.insert((
                            NotShadowCaster,
                            VisibilityRange {
                                start_margin: 0.0..0.0,
                                end_margin: 125.0..175.0,
                                use_aabb: true,
                            },
                        ));
                    }
                }
            }
        }
    }
}

// Linear tints on the dark thatch. With these it gives back what ripe straw does, about three tenths
// of the red light and a fifth as much of the blue. With less of the blue the fields were yellow at
// midnight, when all else is blue. With a fourth more of all of it they were lighter then than the
// road, which draws the eye.
const STANDING: Vec3 = vec3(2.88, 2.40, 0.99);
const STUBBLE: Vec3 = vec3(3.13, 2.62, 1.51);
/// The stalks and ears as they are painted.
const EAR: Vec3 = vec3(178., 142., 75.);

// The standing surface rolls down to
// the soil on all four sides, between the first two ranks of stems.
fn bed(mesh: &mut MeshData, strip: Strip, cut: bool) {
    let length = strip.end - strip.start;
    let width = (strip.outer - strip.inner).abs();
    let rows = (length / 1.7).ceil() as u32;
    let cols = (width / 1.1).ceil() as u32;
    let colour = if cut { STUBBLE } else { STANDING };
    for row in 0..=rows {
        let out = strip.start + length * row as f32 / rows as f32;
        for col in 0..=cols {
            let across = col as f32 / cols as f32;
            let edge = col == 0 || col == cols || row == 0 || row == rows;
            let wave = (out * 0.83 + col as f32 * 2.1 + strip.rank as f32).sin();
            let h = if edge {
                -0.024
            } else if cut {
                0.006 + wave * 0.009
            } else {
                0.82 + wave * 0.12
            };
            let shade = if edge { 0.42 } else { 0.97 + 0.1 * wave };
            mesh.set_brush((colour * shade).to_array());
            let uv = vec2(across * width, out) / 2.8;
            let i = mesh.vertex(strip.at(out, across).with_y(h), Vec3::Y, uv);
            if row > 0 && col > 0 {
                let j = i - cols - 1;
                if strip.inner > 0. {
                    mesh.indices.extend([j - 1, j, i, j - 1, i, i - 1]);
                } else {
                    mesh.indices.extend([j - 1, i, j, j - 1, i - 1, i]);
                }
            }
        }
    }
}

struct Scatter(u32);

impl Scatter {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.
    }
}

fn sprays(mesh: &mut MeshData, strip: Strip, cut: bool) {
    let mut random = Scatter(strip.rank as u32 * 1531 + strip.road as u32);
    let length = strip.end - strip.start;
    let rows = (length / 1.45).ceil() as u32;
    let cols = ((strip.outer - strip.inner).abs() / 1.34).ceil() as u32;
    for row in 0..rows {
        for col in 0..cols {
            let out =
                strip.start + length * (row as f32 + 0.24 + 0.52 * random.unit()) / rows as f32;
            let across = (col as f32 + 0.25 + 0.5 * random.unit()) / cols as f32;
            let p = strip.at(out, across).with_y(-0.027);
            let sway = vec3(
                0.08 + 0.12 * random.unit(),
                1.24 + 0.27 * random.unit(),
                0.08,
            );
            let dir = Vec2::from_angle(TAU * random.unit()) * (0.84 + 0.21 * random.unit());
            // Draw the same number of samples in both meshes to keep
            // every root planted in the same place after the cut.
            let stubble = 0.12 + 0.045 * random.unit();
            let tip = if cut { stubble } else { 1. };
            mesh.set_brush([0.75 + 0.24 * random.unit(); 3]);
            for v in [dir, dir.perp()] {
                let dx = vec3(v.x, 0., v.y);
                let q = p + sway * tip;
                // Use the very same roots in both versions. Cutting takes
                // off the upper part of each blade, including the ear.
                mesh.quad(
                    [p - dx, p + dx, q + dx, q - dx],
                    Vec3::Y,
                    [Vec2::Y, Vec2::ONE, vec2(1., 1. - tip), vec2(0., 1. - tip)],
                );
            }
        }
    }
}

/// One shared cutout. Paint from root to crest, with a folded leaf,
/// a thick, nodding seed head and fine awns above each stalk.
fn stalks() -> Image {
    const SIZE: usize = 256;
    let mut pixels = vec![0u8; SIZE * SIZE * 4];
    let mut random = Scatter(87);
    for i in 0..54 {
        let root = 15. + random.unit() * 226.;
        let height = 199 + (random.unit() * 52.) as usize;
        let lean = random.unit() * 28. - 10.;
        let leaf = if i % 2 == 0 { 1. } else { -1. };
        let hue = 0.75 + 0.25 * random.unit();
        for y in 0..height {
            let t = y as f32 / height as f32;
            let axis = root + t * lean + 7. * t.powi(4);
            let mut paint = |x: f32, radius: f32, brightness: f32| {
                let tone = hue * brightness;
                for u in (x - radius).round() as i32..=(x + radius).round() as i32 {
                    if (0..SIZE as i32).contains(&u) {
                        let k = ((SIZE - 1 - y) * SIZE + u as usize) * 4;
                        let [r, g, b] = (EAR * tone).to_array().map(|part| part as u8);
                        pixels[k..k + 4].copy_from_slice(&[r, g, b, 255]);
                    }
                }
            };
            if t < 0.79 {
                // The foot stands in the shade of the others.
                paint(axis, 0.62, 0.42 + t * 0.71);
                if (0.34..0.61).contains(&t) {
                    let f = (t - 0.34) / 0.27;
                    paint(axis + leaf * 14. * f, 1.32 * (1. - f), 0.84);
                }
            } else if t < 0.94 {
                let grain = (y as f32 * 1.31).sin();
                paint(axis + 0.57 * grain, 1.92, 1.05 + grain * 0.14);
            } else {
                for sign in [-1., 1.] {
                    paint(axis + sign * (t - 0.94) * 32., 0., 1.13);
                }
            }
        }
    }
    Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// What straw and the fields give back of the light, red, green and blue. They were so yellow that
/// they shone by moonlight, beside gates of pale stone that did not.
#[test]
fn neither_straw_nor_the_fields_shine_in_the_dark() {
    // The means of the pictures that they are laid on, in linear light.
    const THATCH: Vec3 = vec3(0.100, 0.077, 0.057);
    const EARTH: Vec3 = vec3(0.372, 0.331, 0.286);
    let painted = stalks().data.unwrap();
    let ink: Vec<_> = painted.chunks_exact(4).filter(|p| p[3] > 0).collect();
    let light = ink.iter().map(|p| {
        let colour = Color::srgb_u8(p[0], p[1], p[2]).to_linear();
        vec3(colour.red, colour.green, colour.blue)
    });
    let ears = light.sum::<Vec3>() / ink.len() as f32;
    let dull = |back: Vec3| back.x < 0.55 && back.z > 0.14 * back.x;
    for (what, back) in [
        ("ears", ears),
        ("standing", STANDING * THATCH),
        ("stubble", STUBBLE * THATCH),
        ("hay", stacks::HAY * THATCH),
        ("caps", stacks::CAP * THATCH),
    ] {
        assert!(dull(back), "{what}: {back}");
        // Ripe rye is golden still.
        assert!(
            back.x > 1.2 * back.y && back.z < 0.45 * back.x,
            "{what}: {back}"
        );
    }
    // What stands is no lighter at night than the road beside it. That was measured in pictures of
    // the game, with a fourth more: 63 of 255 beside 54.
    let red = |tint: Vec3| (tint * THATCH).x;
    assert!(red(STANDING) < 0.30 && red(vec3(3.60, 3.00, 1.24)) > 0.35);
    assert!(ears.x < 0.26, "{ears}");
    for tint in super::land::FIELDS {
        assert!(dull(tint * EARTH), "{tint}");
    }
    // Control: as they were.
    assert!(!dull(vec3(5.18, 3.17, 0.72) * THATCH));
    assert!(!dull(vec3(2.36, 1.42, 0.34) * EARTH));
}

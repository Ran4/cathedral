//! The player's lantern: its shape, the hand that carries it, where they are before the eye, and its
//! light (`features/implemented/egen_lykta.md`). What they do is in [`super`].
//!
//! It is the horn lantern that the people of the city carry (`smart_actors::body::lanterns`), made
//! to be seen from half a metre. Its own frame has the grip at the origin and hangs down -Y.
//!
//! What is held before the eye is drawn together towards it like the map, by [`SCALE`], so that it
//! does not go into a wall. The light is not: it comes from where the wick really is, an arm's
//! length from the eye, for it is that way off that lets one see the shadows it throws.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::RenderLayers,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::map::rig as hands;

/// How much what is held before the eye is drawn together towards it. The body of the player keeps the
/// eye 35 cm from a wall, and all of the lantern is to be nearer than that.
pub const SCALE: f32 = 0.385;

/// The wick, from the grip.
pub const WICK: Vec3 = Vec3::new(0.0, -0.240, 0.0);
/// The foot of it, from the grip.
pub const FOOT_M: f32 = 0.342;

/// What only the light of the lantern sees: the lantern's own frame, and the body of the player. The
/// camera looks at the first layer alone.
const ITS_OWN: usize = 5;

/// The grip before whoever looks straight ahead, in metres from the eye.
const HOLD: Vec3 = Vec3::new(-0.34, -0.075, -0.60);
/// The hand goes this share of the way with the head when it looks up or down.
const WITH_THE_HEAD: f32 = 0.55;
/// Where the elbow is, from the eye of whoever looks straight ahead.
const ELBOW: Vec3 = Vec3::new(-0.50, -0.52, -0.16);
/// The sleeve is drawn longer than an arm, or its end would be seen by who looks down.
const LONGER: f32 = 1.35;
/// The middle of the grip in the hand, from its wrist.
const GRIP_IN_HAND: Vec3 = Vec3::new(0.0, -0.079, -0.026);

// ------------------------------------------------------------------------------- poses

/// The lantern and the arm that holds it, in a frame that has its origin in the eye and turns with
/// the player but does not nod.
pub struct Held {
    /// With the grip at its origin.
    pub lantern: Transform,
    pub hand: Transform,
    /// From the wrist to the elbow along +Y.
    pub sleeve: Transform,
}

/// `pitch` is how the head is bent, `lean` how the lantern hangs seen from the player, and `up` how far
/// it has been raised, from 0, out of sight, to 1. `sway` moves the hand a little.
pub fn held(pitch: f32, lean: Quat, up: f32, sway: Vec3) -> Held {
    let nod = Quat::from_rotation_x(pitch * WITH_THE_HEAD);
    let down = 1.0 - up * up * (3.0 - 2.0 * up);
    let grip = nod * HOLD + sway - Vec3::new(0.05, 0.62, -0.10) * down;
    let elbow = Quat::from_rotation_x(pitch * 0.2) * ELBOW + sway * 0.3 - Vec3::Y * 0.35 * down;
    let fingers = Vec3::new(0.06, -0.20, -0.98).normalize();
    let back = Vec3::Y.reject_from_normalized(fingers).normalize();
    let turn = Mat3::from_cols((-fingers).cross(back), -fingers, back);
    let rotation = Quat::from_mat3(&turn);
    let wrist = grip - rotation * GRIP_IN_HAND;
    Held {
        lantern: Transform::from_translation(grip).with_rotation(lean),
        hand: Transform::from_translation(wrist).with_rotation(rotation),
        sleeve: Transform::from_translation(wrist)
            .with_rotation(Quat::from_rotation_arc(
                Vec3::Y,
                (elbow - wrist).normalize(),
            ))
            .with_scale(Vec3::new(1.0, LONGER, 1.0)),
    }
}

/// The same for the camera, which nods.
pub fn before_the_camera(pose: Transform, pitch: f32) -> Transform {
    Transform::from_rotation(Quat::from_rotation_x(-pitch)) * pose
}

// ------------------------------------------------------------------------------ meshes

fn rod(a: Vec3, b: Vec3, radius: f32) -> Mesh {
    Cylinder::new(radius, a.distance(b))
        .mesh()
        .resolution(8)
        .build()
        .rotated_by(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()))
        .translated_by((a + b) * 0.5)
}

fn block(size: Vec3, at: Vec3) -> Mesh {
    Mesh::from(Cuboid::from_size(size)).translated_by(at)
}

fn together(parts: impl IntoIterator<Item = Mesh>) -> Mesh {
    let mut parts = parts.into_iter();
    let mut whole = parts.next().expect("a part");
    for part in parts {
        whole.merge(&part).expect("parts with the same attributes");
    }
    whole
}

/// Half the breadth of the glass house, and where its corners are.
const HALF_M: f32 = 0.058;
const PANE: [f32; 2] = [-0.322, -0.152];

/// The frame of it: roof, posts, tray and door, all in blackened iron.
pub fn frame_mesh() -> Mesh {
    let corner = HALF_M + 0.003;
    let high = PANE[1] - PANE[0];
    let middle = (PANE[0] + PANE[1]) / 2.0;
    let mut parts = vec![
        // The chimney with its cap, and the four slopes of the roof.
        Cylinder::new(0.021, 0.022)
            .mesh()
            .resolution(14)
            .build()
            .translated_by(Vec3::Y * -0.105),
        Cone::new(0.030, 0.014)
            .mesh()
            .resolution(14)
            .build()
            .translated_by(Vec3::Y * -0.089),
        ConicalFrustum {
            radius_top: 0.026,
            radius_bottom: 0.113,
            height: 0.034,
        }
        .mesh()
        .resolution(4)
        .build()
        .rotated_by(Quat::from_rotation_y(FRAC_PI_4))
        .translated_by(Vec3::Y * -0.132),
        block(Vec3::new(0.164, 0.007, 0.164), Vec3::Y * -0.151),
        // The tray, its lip and the four feet.
        block(Vec3::new(0.150, 0.012, 0.150), Vec3::Y * -0.328),
        block(Vec3::new(0.160, 0.005, 0.160), Vec3::Y * -0.320),
    ];
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            parts.push(block(
                Vec3::new(0.013, high, 0.013),
                Vec3::new(x * corner, middle, z * corner),
            ));
            parts.push(block(
                Vec3::new(0.020, 0.009, 0.020),
                Vec3::new(x * 0.062, -0.3375, z * 0.062),
            ));
        }
        // The slats that keep the horn in, two to a side. One side is the door, with its hinges.
        for y in [-0.205, -0.268] {
            parts.push(block(
                Vec3::new(0.0035, 0.0045, 2.0 * HALF_M),
                Vec3::new(x * (HALF_M + 0.002), y, 0.0),
            ));
            parts.push(block(
                Vec3::new(2.0 * HALF_M, 0.0045, 0.0035),
                Vec3::new(0.0, y, x * (HALF_M + 0.002)),
            ));
        }
        parts.push(block(
            Vec3::new(0.010, 0.022, 0.018),
            Vec3::new(0.068, -0.237 + x * 0.055, 0.055),
        ));
    }
    parts.push(block(
        Vec3::new(0.006, 0.010, 0.026),
        Vec3::new(0.069, -0.240, -0.052),
    ));
    together(parts)
}

/// The bow that it hangs in. It falls to one side when the lantern stands ([`BOW_AT`]).
pub fn bow_mesh() -> Mesh {
    let side = |x: f32| {
        [
            rod(
                Vec3::new(x * 0.043, 0.0, 0.0),
                Vec3::new(x * 0.056, -0.004, 0.0),
                0.0042,
            ),
            rod(
                Vec3::new(x * 0.056, -0.003, 0.0),
                Vec3::new(x * 0.056, -0.060, 0.0),
                0.0036,
            ),
            rod(
                Vec3::new(x * 0.056, -0.059, 0.0),
                BOW_AT + Vec3::X * x * 0.040,
                0.0036,
            ),
            Sphere::new(0.0068)
                .mesh()
                .uv(8, 6)
                .translated_by(BOW_AT + Vec3::X * x * 0.040),
        ]
    };
    together(side(-1.0).into_iter().chain(side(1.0)))
}

/// Where the bow is hinged, from the grip.
pub const BOW_AT: Vec3 = Vec3::new(0.0, -0.126, 0.0);

/// The bow of a lantern that stands, so far on its way down to the slope of the roof.
pub fn bow_laid_down(settled: f32) -> Transform {
    Transform::from_translation(BOW_AT)
        * Transform::from_rotation(Quat::from_rotation_x(1.16 * settled))
        * Transform::from_translation(-BOW_AT)
}

/// Leather wound round the top of the bow, where the fingers are.
pub fn grip_mesh() -> Mesh {
    let turns = (0..9).map(|k| {
        let wide = 0.0098;
        let x = (k as f32 - 4.0) * wide;
        let thick = 0.0122 + 0.0007 * (k % 2) as f32;
        rod(
            Vec3::new(x - wide / 2.0, 0.0, 0.0),
            Vec3::new(x + wide / 2.0, 0.0, 0.0),
            thick,
        )
    });
    together(turns)
}

/// Four sheets of horn. Each has the whole of [`horn_image`], and bulges a little.
pub fn panes_mesh() -> Mesh {
    const N: u32 = 6;
    let (mut at, mut out, mut uvs, mut corners) = (vec![], vec![], vec![], vec![]);
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let first = at.len() as u32;
        for row in 0..=N {
            for column in 0..=N {
                let uv = Vec2::new(column as f32, row as f32) / N as f32;
                let across = 2.0 * uv.x - 1.0;
                let round = (1.0 - across * across) * 0.004;
                let place = Vec3::new(
                    across * HALF_M,
                    PANE[1] + (PANE[0] - PANE[1]) * uv.y,
                    HALF_M + round - 0.004,
                );
                at.push((turn * place).to_array());
                out.push((turn * Vec3::new(across * 0.13, 0.0, 1.0).normalize()).to_array());
                uvs.push(uv.to_array());
                if row < N && column < N {
                    let k = first + row * (N + 1) + column;
                    corners.extend([k, k + N + 1, k + 1, k + 1, k + N + 1, k + N + 2]);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, out)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(corners))
}

/// The holes in the roof that let the smoke out, and some of the light.
pub fn vents_mesh() -> Mesh {
    let holes = (0..4).flat_map(|side| {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        [-0.5, 0.0, 0.5].into_iter().enumerate().map(move |(k, x)| {
            // On the slope of the roof, which is steeper than it looks.
            let down = if k == 1 { 0.45 } else { 0.68 };
            let place = Vec3::new(
                x * 0.060,
                -0.115 - 0.034 * down,
                (0.026 + (0.113 - 0.026) * down) * FRAC_PI_4.cos() + 0.0012,
            );
            Circle::new(0.0034)
                .mesh()
                .resolution(8)
                .build()
                .rotated_by(Quat::from_rotation_x(-0.50))
                .translated_by(place)
                .rotated_by(turn)
        })
    });
    together(holes)
}

/// What throws the lantern's own shadow: the tray, the roof and the posts, seen from the wick.
pub fn shade_mesh() -> Mesh {
    let posts = [-1.0, 1.0].into_iter().flat_map(|x| {
        [-1.0, 1.0].map(|z| {
            block(
                Vec3::new(0.009, 0.17, 0.009),
                Vec3::new(x * 0.061, 0.0, z * 0.061),
            )
        })
    });
    let plates = [
        block(Vec3::new(0.105, 0.010, 0.105), Vec3::Y * 0.086),
        block(Vec3::new(0.085, 0.010, 0.085), Vec3::Y * -0.082),
    ];
    together(plates.into_iter().chain(posts))
}

/// A bowl that stands between the flame and whatever is held before the eye, towards +Y. What is held is
/// drawn nearer than it is, and the light would fall on the wrong side of it. Its shadow falls where that
/// of whoever holds the lantern would: behind them.
pub fn shield_mesh() -> Mesh {
    Cone::new(0.120, 0.055)
        .mesh()
        .resolution(18)
        .build()
        .rotated_by(Quat::from_rotation_x(std::f32::consts::PI))
        .translated_by(Vec3::Y * 0.0525)
}

/// Whoever walks behind the lantern, as a shadow on a wall knows them: a hood, shoulders and a long
/// cloak, 1.72 m from the ground at the origin.
pub fn cloak_mesh() -> Mesh {
    const AROUND: u32 = 20;
    // Height, half the breadth and half the depth.
    let rings = [
        (0.0, 0.0, 0.0),
        (0.02, 0.25, 0.20),
        (0.45, 0.225, 0.17),
        (0.85, 0.20, 0.145),
        (1.10, 0.205, 0.14),
        (1.30, 0.225, 0.13),
        (1.39, 0.20, 0.115),
        (1.44, 0.115, 0.095),
        (1.49, 0.085, 0.090),
        (1.56, 0.105, 0.115),
        (1.64, 0.100, 0.112),
        (1.70, 0.060, 0.070),
        (1.72, 0.0, 0.0),
    ];
    let (mut at, mut out, mut corners) = (vec![], vec![], vec![]);
    for (k, (high, broad, deep)) in rings.into_iter().enumerate() {
        for step in 0..=AROUND {
            let (sin, cos) = (TAU * step as f32 / AROUND as f32).sin_cos();
            at.push([sin * broad, high, cos * deep]);
            out.push([sin, 0.0, cos]);
            if step < AROUND && k + 1 < rings.len() {
                let here = k as u32 * (AROUND + 1) + step;
                let over = here + AROUND + 1;
                corners.extend([here, here + 1, over, here + 1, over + 1, over]);
            }
        }
    }
    let uvs = vec![[0.0_f32; 2]; at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, out)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(corners))
}

/// The left hand of `scripts/figures/lantern_hand.py`, shut round the grip.
pub fn hand_mesh() -> Mesh {
    hands::hand_of(include_bytes!("../../assets/figures/lantern_hand.bin"), 8)
}

// ----------------------------------------------------------------------------- pictures

fn picture(size: [u32; 2], pixel: impl Fn(Vec2) -> [f32; 4]) -> Image {
    let [wide, high] = size;
    let pixels = (0..wide * high)
        .flat_map(|k| {
            let at = Vec2::new((k % wide) as f32 + 0.5, (k / wide) as f32 + 0.5);
            pixel(at / Vec2::new(wide as f32, high as f32))
                .map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8)
        })
        .collect();
    Image::new(
        Extent3d {
            width: wide,
            height: high,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// The grain of a sheet of horn: long streaks with clouds in them, from 0 to 1.
fn grain(at: Vec2) -> f32 {
    let wave = |x: f32, y: f32| (x + 1.7 * (y * 1.3).sin()).sin();
    let streaks = wave(at.x * 31.0 + 2.0 * (at.y * 4.0).sin(), at.y * 5.0);
    let clouds = wave(at.x * 9.0 + 0.7, at.y * 11.0) * wave(at.y * 7.0, at.x * 6.0 + 2.0);
    (0.5 + 0.22 * streaks + 0.28 * clouds).clamp(0.0, 1.0)
}

/// A sheet of horn with the flame behind it: a soft bright core where that is, and amber out to a dark
/// rim. Nobody sees the flame itself, which is why it looks like horn and not like glass.
pub fn horn_image() -> Image {
    picture([64, 96], |uv| {
        let core = (uv - Vec2::new(0.5, 0.535)) * Vec2::new(1.0, 1.35);
        let far = core.length();
        let flame = (-(core * Vec2::new(7.5, 3.9)).length_squared()).exp();
        let glow = (-(far * 2.3).powi(2)).exp();
        let rim = (uv.x * (1.0 - uv.x) * 4.0).powf(0.35) * (uv.y * (1.0 - uv.y) * 4.0).powf(0.22);
        let horn = 0.80 + 0.20 * grain(uv);
        // Soot gathers at the top, over the flame.
        let soot = 1.0 - 0.45 * (1.0 - uv.y * 5.0).clamp(0.0, 1.0);
        let light = (0.33 + 0.67 * glow) * rim * horn * soot;
        [
            light + flame,
            (0.66 + 0.16 * glow) * light + flame * 0.92,
            (0.30 + 0.17 * glow) * light + flame * 0.70,
            1.0,
        ]
    })
}

/// The same sheet of horn with no light behind it.
pub fn dull_horn_image() -> Image {
    picture([64, 96], |uv| {
        let horn = 0.62 + 0.38 * grain(uv);
        [horn, horn * 0.86, horn * 0.62, 1.0]
    })
}

/// A soft glow: the air round a lantern.
pub fn halo_image() -> Image {
    picture([64, 64], |uv| {
        let r2 = (2.0 * uv - 1.0).length_squared();
        let light = (1.0 - r2).max(0.0).powi(2) / (1.0 + 11.0 * r2);
        [1.0, 1.0, 1.0, light]
    })
}

// --------------------------------------------------------------------------- materials

pub fn iron_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.235, 0.165, 0.105),
        metallic: 0.55,
        perceptual_roughness: 0.56,
        ..default()
    }
}

pub fn leather_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.27, 0.155, 0.085),
        perceptual_roughness: 0.78,
        reflectance: 0.25,
        ..default()
    }
}

pub fn horn_material(lit: Handle<Image>, dull: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.62, 0.50, 0.30),
        base_color_texture: Some(dull),
        emissive: LinearRgba::BLACK,
        emissive_texture: Some(lit),
        perceptual_roughness: 0.42,
        ..default()
    }
}

pub fn vent_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        ..default()
    }
}

pub fn halo_material(soft: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        base_color_texture: Some(soft),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    }
}

pub fn drop_material() -> StandardMaterial {
    StandardMaterial {
        alpha_mode: AlphaMode::Add,
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    }
}

/// How the panes shine with a flame so strong behind them, or only a red wick.
pub fn horn_glow(power: f32, ember: f32) -> LinearRgba {
    let p = power.max(0.0);
    let flame = LinearRgba::rgb(2.9 * p, 2.0 * p.powf(1.25), 1.15 * p.powf(1.6));
    let wick = LinearRgba::rgb(0.10, 0.012, 0.002) * ember;
    (flame + wick).with_alpha(1.0)
}

// ------------------------------------------------------------------------------- light

/// The lumens of the flame at its best. The camera is set for the day (EV100 12.8), so a lantern takes
/// a good many to be seen at all.
pub const LUMENS: f32 = 6_000_000.0;
/// How far it reaches.
pub const RANGE_M: f32 = 17.0;

/// So much of its light comes back from walls and ground to where its shadows fall. One light more
/// without shadows does for that, as nothing else in the city throws light back.
pub const THROWN_BACK: f32 = 0.065;

/// The light that comes back.
pub fn fill_light() -> PointLight {
    PointLight {
        intensity: 0.0,
        range: RANGE_M * 0.6,
        radius: 0.0,
        ..default()
    }
}

pub fn light(shadows: bool) -> PointLight {
    PointLight {
        color: Color::WHITE,
        intensity: 0.0,
        range: RANGE_M,
        radius: 0.05,
        shadow_maps_enabled: shadows,
        contact_shadows_enabled: false,
        shadow_map_near_z: 0.02,
        ..default()
    }
}

/// The light that falls on the hand and on the iron, in lumens where the lantern is as big as it is.
/// The roof keeps most of it from them, and a hand so near a flame would be all white.
pub const ON_THE_HAND: f32 = 110_000.0;
/// Nothing in the city is so near the eye.
pub const NEAR_RANGE_M: f32 = 0.34;

/// Half the breadth of the glow in the air round a flame so strong, in metres, and how bright it is.
pub fn halo(power: f32, fog: f32, rain: f32) -> (f32, f32) {
    let thick = (fog + 0.25 * rain).clamp(0.0, 1.0);
    (0.26 + 1.25 * thick, power * (0.05 + 0.42 * thick))
}

/// What the light sees of the city, and what it alone sees.
pub fn sees() -> RenderLayers {
    RenderLayers::from_layers(&[0, ITS_OWN])
}

/// Something that is there for the light of the lantern and for nobody's eyes.
pub fn only_for_the_light() -> impl Bundle {
    (RenderLayers::layer(ITS_OWN), NotShadowReceiver)
}

/// The light never comes nearer the eye than this share of the arm's length: what is seen of the lantern
/// would be before it, and be lit from behind one's back. Whoever stands right before a wall still has the
/// light on their own side of it.
pub const LEAST_REACH: f32 = 0.50;

/// The eye narrows when a wall comes close to the lantern. `near` is how far off the nearest one is.
pub fn dazzle(near: f32) -> f32 {
    let t = ((near - 0.05) / 1.35).clamp(0.0, 1.0);
    0.10 + 0.90 * t * (2.0 - t)
}

/// From so far off the light of the lantern is right for a face, and nearer than that the eye narrows
/// for it. A white face has no features.
pub const FACE_M: f32 = 1.8;

/// How much the eye lets in when a face is so far from the wick. `ahead` is how much one looks at
/// it, from 0 to 1. A face close by is still somewhat lighter than one further off.
pub fn dazzle_of_a_face(far: f32, ahead: f32) -> f32 {
    1.0 + ((far.max(0.6) / FACE_M).min(1.0).powf(1.6) - 1.0) * ahead
}

/// A lantern on the ground is so near it that this much of its light is enough.
pub const ON_THE_GROUND: f32 = 0.85;

/// What is held before the eye throws no shadow.
pub fn before_the_eye() -> impl Bundle {
    (NotShadowCaster, Visibility::Inherited)
}

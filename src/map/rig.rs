//! The parchment in the player's hands: its shape, the hands, the finger and what lies on it
//! (`features/implemented/fysisk_karta.md`). Forms and poses alone. What they do is in [`super::held`].
//!
//! Everything hangs under the camera in natural sizes, metres from the eye, and is then drawn
//! together towards the eye by [`SCALE`]. That changes nothing in the picture, and keeps the sheet
//! out of a wall that the player stands against.
//!
//! The sheet has a frame of its own: its middle, X to the right along it, Y up along it and Z out
//! of it towards the reader. A place on it is `uv`, from the upper left corner to the lower right.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat},
};

/// The piece of the plan that is drawn on the sheet: left, top, right and bottom, in metres of
/// the plan, which has -z to the right and +x down. The same four are in `scripts/draw_hand_map.py`.
pub const PLAN: [f32; 4] = [-420.0, -452.0, 550.0, 396.75];
/// The size of the sheet in metres.
pub const SHEET: Vec2 = Vec2::new(0.60, 0.60 * (PLAN[3] - PLAN[1]) / (PLAN[2] - PLAN[0]));
/// How much everything is drawn together towards the eye.
pub const SCALE: f32 = 0.46;
/// The camera looks down over the sheet by this much from straight ahead.
pub const LOOK_DOWN: f32 = -20.0_f32.to_radians();

/// The tangent of half the camera's upright field of view, 70°.
pub const HALF_VIEW: f32 = 0.700_207_5;
/// Where the upper and the lower edge of the sheet are in the picture at rest, in halves of its height:
/// below a face a couple of metres off, and above the lower edge of the picture.
const REST_TOP: f32 = 0.36;
const REST_BOTTOM: f32 = -0.99;
const REST_LEAN: f32 = 0.50;
/// Held close, a tenth of the city fills the picture.
const CLOSE_M: f32 = 0.270;
const CLOSE_LEAN: f32 = 0.16;

const HANDS: &[u8] = include_bytes!("../../assets/figures/map_hands.bin");

// ------------------------------------------------------------------------------ places

/// A place in the world on the sheet.
pub fn uv_of(x: f32, z: f32) -> Vec2 {
    Vec2::new(
        (-z - PLAN[0]) / (PLAN[2] - PLAN[0]),
        (x - PLAN[1]) / (PLAN[3] - PLAN[1]),
    )
}

/// A place on the sheet in the world, as (x, z).
pub fn place_of(uv: Vec2) -> (f32, f32) {
    (
        PLAN[1] + uv.y * (PLAN[3] - PLAN[1]),
        -(PLAN[0] + uv.x * (PLAN[2] - PLAN[0])),
    )
}

/// How high the sheet stands over its own plane. It is bent a little the long way, which keeps it
/// stiff, has creases where it was folded, and a corner that will not lie down.
fn swell(uv: Vec2) -> f32 {
    let fold = |at: f32, parts: f32| {
        let t = (at * parts).rem_euclid(2.0);
        0.5 - (t - 1.0).abs()
    };
    let bend = -0.085 * (uv.x - 0.46).powi(2);
    let droop = -0.022 * (1.0 - uv.y).powi(3);
    let corner = (uv.x + uv.y - 1.70).max(0.0);
    bend + droop + 0.0045 * fold(uv.x, 4.0) + 0.0035 * fold(uv.y, 3.0) + 0.26 * corner * corner
}

/// A place on the sheet in the sheet's frame.
pub fn on_sheet(uv: Vec2) -> Vec3 {
    Vec3::new((uv.x - 0.5) * SHEET.x, (0.5 - uv.y) * SHEET.y, swell(uv))
}

/// The way straight out of the sheet there.
pub fn out_of_sheet(uv: Vec2) -> Vec3 {
    const E: f32 = 0.012;
    let along = on_sheet(uv + Vec2::X * E) - on_sheet(uv - Vec2::X * E);
    let up = on_sheet(uv - Vec2::Y * E) - on_sheet(uv + Vec2::Y * E);
    along.cross(up).normalize()
}

/// A thing that lies on the sheet there, `over` it, turned so far anticlockwise. Its own Z stands out of the sheet.
pub fn lying(uv: Vec2, over: f32, turn: f32) -> Transform {
    let out = out_of_sheet(uv);
    Transform::from_translation(on_sheet(uv) + out * over)
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, out) * Quat::from_rotation_z(turn))
}

// ------------------------------------------------------------------------------- poses

/// The sheet before the eye. `near` is from 0, where all of it is in the lower part of the picture,
/// to 1, close to the eye. What does not go into the picture then moves with the finger at `uv`.
pub fn sheet_pose(near: f32, uv: Vec2, aspect: f32) -> Transform {
    let near = near.clamp(0.0, 1.0);
    let (top, bottom) = (REST_TOP * HALF_VIEW, REST_BOTTOM * HALF_VIEW);
    // So far off, and so far down, that the two edges are seen where they are to be.
    let (sin, cos) = REST_LEAN.sin_cos();
    let (rise, back) = (SHEET.y / 2.0 * cos, SHEET.y / 2.0 * sin);
    let rest = (2.0 * rise - top * back - bottom * back) / (top - bottom);
    let low = top * (rest + back) - rise;
    // The eye takes steps by their share, and not by the metre.
    let away = rest * (CLOSE_M / rest).powf(near);
    let ease = near * near * (3.0 - 2.0 * near);
    let lean = REST_LEAN.lerp(CLOSE_LEAN, ease);
    let finger = Vec2::new(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y).clamp(Vec2::NEG_ONE, Vec2::ONE);
    // The lower edge leans towards the eye, and less of it is seen.
    let there = away + finger.y * SHEET.y / 2.0 * lean.sin();
    let seen = Vec2::new(aspect, 1.0) * HALF_VIEW * there * 0.93;
    let half = SHEET / 2.0 * Vec2::new(1.0, lean.cos());
    let over = (half - seen).max(Vec2::ZERO) * Vec2::new(1.0, ease);
    let middle = Vec2::new(0.0, low * (1.0 - ease)) - finger * over;
    // On the way there what is pointed at is kept in the picture too.
    let at = middle + finger * half;
    let middle = middle + at.clamp(-seen, seen) - at;
    Transform::from_xyz(middle.x, middle.y, -away).with_rotation(Quat::from_rotation_x(-lean))
}

/// The pointing hand in the sheet's frame, with the tip of its forefinger so far `over` the place.
pub fn pointing_pose(uv: Vec2, over: f32, tip: Vec3) -> Transform {
    // The elbow is down to the right and stays there, more or less.
    let elbow = Vec3::new(0.34, -0.66, 0.30);
    reaching(uv, over, tip, elbow, 0.34)
}

/// The shade that a hand with its fingertip so far `over` the place has under it: one along the finger
/// and one under the fist. Where each lies, its length and breadth in metres, and how it is turned,
/// for [`lay_spot`].
pub fn shades(uv: Vec2, over: f32, hand: &Transform) -> [(Vec2, Vec2, f32); 2] {
    let way = (hand.rotation * Vec3::Y).xy().normalize_or(Vec2::Y);
    // The light comes from above and a little from the left, as in any picture.
    let aside = Vec2::new(0.006, -0.008) + Vec2::new(0.5, -0.6) * over;
    let soft = 1.0 + over * 12.0;
    [(0.022, 0.085, 0.036), (0.098, 0.150, 0.118)].map(|(along, long, broad)| {
        let at = uv + (way * along + aside) / SHEET * Vec2::new(1.0, -1.0);
        (at, Vec2::new(long, broad) * soft, way.to_angle())
    })
}

/// A hand whose forefinger has its tip there and whose arm comes from `elbow`. Seen from the sheet
/// the finger goes `steep` into it for each part that it goes along it.
fn reaching(uv: Vec2, over: f32, tip: Vec3, elbow: Vec3, steep: f32) -> Transform {
    let at = on_sheet(uv) + out_of_sheet(uv) * over;
    let way = (at - elbow).with_z(0.0).normalize_or(Vec3::Y);
    let fingers = (way - Vec3::Z * steep).normalize();
    let back = Vec3::Z.reject_from_normalized(fingers).normalize();
    // The fingers along -Y and the back of the hand along +Z.
    let turn = Mat3::from_cols((-fingers).cross(back), -fingers, back);
    let rotation = Quat::from_mat3(&turn);
    Transform::from_translation(at - rotation * tip).with_rotation(rotation)
}

/// Somebody else's arm, from their shoulder to a place on the sheet. All in the sheet's frame.
pub struct TheirArm {
    pub hand: Transform,
    /// The sleeve from the wrist to where the arm bends, beyond the upper edge.
    pub forearm: Transform,
    /// [`upper_arm_mesh`], from there to the shoulder.
    pub upper: Transform,
    /// It is the left hand: the right one seen in a mirror.
    pub left: bool,
}

/// Whether whoever points at this place does it with their left hand. It is the one that does not
/// have to cross the sheet, for they stand on the other side of it.
pub fn with_the_left(uv: Vec2) -> bool {
    uv.x > 0.5
}

/// Somebody else's finger on the sheet, `over` it. `shoulder` is where theirs is, from the eye and in
/// the rig's own metres, `sheet` is how the sheet is held, `tip` is [`fingertip`], and `left` tells which
/// hand it is ([`with_the_left`]).
pub fn answering_pose(
    uv: Vec2,
    over: f32,
    tip: Vec3,
    sheet: &Transform,
    shoulder: Vec3,
    left: bool,
) -> TheirArm {
    const OVER_THE_EDGE: f32 = 0.058;
    let tip = if left {
        tip * Vec3::new(-1.0, 1.0, 1.0)
    } else {
        tip
    };
    let into = sheet.compute_affine().inverse();
    let (eye, shoulder) = (
        Vec3::from(into.translation),
        into.transform_point3(shoulder),
    );
    let top = SHEET.y / 2.0;
    // Where the shoulder is seen, as a place in the plane of the sheet: in the picture the arm is straight.
    let way: Vec3 = shoulder - eye;
    let seen = eye + way * ((OVER_THE_EDGE - eye.z) / way.z.min(-0.01));
    let seen = Vec3::new(
        seen.x.clamp(-0.55, 0.55),
        seen.y.max(top + 0.08),
        OVER_THE_EDGE,
    );
    let hand = reaching(uv, over, tip, seen, 0.45);
    let wrist = hand.translation;
    let share = ((top + 0.005 - wrist.y) / (seen.y - wrist.y)).clamp(0.0, 1.0);
    let mut bend = wrist.lerp(seen, share);
    if bend.distance(wrist) < 0.10 {
        bend = wrist + (shoulder - wrist).normalize() * 0.10;
    }
    let along = |from: Vec3, to: Vec3, long: f32, wide: f32| {
        Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, (to - from).normalize()))
            .with_scale(Vec3::new(wide, from.distance(to) / long, wide))
    };
    TheirArm {
        hand,
        forearm: along(wrist, bend, SLEEVE_M, 1.0),
        upper: along(bend, shoulder, 1.0, 0.060),
        left,
    }
}

/// The hand under the left edge, with the thumb on the sheet.
pub fn holding_pose() -> Transform {
    // The fingers go in under the sheet, up a little and away from it, and the palm looks at the reader.
    let out = out_of_sheet(Vec2::new(0.08, 0.62));
    let along = Vec3::new(0.93, 0.36, 0.0)
        .reject_from_normalized(out)
        .normalize();
    let (sin, cos) = 0.20_f32.sin_cos();
    let fingers = along * cos - out * sin;
    let back = -(out * cos + along * sin);
    let turn = Mat3::from_cols((-fingers).cross(back), -fingers, back);
    let rotation = Quat::from_mat3(&turn);
    // The gap between the thumb and the fingers, from the wrist, is where the edge is.
    let gap = Vec3::new(0.012, -0.050, -0.021);
    Transform::from_translation(on_sheet(Vec2::new(0.0, 0.62)) - rotation * gap)
        .with_rotation(rotation)
}

// ------------------------------------------------------------------------------ meshes

fn mesh(
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
) -> Mesh {
    let flat = |v: Vec<Vec3>| v.into_iter().map(|v| v.to_array()).collect::<Vec<_>>();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, flat(positions))
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, flat(normals))
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        uvs.into_iter().map(|v| v.to_array()).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// The corners of a net with so many rows and columns.
fn net(rows: u32, columns: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for r in 0..rows - 1 {
        for c in 0..columns - 1 {
            let at = r * columns + c;
            out.extend([
                at,
                at + columns,
                at + 1,
                at + 1,
                at + columns,
                at + columns + 1,
            ]);
        }
    }
    out
}

/// The sheet, as `swell` has it and with an edge that nobody has cut with a ruler.
pub fn parchment_mesh() -> Mesh {
    // Both are multiples of the folds, so that a crease is sharp.
    const ACROSS: u32 = 48;
    const DOWN: u32 = 42;
    let ragged = |t: f32, seed: f32| {
        0.0016 * ((t * 23.0 + seed).sin() + (t * 51.0 + 2.0 * seed).sin() * 0.7)
    };
    let (mut at, mut out, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    for row in 0..=DOWN {
        for column in 0..=ACROSS {
            let uv = Vec2::new(column as f32 / ACROSS as f32, row as f32 / DOWN as f32);
            let mut place = on_sheet(uv);
            match column {
                0 => place.x += ragged(uv.y, 1.0),
                ACROSS => place.x += ragged(uv.y, 4.0),
                _ => {}
            }
            match row {
                0 => place.y += ragged(uv.x, 7.0),
                DOWN => place.y += ragged(uv.x, 9.0),
                _ => {}
            }
            at.push(place);
            out.push(out_of_sheet(uv.clamp(Vec2::splat(0.02), Vec2::splat(0.98))));
            uvs.push(uv);
        }
    }
    let white = vec![[1.0; 4]; at.len()];
    mesh(at, out, uvs, white, net(DOWN + 1, ACROSS + 1))
}

/// One of the two hands of `scripts/figures/map_hands.py`: the right one, which points, or the left
/// one, which holds the sheet. Metres from the wrist.
pub fn hand_mesh(points: bool) -> Mesh {
    let word = |at: usize| u32::from_le_bytes(HANDS[at..at + 4].try_into().unwrap());
    let first = 8;
    if points {
        return hand_of(HANDS, first);
    }
    let passed = 8 + word(first) as usize * 36 + word(first + 4) as usize * 4;
    hand_of(HANDS, first + passed)
}

/// The hand that begins at byte `at` of a file with hands in it. The lantern's is in a file of its own.
pub fn hand_of(file: &[u8], at: usize) -> Mesh {
    let word = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    let real = |at: usize| f32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    let (count, indices) = (word(at) as usize, word(at + 4) as usize);
    let rows = at + 8;
    let value = |row: usize, k: usize| real(rows + row * 36 + k * 4);
    let three = |k: usize| {
        (0..count)
            .map(|row| Vec3::new(value(row, k), value(row, k + 1), value(row, k + 2)))
            .collect()
    };
    let uvs = (0..count).map(|row| Vec2::new(value(row, 6), value(row, 7)));
    let shade = (0..count).map(|row| {
        let shade = value(row, 8);
        [shade, shade * 0.97, shade * 0.95, 1.0]
    });
    let corners = rows + count * 36;
    mesh(
        three(0),
        three(3),
        uvs.collect(),
        shade.collect(),
        (0..indices).map(|k| word(corners + k * 4)).collect(),
    )
}

/// Where the pad of the forefinger of the pointing hand is, from its wrist.
pub fn fingertip() -> Vec3 {
    let mesh = hand_mesh(true);
    let points = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|points| points.as_float3())
        .expect("a hand has corners");
    let low = points
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .expect("a hand has corners");
    Vec3::from(*low) + Vec3::new(0.0, 0.0025, -0.0035)
}

/// A hand seen in a mirror.
pub fn mirrored(mut mesh: Mesh) -> Mesh {
    for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(values)) =
            mesh.attribute_mut(attribute)
        {
            values.iter_mut().for_each(|v| v[0] = -v[0]);
        }
    }
    if let Some(Indices::U32(indices)) = mesh.indices_mut() {
        indices.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    }
    mesh
}

/// The length of [`sleeve_mesh`] to the elbow.
const SLEEVE_M: f32 = 0.450;

/// A sleeve from the wrist back along the arm, +Y: cloth in folds, and wider towards the elbow.
/// `cuff` is the edge of the shirt that looks out of it instead.
pub fn sleeve_mesh(cuff: bool) -> Mesh {
    let stations: &[(f32, f32)] = if cuff {
        &[
            (-0.001, 0.0330),
            (0.003, 0.0362),
            (0.012, 0.0370),
            (0.045, 0.0360),
        ]
    } else {
        &[
            (0.014, 0.0395),
            (0.016, 0.0440),
            (0.022, 0.0455),
            (0.050, 0.0450),
            (0.080, 0.0490),
            (0.105, 0.0475),
            (0.140, 0.0535),
            (0.170, 0.0520),
            (0.215, 0.0585),
            (0.250, 0.0580),
            (0.320, 0.0640),
            (0.440, 0.0680),
            // Round the elbow, which only somebody else's arm shows.
            (0.462, 0.0640),
            (0.480, 0.0500),
            (0.490, 0.0300),
            (0.494, 0.0),
        ]
    };
    tube(stations, !cuff)
}

/// From the bend of somebody's arm to their shoulder, a metre off, and twice as broad there: it is
/// drawn together towards the eye with the rest, and the shoulder is where it is in the world.
pub fn upper_arm_mesh() -> Mesh {
    let round = [(-0.014, 0.0), (-0.012, 0.50), (-0.007, 0.85)];
    let on = [
        0.0, 0.02, 0.05, 0.09, 0.14, 0.20, 0.30, 0.45, 0.65, 0.85, 1.0,
    ];
    let on = on.map(|along: f32| (along, 1.0 + 0.9 * along));
    tube(&[&round[..], &on[..]].concat(), true)
}

/// A tube of cloth along +Y, of the widths that it has so far along it.
fn tube(stations: &[(f32, f32)], folds: bool) -> Mesh {
    const AROUND: u32 = 20;
    let (mut at, mut uvs, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    for (k, &(along, radius)) in stations.iter().enumerate() {
        for step in 0..=AROUND {
            let angle = TAU * step as f32 / AROUND as f32;
            let fold = if !folds {
                0.02 * (angle * 5.0).sin()
            } else {
                // The folds run aslant round the arm.
                0.055 * (angle * 2.0 + along * 46.0).sin()
                    + 0.03 * (angle * 3.0 - along * 71.0).sin()
            };
            let r = radius * (1.0 + fold);
            let place = Vec3::new(angle.sin() * r, along, angle.cos() * r * 0.86);
            at.push(place);
            uvs.push(Vec2::new(step as f32 / AROUND as f32 * 2.0, along * 8.0));
            let first = if folds && k < 2 { 0.62 } else { 1.0 };
            let shade = first * (1.0 + 3.2 * fold).clamp(0.6, 1.25);
            colors.push([shade, shade, shade, 1.0]);
        }
    }
    let (rows, columns) = (stations.len() as u32, AROUND + 1);
    let indices: Vec<u32> = net(rows, columns)
        .chunks_exact(3)
        .flat_map(|t| [t[0], t[2], t[1]])
        .collect();
    let mut normals = vec![Vec3::ZERO; at.len()];
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
        let normal = (at[b] - at[a]).cross(at[c] - at[a]);
        for i in [a, b, c] {
            normals[i] += normal;
        }
    }
    // The seam is one line of cloth.
    for row in 0..rows as usize {
        let (first, last) = (row * columns as usize, (row + 1) * columns as usize - 1);
        let both = normals[first] + normals[last];
        (normals[first], normals[last]) = (both, both);
    }
    let normals = normals.into_iter().map(|n| n.normalize_or(Vec3::Y));
    mesh(at, normals.collect(), uvs, colors, indices)
}

/// A flat form on the sheet with a rim round it: closed, anticlockwise from above, and seen from its middle.
fn flat_form(outline: &[Vec2], rim: f32, fill: [f32; 4], edge: [f32; 4]) -> Mesh {
    let (mut at, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for (share, colour, height) in [(1.0 + rim, edge, 0.0), (1.0, fill, 0.0004)] {
        let first = at.len() as u32;
        at.push(Vec3::new(0.0, 0.0, height));
        at.extend(outline.iter().map(|p| (*p * share).extend(height)));
        colors.resize(at.len(), colour);
        let corners = outline.len() as u32;
        for k in 0..corners {
            indices.extend([first, first + 1 + k, first + 1 + (k + 1) % corners]);
        }
    }
    let count = at.len();
    mesh(
        at,
        vec![Vec3::Z; count],
        vec![Vec2::ZERO; count],
        colors,
        indices,
    )
}

const CREAM: [f32; 4] = [0.95, 0.88, 0.70, 1.0];
const RED: [f32; 4] = [0.44, 0.020, 0.015, 1.0];

/// The player on the sheet: a drop that points the way they look, +Y.
pub fn arrow_mesh() -> Mesh {
    let round = (0..=20).map(|k| {
        let angle = (-210.0 + 240.0 * k as f32 / 20.0_f32).to_radians();
        Vec2::new(angle.cos(), angle.sin()) * 0.0072
    });
    let outline: Vec<Vec2> = round.chain([Vec2::new(0.0, 0.0175)]).collect();
    flat_form(&outline, 0.30, RED, CREAM)
}

/// The ring round a place that somebody points back at.
pub fn ring_mesh() -> Mesh {
    const AROUND: u32 = 40;
    let (mut at, mut colors) = (Vec::new(), Vec::new());
    for (radius, colour) in [
        (0.0130, CREAM),
        (0.0144, CREAM),
        (0.0144, RED),
        (0.0180, RED),
        (0.0180, CREAM),
        (0.0192, CREAM),
    ] {
        for step in 0..=AROUND {
            let angle = TAU * step as f32 / AROUND as f32;
            // Drawn by hand, and so not quite round.
            let r = radius * (1.0 + 0.03 * (angle * 2.0 + 0.6).sin());
            at.push(Vec3::new(angle.cos() * r, angle.sin() * r, 0.0));
            colors.push(colour);
        }
    }
    let count = at.len();
    let columns = AROUND + 1;
    let indices = net(6, columns)
        .chunks_exact(3)
        .flat_map(|t| [t[0], t[1], t[2]])
        .collect();
    mesh(
        at,
        vec![Vec3::Z; count],
        vec![Vec2::ZERO; count],
        colors,
        indices,
    )
}

/// The small piece of turned wood that stands where somebody has promised to be.
pub fn piece_mesh() -> Mesh {
    const AROUND: u32 = 18;
    // Its outline from the foot up, and how dark the wood is there.
    let outline = [
        (0.0, 0.0, 0.5),
        (0.0092, 0.0, 0.5),
        (0.0094, 0.0022, 0.95),
        (0.0078, 0.0040, 0.8),
        (0.0046, 0.0062, 0.75),
        (0.0036, 0.0120, 0.9),
        (0.0052, 0.0142, 0.7),
        (0.0040, 0.0158, 0.9),
        (0.0062, 0.0190, 1.05),
        (0.0066, 0.0222, 1.1),
        (0.0050, 0.0256, 1.15),
        (0.0, 0.0268, 1.15),
    ];
    let (mut at, mut normals, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    for (k, &(radius, high, shade)) in outline.iter().enumerate() {
        let before = outline[k.saturating_sub(1)];
        let after = outline[(k + 1).min(outline.len() - 1)];
        let slope = Vec2::new(after.1 - before.1, before.0 - after.0).normalize_or(Vec2::Y);
        for step in 0..=AROUND {
            let (sin, cos) = (TAU * step as f32 / AROUND as f32).sin_cos();
            at.push(Vec3::new(cos * radius, sin * radius, high));
            normals.push(Vec3::new(cos * slope.x, sin * slope.x, slope.y));
            colors.push([0.42 * shade, 0.055 * shade, 0.035 * shade, 1.0]);
        }
    }
    let count = at.len();
    let indices = net(outline.len() as u32, AROUND + 1)
        .chunks_exact(3)
        .flat_map(|t| [t[0], t[2], t[1]])
        .collect();
    mesh(at, normals, vec![Vec2::ZERO; count], colors, indices)
}

/// The corners of a spot each way.
const SPOT: u32 = 9;

/// A spot for [`blot_image`] that lies on the sheet and is bent as it is, so long and broad and turned
/// so far anticlockwise. What would hang over the edge is pushed in from it.
pub fn spot_mesh(uv: Vec2, size: Vec2, turn: f32) -> Mesh {
    let (at, out) = spot(uv, size, turn);
    let uvs = corners_of_a_spot().map(|corner| corner + 0.5).collect();
    let white = vec![[1.0; 4]; at.len()];
    mesh(at, out, uvs, white, net(SPOT, SPOT))
}

/// Moves a [`spot_mesh`] there.
pub fn lay_spot(mesh: &mut Mesh, uv: Vec2, size: Vec2, turn: f32) {
    let (at, out) = spot(uv, size, turn);
    let flat = |v: Vec<Vec3>| v.into_iter().map(|v| v.to_array()).collect::<Vec<_>>();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, flat(at));
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, flat(out));
}

fn corners_of_a_spot() -> impl Iterator<Item = Vec2> {
    let share = |k: u32| k as f32 / (SPOT - 1) as f32 - 0.5;
    (0..SPOT * SPOT).map(move |k| Vec2::new(share(k % SPOT), -share(k / SPOT)))
}

fn spot(uv: Vec2, size: Vec2, turn: f32) -> (Vec<Vec3>, Vec<Vec3>) {
    let way = Vec2::from_angle(turn);
    let corners = corners_of_a_spot().map(|corner| {
        let aside = way.rotate(corner * size) / SHEET * Vec2::new(1.0, -1.0);
        let uv = (uv + aside).clamp(Vec2::splat(0.006), Vec2::splat(0.994));
        let out = out_of_sheet(uv);
        (on_sheet(uv) + out * 0.0014, out)
    });
    corners.unzip()
}

/// A soft round spot: a shadow, or a stain.
pub fn blot_image() -> Image {
    const N: u32 = 64;
    let pixels = (0..N * N).flat_map(|k| {
        let at = Vec2::new((k % N) as f32, (k / N) as f32) + 0.5 - N as f32 / 2.0;
        let t = (1.0 - at.length() / (N as f32 / 2.0)).clamp(0.0, 1.0);
        let soft = t * t * (3.0 - 2.0 * t);
        [255, 255, 255, (soft * 255.0) as u8]
    });
    Image::new(
        Extent3d {
            width: N,
            height: N,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

// --------------------------------------------------------------------------- materials

/// So little light the sheet has of its own, as a share of white in the finished picture: at night one
/// holds it to whatever light there is, and can just read it.
const OWN_LIGHT: f32 = 0.100;

pub fn parchment_material(picture: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        // Skin is not as white as the picture: the noon sun would wash the names off it.
        base_color: Color::srgb(0.84, 0.82, 0.78),
        base_color_texture: Some(picture.clone()),
        perceptual_roughness: 0.88,
        reflectance: 0.22,
        // Thin skin: with the sun behind it the light comes through.
        diffuse_transmission: 0.28,
        emissive: LinearRgba::rgb(OWN_LIGHT, OWN_LIGHT * 0.90, OWN_LIGHT * 0.72),
        emissive_texture: Some(picture),
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// What is painted in the corners of a mesh: the arrow, the ring and the pieces.
pub fn painted_material(own_light: bool) -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.55,
        reflectance: 0.35,
        emissive: if own_light {
            LinearRgba::rgb(0.05, 0.005, 0.003)
        } else {
            LinearRgba::BLACK
        },
        cull_mode: Some(Face::Back),
        ..default()
    }
}

pub fn skin_material(picture: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.93, 0.74, 0.62),
        base_color_texture: Some(picture),
        perceptual_roughness: 0.70,
        reflectance: 0.22,
        ..default()
    }
}

pub fn cloth_material(colour: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: colour,
        perceptual_roughness: 0.96,
        reflectance: 0.10,
        cull_mode: None,
        double_sided: true,
        ..default()
    }
}

/// A spot of a colour, soft at the edge, which the light falls on or not.
pub fn blot_material(soft: Handle<Image>, colour: Color, unlit: bool) -> StandardMaterial {
    StandardMaterial {
        base_color: colour,
        base_color_texture: Some(soft),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        unlit,
        ..default()
    }
}

/// Nothing that is held before the eye throws a shadow on the city.
pub fn before_the_eye() -> impl Bundle {
    (NotShadowCaster, Visibility::Inherited)
}

/// The shade that a hand throws on the sheet has no light of its own either.
pub fn without_shadow() -> impl Bundle {
    (NotShadowCaster, NotShadowReceiver, Visibility::Inherited)
}

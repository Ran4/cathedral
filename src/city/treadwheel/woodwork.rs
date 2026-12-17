//! One immutable batch per material and moving part, all in crane space.

use super::*;
use crate::city::{MeshData, add_dressed_stone, add_oriented_box, add_rope_ribbons};
use std::f32::consts::FRAC_PI_2;

pub(in crate::city) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    position: Vec3,
    angle: f32,
) {
    let crane = Crane::new(position, angle);
    for (part, name, mesh, material) in batches(materials) {
        let mut entity = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(mesh.into_mesh())),
            MeshMaterial3d(material.clone()),
            part.pose(&crane),
        ));
        if part != Part::Frame {
            entity.insert(part);
        }
    }
    commands.insert_resource(crane);
}

fn batches(m: &CityMaterials) -> [(Part, &'static str, MeshData, &Handle<StandardMaterial>); 10] {
    let mut frame = MeshData::default();
    let mut fittings = MeshData::default();
    let mut standing = hemp();
    gantry(&mut frame, &mut fittings, &mut standing);

    let mut wood = MeshData::default();
    let mut pins = MeshData::default();
    let mut coils = hemp();
    wheel(&mut wood, &mut pins, &mut coils);

    let mut line = hemp();
    add_rope_ribbons(&mut line, Vec3::ZERO, Vec3::NEG_Y, 0.027);
    let mut stone = MeshData::default();
    let mut sling = hemp();
    load(&mut stone, &mut sling);
    [
        (Part::Frame, "Yard crane", frame, &m.timber),
        (Part::Frame, "Crane journals and sheaves", fittings, &m.iron),
        (Part::Frame, "Crane running tackle", standing, &m.linen),
        (Part::Frame, "Mason's chips", chips(), &m.limestone),
        (Part::Wheel, "Coswald's treadwheel", wood, &m.timber),
        (Part::Wheel, "Treadwheel bolts and bands", pins, &m.iron),
        (Part::Wheel, "Windlass turns", coils, &m.linen),
        (Part::Line, "Crane fall", line, &m.linen),
        (Part::Load, "Dressed ashlar", stone, &m.limestone),
        (Part::Load, "Stone slings", sling, &m.linen),
    ]
}

fn hemp() -> MeshData {
    let mut mesh = MeshData::default();
    mesh.set_brush([0.55, 0.35, 0.16]);
    mesh
}

/// A timber with closed ends. All braces, planks and spokes lie in XY.
fn timber(mesh: &mut MeshData, a: Vec3, b: Vec3, width: f32, depth: f32) {
    let start = mesh.positions.len();
    let axis = b - a;
    let rotation = Quat::from_rotation_z(axis.y.atan2(axis.x));
    let half = Vec3::new(axis.length(), width, depth) * 0.5;
    add_oriented_box(mesh, Vec3::ZERO, half, Vec2::X);
    for p in &mut mesh.positions[start..] {
        *p = ((a + b) * 0.5 + rotation * Vec3::from_array(*p)).to_array();
    }
    for n in &mut mesh.normals[start..] {
        *n = (rotation * Vec3::from_array(*n)).to_array();
    }
}

/// Short cylinders on the Z axis, from a bolt head up to a pulley cheek.
fn drum(mesh: &mut MeshData, center: Vec3, radius: f32, length: f32) {
    let end = Vec3::Z * length * 0.5;
    for i in 0..16 {
        let point = |j| Vec2::from_angle(j as f32 * TAU / 16.0).extend(0.0) * radius;
        let (a, b) = (point(i), point(i + 1));
        let (lo, hi) = (center - end, center + end);
        mesh.quad(
            [lo + a, lo + b, hi + b, hi + a],
            a + b,
            [
                Vec2::ZERO,
                Vec2::X * 0.08,
                Vec2::new(0.08, length),
                Vec2::Y * length,
            ],
        );
        mesh.triangle([hi, hi + a, hi + b], [Vec2::ZERO, a.xy(), b.xy()], false);
        mesh.triangle([lo, lo + b, lo + a], [Vec2::ZERO, b.xy(), a.xy()], false);
    }
}

fn gantry(frame: &mut MeshData, iron: &mut MeshData, rope: &mut MeshData) {
    // Keep the original post, arm and reach. Box in both bearings, leaving
    // the front right side of the wheel open for the step up from the yard.
    timber(frame, Vec3::ZERO, Vec3::Y * 9.0, 0.75, 0.75);
    timber(
        frame,
        Vec3::new(-4.0, 8.0, 0.0),
        Vec3::new(4.0, 8.0, 0.0),
        0.55,
        0.55,
    );
    for side in [-1.0, 1.0] {
        timber(
            frame,
            Vec3::Y * 5.55,
            Vec3::new(side * 2.85, 7.94, 0.0),
            0.28,
            0.29,
        );
        timber(
            frame,
            Vec3::Y * 1.8,
            Vec3::new(side * 1.56, 0.09, 0.0),
            0.28,
            0.30,
        );
        let bearing = AXLE + Vec3::Z * (side * 0.75);
        let base = bearing.with_y(0.095);
        timber(frame, base, bearing, 0.23, 0.20);
        timber(
            frame,
            base - Vec3::X * 1.08,
            base + Vec3::X * 0.94,
            0.18,
            0.27,
        );
        timber(frame, base - Vec3::X, bearing - Vec3::Y * 0.60, 0.14, 0.15);
        drum(iron, bearing, 0.19, 0.22);
        for y in [0.34, 1.65] {
            timber(iron, base.with_y(y), base.with_y(y + 0.075), 0.245, 0.218);
        }
    }
    for y in [0.45, 5.42, 7.49, 8.53] {
        timber(iron, Vec3::Y * y, Vec3::Y * (y + 0.13), 0.77, 0.77);
    }
    for center in [GUIDE, SHEAVE] {
        drum(frame, center, DRUM_RADIUS, 0.10);
        for side in [-1.0, 1.0] {
            drum(iron, center + Vec3::Z * (0.068 * side), 0.235, 0.036);
        }
        drum(iron, center - Vec3::Z * 0.13, 0.067, 0.54);
    }

    // Internal common tangent: a clockwise turn seen from the open side
    // must wind the rope onto the underside of the drum, lifting the stone.
    let winch = AXLE.with_z(GUIDE.z);
    let span = GUIDE - winch;
    let turn = (2.0 * DRUM_RADIUS / span.length()).asin();
    let run = Quat::from_rotation_z(turn) * span.normalize();
    let offset = Vec3::new(run.y, -run.x, 0.0) * DRUM_RADIUS;
    add_rope_ribbons(rope, winch + offset, GUIDE - offset, 0.027);
    let top = Vec3::Y * DRUM_RADIUS;
    add_rope_ribbons(rope, GUIDE + top, SHEAVE + top, 0.027);
    for (center, from, to) in [
        (GUIDE, (-offset.y).atan2(-offset.x), FRAC_PI_2),
        (SHEAVE, FRAC_PI_2, 0.0),
    ] {
        let rim = |i| {
            let angle = from + (to - from) * (i as f32 / 6.0);
            center + Vec2::from_angle(angle).extend(0.0) * DRUM_RADIUS
        };
        for i in 0..6 {
            add_rope_ribbons(rope, rim(i), rim(i + 1), 0.027);
        }
    }
}

fn wheel(wood: &mut MeshData, iron: &mut MeshData, rope: &mut MeshData) {
    // Work in axle space. Wide sawn boards stand between two segmented
    // rims. Only the far rim is spoked, so the operator can step through.
    for i in 0..TREAD_COUNT {
        let angle = i as f32 * TREAD_ANGLE;
        let tangent = Vec2::from_angle(angle).extend(0.0);
        let ray = tangent.cross(Vec3::Z);
        let plank = ray * (TREAD_RADIUS + 0.026);
        let half = tangent * (TREAD_RADIUS * (TREAD_ANGLE * 0.5).tan() - 0.005);
        wood.set_brush([0.74 + (i * 13 % 9) as f32 * 0.06; 3]);
        timber(wood, plank - half, plank + half, 0.052, 1.06);
        for side in [-1.0, 1.0] {
            let rim = ray * 1.813 + Vec3::Z * (side * 0.56);
            let half = tangent * 0.186;
            wood.set_brush([1.45, 1.21, 0.94]);
            timber(wood, rim - half, rim + half, 0.17, 0.116);
            if i % 2 == 0 {
                drum(iron, rim + Vec3::Z * (side * 0.061), 0.029, 0.018);
            }
        }
        if i % 4 == 0 {
            let hub = Vec3::NEG_Z * 0.56;
            wood.set_brush(if i == 0 {
                [1.65, 1.41, 1.10]
            } else {
                [0.75; 3]
            });
            timber(wood, hub, hub + ray * 1.79, 0.105, 0.102);
        }
    }
    wood.reset_brush();
    drum(wood, Vec3::Z * 0.16, 0.118, 2.18);
    drum(wood, Vec3::NEG_Z * 0.56, 0.245, 0.21);
    let winding = Vec3::Z * (GUIDE.z - AXLE.z);
    drum(wood, winding, DRUM_RADIUS - 0.018, 0.30);
    for i in -2..=2 {
        drum(
            rope,
            winding + Vec3::Z * (i as f32 * 0.054),
            DRUM_RADIUS,
            0.047,
        );
    }
    for side in [-1.0, 1.0] {
        drum(iron, winding + Vec3::Z * (side * 0.154), 0.243, 0.034);
    }
    timber(
        iron,
        Vec3::new(-0.15, 0.0, 1.26),
        Vec3::new(0.15, 0.0, 1.26),
        0.05,
        0.045,
    );
}

fn load(stone: &mut MeshData, sling: &mut MeshData) {
    // Two loops go under the load, then converge on a single swivel.
    add_dressed_stone(stone, Vec3::Y * 0.36, Vec3::new(0.625, 0.36, 0.405));
    let knot = Vec3::Y * SLING_TOP;
    for x in [-0.38, 0.38] {
        let bottom = Vec3::new(x, -0.015, 0.0);
        let edge = Vec3::Z * 0.416;
        add_rope_ribbons(sling, bottom - edge, bottom + edge, 0.038);
        for side in [-1.0, 1.0] {
            let foot = bottom + edge * side;
            let shoulder = foot.with_y(0.735);
            add_rope_ribbons(sling, foot, shoulder, 0.038);
            add_rope_ribbons(sling, shoulder, knot, 0.032);
        }
    }
    drum(sling, knot, 0.065, 0.105);
}

fn chips() -> MeshData {
    let mut chips = MeshData::default();
    for i in 0..55 {
        let direction = Vec2::from_angle(i as f32 * 2.4);
        let r = 0.62 + (i * 17 % 31) as f32 * 0.028;
        let at = FALL.xz() + direction * r;
        let size = 0.026 + (i * 7 % 13) as f32 * 0.006;
        let half = Vec3::new(size, size * 0.31, size * 0.52);
        chips.set_brush([0.76 + (i % 7) as f32 * 0.065; 3]);
        add_oriented_box(
            &mut chips,
            Vec3::new(at.x, 0.02 + half.y, at.y),
            half,
            direction,
        );
    }
    chips
}

#[cfg(test)]
#[test]
fn each_board_has_a_walkable_face_and_the_rims_clear_the_yard() {
    let mut wood = MeshData::default();
    wheel(&mut wood, &mut MeshData::default(), &mut hemp());
    let mut faces = [false; TREAD_COUNT];
    for (p, n) in wood.positions.iter().zip(&wood.normals) {
        let p = Vec3::from_array(*p);
        let normal = Vec3::from_array(*n);
        assert!(p.xy().length() < AXLE.y - 0.02);
        if (p.z.abs() - 0.53).abs() > 0.001 {
            continue;
        }
        for (i, face) in faces.iter_mut().enumerate() {
            let tangent = Vec2::from_angle(i as f32 * TREAD_ANGLE);
            let inward = Vec2::new(-tangent.y, tangent.x);
            if normal.xy().dot(inward) > 0.999 && (p.xy().dot(inward) + TREAD_RADIUS).abs() < 0.001
            {
                *face = true;
            }
        }
    }
    assert!(faces.into_iter().all(|face| face));
}

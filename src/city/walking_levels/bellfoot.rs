//! The stone flight first seen from the square. A crosswalk at the twentieth
//! rise and a timber flight hung from the other wall make the watch landing
//! part of a circuit. The space in the middle stays open to the old lamps.

use super::{
    joinery::{Builder, at, beam, block, face, wrap},
    layout::{BELL, Floor, MID, PORCH, Run, Strip, WATCH},
    rails::Rail,
};
use crate::{
    city::{MeshData, add_mouth_arch},
    controller::CollisionWorld,
};
use bevy::math::{Vec2, Vec3, vec2, vec3};

pub(in crate::city) fn bellfoot(
    stone: &mut MeshData,
    boards: &mut MeshData,
    iron: &mut MeshData,
    collision_world: &mut CollisionWorld,
) {
    let mut b = Builder {
        stone,
        wood: boards,
        iron,
        world: collision_world,
        // The reused untextured tarred-door material is sRGB (0.075,0.045,
        // 0.028). Leave the recessed parts dark but bring out the cut ends.
        oak: [5.6, 4.7, 3.8],
    };
    mouth(&mut b);
    b.iron.set_brush([2.62, 2.45, 2.19]);
    for run in Run::BELL {
        b.steps(run);
        b.flight_rails(run);
    }
    let [crossing, walk, reveal] = BELL;
    crosswalk(&mut b, crossing);
    b.deck(walk, true);
    b.deck(reveal, true);
    support(&mut b);
    // Leave three breaks, one at the lower approach and one at each upper
    // flight. The cap of the stone cheek leads straight into the oak grip.
    for p in [
        Strip::rect(32.30, 38.95, -166.15, -166.),
        Strip::rect(34.45, 38.95, -168., -167.85),
    ] {
        b.rail(p, MID, Rail::Turn);
    }
    for p in [
        Strip::rect(32.15, 32.30, -168., -166.),
        Strip::rect(41.90, 42.05, -168., -166.),
    ] {
        b.rail(p, MID, Rail::Watch);
    }
    for p in [
        Strip::rect(34.45, 38.95, -174.87, -174.72),
        Strip::rect(32.15, 32.30, -176.50, -174.72),
        Strip::rect(32.30, 33.80, -176.50, -176.35),
        Strip::rect(41.90, 42.05, -176.25, -174.72),
    ] {
        b.rail(p, WATCH, Rail::Watch);
    }
    watch_panel(&mut b);
    b.reset();
}

/// Broad through stones at the foot and occasional two-piece repairs among
/// the three-piece rows. The most worn nosing lies on the main walking line.
pub(super) fn nosings(stone: &mut MeshData, p: Strip, bed: f32, top: f32, i: usize) {
    let split = (i * 3 + i / 3) % 7;
    let off = ((i * 5 + i / 2) % 9) as f32 * 0.014;
    let cuts = if i == 0 {
        [0., 1., 1., 1.]
    } else if split < 3 {
        let seam = if split == 1 { 0.62 - off } else { 0.29 + off };
        [0., seam, 1., 1.]
    } else {
        [0., 0.19 + off, 0.63 + off, 1.]
    };
    for (j, ends) in cuts.windows(2).enumerate() {
        if ends[0] == ends[1] {
            break;
        }
        let middle = ends[0] < 0.5 && ends[1] > 0.5;
        let tone = if middle { 0.94 } else { 0.78 } + ((i + 3 * j) % 5) as f32 * 0.032;
        stone.set_brush([tone, tone - 0.031, tone - 0.083]);
        let piece = p.slice(true, p.length(true) * ends[0], p.length(true) * ends[1]);
        let bevel = if middle { 0.018 + off * 0.06 } else { 0.009 };
        block(stone, piece, bed, top, bevel);
    }
}

/// The outside stair is visible from the street on both sides and underneath.
/// Keep the full soffit, the little rebate under the plank and both end cuts.
pub(super) fn return_tread(b: &mut Builder<'_>, tread: Floor, i: usize, grain: f32) {
    let p = tread.plan;
    let bed = tread.y - 0.085;
    let layer = |y| p.corners().map(|q| at(q, y));
    let inset = |cut: f32, y| {
        p.slice(true, cut, p.length(true) - cut)
            .slice(false, cut, p.length(false) - cut)
            .corners()
            .map(|q| at(q, y))
    };
    b.oak_tint(0.65 + grain);
    let foot = layer(tread.bottom);
    let shoulder = layer(bed - 0.005);
    face(b.wood, foot, 0.63);
    wrap(b.wood, foot, shoulder, 0.86);
    // The full underside of the plank closes the inset top of the riser.
    wrap(b.wood, shoulder, inset(0.005, bed), 1.14);

    // The next riser (or the stone landing) starts only 10 mm below the
    // bed. Omit just the buried upright face, never the bevel above it.
    let next = if i + 1 == Run::Outside.count() {
        BELL[1]
    } else {
        Run::Outside.tread(i + 1)
    };
    let rim_y = tread.y - 0.012;
    let backed = p.skew == 0.
        && next.plan.skew == 0.
        && next.plan.z1 == p.z0
        && next.plan.x0 <= p.x0
        && next.plan.x1 >= p.x1
        && next.bottom <= bed
        && next.y - 0.10 >= rim_y;
    b.oak_tint(1.33 - grain);
    let sole = layer(bed);
    let rim = layer(rim_y);
    let top = inset(0.012, tread.y);
    face(b.wood, sole, 0.63);
    for j in 0..4 {
        let k = (j + 1) % 4;
        if j != 0 || !backed {
            // The first board presents its broad cut face to the crosswalk.
            let shade = if j == 2 && i == 0 { 1.12 } else { 0.86 };
            face(b.wood, [sole[j], rim[j], rim[k], sole[k]], shade);
        }
        let shade = if j == 0 { 0.64 } else { 1.14 };
        face(b.wood, [rim[j], top[j], top[k], rim[k]], shade);
    }
    worn_oak(b.wood, top, i, grain);
}

/// Looking down the flight, the front bevel faces away and the next step
/// hides all but the last few centimetres of the flat. Set the polish back
/// from the arris. Feet enter from +X and straighten out after the turn.
fn worn_oak(mesh: &mut MeshData, [a, b, c, d]: [Vec3; 4], i: usize, grain: f32) {
    let turn = (1. - i as f32 * 0.25).max(0.);
    let bias = ((i * 3 + i / 3) % 7) as f32 / 6.;
    let centre = (a.x + b.x) * 0.5 + 0.16 * turn + 0.10 * (bias - 0.5);
    let half = 0.52 + grain;
    let left = vec3(centre - half, a.y, d.z - 0.025 - grain * 0.11);
    let right = vec3(centre + half, a.y, c.z - 0.039 + bias * 0.013);
    let origin = vec2(d.x + d.z, d.y);
    let [a, b, c, d, l, r] = [
        (a, 0.78),
        (b, 0.82),
        (c, 0.91 + 0.09 * turn),
        (d, 0.94 - 0.06 * bias),
        (left, 1.36 + 0.12 * bias),
        (right, 1.47 - 0.10 * bias + 0.10 * turn),
    ]
    .map(|(p, shade)| {
        let uv = (origin + vec2(p.x - d.x, d.z - p.z)) / 3.2;
        mesh.vertex_shaded(p, Vec3::Y, uv, shade)
    });
    // Two interior vertices share all six triangles. The four edges still
    // match the bevels exactly, including where the guard meets the tread.
    mesh.indices.extend_from_slice(&[
        a, d, l, d, c, l, l, c, r, c, b, r, b, a, r, r, a, l,
    ]);
}

/// Long oak boards run towards the side stair. Stagger the butt joints
/// over the west wall, the rib and the stair bearing. This is the one
/// place where the grain of the floor leads across the two flights.
fn crosswalk(b: &mut Builder<'_>, deck: Floor) {
    deck.solid(b.world);
    let p = deck.plan;
    let bed = deck.y - 0.07;
    b.oak_tint(1.34);
    block(b.wood, p, deck.bottom, bed, 0.);
    // Two long, foot-polished boards span both turns without a butt joint
    // at the mouth. The shorter replacements still break over bearings.
    let rows = [0., 0.23, 0.51, 0.82, 1.17, 1.49, 1.76, p.length(false)];
    let wear = [0.94, 1.43, 2.09, 1.91, 2.16, 1.49, 1.02];
    for (i, span) in rows.windows(2).enumerate() {
        let row = p.slice(false, span[0], span[1]);
        let joints: &[f32] = match i {
            2 | 4 => &[p.x0, 34.66, p.x1],
            0 | 6 => &[p.x0, 34.66, 38.56, p.x1],
            _ => &[p.x0, 34.91, 40.30, p.x1],
        };
        for (j, ends) in joints.windows(2).enumerate() {
            b.oak_tint(wear[i] + ((5 * i + j * 2) % 7) as f32 * 0.034);
            block(
                b.wood,
                Strip {
                    x0: ends[0],
                    x1: ends[1],
                    ..row
                },
                bed,
                deck.y,
                0.009,
            );
        }
    }
}

/// The outer face of the ring over the mouth. That of the western post is at Z -163.325 and that of
/// the eastern one 5 mm further out.
const RING_FACE: f32 = -163.34;

/// The arch between the posts, as thick as those of the bridges.
pub(super) fn mouth_ring(stone: &mut MeshData) {
    add_mouth_arch(
        stone,
        vec2(0., -163.49),
        Vec2::X,
        Vec2::Y,
        34.96, // house the springing 15 mm into the western post
        38.57,
        2.38,
        2.96,
        0.21,
        3.41,
    );
}

fn mouth(b: &mut Builder<'_>) {
    // Match old band footprints 328/329 exactly, including their order.
    // The eastern post used to run up through tread 12 to Y 3.85.
    for (x, y) in [(34.8_f32, 3.85), (40.3, Run::Porch.tread(12).bottom)] {
        let p = Strip::rect(x - 0.20, x + 0.20, -163.5 - 0.20, -163.5 + 0.20);
        p.solid(b.world, 0., y);
        // Keep the timber out of the wet. From the square the dressed
        // stone reads against both the paving and the shaded oak. The
        // outside of the shoe is the original post footprint throughout.
        b.stone.set_brush([0.71, 0.68, 0.62]);
        block(b.stone, p, 0., 0.145, 0.008);
        b.stone.set_brush([1.06, 1.01, 0.92]);
        block(b.stone, p, 0.145, 0.59, 0.024);
        let post = p.slice(true, 0.025, 0.375).slice(false, 0.025, 0.375);
        b.oak_tint(1.46);
        block(b.wood, post, 0.59, y.min(3.41), 0.);
    }

    // The city owns the two walls and draws the boards and longitudinal
    // stone rib. Give the latter real undersides and close the sight rays.
    for floor in &PORCH[2..] {
        floor.solid(b.world);
    }
    let [_, _, _, _, head, spine, first, second] = PORCH;
    b.stone.set_brush([0.71, 0.69, 0.65]);
    block(b.stone, head.plan, head.bottom, head.y - 0.11, 0.01);
    b.stone.set_brush([0.95, 0.91, 0.83]);
    block(b.stone, head.plan, head.y - 0.11, head.y, 0.025);
    b.oak_tint(1.65);
    for tie in [spine, first, second] {
        block(b.wood, tie.plan, tie.bottom, tie.y, 0.008);
    }

    // Return the header along the rib to a shoe under the crosswalk. The
    // shorter eastern post now carries a projecting sole beneath the stair.
    b.oak_tint(1.16);
    let lintel = Strip::rect(34.60, 38.72, -163.70, -163.30);
    block(b.wood, lintel, 3.41, 3.80, 0.012);
    lintel.solid(b.world, 3.41, 3.80);
    b.oak_tint(1.79);
    for (p, lo, hi) in [
        (Strip::rect(38.45, 40.31, -163.66, -163.34), 2.09, 2.25),
        (Strip::rect(38.45, 38.72, -163.68, -163.32), 2.25, 3.41),
        (Strip::rect(38.45, 38.72, -166.22, -165.83), 3.49, 3.95),
    ] {
        block(b.wood, p, lo, hi, 0.008);
        p.solid(b.world, lo, hi);
    }
    // The inside of this elbow is seen against the bright opening. Seat
    // the short knee above the sole, within the slot beside the stair.
    b.oak_tint(2.52);
    beam(
        b.wood,
        vec3(38.60, 2.69, -163.50),
        vec3(38.99, 2.17, -163.50),
        0.23,
        0.147,
    );
    // A broad segmental ring, set back from the posted wall. The low end
    // springs to the right of the main walking line, under the stone stair.
    b.stone.set_brush([0.73, 0.69, 0.61]);
    let ring = b.stone.positions.len();
    mouth_ring(b.stone);
    // On a bridge the ring stands 14 cm out from its wall. Here its last stones would lie across
    // the faces of the two posts, so it stands out 3 cm and goes in behind them.
    for [_, _, z] in &mut b.stone.positions[ring..] {
        *z = z.min(RING_FACE);
    }
    // Three soffit heights approximate the arch for a jump or sight test.
    // Keep the 2.96 m crown clear over the centre of the passage.
    for (x0, x1, lo) in [
        (35., 35.32, 2.43),
        (35.32, 35.88, 2.69),
        (35.88, 37.70, 2.93),
        (37.70, 38.26, 2.69),
        (38.26, 38.57, 2.43),
    ] {
        Strip::rect(x0, x1, -163.67, -163.37).solid(b.world, lo, 3.41);
    }
    // Iron dogs clasp the two shoulders of the lintel.
    for x in [34.82, 38.56] {
        block(
            b.iron,
            Strip::rect(x - 0.055, x + 0.055, -163.74, -163.27),
            3.34,
            3.92,
            0.01,
        );
    }
}

fn support(b: &mut Builder<'_>) {
    // Stone shoes set into the reserved face. No beam intrudes into the
    // adjacent sill at X 42.25, nor into the square in front of Colm.
    for x in [40., 36.30, 34.40] {
        b.stone.set_brush([0.72, 0.69, 0.63]);
        block(
            b.stone,
            Strip::rect(x - 0.20, x + 0.20, -176.52, -175.88),
            8.10,
            8.25,
            0.012,
        );
        block(
            b.stone,
            Strip::rect(x - 0.24, x + 0.24, -176.52, -175.35),
            8.25,
            8.41,
            0.014,
        );
    }
    b.oak_tint(1.46);
    // End girder of the watch walk and a return beam on the upper edge of
    // the crosswalk. Two raking stringers lap each of their seats.
    for (y, z) in [(8.29, -175.25), (3.83, -167.72)] {
        beam(b.wood, vec3(32.18, y, z), vec3(42.02, y, z), 0.29, 0.26);
    }
    for x in [32.34, 34.26, 39.14, 41.86] {
        b.oak_tint(if x < 35. { 1.95 } else { 1.31 });
        beam(
            b.wood,
            vec3(x, 3.69, -167.55),
            vec3(x, 8.59, -175.20),
            0.21,
            0.28,
        );
    }
    // The successive wall pockets step out of the lit face of the old
    // notice wall. The last tall bent carries the overhanging corner.
    for (i, z) in [-166.60, -169.44, -171.68, -173.92, -175.25]
        .into_iter()
        .enumerate()
    {
        let seat = match i {
            0 => 3.84,
            4 => 8.29,
            _ => 3.735 + (-z - 168.) * 0.205 / 0.32,
        };
        b.stone.set_brush([0.77, 0.74, 0.68]);
        for (course, x) in [34.24, 34.03, 33.82].into_iter().enumerate() {
            let base = 3.22 + course as f32 * 0.16;
            block(
                b.stone,
                Strip::rect(x, 34.53, z - 0.21, z + 0.21),
                base,
                base + 0.16,
                0.012,
            );
        }
        // The entire bearing is in the shade of the return. Differentiate
        // its sawn ends, diagonal props and darker horizontal timbers.
        b.oak_tint(1.56 + i as f32 * 0.055);
        beam(
            b.wood,
            vec3(34.72, 3.81, z),
            vec3(33.91, 3.81, z),
            0.24,
            0.24,
        );
        if i != 4 {
            beam(
                b.wood,
                vec3(32.21, seat, z),
                vec3(34.8, seat, z),
                0.24,
                0.235,
            );
        }
        b.oak_tint(2.70 - i as f32 * 0.11);
        if i == 0 {
            beam(
                b.wood,
                vec3(34.38, 3.35, z),
                vec3(32.42, 3.81, z),
                0.19,
                0.18,
            );
        } else {
            beam(
                b.wood,
                vec3(34.65, 3.89, z),
                vec3(34.65, seat, z),
                0.235,
                0.235,
            );
            beam(
                b.wood,
                vec3(34.05, 3.84, z),
                vec3(32.38, seat, z),
                0.195,
                0.21,
            );
            if i >= 2 {
                b.oak_tint(1.94);
                beam(
                    b.wood,
                    vec3(34.62, seat - 0.76, z),
                    vec3(33.70, seat, z),
                    0.16,
                    0.155,
                );
            }
        }
        block(
            b.iron,
            Strip::rect(32.26, 32.36, z - 0.151, z + 0.151),
            seat - 0.14,
            seat + 0.14,
            0.008,
        );
    }

    // The east flight is seated on the existing low wall. Light enters on
    // either side of these bents, even when seen from deep inside the bay.
    for (z, head) in [
        (-165.78, 3.56),
        (-167.72, 3.83),
        (-171.40, 5.91),
        (-175.25, 8.29),
    ] {
        b.oak_tint(1.41);
        beam(
            b.wood,
            vec3(40.30, 2.42, z),
            vec3(40.30, head, z),
            0.26,
            0.28,
        );
        if z > -166. || (z + 171.4).abs() < 0.01 {
            beam(
                b.wood,
                vec3(38.98, head, z),
                vec3(42.02, head, z),
                0.24,
                0.27,
            );
        }
        b.oak_tint(2.08);
        for x in [39.19, 41.78] {
            beam(
                b.wood,
                vec3(40.3, head - 0.94, z),
                vec3(x, head, z),
                0.17,
                0.18,
            );
        }
    }
}

/// The watch opening is barred from this side. Both keepers are let into
/// the stone, clear of the route along the wall. The working entrance is
/// still on the opposite face of the tower, at its own baked door node.
fn watch_panel(b: &mut Builder<'_>) {
    let base = WATCH + 0.02;
    let face = Strip::rect(39.88, 41.12, -176.505, -176.425);
    face.solid(b.world, base, WATCH + 2.15);
    for i in 0..7 {
        let width = (face.x1 - face.x0) / 7.;
        let p = face.slice(true, width * i as f32, width * (i + 1) as f32);
        b.oak_tint(0.68 + 0.13 * ((i * 3) % 5) as f32);
        block(
            b.wood,
            Strip {
                z1: p.z1 + if i % 2 == 0 { 0.005 } else { 0. },
                ..p
            },
            base,
            WATCH + 2.15,
            0.006,
        );
    }
    b.stone.set_brush([0.69, 0.65, 0.59]);
    for x in [39.79, 41.21] {
        block(
            b.stone,
            Strip::rect(x - 0.09, x + 0.09, -176.51, -176.394),
            WATCH,
            WATCH + 2.15,
            0.012,
        );
    }
    block(
        b.stone,
        Strip::rect(39.62, 41.38, -176.51, -176.33),
        WATCH + 2.15,
        WATCH + 2.32,
        0.024,
    );
    b.iron.set_brush([2.4, 2.0, 1.65]);
    for y in [base + 0.38, base + 1.83] {
        block(
            b.iron,
            Strip::rect(39.87, 41.02, -176.43, -176.39),
            y - 0.042,
            y + 0.042,
            0.006,
        );
        for x in [39.99, 40.34, 40.69, 40.94] {
            block(
                b.iron,
                Strip::rect(x - 0.029, x + 0.029, -176.39, -176.36),
                y - 0.029,
                y + 0.029,
                0.012,
            );
        }
    }
    b.oak_tint(1.98);
    let bar = base + 1.39;
    block(
        b.wood,
        Strip::rect(39.69, 41.31, -176.425, -176.38),
        bar - 0.095,
        bar + 0.095,
        0.013,
    );
    for x in [39.80, 41.20] {
        block(
            b.iron,
            Strip::rect(x - 0.041, x + 0.041, -176.41, -176.371),
            bar - 0.16,
            bar + 0.16,
            0.006,
        );
        for y in [bar - 0.124, bar + 0.124] {
            block(
                b.iron,
                Strip::rect(x - 0.021, x + 0.021, -176.371, -176.36),
                y - 0.021,
                y + 0.021,
                0.005,
            );
        }
    }
}

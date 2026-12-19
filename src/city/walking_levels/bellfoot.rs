//! The stone flight first seen from the square. A crosswalk at the twentieth
//! rise and a timber flight hung from the other wall make the watch landing
//! part of a circuit. The space in the middle stays open to the old lamps.

use super::{
    joinery::{Builder, beam, block},
    layout::{BELL, MID, PORCH, Run, Strip, WATCH},
    rails::Rail,
};
use crate::{
    city::{MeshData, add_mouth_arch},
    controller::CollisionWorld,
};
use bevy::math::{Vec2, vec2, vec3};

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
    for run in Run::BELL {
        b.steps(run);
        b.flight_rails(run);
    }
    for deck in BELL {
        b.deck(deck, true);
    }
    support(&mut b);
    // Leave three breaks, one at the lower approach and one at each upper
    // flight. The cap of the stone cheek leads straight into the oak grip.
    for p in [
        Strip::rect(32.30, 38.95, -166.15, -166.),
        Strip::rect(34.45, 38.95, -168., -167.85),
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

fn mouth(b: &mut Builder<'_>) {
    // Match old band footprints 328/329 exactly, including their order.
    // The eastern post used to run up through tread 12 to Y 3.85.
    b.oak_tint(0.82);
    for (x, y) in [(34.8_f32, 3.85), (40.3, Run::Porch.tread(12).bottom)] {
        let p = Strip::rect(x - 0.20, x + 0.20, -163.5 - 0.20, -163.5 + 0.20);
        block(b.wood, p, 0., y, 0.008);
        p.solid(b.world, 0., y);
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
    b.oak_tint(0.86);
    for tie in [spine, first, second] {
        block(b.wood, tie.plan, tie.bottom, tie.y, 0.008);
    }

    // Return the header along the rib to a shoe under the crosswalk. The
    // shorter eastern post now carries a projecting sole beneath the stair.
    let lintel = Strip::rect(34.60, 38.72, -163.70, -163.30);
    block(b.wood, lintel, 3.41, 3.80, 0.012);
    lintel.solid(b.world, 3.41, 3.80);
    for (p, lo, hi) in [
        (Strip::rect(38.45, 40.31, -163.66, -163.34), 2.09, 2.25),
        (Strip::rect(38.45, 38.72, -163.68, -163.32), 2.25, 3.41),
        (Strip::rect(38.45, 38.72, -166.22, -165.83), 3.49, 3.95),
    ] {
        block(b.wood, p, lo, hi, 0.008);
        p.solid(b.world, lo, hi);
    }
    // A broad segmental ring, set back from the posted wall. The low end
    // springs to the right of the main walking line, under the stone stair.
    b.stone.set_brush([0.73, 0.69, 0.61]);
    add_mouth_arch(
        b.stone,
        vec2(0., -163.49),
        Vec2::X,
        Vec2::Y,
        35.01,
        38.57,
        2.38,
        2.96,
        0.21,
        3.41,
    );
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
    b.oak_tint(0.94);
    // End girder of the watch walk and a return beam on the upper edge of
    // the crosswalk. Two raking stringers lap each of their seats.
    for (y, z) in [(8.29, -175.25), (3.83, -167.72)] {
        beam(b.wood, vec3(32.18, y, z), vec3(42.02, y, z), 0.29, 0.26);
    }
    for x in [32.34, 34.26, 39.14, 41.86] {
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
        b.oak_tint(0.84 + i as f32 * 0.045);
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
        if i == 0 {
            beam(
                b.wood,
                vec3(34.38, 3.30, z),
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
    b.oak_tint(0.81);
    for (z, head) in [
        (-165.78, 3.56),
        (-167.72, 3.83),
        (-171.40, 5.91),
        (-175.25, 8.29),
    ] {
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

/// The closed watch panel was behind the tower wall. Bring the boards, studs
/// and lock irons out into the 25 cm reveal. The working entrance is still on
/// the other side of the tower, at its own baked door node.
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
            Strip::rect(x - 0.09, x + 0.09, -176.51, -176.36),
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
    for y in [base + 0.38, base + 1.06, base + 1.80] {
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
    block(
        b.iron,
        Strip::rect(40.94, 41.06, -176.43, -176.36),
        base + 0.92,
        base + 1.19,
        0.011,
    );
}

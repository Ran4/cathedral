//! A hooded light at the foot of the timber flight. The host supplies the
//! two existing Bellfoot batches and aims the light from the returned lip.
use super::super::joinery::{face, wrap};
use super::{Run, Strip, at};
use crate::city::MeshData;
use bevy::math::{Vec3, vec3};

pub(in crate::city) fn turn_lantern(iron: &mut MeshData, glass: &mut MeshData) -> Vec3 {
    let post = Run::Outside.edge(true, 0, 1);
    let z = post.centre().y;
    // At the post axis the top arris of the rising grip is at 5.8905 m.
    let lip = vec3(post.x0, 6.0705, z);
    let brushes = (iron.brush, glass.brush);
    iron.set_brush([2.62, 2.45, 2.19]);

    // A flat iron grows out of the existing strap, passing the grip in
    // its 6 mm outer rebate. Flare the knee only above a hand on the oak.
    // Both ends terminate inside solid iron.
    let strap = |y: f32, inset: f32, outer: f32, half: f32| {
        Strip::rect(post.x1 - inset, post.x1 - outer, z - half, z + half)
            .corners()
            .map(|p| at(p, y))
    };
    let heel = strap(Run::Outside.tread(0).y + 1.20, 0.0055, 0.0005, 0.021);
    let neck = strap(lip.y - 0.052, 0.0055, 0.0005, 0.017);
    let knee = strap(lip.y - 0.012, 0.023, 0.0005, 0.033);
    let seat = strap(lip.y + 0.050, 0.058, 0.012, 0.043);
    wrap(iron, heel, neck, 0.88);
    wrap(iron, neck, knee, 1.15);
    wrap(iron, knee, seat, 0.72);

    // Transverse sections face the steps (-X). Turn the metal back into
    // the opening to meet a single recessed pane. The raised rear and
    // deep cheeks hide the fire from above and either side of the turn.
    let section = |depth: f32, rise: f32, half_height: f32, half_width: f32| {
        let centre = lip + vec3(depth, rise, 0.);
        let up = Vec3::Y * half_height;
        let side = Vec3::Z * half_width;
        [
            centre - up - side,
            centre - up + side,
            centre + up + side,
            centre + up - side,
        ]
    };
    let pane = section(0.060, 0.083, 0.008, 0.010);
    let opening = section(0., 0., 0.035, 0.040);
    let rim = section(0., 0.003, 0.042, 0.048);
    let brow = section(0.015, 0.011, 0.050, 0.055);
    let ridge = section(0.091, 0.078, 0.077, 0.062);
    let mut back = section(0.142, 0.076, 0.063, 0.056);
    wrap(iron, pane, opening, 0.58);
    wrap(iron, opening, rim, 1.18);
    wrap(iron, rim, brow, 0.86);
    wrap(iron, brow, ridge, 1.04);
    wrap(iron, ridge, back, 0.82);
    back.reverse();
    face(iron, back, 0.75);
    glass.set_brush([1., 0.85, 0.55]);
    face(glass, pane, 1.);
    (iron.brush, glass.brush) = brushes;
    lip
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::walking_levels::{bellfoot, layout::MID};
    use crate::controller::CollisionWorld;

    const PANE: Vec3 = Vec3::new(34.36, 6.1535, -168.16);

    fn fixture() -> (Vec3, MeshData, MeshData) {
        let mut iron = MeshData::default();
        let mut glass = MeshData::default();
        let lip = turn_lantern(&mut iron, &mut glass);
        (lip, iron, glass)
    }

    fn stair() -> (MeshData, MeshData) {
        let mut oak = MeshData::default();
        let mut straps = MeshData::default();
        bellfoot(
            &mut MeshData::default(),
            &mut oak,
            &mut straps,
            &mut CollisionWorld::default(),
        );
        (oak, straps)
    }

    // Intersect only front faces, as seen in the game. A reversed cheek
    // or a missing underside must not be rescued by a double-sided test.
    fn blocks(mesh: &MeshData, eye: Vec3, target: Vec3) -> bool {
        let eye = eye.as_dvec3();
        let ray = target.as_dvec3() - eye;
        mesh.indices.chunks_exact(3).any(|t| {
            let [a, b, c] = [t[0], t[1], t[2]]
                .map(|i| Vec3::from_array(mesh.positions[i as usize]).as_dvec3());
            let p = ray.cross(c - a);
            let det = (b - a).dot(p);
            if det <= 1e-12 {
                return false;
            }
            let q = (eye - a).cross(b - a);
            let u = (eye - a).dot(p) / det;
            let v = ray.dot(q) / det;
            let depth = (c - a).dot(q) / det;
            u >= -1e-8 && v >= -1e-8 && u + v <= 1. + 1e-8 && depth > 0. && depth < 1.
        })
    }

    #[test]
    fn turn_lantern_appends_only_iron_and_one_pane_within_budget() {
        let (mut iron, mut glass) = (MeshData::default(), MeshData::default());
        for mesh in [&mut iron, &mut glass] {
            mesh.set_brush([0.6, 0.7, 0.8]);
            face(mesh, [Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y], 1.);
        }
        let lip = turn_lantern(&mut iron, &mut glass);
        assert_eq!(lip, vec3(34.30, 6.0705, -168.16));
        for (mesh, count) in [(&iron, 66), (&glass, 2)] {
            assert_eq!(mesh.brush, [0.6, 0.7, 0.8, 1.]);
            assert_eq!(mesh.indices.len() - 6, 3 * count);
            for t in mesh.indices[6..].chunks_exact(3) {
                assert!(t.iter().all(|&i| i >= 4));
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let n = (b - a).cross(c - a).normalize_or_zero();
                assert!(n.dot(Vec3::from_array(mesh.normals[t[0] as usize])) > 0.99);
            }
        }
        assert_eq!(glass.colors[4], [1., 0.85, 0.55, 1.]);
    }

    #[test]
    fn turn_lantern_seats_in_the_first_band_and_leaves_a_hand_above_the_grip() {
        let (_, iron, glass) = fixture();
        let (oak, bands) = stair();
        let mut feet = 0;
        for &vertex in iron.positions.iter().chain(&glass.positions) {
            let p = Vec3::from_array(vertex);
            assert!((34.30..=34.45).contains(&p.x));
            assert!((-168.223..=-168.097).contains(&p.z));
            let crown = 4.405 + 1.30 + 0.083 + (-168. - p.z) * 0.205 / 0.32;
            assert!(p.x > 34.444 || p.y >= crown + 0.10, "{p:?}");
            if p.y < 5.615 {
                assert!(blocks(&bands, p + Vec3::Y * 0.05, p));
                assert!(blocks(&bands, p - Vec3::Y * 0.10, p));
                feet += 1;
            }
        }
        assert!(feet >= 4);
        for z in [-168.22_f32, -168.16, -168.10] {
            let grip = vec3(34.375, 5.788 + (-168. - z) * 0.205 / 0.32, z);
            assert!(blocks(&oak, grip + Vec3::Y * 0.01, grip - Vec3::Y * 0.01));
            assert!(!blocks(&iron, grip, grip + Vec3::Y * 0.10));
        }
    }

    #[test]
    fn u15_p88_p87_and_the_street_cannot_see_the_bare_pane() {
        let (_, iron, glass) = fixture();
        let (oak, _) = stair();
        let corners = glass.positions.iter().copied().map(Vec3::from_array);
        for target in corners.chain([PANE]) {
            for eye in [
                vec3(33.20, 10.262, -175.60),
                vec3(33.25, 8.007, -171.168),
                vec3(35.15, 5.752, -166.90),
                vec3(33.20, 5.752, -166.502),
                vec3(33.70, 5.752, -167.64),
                vec3(33.94, 5.957, -168.16),
            ] {
                assert!(blocks(&iron, eye, target), "{eye:?} to {target:?}");
            }
            for x in [31., 32.25, 33.25, 34.] {
                for z in [-175., -169., -168.16, -167., -165., -158.] {
                    let eye = vec3(x, 1.552, z);
                    assert!(
                        blocks(&iron, eye, target) || blocks(&oak, eye, target),
                        "{eye:?} to {target:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_throat_opens_to_three_treads_and_the_crosswalk_edge() {
        let (lip, iron, glass) = fixture();
        let (oak, bands) = stair();
        let axis = (vec3(32.88, 4.66, -168.27) - lip).normalize();
        let check = |point: Vec3| {
            let ray = point - lip;
            assert!(ray.length() < 2.20);
            assert!(axis.dot(ray.normalize()) > 0.34_f32.cos());
            let start = point + 0.003 * Vec3::Y;
            assert!(blocks(&glass, start, start.lerp(PANE, 1.05)));
            for mesh in [&iron, &oak, &bands] {
                assert!(!blocks(mesh, start, PANE), "blocked at {point:?}");
                assert!(!blocks(mesh, start, lip), "shaded at {point:?}");
            }
        };
        for tread in Run::Outside.treads().take(3) {
            check(vec3(33.25, tread.y, tread.plan.centre().y));
        }
        check(vec3(33.25, MID, -167.96));
        let beam_top = 3.83 + 0.26 * 0.5;
        let steepest = axis.dot(Vec3::NEG_Y).acos() - 0.42;
        assert!(lip.y - 2.20 * steepest.cos() > beam_top + 0.059);
    }
}

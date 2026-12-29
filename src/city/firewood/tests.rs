use super::*;

const ALONG: Vec2 = Vec2::new(0.8, 0.6);
const OUT: Vec2 = Vec2::new(0.6, -0.8);

fn outline(billet: &Billet) -> Vec<Vec2> {
    if billet.is_cloven() {
        [billet.pith]
            .into_iter()
            .chain(billet.rim.iter().copied())
            .collect()
    } else {
        billet.rim[1..].to_vec()
    }
}

/// How far two outlines are apart, or less than nothing if one is in the other. Neither has a dent.
fn apart(a: &[Vec2], b: &[Vec2]) -> f32 {
    let mut most = f32::MIN;
    for (one, other) in [(a, b), (b, a)] {
        let middle = one.iter().sum::<Vec2>() / one.len() as f32;
        for (k, &p) in one.iter().enumerate() {
            let way = (one[(k + 1) % one.len()] - p).perp().normalize();
            let way = way * (p - middle).dot(way).signum();
            let gap = other.iter().map(|&q| (q - p).dot(way));
            most = most.max(gap.fold(f32::MAX, f32::min));
        }
    }
    most
}

#[test]
fn the_billets_lie_free_of_each_other_and_on_each_other() {
    for turned in [false, true] {
        let all: Vec<_> = billets(turned).iter().map(outline).collect();
        for (k, one) in all.iter().enumerate() {
            for at in one {
                assert!((-1e-4..DEPTH_M + 1e-4).contains(&at.x), "{k} {at}");
                assert!((0.0..0.73).contains(&at.y), "{k} {at}");
            }
            for (other, beside) in all.iter().enumerate().skip(k + 1) {
                let gap = apart(one, beside);
                assert!(gap > 0.0, "{k} is {gap} m in {other}");
            }
            // Let down by three centimetres, each comes to the ground or into another.
            let lower: Vec<_> = one.iter().map(|at| *at - Vec2::Y * 0.03).collect();
            let ground = lower.iter().any(|at| at.y < 0.0);
            let mut others = all.iter().enumerate().filter(|(other, _)| *other != k);
            assert!(
                ground || others.any(|(_, beside)| apart(&lower, beside) < 0.0),
                "{k} hangs in the air"
            );
        }
    }
}

#[test]
fn a_stack_has_as_many_triangles_as_before_and_each_looks_out_of_its_billet() {
    /// Six round logs had so many.
    const BEFORE: usize = 168;
    let mut whole = 0;
    for place in 0..60 {
        let base = Vec3::new(place as f32 * 1.7 - 40.0, 3.0, 11.0 - place as f32 * 2.9);
        let mut mesh = MeshData::default();
        add_firewood(&mut mesh, base, ALONG, OUT);
        let count = mesh.indices.len() / 3;
        assert!(count * 10 <= BEFORE * 11, "{count}");
        whole += usize::from(count * 10 >= BEFORE * 9);
        for face in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let way = (b - a).cross(c - a);
            assert!(way.length() > 1e-5);
            for &k in face {
                let out = Vec3::from(mesh.normals[k as usize]);
                assert!((out.length() - 1.0).abs() < 1e-3);
                assert!(way.dot(out) > 0.0, "a face of a billet looks into it");
            }
        }
        // It keeps to its place by the door, on the ground.
        for at in &mesh.positions {
            let from = Vec3::from(*at) - base;
            let [along, out] = [ALONG, OUT].map(|way| from.xz().dot(way));
            assert!(along.abs() <= LENGTH_M / 2.0 + 1e-3, "{along}");
            assert!((-0.216..0.316).contains(&out), "{out}");
            assert!((-SETTLED_M - 1e-3..0.70).contains(&from.y), "{}", from.y);
        }
    }
    // From the others the topmost has been burnt.
    assert!((20..58).contains(&whole), "{whole}");
}

/// The picture is a board with its grain up. It goes along a billet, and across its sawn ends the
/// rings go round the pith. Those are the lightest of it, and the bark is the darkest.
#[test]
fn the_grain_goes_along_the_wood_and_round_its_ends() {
    let mut mesh = MeshData::default();
    add_firewood(&mut mesh, Vec3::ZERO, ALONG, OUT);
    let along = Vec3::new(ALONG.x, 0.0, ALONG.y);
    let mut light = [Vec::new(), Vec::new()];
    for face in mesh.indices.chunks_exact(3) {
        let corner = |k: usize| face[k] as usize;
        let at = |k: usize| Vec3::from(mesh.positions[corner(k)]);
        let across = |k: usize| mesh.uvs[corner(k)][0];
        let end = Vec3::from(mesh.normals[corner(0)]).dot(along).abs() > 0.99;
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let way = (at(b) - at(a)).normalize();
            let same = (across(a) - across(b)).abs() < 1e-5;
            if end {
                let bark = [a, b].iter().all(|&k| corner(k) != face[0] as usize);
                assert_eq!(same, bark, "the rings do not go round the pith");
            } else if way.dot(along).abs() > 0.999 {
                assert!(same, "the grain goes across a billet");
            }
        }
        light[usize::from(end)].extend((0..3).map(|k| mesh.colors[corner(k)][1]));
    }
    let [sides, ends] = light.map(|all| all.iter().sum::<f32>() / all.len() as f32);
    assert!(ends > 1.5 * sides, "{ends} {sides}");
}

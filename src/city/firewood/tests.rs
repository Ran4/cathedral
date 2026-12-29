use super::*;

const ALONG: Vec2 = Vec2::new(0.8, 0.6);
const OUT: Vec2 = Vec2::new(0.6, -0.8);

/// Places by many doors, each with a stack of its own.
fn doors() -> impl Iterator<Item = Vec3> {
    (0..60).map(|k| Vec3::new(k as f32 * 1.7 - 40.0, 3.0, 11.0 - k as f32 * 2.9))
}

fn outline(billet: &Billet) -> Vec<Vec2> {
    if billet.is_cloven() {
        let pith = [billet.pith].into_iter();
        pith.chain(billet.rim.iter().copied()).collect()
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
    let mut round = 0;
    for start in 0..40 {
        let mut seed = start as f32 * 3.1;
        let (stack, left) = billets(&mut || {
            seed += 0.377;
            seed.fract()
        });
        assert!((2..=CELLS).contains(&left), "{left}");
        round += stack.iter().filter(|billet| !billet.is_cloven()).count();
        let all: Vec<_> = stack.iter().map(outline).collect();
        for (k, one) in all.iter().enumerate() {
            for at in one {
                assert!((0.0..=WIDTH_M).contains(&at.x), "{k} {at}");
                assert!((0.0..=ROWS as f32 * ROW_M).contains(&at.y), "{k} {at}");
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
    assert!(round > 0);
}

#[test]
fn a_stack_has_as_many_triangles_as_before_and_keeps_to_its_place() {
    /// Six round logs had so many.
    const BEFORE: usize = 168;
    for base in doors() {
        let mut mesh = MeshData::default();
        add_firewood(&mut mesh, base, ALONG, OUT);
        let count = mesh.indices.len() / 3;
        assert!(
            (BEFORE * 9..=BEFORE * 11).contains(&(count * 10)),
            "{count}"
        );
        for face in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let way = (b - a).cross(c - a);
            assert!(way.length() > 1e-5);
            for &k in face {
                let looks = Vec3::from(mesh.normals[k as usize]);
                assert!((looks.length() - 1.0).abs() < 1e-3);
                assert!(way.dot(looks) > 0.0, "a face looks into the wood");
            }
        }
        for at in &mesh.positions {
            let from = Vec3::from(*at) - base;
            let [along, out] = [ALONG, OUT].map(|way| from.xz().dot(way));
            assert!(along.abs() <= WIDTH_M / 2.0 + 1e-3, "{along}");
            assert!((-0.216..0.316).contains(&out), "{out}");
            assert!((-0.031..0.70).contains(&from.y), "{}", from.y);
        }
    }
}

/// The picture is a board with its grain up. It goes along a billet, and on its sawn end the rings go
/// round the pith. Those ends are most of what one sees from the street, and the lightest of it.
#[test]
fn the_grain_goes_along_the_wood_and_round_its_ends() {
    let street = Vec3::new(OUT.x, 0.0, OUT.y);
    for base in doors() {
        let mut mesh = MeshData::default();
        add_firewood(&mut mesh, base, ALONG, OUT);
        let mut sawn = 0.0;
        // How light the ends are and the other sides, and how many corners were told.
        let mut told = [(0.0, 0); 2];
        // The last six faces are the dark within.
        for face in mesh.indices[..mesh.indices.len() - 18].chunks_exact(3) {
            let corner = |k: usize| face[k] as usize;
            let at = |k: usize| Vec3::from(mesh.positions[corner(k)]);
            let across = |k: usize| mesh.uvs[corner(k)][0];
            let end = Vec3::from(mesh.normals[corner(0)]).dot(street) > 0.99;
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let way = (at(b) - at(a)).normalize();
                let same = (across(a) - across(b)).abs() < 1e-5;
                if end {
                    let bark = [a, b].iter().all(|&k| corner(k) != face[0] as usize);
                    assert_eq!(same, bark, "the rings do not go round the pith");
                } else if way.dot(street).abs() > 0.999 {
                    assert!(same, "the grain goes across a billet");
                }
            }
            if end {
                sawn += (at(1) - at(0)).cross(at(2) - at(0)).length() / 2.0;
            }
            let (light, count) = &mut told[usize::from(end)];
            *light += (0..3).map(|k| mesh.colors[corner(k)][1]).sum::<f32>();
            *count += 3;
        }
        // Of four whole rows.
        let whole = WIDTH_M * ROW_M * (ROWS - 1) as f32;
        assert!(sawn > 0.6 * whole, "{sawn}");
        let [sides, ends] = told.map(|(light, count)| light / count as f32);
        assert!(ends > 1.5 * sides, "{ends} {sides}");
    }
}

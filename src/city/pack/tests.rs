use super::*;

/// The first corners of the pieces with four corners in a cloth.
fn pieces(mesh: &MeshData) -> Vec<[u32; 6]> {
    let all = mesh.indices.chunks_exact(6);
    // A piece with more or fewer corners puts the rest out of step, so look at every triangle.
    let skewed = mesh.indices[3..].chunks_exact(6);
    let fan = |t: &&[u32]| t[0] == t[3] && t[2] == t[4];
    let mut found: Vec<[u32; 6]> = all
        .chain(skewed)
        .filter(fan)
        .map(|t| t.try_into().unwrap())
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// Where two sheets of a cloth lie with their backs to each other, how far the one is behind the
/// other at the corners and in the middle. Less than nothing, and they have gone through each other.
fn sheets(mesh: &MeshData) -> Vec<[f32; 2]> {
    let at = |corner: u32| Vec3::from_array(mesh.positions[corner as usize]);
    let normal = |corner: u32| Vec3::from_array(mesh.normals[corner as usize]);
    let pieces = pieces(mesh);
    let mut found = Vec::new();
    for (k, &[a, b, c, _, _, d]) in pieces.iter().enumerate() {
        let way = normal(a);
        // The other sheet of an awning comes right after the first one: `fronts.sail`.
        for other in &pieces[k + 1..] {
            if normal(other[0]).dot(way) > -0.9 || at(other[0]).distance(at(a)) > 1.5 {
                continue;
            }
            let back = [other[0], other[1], other[2], other[5]];
            let near = |p: u32| {
                let near = back.into_iter().min_by(|&e, &f| {
                    let far = |e| at(e).distance(at(p));
                    far(e).total_cmp(&far(f))
                });
                near.unwrap()
            };
            let apart = [a, b, c, d].map(|p| at(p) - at(near(p)));
            if apart.iter().any(|apart| apart.length() > 0.03) {
                continue;
            }
            let corner = apart.iter().sum::<Vec3>().dot(way) / 4.0;
            let fold = |piece: [u32; 2]| (at(piece[0]) + at(piece[1])) / 2.0;
            let middle = (fold([a, c]) - fold([other[0], other[2]])).dot(way);
            found.push([corner, middle]);
        }
    }
    found
}

/// A piece of an awning that is not flat, and its back, as `Kit.face` writes them: it begins at the
/// other end of what looks the other way.
#[test]
fn two_sheets_of_a_cloth_do_not_go_through_each_other() {
    for lift in [-0.05, 0.05] {
        let ring = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.3], [0.0, 0.3]];
        let corner = |k: usize, up: f32| {
            let [x, z] = ring[k];
            [x, up + if k == 2 { lift } else { 0.0 }, z]
        };
        let mut mesh = MeshData {
            positions: (0..4)
                .map(|k| corner(k, 0.006))
                .chain((0..4).rev().map(|k| corner(k, -0.006)))
                .collect(),
            normals: [[0.0, 1.0, 0.0]; 4]
                .into_iter()
                .chain([[0.0, -1.0, 0.0]; 4])
                .collect(),
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
            ..default()
        };
        let [[corners, before]] = sheets(&mesh)[..] else {
            panic!("no sheets")
        };
        fold_alike(&mesh.positions, &mut mesh.indices);
        let [[_, after]] = sheets(&mesh)[..] else {
            panic!("no sheets")
        };
        assert!((corners - 0.012).abs() < 1e-6);
        // Where the corner hangs they went through each other, and where it stands up there was a
        // gap between them.
        let gone_wrong = if lift < 0.0 { -0.013 } else { 0.037 };
        assert!((before - gone_wrong).abs() < 1e-6, "{lift}: {before}");
        assert!((after - 0.012).abs() < 1e-6, "{lift}: {after}");
    }
}

/// A piece with three or with five corners stays as it is.
#[test]
fn only_pieces_with_four_corners_are_folded_anew() {
    let positions = [
        [0.0, 0.0, 0.0],
        [1.0, 0.5, 0.0],
        [1.5, 0.0, 1.0],
        [1.0, 0.5, 2.0],
        [0.0, 0.0, 2.0],
    ];
    for whole in [vec![0, 1, 2], vec![0, 1, 2, 0, 2, 3, 0, 3, 4]] {
        let mut indices = whole.clone();
        fold_alike(&positions, &mut indices);
        assert_eq!(indices, whole);
    }
    let mut four = vec![0, 1, 2, 0, 2, 3];
    fold_alike(&positions, &mut four);
    assert_eq!(four, [1, 2, 3, 1, 3, 0]);
    // The same again changes nothing.
    fold_alike(&positions, &mut four);
    assert_eq!(four, [1, 2, 3, 1, 3, 0]);
}

/// In the files themselves: before, 2,406 of 13,852 pieces had gone through each other.
#[test]
fn no_awning_has_patches_of_its_other_side() {
    for (name, least) in [
        ("the_cut", 1000),
        ("cut_to_shambles", 200),
        ("fabric_way", 15),
    ] {
        let bytes = std::fs::read(format!("assets/places/{name}.bin")).unwrap();
        let mut count = 0;
        for front in fronts(bytes.leak(), name).fronts {
            for batch in front.batches.iter().filter(|batch| batch.name == "cloth") {
                for [corners, middle] in sheets(&batch.mesh) {
                    assert!(
                        corners * middle > 0.0,
                        "{name}: {} {corners} {middle}",
                        front.house
                    );
                    count += 1;
                }
            }
        }
        assert!(count >= least, "{name}: {count}");
    }
}

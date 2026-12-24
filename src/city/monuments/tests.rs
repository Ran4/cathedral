use super::*;
use bevy::asset::AssetPlugin;

/// Half the width of the way between the two that has to stay free.
const APPROACH: f32 = 12.0;

fn place(corner: &[f32; 3]) -> Vec3 {
    Vec3::from(*corner)
}

/// The least and the most of the places of some batches.
fn bounds<'a>(batches: impl IntoIterator<Item = &'a Batch>) -> [Vec3; 2] {
    let corners = batches.into_iter().flat_map(|batch| &batch.mesh.positions);
    corners.map(place).fold(
        [Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)],
        |[low, high], at| [low.min(at), high.max(at)],
    )
}

fn seen_from(batches: &[Batch], statue: &str, level: &str) -> Vec<usize> {
    let of = |batch: &Batch| batch.statue == statue && batch.level == level;
    let all = batches.iter().enumerate();
    all.filter(|(_, batch)| of(batch)).map(|(k, _)| k).collect()
}

/// As high and as wide as the first ones, from every distance, and inside their boxes.
#[test]
fn they_are_as_large_as_the_first_ones_were() {
    let batches = unpack();
    for (statue, _) in STATUES {
        for level in ["near", "mid", "far"] {
            let parts = seen_from(&batches, statue, level);
            let [low, high] = bounds(parts.iter().map(|&k| &batches[k]));
            let top = if statue == "dawn" { HEIGHT } else { 29.8 };
            assert!((high.y - top).abs() < 0.12, "{statue} {level}: {high}");
            let wide = [-low.x, high.x, -low.z, high.z];
            let most = [HALF.x, HALF.x, HALF.y, HALF.y];
            for (wide, most) in wide.into_iter().zip(most) {
                assert!(wide <= most, "{statue} {level}: {wide} of {most} m");
            }
            assert!(high.x - low.x > 9.0, "{statue} {level} has its wings");
        }
    }
    // The bronze stands on the plinth, and the plate it was cast on is let into the stone.
    for batch in batches.iter().filter(|batch| batch.material == "bronze") {
        let [low, _] = bounds([batch]);
        assert!((2.8..3.1).contains(&low.y), "{} {}", batch.statue, low.y);
    }
}

#[test]
fn they_flank_the_approach_without_blocking_it() {
    for (statue, at) in STATUES {
        let inner = at.x.abs() - HALF.x;
        assert!(inner > APPROACH, "{statue}: {inner}");
    }
}

/// Each part is seen from every distance, in one shape or in two that go over into each other.
#[test]
fn nothing_is_gone_at_any_distance() {
    let batches = unpack();
    for (statue, _) in STATUES {
        let mut parts = vec!["bronze", "gold", "stone"];
        if statue == "dawn" {
            parts.push("light");
        }
        for part in parts {
            let of = |batch: &&Batch| (batch.statue, batch.material) == (statue, part);
            let mut ranges: Vec<_> = batches
                .iter()
                .filter(of)
                .map(|batch| seen(part, batch.level))
                .collect();
            assert!(!ranges.is_empty(), "{statue} {part}");
            if part == "light" {
                assert!(ranges == [None], "the flame is seen from everywhere");
                continue;
            }
            ranges.sort_by(|a, b| {
                let from =
                    |range: &Option<VisibilityRange>| range.as_ref().unwrap().start_margin.start;
                from(a).total_cmp(&from(b))
            });
            let ranges: Vec<_> = ranges.into_iter().flatten().collect();
            assert_eq!(ranges[0].start_margin, 0.0..0.0);
            for pair in ranges.windows(2) {
                assert_eq!(pair[0].end_margin, pair[1].start_margin, "{statue} {part}");
            }
            assert_eq!(ranges.last().unwrap().end_margin.end, f32::MAX);
            assert!(ranges.iter().all(|range| !range.use_aabb));
        }
    }
}

/// The two may cost a fifth of a millisecond, and next to nothing over the roofs.
#[test]
fn they_are_cheaper_the_farther_off_they_are() {
    let batches = unpack();
    for (statue, _) in STATUES {
        let [near, mid, far] = ["near", "mid", "far"].map(|level| {
            let parts = seen_from(&batches, statue, level).into_iter();
            parts
                .map(|k| batches[k].mesh.indices.len() / 3)
                .sum::<usize>()
        });
        println!("STATUES {statue} near={near} mid={mid} far={far}");
        assert!((100_000..190_000).contains(&near), "{statue}: {near}");
        assert!((8_000..40_000).contains(&mid), "{statue}: {mid}");
        assert!((2_000..9_000).contains(&far), "{statue}: {far}");
    }
}

#[test]
fn the_pack_is_whole() {
    for Batch {
        statue,
        material,
        level,
        mesh,
        tangents,
    } in unpack()
    {
        let title = format!("{statue} {material} {level}");
        let corners = mesh.positions.len();
        assert_eq!(mesh.normals.len(), corners, "{title}");
        assert_eq!(mesh.uvs.len(), corners, "{title}");
        assert_eq!(mesh.colors.len(), corners, "{title}");
        assert_eq!(tangents.len(), corners, "{title}");
        assert_eq!(mesh.indices.len() % 3, 0, "{title}");
        for (normal, tangent) in mesh.normals.iter().zip(&tangents) {
            let (normal, along) = (Vec3::from(*normal), Vec4::from(*tangent));
            assert!((normal.length() - 1.0).abs() < 1e-3, "{title}: {normal}");
            assert!(normal.dot(along.truncate()).abs() < 0.05, "{title}");
            assert_eq!(along.w.abs(), 1.0, "{title}");
        }
        // Whatever is turned the wrong way is lit from the wrong side, or not drawn at all.
        let mut turned = 0;
        for face in mesh.indices.chunks_exact(3) {
            let at = |k: usize| place(&mesh.positions[face[k] as usize]);
            let [a, b, c] = [at(0), at(1), at(2)];
            let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
            let normal: Vec3 = normals.sum();
            turned += usize::from((b - a).cross(c - a).dot(normal) < 0.0);
        }
        // In the simpler shapes a normal may lean over a fold that is no longer there.
        let share = if level == "near" { 500 } else { 40 };
        assert!(
            turned * share <= mesh.indices.len() / 3,
            "{title}: {turned} turned"
        );
    }
}

/// Old bronze, and no black: that was the fault of the first ones. The Seraph is the darker of the
/// two, so that they are told apart from afar, and it takes nothing from its gilding.
#[test]
fn the_bronze_is_green_and_brown_and_the_seraph_is_the_darker() {
    let batches = unpack();
    for level in ["near", "mid", "far"] {
        let [dawn, seraph] = STATUES.map(|(statue, _)| {
            let of = |b: &&Batch| (b.statue, b.material, b.level) == (statue, "bronze", level);
            let colors = &batches.iter().find(of).unwrap().mesh.colors;
            let sum: Vec3 = colors.iter().map(|&[r, g, b, _]| vec3(r, g, b)).sum();
            sum / colors.len() as f32
        });
        println!("STATUES {level} dawn={dawn} seraph={seraph}");
        assert!(dawn.y > dawn.x && dawn.y > dawn.z, "{level}: {dawn}");
        assert!(dawn.y > 0.09, "{level}: {dawn}");
        assert!(seraph.y > 0.03, "{level}: {seraph}");
        assert!(seraph.y < 0.75 * dawn.y, "{level}: {seraph} by {dawn}");
    }
}

/// The street falls by half a metre round the Dawn Bearer in the city that climbs. The plinths go
/// on below it, and nowhere does it come up over the step that people sit on.
#[test]
fn the_plinths_stand_in_the_ground_of_both_cities() {
    let batches = unpack();
    for trial in [None, Some(View::terraces())] {
        let ground = |at: Vec2| trial.as_ref().map_or(0.0, |view| view.ground(at));
        for (statue, middle) in STATUES {
            let of = |b: &&Batch| (b.statue, b.material, b.level) == (statue, "stone", "near");
            let [low, _] = bounds(batches.iter().find(of));
            for k in 0..48 {
                let turn = k as f32 * std::f32::consts::TAU / 48.0;
                let at = middle + vec2(turn.cos() * 4.5, turn.sin() * 4.1);
                let step = ground(at) - ground(middle);
                assert!(step > low.y + 0.05, "{statue} hovers: {step} at {at}");
                assert!(step < 0.35, "{statue} is buried: {step} at {at}");
            }
        }
    }
}

/// The colours are read as colours, and the reliefs as numbers.
#[test]
fn a_relief_is_read_as_numbers() {
    let mut settings = ImageLoaderSettings::default();
    assert!(settings.is_srgb, "nobody has to say it any more");
    numbers(&mut settings);
    assert!(!settings.is_srgb);
}

/// A mesh that fades is measured from its own zero by the shader. So the zero of every part has to be
/// the foot of its statue, and no other place.
#[test]
fn every_part_stands_at_the_foot_of_its_statue() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let world = app.world_mut();
    let assets = world.resource::<AssetServer>().clone();
    let mut solid = CollisionWorld::default();
    build_approach_monuments(
        &mut world.commands(),
        &mut Assets::default(),
        &assets,
        &mut Assets::default(),
        &mut solid,
        None,
    );
    world.flush();
    let mut parts = world.query_filtered::<(&Name, &Transform), With<Mesh3d>>();
    let mut count = 0;
    for (name, at) in parts.iter(world) {
        let of = |(statue, _): &(&str, Vec2)| name.contains(statue);
        let (_, foot) = STATUES.into_iter().find(of).unwrap();
        assert_eq!(at.translation, vec3(foot.x, 0.0, foot.y), "{name}");
        count += 1;
    }
    assert_eq!(count, unpack().len());
    let mut lights = world.query::<(&PointLight, &Transform)>();
    let (_, flame) = lights.single(world).unwrap();
    assert!((flame.translation - vec3(-70.35, 28.45, 189.8)).length() < 0.01);
    // The streets were baked round these two boxes.
    for (_, at) in STATUES {
        for (x, z, inside) in [(4.9, 4.1, true), (5.1, 0.0, false), (0.0, 4.3, false)] {
            let stands = solid.blocks_walk_band(at.x + x, at.y + z, 0.01, 1.81);
            assert_eq!(stands, inside, "{x} {z}");
        }
    }
}

/// From below against the sun, what a surface gives back is its light at a grazing angle. For a
/// material of Bevy that is all of it above a sixteenth part, and next to nothing for this one.
#[test]
fn the_bronze_does_not_flash_against_the_sun() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let server = app.world().resource::<AssetServer>();
    let grazing = |name: &str| {
        let stuff = material_of(name, server);
        let base = stuff.base_color.to_linear();
        let plain = 0.16 * stuff.reflectance * stuff.reflectance * (1.0 - stuff.metallic);
        let own = (base.red + base.green + base.blue) * stuff.metallic;
        (50.0 * 0.33 * (3.0 * plain + own)).min(1.0)
    };
    assert!(grazing("bronze") < 0.2, "{}", grazing("bronze"));
    // Control: the gold is meant to.
    assert_eq!(grazing("gold"), 1.0);
}

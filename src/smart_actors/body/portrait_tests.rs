use super::*;
use crate::smart_actors::{
    actors,
    model::{WorldSnapshot, actor_id_from_sim},
};
use cathedral_sim as sim;
use std::path::Path;

// Subjects in file order, independently of the renderer's choice lists.
// The first 24 come from the original painted studies. The rest are the
// local studies in derive_npc_portraits.py.
#[rustfmt::skip]
const SUBJECTS: [(&str, u16); FACE_COUNT] = [
    ("m", 50), ("m", 16), ("f", 70), ("m", 50), ("f", 20), ("m", 40),
    ("m", 75), ("f", 45), ("m", 25), ("f", 30), ("m", 35), ("m", 65),
    ("f", 50), ("m", 19), ("m", 50), ("f", 35), ("m", 60), ("f", 18),
    ("m", 45), ("f", 68), ("m", 30), ("f", 40), ("m", 55), ("m", 15),
    ("f", 3),  ("f", 4),  ("m", 3),  ("m", 4),
    ("f", 8),  ("f", 9),  ("m", 8),  ("m", 9),
    ("f", 14), ("f", 13), ("m", 13), ("f", 30), ("f", 28), ("f", 58),
];

fn check_portrait(appearance: &AppearanceSnapshot, gender: &str, age: u16) -> usize {
    let index = face_index(appearance);
    let (sex, years) = SUBJECTS[index];
    assert_eq!(sex, gender, "face_{index:02} on {appearance:?}");
    let suitable = match age {
        0..=5 => 0..=5,
        6..=11 => 6..=11,
        12..=15 => 12..=15,
        16..=23 => 16..=23,
        24..=32 => 24..=35,
        33..=42 => 33..=42,
        43..=54 => 43..=54,
        55..=64 => 55..=68,
        _ => 65..=80,
    };
    assert!(
        suitable.contains(&years),
        "face_{index:02} ({years}) on a {age}-year-old {appearance:?}"
    );
    index
}

#[test]
fn portrait_boundaries_keep_both_builds_in_age_and_every_painting_in_use() {
    let mut atlas = HashSet::new();
    let id = sim::ActorId::from_raw("p00ar");
    for gender in ["f", "m"] {
        for age in (0..=81).chain([u16::MAX]) {
            let mut look = AppearanceSnapshot::compose(&id, gender, age, None, None, &[]);
            let mut choices = HashSet::new();
            for seed in (0..64).chain([0xDEAD_BEEF, u32::MAX]) {
                look.palette_seed = seed;
                let i = check_portrait(&look, gender, age);
                choices.insert(i);
                atlas.insert(i);
            }
            assert!(choices.len() >= 2, "{gender} {age}");
        }
    }
    assert_eq!(atlas.len(), FACE_COUNT);
    check_portrait(&AppearanceSnapshot::default(), "m", 30);
}

fn shipped_seed() -> sim::WorldSeed {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
        .unwrap()
}

#[test]
fn portraits_follow_the_real_families_and_generated_households_into_the_mirror() {
    let seed = shipped_seed();
    let original_population = seed.characters.len();
    let nav = sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .and_then(|nav| nav.with_rooms(sim::rooms::ROOMS_JSON))
    .unwrap();
    let occupied: Vec<_> = seed.characters.iter().map(|c| c.position_m).collect();
    let crowd = sim::generate_ambient(&nav, 256, 0, &occupied, &[]).unwrap();
    assert!(crowd.placement.housed > 0 && crowd.placement.hardship > 0);
    let seed = seed.with_extra_ambient(crowd.sheets).unwrap();
    let town = sim::build_world(&seed, default());
    let public = town.public_snapshot(&sim::ActorId::from_raw("player"));
    let mut mirror = WorldMirror::default();
    mirror
        .replace_snapshot(WorldSnapshot::from(&public))
        .unwrap();
    let mut generated = 0;
    for sheet in seed
        .characters
        .iter()
        .filter(|s| s.control == sim::Control::Llm)
    {
        let lore = sheet.lore.as_ref().unwrap();
        let actor = mirror.actor(&actor_id_from_sim(&sheet.id)).unwrap();
        let look = &actor.appearance;
        check_portrait(look, &lore.gender, lore.age);
        assert_eq!(look.palette_seed, sim::palette_seed_of(&sheet.id));
        generated += usize::from(lore.generated);
    }
    assert_eq!(generated, 256);
    assert_eq!(mirror.actors().len(), original_population + generated);
    // The two generated residents in the daylight comparison. The generator
    // supplies age and build for them, but no named parents or children.
    for (who, gender, age) in [("x00009", "m", 18), ("x00004", "f", 64)] {
        let lore = town.characters[&sim::ActorId::from_raw(who)]
            .lore()
            .unwrap();
        assert!(lore.generated);
        assert_eq!((lore.gender.as_str(), lore.age), (gender, age));
    }

    let face = |id: &str| face_index(&mirror.actor(&ActorId(id.into())).unwrap().appearance);
    assert_eq!(
        [face("e9nan"), face("fr5as"), face("c6pkl"), face("p00ar")],
        [2, 15, 19, 25]
    );
    // Rohese and Cobb, Idonea and the Rill children, Gude Quern and her
    // two young daughters. Even the two schoolgirls have distinct faces.
    for (mother, children) in [
        ("fr5as", &["fc2hb"][..]),
        ("p005i", &["p00ar", "p009o"][..]),
        ("p004q", &["p005p", "p005s"][..]),
    ] {
        let mut portraits = HashSet::from([face(mother)]);
        for &child in children {
            let lore = town.characters[&sim::ActorId::from_raw(child)]
                .lore()
                .unwrap();
            assert_eq!(lore.mother.as_ref().unwrap().as_str(), mother);
            assert!(portraits.insert(face(child)), "{mother} {child}");
        }
    }
}

/// The median of a patch of 14 × 14 dots, in sRGB bytes.
fn patch(image: &Image, (x, y): (u32, u32)) -> [f32; 3] {
    std::array::from_fn(|channel| {
        let mut patch = Vec::new();
        for v in y - 7..y + 7 {
            for u in x - 7..x + 7 {
                patch.push(image.pixel_bytes(UVec3::new(u, v, 0)).unwrap()[channel]);
            }
        }
        patch.sort_unstable();
        (f32::from(patch[97]) + f32::from(patch[98])) * 0.5
    })
}

/// The middle two of four patches, in sRGB from 0 to 1.
fn skin_in(image: &Image, patches: [(u32, u32); 4]) -> [f32; 3] {
    let patches = patches.map(|at| patch(image, at));
    std::array::from_fn(|channel| {
        let mut medians = patches.map(|colour| colour[channel]);
        medians.sort_by(f32::total_cmp);
        (medians[1] + medians[2]) / 510.0
    })
}

/// Measured on the faces and the hands themselves, in the pictures that the game shows.
#[test]
fn portrait_textures_decode_and_their_skin_matches_the_four_painted_patches() {
    use bevy::image::{CompressedImageFormats, ImageType};

    // Before beards and hair begin: the brow, the bridge of the nose and under both eyes.
    const FACE: [(u32, u32); 4] = [(256, 140), (256, 196), (212, 216), (300, 216)];
    // On both sides of the seam at the back, just over the edge of the neck.
    const NAPE: [(u32, u32); 4] = [(486, 366), (26, 366), (456, 366), (56, 366)];
    // The back of the hand, the palm, and the back of a finger, below its first joint and its last.
    const HAND: [(u32, u32); 4] = [(74, 72), (22, 120), (202, 60), (202, 165)];
    // Each of them for itself. The back is the darkest and the palm the lightest, so that neither of
    // the two would show among the middle ones.
    const PAINTED: [[f32; 3]; 4] = [
        [163.0, 166.5, 166.0],
        [193.0, 188.0, 187.0],
        [177.0, 175.0, 174.0],
        [175.0, 177.0, 177.0],
    ];
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/textures/npc");
    let open = |name: String, kind| {
        let file = dir.join(name);
        let bytes = std::fs::read(&file).unwrap();
        let formats = CompressedImageFormats::NONE;
        Image::from_buffer(
            &bytes,
            ImageType::Extension(kind),
            formats,
            true,
            default(),
            default(),
        )
        .unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .add_systems(Startup, setup_body_assets);
    app.update();
    let assets = app.world().resource::<BodyAssets>();
    let materials = app.world().resource::<Assets<StandardMaterial>>();

    let hand = open("skin.ktx2".into(), "ktx2");
    assert_eq!(hand.size(), UVec2::splat(256));
    for (at, painted) in HAND.into_iter().zip(PAINTED) {
        let seen = patch(&hand, at);
        let off = seen
            .iter()
            .zip(painted)
            .map(|(s, p)| (s - p).abs())
            .fold(0.0, f32::max);
        assert!(off <= 0.5, "the hand at {at:?}: {seen:?}");
    }
    let [r, g, b] = skin_in(&hand, HAND);
    let hand = Color::srgb(r, g, b).to_linear();
    // The hand of each sitter as it is drawn: the picture under their colour.
    let hands: Vec<[f32; 3]> = assets
        .portraits
        .iter()
        .map(|portrait| {
            let dye = materials
                .get(&portrait.skin)
                .unwrap()
                .base_color
                .to_linear();
            let drawn = LinearRgba::rgb(
                hand.red * dye.red,
                hand.green * dye.green,
                hand.blue * dye.blue,
            );
            Srgba::from(drawn).to_f32_array_no_alpha()
        })
        .collect();
    let mut paintings = HashSet::new();
    for (index, tone) in FACE_SKIN_TONES.iter().enumerate() {
        let portrait = open(format!("face_{index:02}.png"), "png");
        assert_eq!(portrait.size(), UVec2::splat(256));
        assert!(
            paintings.insert(portrait.data.unwrap()),
            "duplicate face_{index:02}"
        );

        let head = open(format!("heads/head_{index:02}.ktx2"), "ktx2");
        assert_eq!(head.size(), UVec2::splat(512));
        let face = skin_in(&head, FACE);
        for (channel, (sampled, expected)) in face.iter().zip(tone).enumerate() {
            assert!(
                (sampled - expected).abs() <= 0.00051,
                "head_{index:02} channel {channel}: {sampled}"
            );
        }

        for (sampled, expected) in skin_in(&head, NAPE).iter().zip(FACE_NAPE_TONES[index]) {
            assert!(
                (sampled - expected).abs() <= 0.00051,
                "the nape of head_{index:02}: {sampled}"
            );
        }

        // The hand that goes with this face is a fifth darker, and a little greyer.
        let grey = face[0] * 0.30 + face[1] * 0.59 + face[2] * 0.11;
        let expected = face.map(|v| 0.791 * (v + (grey - v) * 0.08));
        let fitting: Vec<usize> = (0..FACE_COUNT)
            .filter(|&k| {
                hands[k]
                    .iter()
                    .zip(expected)
                    .all(|(seen, v)| (seen - v).abs() < 0.003)
            })
            .collect();
        assert!(
            fitting.contains(&index),
            "face_{index:02}: {:?} for {expected:?}",
            hands[index]
        );
        // Anybody else's is seen not to belong. A few have a double.
        assert!(
            fitting.len() <= 2,
            "face_{index:02} could have the hands of {fitting:?}"
        );
    }
}

#[test]
fn portrait_and_exposed_skin_change_together_on_existing_rigs() {
    // Only the presentation gets a reduced snapshot. No routes run here.
    let town = sim::build_world(&shipped_seed(), default());
    let mut scene = WorldSnapshot::from(&town.public_snapshot(&sim::ActorId::from_raw("player")));
    scene
        .actors
        .retain(|a| matches!(a.id.0.as_str(), "player" | "fr5as" | "c6pkl"));
    scene
        .items
        .retain(|i| scene.actors.iter().any(|a| a.holds.contains(&i.id)));
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<WorldMirror>()
        .add_systems(Startup, setup_body_assets)
        .add_systems(Update, actors::reconcile_actor_views);

    let mut original = HashMap::new();
    for refresh in [false, true] {
        if refresh {
            scene.world_revision += 1;
            for actor in &mut scene.actors {
                if actor.id.0 != "player" {
                    actor.appearance.face_age = FaceAge::YoungAdult;
                }
            }
        }
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(scene.clone())
            .unwrap();
        app.update();
        let world = app.world_mut();
        let mut rigs = world.query::<(&ActorId, &BodyRig)>();
        let assets = world.resource::<BodyAssets>();
        let material = |part| {
            world
                .get::<MeshMaterial3d<StandardMaterial>>(part)
                .unwrap()
                .0
                .id()
        };
        assert_eq!(rigs.iter(world).count(), 2);
        for (id, rig) in rigs.iter(world) {
            let look = &world
                .resource::<WorldMirror>()
                .actor(id)
                .unwrap()
                .appearance;
            let portrait = assets.portrait(look);
            let face = world.get::<ActorFace>(rig.head).unwrap();
            if refresh {
                let (head, old) = original[id];
                assert_eq!(rig.head, head);
                assert_ne!(material(rig.head), old);
            } else {
                original.insert(id.clone(), (rig.head, material(rig.head)));
            }
            assert_eq!(material(rig.head), portrait.face.id());
            assert_eq!(face.palms, [rig.left_palm, rig.right_palm]);
            assert!(
                face.palms
                    .iter()
                    .all(|&e| material(e) == portrait.skin.id())
            );
            // The shape follows the painting, and the hat stays on.
            let form = *world.get::<heads::HeadForm>(rig.head).unwrap();
            assert_eq!(form, heads::HeadForm::of(look));
            assert_eq!(form.covered, rig.headgear.is_some());
            assert_eq!(
                world.get::<Mesh3d>(rig.head).unwrap().0,
                assets.heads.mesh(form)
            );
            // The neck and bare forearms are part of the body, which knows
            // the sitter's skin by number.
            assert_eq!(
                world.get::<MeshTag>(rig.body),
                Some(&assets.clothes(look).0)
            );
        }
    }
}

use super::*;
use crate::{
    city::{build_city, built_terraces, tangents},
    controller::CollisionWorld,
    materials::WindowGlassMaterial,
};
use bevy::{asset::AssetPlugin, transform::TransformPlugin};
use std::collections::BTreeMap;

#[test]
fn the_levers_shut_the_light_out_or_let_another_share_through() {
    assert_eq!(asked(false, None), THROUGH);
    assert_eq!(asked(true, None), 0.0);
    assert_eq!(asked(true, Some("0.3")), 0.0);
    assert_eq!(asked(false, Some("0.3")), 0.3);
    assert_eq!(asked(false, Some("0")), 0.0);
    assert_eq!(asked(false, Some("7")), 0.7);
    assert_eq!(asked(false, Some("much")), THROUGH);
}

/// It is lit from behind, and from before nearly as well as it was.
#[test]
fn a_thin_cloth_keeps_most_of_its_light_on_the_side_of_the_sun() {
    let cloth = StandardMaterial {
        base_color: Color::srgb(0.92, 0.90, 0.86),
        perceptual_roughness: 0.96,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let light = |material: &StandardMaterial| material.base_color.to_linear().green;
    let thin = let_through(cloth.clone(), THROUGH);
    let before = light(&thin) * (1.0 - thin.diffuse_transmission) / light(&cloth);
    let behind = light(&thin) * thin.diffuse_transmission / light(&cloth);
    assert!((0.75..0.9).contains(&before), "{before}");
    assert!((0.4..0.7).contains(&behind), "{behind}");
    assert_eq!(thin.base_color.alpha(), 1.0);
    assert!(thin.double_sided && thin.cull_mode.is_none());
    assert_eq!(thin.perceptual_roughness, cloth.perceptual_roughness);

    let shut = let_through(cloth.clone(), 0.0);
    assert_eq!(shut.base_color, cloth.base_color);
    assert_eq!((shut.diffuse_transmission, shut.thickness), (0.0, 0.0));
}

/// The things of thin cloth by their names, without the tile they are in or what is before them. The
/// washing has a material of its own that needs a renderer (`laundry/tests.rs`).
const THIN: [&str; 8] = [
    "Shopfront awnings",
    "Stall awning",
    "Alder Moorings sails",
    "Patched mill sails",
    "Wickmarket awnings",
    "Tally Bridge awning",
    "Terrace stair banner cloth",
    "awnings",
];

/// Both cities as the game builds them, until the first frame is drawn.
#[test]
fn light_goes_through_every_awning_and_through_no_sack() {
    let mut level = App::new();
    level
        .add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    for (city, mut app) in [("terraces", built_terraces()), ("level", level)] {
        app.add_plugins(TransformPlugin);
        tangents::install(&mut app);
        afar::install(&mut app);
        install(&mut app);
        app.update();

        let mut things = app.world_mut().query::<(
            &Name,
            &MeshMaterial3d<StandardMaterial>,
            Has<TransmittedShadowReceiver>,
        )>();
        let world = app.world();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let mut found = BTreeMap::new();
        for (name, material, shaded) in things.iter(world) {
            let whole = name.as_str();
            let kind = whole.rsplit(": ").next().unwrap();
            let kind = kind.split(" [").next().unwrap();
            let kind = kind.trim_end_matches(" from afar");
            let kind = kind.trim_end_matches(" far away");
            let material = materials.get(&material.0).unwrap();
            let lit = material.diffuse_transmission > 0.0;
            assert_eq!(lit, shaded, "{city}: {whole}");
            assert_eq!(lit, THIN.contains(&kind), "{city}: {whole}");
            if lit {
                assert!(material.thickness > 0.012, "{city}: {whole}");
                assert_eq!(material.alpha_mode, AlphaMode::Opaque);
                *found.entry(kind.to_owned()).or_insert(0) += 1;
            }
        }
        eprintln!("SHEER {city} {found:?}");
        // The great stair with its banners is only in the city that climbs.
        let kinds = THIN.len() - usize::from(city == "level");
        assert_eq!(found.len(), kinds, "{city}");
    }
}

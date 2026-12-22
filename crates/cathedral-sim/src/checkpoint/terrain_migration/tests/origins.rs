use super::*;
use crate::{Engine, EngineConfig, RestoreError, geometry_fingerprint};

const NO_NAV: u64 = 0xe866_b974_6530_70a6;
const NO_ROOMS: u64 = 0x4b5b_9a49_92ba_d7bd;
const SERVICE_DOOR_MOVED: u64 = 0xf401_b6b8_fda4_0f05;

#[test]
fn old_fingerprint_includes_room_y_but_not_ordinary_ground_or_mask() {
    let (nav, areas, shelters) = map();
    assert_eq!(nav.baked_node_count(), 10_169);
    assert_eq!(nav.node_count(), 10_215);
    assert_eq!(geometry_fingerprint(Some(nav), areas, shelters), CITY_V8);
    assert_eq!(geometry_fingerprint(None, areas, shelters), NO_NAV);
    let bare = NavData::from_parts(NAV, MASK).unwrap();
    assert_eq!(geometry_fingerprint(Some(&bare), areas, shelters), NO_ROOMS);

    // In-memory counterexample only. Move service_door (room 29) by 8 cm.
    let rooms = ROOMS_JSON.replacen("[-188.9, 4.235, 33.2]", "[-188.9, 4.315, 33.2]", 1);
    let changed = bare.with_rooms(&rooms).unwrap();
    assert_eq!(nav.node_xz(10198), changed.node_xz(10198));
    assert_eq!(changed.node_point(10198).y, 4.315);
    assert_eq!(
        geometry_fingerprint(Some(&changed), areas, shelters),
        SERVICE_DOOR_MOVED
    );
    let source = Origin::Frozen(LegacyMap {
        nav: &changed,
        areas,
        shelters,
    });
    assert_eq!(
        classify(8, 8, CITY_V8, source, &Survey::default()),
        Err(MigrationError::UnknownOrigin)
    );

    // A changed bit outside the city does not change the v8 fingerprint.
    let mut mask = MASK.to_vec();
    mask[0] ^= 1;
    let other = NavData::from_parts(NAV, &mask)
        .unwrap()
        .with_rooms(ROOMS_JSON)
        .unwrap();
    assert_ne!(nav, &other);
    assert_eq!(geometry_fingerprint(Some(&other), areas, shelters), CITY_V8);
    let source = Origin::Frozen(LegacyMap {
        nav: &other,
        areas,
        shelters,
    });
    assert_eq!(
        classify(8, 8, CITY_V8, source, &Survey::default()),
        Err(MigrationError::UnknownOrigin)
    );
}

#[test]
fn unproven_ambiguous_mismatched_and_other_maps_never_upgrade() {
    use MigrationError::*;
    let target = &Survey::default();
    let legacy = |geometry, origin| classify(8, 8, geometry, origin, target);
    assert_eq!(legacy(CITY_V8, frozen()), Ok(Mode::UpgradeV8));
    assert_eq!(legacy(CITY_V8, Origin::Unknown), Err(UnknownOrigin));
    assert_eq!(legacy(CITY_V8, Origin::Ambiguous), Err(AmbiguousOrigin));
    for geometry in [0, CITY_V8 ^ 1, NO_NAV, NO_ROOMS, SERVICE_DOOR_MOVED] {
        assert_eq!(legacy(geometry, frozen()), Err(UnknownOrigin));
    }
    for (header, body) in [(9, 8), (8, 9), (7, 8)] {
        assert_eq!(
            classify(header, body, CITY_V8, frozen(), target),
            Err(VersionMismatch { header, body })
        );
    }
    for version in [0, 7, 10, u32::MAX] {
        assert_eq!(
            classify(version, version, CITY_V8, frozen(), target),
            Err(UnsupportedVersion(version))
        );
    }
}

#[test]
fn matching_geometry_alone_never_replaces_a_terrain_mark() {
    use MigrationError::*;
    let model = Model {
        geometry: CITY_V8,
        terrain: [42; 32],
    };
    let marks = Marks {
        model,
        tracks: BTreeMap::new(),
        indices: BTreeMap::new(),
    };
    let marked = Origin::Marked(&marks);
    let scene = Survey {
        model,
        ..Default::default()
    };
    assert_eq!(classify(8, 8, CITY_V8, marked, &scene), Err(UnexpectedMark));
    assert_eq!(classify(9, 9, CITY_V8, frozen(), &scene), Err(MissingMark));
    assert_eq!(
        classify(9, 9, CITY_V8, marked, &scene),
        Ok(Mode::VerifyOnly)
    );
    assert_eq!(classify(9, 9, NO_ROOMS, marked, &scene), Err(WrongModel));
    for terrain in [[0; 32], [43; 32]] {
        let other = Survey {
            model: Model { terrain, ..model },
            ..Default::default()
        };
        assert_eq!(classify(9, 9, CITY_V8, marked, &other), Err(WrongModel));
    }
}

fn captured(config: EngineConfig) -> Checkpoint {
    let seed = crate::WorldSeed {
        items: vec![],
        characters: vec![character("player", "Player", Vec3::ZERO).sheet],
    };
    let prompts = crate::PromptEnv::new(
        include_str!("../../../../../../assets/prompts/turn.j2"),
        include_str!("../../../../../../assets/prompts/night.j2"),
        include_str!("../../../../../../assets/prompts/strings.toml"),
    )
    .unwrap();
    let engine = Engine::new(
        config,
        &seed,
        map().1.clone(),
        crate::SoundCatalog::from_toml_str(include_str!(
            "../../../../../../assets/sounds/catalog.toml"
        ))
        .unwrap(),
        prompts,
        Box::new(crate::FakeCognition::new()),
        Box::new(crate::NullTranscription),
        Box::new(crate::NullTts),
        Box::new(crate::NullSight),
        Default::default(),
        (Vec3::new(0.0, WALK_Y, 95.0), 0.0),
        0,
        0.0,
    )
    .unwrap();
    engine.checkpoint(0.0)
}

#[test]
fn existing_direct_verifier_accepts_its_own_map_including_without_nav() {
    let (nav, areas, shelters) = map();
    let config = EngineConfig {
        fake_mode: true,
        nav: None,
        shelters: Arc::new(shelters.clone()),
        ..Default::default()
    };
    let mut checkpoint = captured(config.clone());
    assert_eq!(checkpoint.version, 8);
    assert_eq!(checkpoint.geometry, NO_NAV);
    assert_eq!(checkpoint.verify(&config, areas), Ok(()));
    let scene = Survey::default();
    let ctx = scene.context(&config.player_id, 8, frozen());
    assert!(matches!(
        prepare(checkpoint.clone(), WALKING, &ctx),
        Err(MigrationError::UnknownOrigin)
    ));

    // Compare the same typed state against the existing checker's three
    // configurations, without restoring an engine or reading a slot.
    let mut other = config.clone();
    other.nav = Some(Arc::new(NavData::from_parts(NAV, MASK).unwrap()));
    assert_eq!(
        checkpoint.verify(&other, areas),
        Err(RestoreError::Geometry)
    );
    checkpoint.geometry = NO_ROOMS;
    assert_eq!(checkpoint.verify(&other, areas), Ok(()));
    other.nav = Some(Arc::new(nav.clone()));
    assert_eq!(
        checkpoint.verify(&other, areas),
        Err(RestoreError::Geometry)
    );
    checkpoint.geometry = CITY_V8;
    assert_eq!(checkpoint.verify(&other, areas), Ok(()));
    checkpoint.now = f64::NAN;
    assert!(matches!(
        checkpoint.verify(&other, areas),
        Err(RestoreError::Invalid(_))
    ));
    let mut invalid = scene.context(&config.player_id, 8, frozen());
    invalid.access.whole = |value, _| {
        if !value.now.is_finite() {
            Err("non-finite time".into())
        } else {
            Ok(())
        }
    };
    assert!(matches!(
        prepare(checkpoint, WALKING, &invalid),
        Err(MigrationError::InvalidState(_))
    ));
}

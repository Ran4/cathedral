//! A save from before the streets were baked anew goes on in the city as it is since.
//!
//! No bake is made here. A city of today is saved, and loaded on streets that were changed by
//! hand: with stones where somebody stands, on a dog and across the way of another, and with the
//! patches of the residents in another order, one of them gone and one spot of another.
use super::*;
use cathedral_sim::{WALK_Y, crowd::GeneratedRoutine, dogs::Dog, nav::residents::ResidentPatch};

/// Half the side of a stone, with room for a body round it.
const STONE_M: f64 = 1.0;

fn inside(stone: Vec3, at: Vec3) -> bool {
    (at.x - stone.x).abs().max((at.z - stone.z).abs()) < STONE_M
}

fn open(nav: &NavData, at: Vec3) -> bool {
    nav.on_layer(at).is_some() || nav.segment_walkable_exact(at, at)
}

/// The streets of today with these stones on them, and without a patch and a spot.
fn changed(stones: &[Vec3], gone: [&str; 2]) -> NavData {
    let world = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/world");
    let read = |name: &str| std::fs::read(world.join(name)).unwrap();
    let mut doc: Value = serde_json::from_slice(&read("navigation.json")).unwrap();
    let mut bits = read("navigation.bin");
    let grid = assets().nav.grid();
    for stone in stones {
        let (row, col) = grid.cell(stone.x - STONE_M, stone.z - STONE_M).unwrap();
        for (row, col) in (row..row + 10).flat_map(|r| (col..col + 10).map(move |c| (r, c))) {
            let (x, z) = grid.centre(row, col);
            if inside(*stone, Vec3::new(x, WALK_Y, z)) {
                let bit = row * grid.w + col;
                bits[bit / 8] &= !(0x80 >> (bit % 8));
            }
        }
    }
    let mut patches = doc["resident_places"].take();
    let shelter_spots = patches["shelter_spots"].take();
    let mut patches: Vec<Value> = serde_json::from_value(patches["patches"].take()).unwrap();
    doc["resident_places"] = serde_json::json!({ "patches": [] });
    let bare = NavData::from_parts(&doc.to_string(), &bits).unwrap();

    patches.reverse();
    patches.retain_mut(|patch| {
        let spots = patch["spots"].as_array_mut().unwrap();
        spots.retain(|spot| spot["id"] != gone[1]);
        let left = spots.len();
        patch["capacity"] = left.into();
        // The bake leaves out a patch with something in the way as well.
        let patch: ResidentPatch = serde_json::from_value(patch.clone()).unwrap();
        let point = |[x, z]: [f64; 2]| Vec3::new(x, WALK_Y, z);
        let clear = |a, b| bare.segment_walkable_exact(point(a), point(b));
        let first = patch.spots[0].xz;
        patch.id != gone[0]
            && [&patch.graph_path, &patch.home_path]
                .iter()
                .all(|way| way.windows(2).all(|p| clear(p[0], p[1])))
            && patch.spots.iter().all(|spot| clear(first, spot.xz))
    });
    doc["resident_places"] =
        serde_json::json!({ "patches": patches, "shelter_spots": shelter_spots });
    let nav = NavData::from_parts(&doc.to_string(), &bits).unwrap();
    nav.with_rooms(ROOMS_JSON).unwrap()
}

fn way(dog: &Dog) -> Vec<Vec3> {
    let dog = serde_json::to_value(dog).unwrap();
    serde_json::from_value(dog["path"].clone()).unwrap()
}

/// The patch and the spot of every resident, by their names.
fn homes(city: &City) -> BTreeMap<ActorId, (String, String)> {
    let cast = city.engine.world().characters.iter();
    cast.filter_map(|(id, who)| match &who.lore()?.generated_routine {
        Some(GeneratedRoutine::Resident { patch, spot }) => {
            Some((id.clone(), (patch.clone(), spot.clone())))
        }
        _ => None,
    })
    .collect()
}

/// The same, from the rows that the round goes by.
fn kept(city: &City, nav: &NavData) -> BTreeMap<ActorId, (String, String)> {
    let people = round_entry(city, "/residents/people").unwrap();
    let named = |(id, resident): (&String, &Value)| {
        let row = |field: &str| resident[field].as_u64().unwrap() as usize;
        let patch = nav.resident_places().patches.get(row("patch"));
        let spot = patch.and_then(|patch| patch.spots.get(row("preferred_spot")));
        let names = patch.zip(spot).map(|(p, s)| (p.id.clone(), s.id.clone()));
        (ActorId::from_raw(id.as_str()), names.unwrap_or_default())
    };
    people.as_object().unwrap().iter().map(named).collect()
}

#[test]
fn a_save_from_before_a_bake_goes_on_where_stones_have_come_since() {
    let today = &assets().nav;
    let mut a = City::with_crowd(Office::Dayspring, FAR_CORNER, 150);
    a.step_seconds = WALK_STEP;
    // A dog on its way over a stretch with room for a stone on it.
    let stretch = |dog: &Dog| {
        let to = *way(dog).first()?;
        let middle = (dog.position_m + to) * 0.5;
        (to.distance(dog.position_m) > 6.0).then_some(middle)
    };
    a.step_until(1500, "a dog on a long stretch", none, |city, _| {
        city.engine
            .world()
            .dogs
            .iter()
            .any(|dog| stretch(dog).is_some())
    });
    let dogs = &a.engine.world().dogs;
    let walker = dogs.iter().position(|dog| stretch(dog).is_some()).unwrap();
    let across = stretch(&dogs[walker]).unwrap();
    // Somebody with a round who stands in the street.
    let people = round_entry(&a, "/people").unwrap();
    let world = a.engine.world();
    let (stander, corner) = world
        .characters
        .iter()
        .filter(|(id, who)| {
            let legs = people[id.as_str()]["legs"].as_array();
            legs.is_some_and(|legs| !legs.is_empty())
                && !who.is_walking()
                && world.is_present(id)
                && !world.custody.holds(id)
        })
        .map(|(id, who)| (id.clone(), who.position_m()))
        .find(|&(_, at)| {
            today.on_layer(at).is_none()
                && today.segment_walkable_exact(at, at)
                && at.distance(across) > 40.0
        })
        .expect("somebody stands in the street");
    // Another dog is there as well.
    let other = usize::from(walker == 0);
    a.engine.world_mut().dogs[other].position_m = corner;

    // One resident loses the whole frontage, and another the spot.
    let before = homes(&a);
    assert_eq!(before.len(), 150);
    assert_eq!(kept(&a, today), before);
    let (left, (gone_patch, _)) = before.first_key_value().unwrap();
    let last_of_three = |(patch, spot): &(String, String)| {
        let spots = &today.resident_places().patch_for_spot(spot).unwrap().spots;
        patch != gone_patch && spots.len() > 2 && spots[0].id != *spot
    };
    let mut others = before.iter().filter(|(_, home)| last_of_three(home));
    let (moved, (_, gone_spot)) = others.next().unwrap();

    let stones = [corner, across];
    let streets = Arc::new(changed(&stones, [gone_patch, gone_spot]));
    let setup = EngineConfig {
        nav: Some(Arc::clone(&streets)),
        ..config(Office::Dayspring)
    };
    let saved = a.capture();
    let checkpoint = || serde_json::from_slice::<Checkpoint>(&saved).unwrap();
    // As it is, the save does not fit these streets.
    assert!(!open(&streets, corner) && !open(&streets, across));
    assert_ne!(kept(&a, &streets), before);
    // One of a city that nobody knows is still refused.
    let mut unknown = checkpoint();
    unknown.geometry ^= 1;
    let refused = City::restore_under(unknown, a.spatial_seq, setup.clone());
    assert!(matches!(refused, Err(RestoreError::Geometry)));

    let mut c = City::restore_under(checkpoint(), a.spatial_seq, setup).expect("it is taken in");
    let world = c.engine.world();
    for (id, was) in &a.engine.world().characters {
        let (was, now) = (was.position_m(), world.characters[id].position_m());
        if open(&streets, was) {
            assert_eq!(now, was, "{id} was in nobody's way");
        }
    }
    let aside = world.characters[&stander].position_m();
    assert!(
        open(&streets, aside) && aside.distance(corner) < 4.0,
        "{aside:?}"
    );
    assert!(streets.street_connector(aside).is_some());
    assert_eq!(world.dogs[other].position_m, world.dogs[other].base);
    assert!(way(&world.dogs[walker]).is_empty());

    // Everybody has the spot of the same name, but for those whose spot is gone.
    let after = homes(&c);
    assert_eq!(kept(&c, &streets), after);
    let spots: BTreeSet<&String> = after.values().map(|(_, spot)| spot).collect();
    assert_eq!(spots.len(), 150, "two share a spot");
    let places = streets.resident_places();
    for (id, home) in &before {
        let still = places.spot(&home.1).is_some();
        assert_eq!(
            after[id] == *home,
            still,
            "{id}: {home:?} and {:?}",
            after[id]
        );
    }
    assert!(after[left].0 != *gone_patch && after[moved].1 != *gone_spot);

    // They go on, and nobody goes through a stone.
    c.step_seconds = WALK_STEP;
    let mut settled = BTreeSet::new();
    for _ in 0..900 {
        c.step(Vec::new());
        let world = c.engine.world();
        let dogs = world
            .dogs
            .iter()
            .map(|dog| (dog.name.as_str(), dog.position_m));
        let cast = world.characters.iter();
        let cast = cast.filter(|(id, _)| world.is_present(id) && !world.custody.holds(id));
        let cast = cast.map(|(id, who)| (id.as_str(), who.position_m()));
        let within = cast
            .chain(dogs)
            .find(|&(_, at)| stones.iter().any(|s| inside(*s, at)));
        assert_eq!(within, None);
        for id in [left, moved] {
            let resident = world.characters[id].state.resident.as_ref();
            if resident.is_some_and(|resident| resident.spot.is_some()) {
                settled.insert(id.clone());
            }
        }
    }
    assert_eq!(settled.len(), 2, "both are at a spot again: {settled:?}");
}

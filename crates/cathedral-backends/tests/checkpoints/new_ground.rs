//! A save from before the streets were baked anew goes on in the city as it is since.
//!
//! No bake is made here. A city is saved, and loaded on streets that were changed by hand: with
//! stones where somebody stands, under a resident and across the way of a dog, and with the
//! patches of the residents in another order, one of them gone and one spot of another.
use super::*;
use cathedral_sim::{WALK_Y, crowd::GeneratedRoutine, dogs::Dog, nav::residents::ResidentPatch};

/// Half the side of a stone, with room for a body round it.
const STONE_M: f64 = 1.0;
/// It shuts every cell that has its middle on it, so this much of it is shut however it lies.
const SHUT_M: f64 = 0.85;
/// What the saves of the level city from 2026-12-24 say of its ground.
const BEFORE: u64 = 1_941_529_049_057_589_207;

/// How far a place is from the middle of a stone, along the side that is farther.
fn apart(stone: Vec3, at: Vec3) -> f64 {
    (at.x - stone.x).abs().max((at.z - stone.z).abs())
}

fn point([x, z]: [f64; 2]) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

/// Whether a way leads through a stone, with half a metre to spare.
fn meets(way: &[[f64; 2]], stone: Vec3) -> bool {
    way.windows(2).any(|p| {
        let (a, b) = (point(p[0]), point(p[1]));
        let steps = (a.distance(b) / 0.2).ceil().max(1.0) as usize;
        (0..=steps).any(|k| {
            let at = a + (b - a) * (k as f64 / steps as f64);
            apart(stone, at) < STONE_M + 0.5
        })
    })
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
            if apart(*stone, point([x, z])) < STONE_M {
                let bit = row * grid.w + col;
                bits[bit / 8] &= !(0x80 >> (bit % 8));
            }
        }
    }
    let mut patches = doc["resident_places"].take();
    let mut shelter_spots: Vec<Value> =
        serde_json::from_value(patches["shelter_spots"].take()).unwrap();
    let mut patches: Vec<Value> = serde_json::from_value(patches["patches"].take()).unwrap();
    doc["resident_places"] = serde_json::json!({ "patches": [] });
    let bare = NavData::from_parts(&doc.to_string(), &bits).unwrap();

    let stands = |spot: &Value| {
        let at = point(serde_json::from_value(spot["xz"].clone()).unwrap());
        bare.segment_walkable_exact(at, at)
    };
    shelter_spots.retain(|sheltered| stands(&sheltered["spot"]));
    patches.reverse();
    patches.retain_mut(|patch| {
        let spots = patch["spots"].as_array_mut().unwrap();
        spots.retain(|spot| spot["id"] != gone[1] && stands(spot));
        let left = spots.len();
        patch["capacity"] = left.into();
        // The bake leaves out a patch with something in the way as well.
        let patch: ResidentPatch = serde_json::from_value(patch.clone()).unwrap();
        let clear = |a, b| bare.segment_walkable_exact(point(a), point(b));
        left >= 2
            && patch.id != gone[0]
            && patch.graph_path[0] == patch.spots[0].xz
            && [&patch.graph_path, &patch.home_path]
                .iter()
                .all(|way| way.windows(2).all(|p| clear(p[0], p[1])))
            && patch.spots.iter().all(|s| clear(patch.spots[0].xz, s.xz))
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

/// The middle of the stretch that a dog is on, with room for a stone there.
fn stretch(dog: &Dog) -> Option<Vec3> {
    let to = *way(dog).first()?;
    let middle = (dog.position_m + to) * 0.5;
    (to.distance(dog.position_m) > 6.0).then_some(middle)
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

/// The spot that a resident stands at.
fn spot_of<'c>(city: &'c City, id: &ActorId) -> Option<&'c String> {
    let who = &city.engine.world().characters[id];
    let resident = who.state.resident.as_ref();
    resident.and_then(|resident| resident.spot.as_ref())
}

/// A resident who lingers at the last spot of their patch, which is not their own, where a stone
/// shuts nothing else of it.
fn lingers(city: &City) -> Option<(ActorId, Vec3)> {
    homes(city).into_iter().find_map(|(id, (_, own))| {
        let spot = spot_of(city, &id).filter(|spot| **spot != own)?;
        let patch = assets().nav.resident_places().patch_for_spot(spot)?;
        let (last, others) = patch.spots.split_last()?;
        let at = last.position();
        let line = [others[0].xz, others[others.len() - 1].xz];
        let free: [&[[f64; 2]]; 3] = [&line, &patch.graph_path, &patch.home_path];
        let there = city.position_of(id.as_str()).distance(at) < 0.2;
        (last.id == *spot && others.len() > 1 && there && !free.iter().any(|way| meets(way, at)))
            .then_some((id, at))
    })
}

#[test]
fn a_save_from_before_a_bake_goes_on_where_stones_have_come_since() {
    let today = &assets().nav;
    let mut a = City::with_crowd(Office::Dayspring, FAR_CORNER, 150);
    a.step_seconds = WALK_STEP;
    a.step_until(
        3000,
        "a dog on a long stretch and a resident off their spot",
        none,
        |city, _| {
            let mut dogs = city.engine.world().dogs.iter();
            dogs.any(|dog| stretch(dog).is_some()) && lingers(city).is_some()
        },
    );
    let dogs = &a.engine.world().dogs;
    let walker = dogs.iter().position(|dog| stretch(dog).is_some()).unwrap();
    let across = stretch(&dogs[walker]).unwrap();
    let (lingerer, off) = lingers(&a).unwrap();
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
                && !cathedral_sim::nav::in_the_nave(at.x, at.z)
                && today.segment_walkable_exact(at, at)
                && [across, off].iter().all(|stone| at.distance(*stone) > 40.0)
        })
        .expect("somebody stands in the street");
    // A child who has no round is on their spot as well, and another dog.
    let child = ActorId::from_raw("p00as");
    let other = usize::from(walker == 0);
    let world = a.engine.world_mut();
    assert_eq!(people["p00as"]["legs"].as_array().map(Vec::len), Some(0));
    world.dogs[other].position_m = corner;
    let playing = world.characters.get_mut(&child).unwrap();
    (playing.state.position_m, playing.state.movement) = (corner, None);

    // One resident loses the whole frontage, and another the spot.
    let before = homes(&a);
    assert_eq!(before.len(), 150);
    assert_eq!(kept(&a, today), before);
    let elsewhere = |id: &&ActorId| before[*id].0 != before[&lingerer].0;
    let left = before.keys().find(elsewhere).unwrap();
    let gone_patch = &before[left].0;
    let of_three = |id: &&ActorId| {
        let (patch, spot) = &before[*id];
        let spots = &today.resident_places().patch_for_spot(spot).unwrap().spots;
        elsewhere(id) && patch != gone_patch && spots.len() > 2 && spots[0].id != *spot
    };
    let moved = before.keys().find(of_three).unwrap();
    let gone_spot = &before[moved].1;

    let stones = [corner, across, off];
    let streets = Arc::new(changed(&stones, [gone_patch, gone_spot]));
    let setup = EngineConfig {
        nav: Some(Arc::clone(&streets)),
        ..config(Office::Dayspring)
    };
    let saved = a.capture();
    let checkpoint = |geometry: u64| {
        let mut checkpoint: Checkpoint = serde_json::from_slice(&saved).unwrap();
        checkpoint.geometry = geometry;
        checkpoint
    };
    // As it is, the save does not fit these streets.
    assert!(stones.iter().all(|stone| !open(&streets, *stone)));
    assert_ne!(kept(&a, &streets), before);
    // One of a city that nobody knows is still refused.
    let refused = City::restore_under(checkpoint(BEFORE ^ 1), a.spatial_seq, setup.clone());
    assert!(matches!(refused, Err(RestoreError::Geometry)));

    let taken_in = City::restore_under(checkpoint(BEFORE), a.spatial_seq, setup);
    let mut c = taken_in.expect("it is taken in");
    let world = c.engine.world();
    for (id, was) in &a.engine.world().characters {
        let (was, now) = (was.position_m(), world.characters[id].position_m());
        if open(&streets, was) {
            assert_eq!(now, was, "{id} was in nobody's way");
        }
    }
    let aside = [&stander, &child, &lingerer].map(|id| world.characters[id].position_m());
    for (at, stone) in aside.iter().zip([corner, corner, off]) {
        assert!(open(&streets, *at) && at.distance(stone) < 5.0, "{at:?}");
        assert!(streets.street_connector(*at).is_some());
    }
    assert!(
        aside[0].distance(aside[1]) >= 1.2,
        "they stand in each other"
    );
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
        let same = after[id] == *home;
        assert_eq!(same, still, "{id}: {home:?} and {:?}", after[id]);
    }
    assert_eq!(after[&lingerer], before[&lingerer]);
    assert!(after[left].0 != *gone_patch);
    assert!(after[moved].0 == before[moved].0 && after[moved].1 != *gone_spot);
    let told = &world.characters[left].state.daily_round[0];
    let patch = places
        .patches
        .iter()
        .find(|patch| patch.id == after[left].0);
    assert!(told.contains(&patch.unwrap().description), "{told}");

    // They go on, and nobody goes through a stone.
    c.step_seconds = WALK_STEP;
    let mut settled = BTreeSet::new();
    let mut trotted: f64 = 0.0;
    let sat = c.engine.world().dogs[walker].position_m;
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
            .find(|&(_, at)| stones.iter().any(|stone| apart(*stone, at) < SHUT_M));
        assert_eq!(within, None);
        trotted = trotted.max(world.dogs[walker].position_m.distance(sat));
        let residents = [left, moved, &lingerer].into_iter();
        settled.extend(residents.filter(|id| spot_of(&c, id).is_some()).cloned());
    }
    assert_eq!(
        settled.len(),
        3,
        "all three are at a spot again: {settled:?}"
    );
    assert!(trotted > 3.0, "the dog sits before the stone");
}

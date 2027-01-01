//! Those the law leads through the real streets (`law_and_order.md` M4), in
//! both cities: where the led one stands, and what becomes of them when the
//! officer does not get there.

mod prompt_support;

use std::sync::Arc;

use cathedral_sim::{
    ActorId, NavData, World,
    custody::{self, CUSTODY_ESCORT_CONTACT_M, Confinement, Station},
};
use prompt_support::{actor, asset, repo_root, seed_world};

const OFFICER: &str = "k0fb1";
const PRISONER: &str = "cb947";

fn level() -> NavData {
    let bits = std::fs::read(repo_root().join("assets/world/navigation.bin")).expect("the bitset");
    NavData::from_parts(&asset("world/navigation.json"), &bits).expect("the committed nav loads")
}

fn both_cities() -> [(&'static str, Arc<NavData>); 2] {
    [
        ("level", Arc::new(level())),
        ("terraces", Arc::new(NavData::terraced().expect("the terraced nav loads"))),
    ]
}

fn a_station_far_off() -> Station {
    Station {
        place_id: cathedral_sim::PlaceId::from_raw("pl_far"),
        name: "a gate far off".into(),
        point: cathedral_sim::Vec3::new(5000.0, 0.0, 5000.0),
        stone_house: false,
    }
}

fn place(world: &mut World, id: &ActorId, at: cathedral_sim::Vec3, yaw: f64) {
    let state = &mut world.characters.get_mut(id).expect("in the seed").state;
    state.position_m = at;
    state.facing_yaw = yaw;
}

/// The pace behind an officer is often no street: they turn a corner, or turn
/// to face somebody, and behind them is a house. Somebody let go in there
/// never took a step again, for no walk starts off the streets, in that game or
/// in any save of it.
#[test]
fn nobody_is_led_into_a_house() {
    for (city, nav) in both_cities() {
        let mut world = seed_world();
        let (officer, prisoner) = (actor(OFFICER), actor(PRISONER));
        world.nav = Some(nav.clone());
        world
            .custody
            .seize(prisoner.clone(), officer.clone(), None, a_station_far_off(), 0.0);
        let mut led = 0;
        for node in 0..nav.baked_node_count() {
            let at = nav.node_point(node);
            if !nav.is_walkable(at.x, at.z) {
                continue;
            }
            place(&mut world, &prisoner, at, 0.0);
            for turn in 0..8 {
                place(&mut world, &officer, at, f64::from(turn) * std::f64::consts::FRAC_PI_4);
                custody::follow_escorts(&mut world, 1.0);
                let stands = world.characters[&prisoner].position_m();
                assert!(
                    nav.segment_walkable_exact(at, stands) && !nav.wall_between(at, stands),
                    "{city}: the officer stands at {at:?} and the one they lead at {stands:?}"
                );
                assert!(at.distance(stands) < CUSTODY_ESCORT_CONTACT_M + 1e-9);
                led += 1;
            }
        }
        assert!(led > 5_000, "{city}: {led}");
        assert_eq!(
            world.custody.get(&prisoner).expect("still led").state,
            Confinement::InCharge
        );
    }
}

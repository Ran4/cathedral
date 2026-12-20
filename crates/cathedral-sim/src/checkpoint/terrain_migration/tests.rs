//! Independent, in-memory cases for M2. Only the shipped map and public game
//! types are used. No slot files, private captures, engine swap or clock tick.

use super::*;
use crate::{
    Character, CharacterSheet, Control, EconomicClass, Movement, Presence, Vec3, WALK_Y,
    rooms::{DoorState, ROOMS_JSON},
};
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

mod bodies;
mod dogs;
mod origins;
mod rooms;
mod routes;
mod state;

const NAV: &str = include_str!("../../../../../assets/world/navigation.json");
const MASK: &[u8] = include_bytes!("../../../../../assets/world/navigation.bin");
const STREET: Surface<u32> = Surface {
    id: 1,
    layer: Layer::Street,
};
const SKINNED_HALF_Y: f32 = 0.9_f32 + 0.002;
const WALKING: HostPose = HostPose {
    pitch: 0.10471976,
    flying: false,
};
type Marks = Bindings<u32, u32>;
type ResultOfPlan = Result<(Marks, Report), MigrationError>;

fn map() -> &'static (NavData, AreaMap, ShelterMap) {
    static DATA: OnceLock<(NavData, AreaMap, ShelterMap)> = OnceLock::new();
    DATA.get_or_init(|| {
        (
            NavData::from_parts(NAV, MASK)
                .unwrap()
                .with_rooms(ROOMS_JSON)
                .unwrap(),
            AreaMap::from_json_str(include_str!("../../../../../assets/world/areas.json")).unwrap(),
            ShelterMap::from_json_str(include_str!("../../../../../assets/world/shelters.json"))
                .unwrap(),
        )
    })
}

fn legacy_map() -> LegacyMap<'static> {
    let (nav, areas, shelters) = map();
    LegacyMap {
        nav,
        areas,
        shelters,
    }
}

fn frozen() -> Origin<'static, u32, u32> {
    Origin::Frozen(legacy_map())
}

fn character(id: &str, name: &str, at: Vec3) -> Character {
    Character::from_sheet(CharacterSheet {
        id: ActorId::from_raw(id),
        name: name.into(),
        control: if id == "player" {
            Control::Player
        } else {
            Control::Llm
        },
        back_story: String::new(),
        location_description: String::new(),
        appearance: Default::default(),
        voice_key: None,
        position_m: at,
        facing_yaw: 0.0,
        holds: vec![],
        pockets: vec![],
        frontbutt: None,
        goal: "None".into(),
        memories: vec![],
        knows: BTreeSet::new(),
        lore: None,
        presence: Presence::InCity,
        presence_epoch: 0,
        economic_class: EconomicClass::Resident,
    })
}

fn walk(path: Vec<Vec3>) -> Movement {
    Movement {
        exact_local: false,
        path,
        speed: 2.1,
        gait_phase: 73.88657589207897,
        patrol: None,
        choke_wait: 0.0,
    }
}

fn with_player(at: Vec3, yaw: f64) -> World {
    let mut world = World::new();
    let mut player = character("player", "Player", Vec3::new(0.0, WALK_Y, 95.0));
    player.state.position_m = at;
    player.state.facing_yaw = yaw;
    world.add_character(player);
    world
}

fn street_world() -> World {
    with_player(
        Vec3::new(58.900001525878906, 0.9019999504089355, 129.3000030517578),
        -0.3141592741012573,
    )
}

fn contact(rest: f32) -> Height {
    Height::Contact {
        rest,
        min: rest,
        max: rest,
    }
}

fn ordinary(point: Point<'_>, _: Lookup<Binding<u32>>, lift: f64) -> Result<Sample<u32>, Fault> {
    let height = match point.field.role {
        Role::Player => contact(lift as f32 + SKINNED_HALF_Y),
        Role::Body | Role::Dog => Height::Walk { floor: lift },
        Role::Dormant | Role::RoadOrigin => panic!("a dormant pose must not query a surface"),
        _ => Height::Anchor { reference: lift },
    };
    Ok(Sample {
        surface: STREET,
        height,
    })
}

/// Analytical *final* test surfaces. Per-test probes can demand a particular
/// footprint, direction, loaded door, gate, leg or remapped index.
struct Survey {
    model: Model,
    lift: f64,
    waypoint_delta: f64,
    variation: fn(Vec3) -> f64,
    sample: fn(Point<'_>, Lookup<Binding<u32>>, f64) -> Result<Sample<u32>, Fault>,
    check: fn(Side, Point<'_>, Binding<u32>) -> Result<(), Fault>,
    passage: fn(Leg<'_, u32, u32>) -> Result<Passage<u32, u32>, Fault>,
    index: fn(Side, &Field, usize) -> Result<IndexPair, Fault>,
    audit: fn(Side, &World, &Round, Option<&Marks>) -> Result<(), MigrationError>,
    cart: fn(Cart<'_, u32, u32>) -> Result<(), Fault>,
    private: PrivateFields,
}

impl Default for Survey {
    fn default() -> Self {
        Self {
            model: Model {
                geometry: 0xf401_b6b8_fda4_0f05,
                terrain: [1; 32],
            },
            lift: 3.0,
            waypoint_delta: 0.0,
            variation: |_| 0.0,
            sample: ordinary,
            check: |_, _, _| Ok(()),
            passage: |leg| {
                Ok(if leg.exact_local {
                    Passage::Local
                } else {
                    Passage::Street
                })
            },
            index: |_, _, _| Err(Fault::MissingIndex),
            audit: |_, _, _, _| Ok(()),
            cart: |_| {
                Err(Fault::MissingCartHistory {
                    possible_obstacle: None,
                })
            },
            private: PrivateFields {
                visit: |places, custody, round, _| {
                    assert!(places.is_empty() && custody.is_empty());
                    assert_eq!(round, &Round::default());
                    Ok(BTreeSet::new())
                },
                dog_path: |_| panic!("no dog in this case"),
            },
        }
    }
}

impl Scene<u32, u32> for Survey {
    fn model(&self) -> Model {
        self.model
    }

    fn frozen_map(&self) -> Option<LegacyMap<'_>> {
        Some(legacy_map())
    }

    fn cart(&self, cart: Cart<'_, u32, u32>) -> Result<(), Fault> {
        (self.cart)(cart)
    }

    fn audit(
        &self,
        side: Side,
        world: &World,
        round: &Round,
        marks: Option<&Marks>,
    ) -> Result<(), MigrationError> {
        world
            .check_invariants()
            .map_err(MigrationError::InvalidState)?;
        (self.audit)(side, world, round, marks)
    }

    fn sample(&self, point: Point<'_>, lookup: Lookup<Binding<u32>>) -> Result<Sample<u32>, Fault> {
        let lift = if lookup == Lookup::Frozen {
            0.0
        } else {
            self.lift
                + (self.variation)(point.at)
                + if point.waypoint.is_some() {
                    self.waypoint_delta
                } else {
                    0.0
                }
        };
        (self.sample)(point, lookup, lift)
    }

    fn check(&self, side: Side, point: Point<'_>, binding: Binding<u32>) -> Result<(), Fault> {
        (self.check)(side, point, binding)
    }

    fn passage(&self, leg: Leg<'_, u32, u32>) -> Result<Passage<u32, u32>, Fault> {
        (self.passage)(leg)
    }

    fn index(&self, side: Side, field: &Field, slot: usize) -> Result<IndexPair, Fault> {
        (self.index)(side, field, slot)
    }
}

impl Survey {
    fn context<'a>(
        &'a self,
        player: &'a ActorId,
        header: u32,
        origin: Origin<'a, u32, u32>,
    ) -> MigrationContext<'a, u32, u32> {
        MigrationContext {
            header,
            origin,
            player,
            scene: self,
            access: Access {
                whole: |_, _| panic!("unavailable EngineState reached"),
                parts: |_| panic!("unavailable EngineState reached"),
                fields: self.private,
            },
        }
    }

    // Exercise the same traversal as prepare on detached, typed world/round
    // values. Only the private EngineState split is left to integration.
    fn apply(
        &self,
        world: &mut World,
        round: &mut Round,
        pose: HostPose,
        saved: Option<&Marks>,
    ) -> ResultOfPlan {
        let (version, geometry, origin) = match saved {
            Some(marks) => (RESERVED_V9, self.model.geometry, Origin::Marked(marks)),
            None => (V8, CITY_V8, frozen()),
        };
        let player = ActorId::from_raw("player");
        let ctx = self.context(&player, version, origin);
        let mode = classify(version, version, geometry, origin, self)?;
        plan::convert(world, round, pose, &ctx, mode, self.model)
    }

    fn upgrade(&self, world: &mut World, pose: HostPose) -> ResultOfPlan {
        self.apply(world, &mut Round::default(), pose, None)
    }

    fn reread(&self, world: &mut World, pose: HostPose, marks: &Marks) {
        let before = world.clone();
        let (again, report) = self
            .apply(world, &mut Round::default(), pose, Some(marks))
            .unwrap();
        assert_eq!(again, *marks);
        assert_eq!(report.mode, Mode::VerifyOnly);
        assert_eq!((report.changed_heights, report.changed_indices), (0, 0));
        assert_eq!(*world, before);
    }
}

fn fault(result: ResultOfPlan, side: Side, field: Field, waypoint: Option<usize>, fault: Fault) {
    assert_eq!(
        result.unwrap_err(),
        MigrationError::At {
            side,
            field,
            waypoint,
            fault
        }
    );
}

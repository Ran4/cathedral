//! Street dogs — sim-owned wanderers that are *seen* but never simulated as
//! minds (`features/implemented/dogs.md`).
//!
//! A dog is deliberately none of the things a [`Character`](crate::character)
//! is: it has no sheet, no inbox, no `knows`, takes no turns, enters no
//! scheduler lane and never appears in `characters_within` — so it can never
//! cost a token, wake the novelty gate, or receive speech. What it *does* do
//! is stand in the world with a position, drift about its own few streets on
//! the same walkable bitset the cast uses, and appear on every nearby sheet
//! under `**dogs_nearby**` — unconditionally, with no `knows` gating, because
//! nobody needs an introduction to see a dog.
//!
//! The pack is hand-authored like the cast (the no-procedural-characters
//! rule): each dog has a name, a coat and a home patch, anchored where the
//! city already asserts dogs — the market bark anchors, the Sparr furnace
//! yard, the Shambles. Drifts use pure [`hash01`]-style rolls. The two
//! market dogs can break off a drift to follow food the player carries.
//!
//! Positions reach the host on their own hot channel
//! ([`EngineMessage::Dogs`](crate::engine::EngineMessage::Dogs)), the
//! `Movement`/`Lamps` shape: republished whole when any dog moves, never
//! bumping `world_revision`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::ids::{ActorId, DogId};
use crate::math::Vec3;
use crate::nav::{NavData, WALK_Y};
use crate::{Office, World};

/// A dog's amble — slower than the cast's [`WALK_SPEED_MPS`](crate::WALK_SPEED_MPS)
/// (2.1): a street dog drifts, it does not march.
pub const DOG_TROT_MPS: f64 = 1.7;

/// Give a resting dog time to transfer its weight before reaching cruise pace.
pub const DOG_ACCEL_MPS2: f64 = 1.8;
/// Braking applies to the final approach and corners requiring a planted turn.
pub const DOG_BRAKE_MPS2: f64 = 2.8;
/// Leave time for supporting steps during a sharp change of direction.
pub const DOG_TURN_RAD_S: f64 = std::f64::consts::FRAC_PI_2;
const TRAVEL_ALIGNMENT_RAD: f64 = 0.30;

/// Gait cycles per metre — quicker than the human `GAIT_CADENCE` (0.67)
/// because the stride is half as long.
pub const DOG_GAIT_CADENCE: f64 = 1.15;

/// Below this a dog reads as standing in the sheet's `moving` flag.
/// The render rig also handles slower start/stop
/// steps so a rising dog does not slide before the sheet calls it moving.
pub const DOG_SETTLED_MPS: f64 = 0.15;

const NOTICE_M: f64 = 6.0;
const SIT_M: f64 = 3.0;
// A player walks at 8 m/s. Let them get a few strides ahead once noticed.
const LOSE_SIGHT_M: f64 = 12.0;

/// A market dog's exception to its ordinary wander. The same pose request
/// reaches the rig even when neither position nor heading has changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FoodFocus {
    Notice,
    Follow,
    Sit,
    WatchAtEdge,
}

/// Read the actual holder once for the pack. An offered or pocketed portion
/// is still there until it changes hands or is consumed.
pub(crate) fn food_carrier(world: &World, player: &ActorId) -> Option<Vec3> {
    if !matches!(
        world.current_time?.office,
        Office::Dayspring | Office::HighWick | Office::Waning
    ) || !world.is_present(player)
    {
        return None;
    }
    let player = world.characters.get(player)?;
    let at = player.position_m();
    if player.control() != crate::Control::Player || (at.y - WALK_Y).abs() > 1.0 {
        return None;
    }
    player
        .holds()
        .iter()
        .any(|id| {
            world.items.get(id).is_some_and(|item| {
                item.quantity > 0
                    && matches!(
                        item.kind.as_str(),
                        "herring" | "smoked_eel" | "pie" | "meat"
                    )
            })
        })
        .then_some(Vec3::new(at.x, WALK_Y, at.z))
}

/// The coat, for the host's material choice. Render vocabulary only — the
/// sheet renders the authored `description` prose instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DogCoat {
    Brindle,
    Black,
    Grey,
    Fawn,
    White,
    Pied,
}

/// One street dog. World state like a character's position: stepped on the
/// movement tick, never part of the cold public snapshot.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Dog {
    pub id: DogId,
    /// The authored name — for logs and the lore record. Never rendered on a
    /// sheet: people know *of* the dog, not its kennel name.
    pub name: String,
    /// The noun phrase every sheet shows, lowercase, article included:
    /// `a lean brindle dog`.
    pub description: String,
    pub coat: DogCoat,
    /// Body scale for the host's puppet, `1.0` = a middling street dog.
    pub build: f32,
    /// The home patch the leash circles.
    pub base: Vec3,
    pub leash_m: f64,
    pub position_m: Vec3,
    pub facing_yaw: f64,
    /// Current amble speed in m/s; `0.0` while resting.
    pub speed: f64,
    /// Advances with distance walked, like a character's — the host swings
    /// legs off it.
    pub gait_phase: f64,
    /// Remaining waypoints of the current drift.
    path: Vec<Vec3>,
    /// Seconds until the next drift, or the current look/settle ends.
    rest_s: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    food: Option<FoodFocus>,
    /// Decision counter salting the wander rolls.
    epoch: u64,
}

/// What the host sees of one dog, on the hot channel. The static fields
/// (name, coat, build) ride along so the first message is enough to spawn a
/// body from — ten dogs at 20 Hz is nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct DogView {
    pub id: DogId,
    pub name: String,
    pub coat: DogCoat,
    pub build: f32,
    pub position_m: Vec3,
    pub facing_yaw: f64,
    pub speed: f32,
    pub gait_phase: f32,
    pub food: Option<FoodFocus>,
}

impl Dog {
    pub fn view(&self) -> DogView {
        DogView {
            id: self.id.clone(),
            name: self.name.clone(),
            coat: self.coat,
            build: self.build,
            position_m: self.position_m,
            facing_yaw: self.facing_yaw,
            speed: self.speed as f32,
            gait_phase: self.gait_phase as f32,
            food: self.food,
        }
    }

    pub fn is_moving(&self) -> bool {
        self.speed >= DOG_SETTLED_MPS
    }
}

/// One authored row of the pack.
struct DogSeedRow {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    coat: DogCoat,
    build: f32,
    /// The anchor, XZ on the walk plane; snapped to the nearest graph node at
    /// seed time when the authored point misses the walkable bitset.
    x: f64,
    z: f64,
    leash_m: f64,
}

/// The whole dog population — authored, never spread, exactly like the cast.
/// Anchors sit where the city already asserts dogs: the six market-bark
/// anchors the soundscape plays (`src/soundscape.rs::MARKET_DOG_ANCHORS`),
/// Jonet Sparr's yard-dogs at the furnace yard (`lore/families/family_sparr.md`),
/// the Shambles' slaughter courts, the Eelback fish lanes, and the
/// cathedral's own forecourt paving.
const PACK: &[DogSeedRow] = &[
    DogSeedRow {
        id: "dog_wick",
        name: "Bracken",
        description: "a rangy brindle dog",
        coat: DogCoat::Brindle,
        build: 1.0,
        // In the open middle of the square. The street net does not know the houses and the
        // stalls round it, and a longer leash leads through them.
        x: -14.0,
        z: 245.0,
        leash_m: 9.0,
    },
    DogSeedRow {
        id: "dog_tallage",
        name: "Marrow",
        description: "a heavy black dog with a grey muzzle",
        coat: DogCoat::Black,
        build: 1.12,
        x: -222.6,
        // The street net does not know the bridge's pier, the balance or the goods. This much
        // of the square is clear of them.
        z: 58.0,
        leash_m: 9.0,
    },
    DogSeedRow {
        id: "dog_coswald",
        name: "Sedge",
        description: "a smoke-grey wolfhound",
        coat: DogCoat::Grey,
        build: 1.15,
        // The corner of the yard where the masons have nothing: the street net does not
        // know what they have built since, and a longer leash leads through it. In the
        // level city it would also lead round half the town, from one node to the next.
        x: 252.4,
        z: 128.5,
        leash_m: 8.0,
    },
    DogSeedRow {
        id: "dog_green",
        name: "Pip",
        description: "a small white ratting dog",
        coat: DogCoat::White,
        build: 0.72,
        x: -221.2,
        z: -255.5,
        leash_m: 24.0,
    },
    DogSeedRow {
        id: "dog_stonegate",
        name: "Warden",
        description: "a broad-headed fawn mastiff",
        coat: DogCoat::Fawn,
        build: 1.2,
        x: 335.0,
        z: 94.5,
        leash_m: 26.0,
    },
    DogSeedRow {
        id: "dog_rivergate",
        name: "Eel",
        description: "a wiry black-and-white dog",
        coat: DogCoat::Pied,
        build: 0.9,
        x: -353.5,
        z: -94.5,
        leash_m: 26.0,
    },
    DogSeedRow {
        id: "dog_sparr",
        name: "Cinder",
        description: "a chain-galled tawny yard dog",
        coat: DogCoat::Fawn,
        build: 1.1,
        x: -112.0,
        z: 270.0,
        leash_m: 20.0,
    },
    DogSeedRow {
        id: "dog_shambles",
        name: "Gnaw",
        description: "a butcher's cur with a torn ear",
        coat: DogCoat::Brindle,
        build: 0.95,
        x: -294.0,
        z: 220.0,
        leash_m: 22.0,
    },
    DogSeedRow {
        id: "dog_eelback",
        name: "Smoke",
        description: "a grey-muzzled fish-lane dog",
        coat: DogCoat::Grey,
        build: 0.9,
        x: -275.5,
        z: -328.6,
        leash_m: 22.0,
    },
    DogSeedRow {
        id: "dog_forecourt",
        name: "Alms",
        description: "a patient dun beggar's dog",
        coat: DogCoat::Fawn,
        build: 0.95,
        x: 0.0,
        z: 100.0,
        leash_m: 28.0,
    },
];

/// Build the authored pack against the street graph. An anchor that misses
/// the walkable bitset (the city plan shifts under authored numbers) snaps to
/// the nearest graph node instead of being dropped — a dog with a slightly
/// moved home is right; a missing dog is a silent hole.
pub fn seed_pack(nav: &NavData) -> Vec<Dog> {
    PACK.iter()
        .map(|row| {
            let authored = Vec3::new(row.x, WALK_Y, row.z);
            let base = if nav.is_walkable(authored.x, authored.z) {
                authored
            } else {
                nav.nearest_node(authored.x, authored.z)
                    .map_or(authored, |node| nav.node_point(node))
            };
            let id = DogId::from_raw(row.id);
            // Stagger the first drift so the pack does not set off as one.
            let rest_s = 3.0 + dog_hash01("dog_first_rest", &id, 0) * 8.0;
            Dog {
                id,
                name: row.name.to_string(),
                description: row.description.to_string(),
                coat: row.coat,
                build: row.build,
                base,
                leash_m: row.leash_m,
                position_m: base,
                facing_yaw: 0.0,
                speed: 0.0,
                gait_phase: 0.0,
                path: Vec::new(),
                rest_s,
                food: None,
                epoch: 0,
            }
        })
        .collect()
}

/// Read again where each dog of a loaded save belongs. The save holds its place and its
/// leash with the rest of it, so a dog that has been given others since would keep to the
/// old ones for good. It begins at its new place, as on the first morning: from where it
/// stood, that can be further off than it ever walks. The others go on as they were.
pub(crate) fn rehome(dogs: &mut [Dog], nav: &NavData) {
    for home in seed_pack(nav) {
        let old = dogs.iter_mut().find(|dog| dog.id == home.id);
        if let Some(dog) = old
            && (dog.base, dog.leash_m) != (home.base, home.leash_m)
        {
            *dog = home;
        }
    }
}

/// After a bake of the streets. Nothing looks at the ground under a dog that has set off, so one
/// whose way leads through something new forgets where it was going. One that stands in it begins
/// at home.
pub(crate) fn step_aside(dogs: &mut [Dog], nav: &NavData) {
    let home = seed_pack(nav);
    for dog in dogs {
        let ends = dog.path.iter().copied();
        let starts = std::iter::once(dog.position_m).chain(ends.clone());
        if !nav.segment_walkable_exact(dog.position_m, dog.position_m) {
            if let Some(home) = home.iter().find(|home| home.id == dog.id) {
                *dog = home.clone();
            }
        } else if !starts
            .zip(ends)
            .all(|(a, b)| nav.segment_walkable_exact(a, b))
        {
            dog.path.clear();
            dog.speed = 0.0;
        }
    }
}

/// Advance every dog by `dt` (one movement slice). Returns whether any pose
/// changed — the engine's cue to republish the hot channel.
///
/// The same shape as `World::step_movement`, minus everything a dog does not
/// have: no Needle claim (a dog slips between legs), no separation steering,
/// no lane discipline. Between drifts a dog rests a hashed few seconds where
/// it stands.
pub fn step_dogs(dogs: &mut [Dog], dt: f64, nav: &NavData) -> bool {
    step_with_carrier(dogs, dt, nav, None)
}

/// The city supplies the live carrier. Standalone route and rig previews
/// have no player and still exercise the same movement code.
pub(crate) fn step_with_carrier(
    dogs: &mut [Dog],
    dt: f64,
    nav: &NavData,
    carrier: Option<Vec3>,
) -> bool {
    let mut changed = false;
    for dog in dogs {
        // Publish the last zero-speed sample and changes of attention even
        // when all four paws stay planted. A held sit stays quiet.
        let before = dog.pose();
        if let Some(at) = carrier.filter(|&at| dog.sees_food(at, nav)) {
            dog.follow_food(at, dt, nav);
        } else if dog.food.is_some() {
            dog.lose_interest();
        } else {
            dog.wander(dt, nav);
        }
        changed |= dog.pose() != before;
    }
    changed
}

impl Dog {
    fn pose(&self) -> (Vec3, f64, f64, Option<FoodFocus>) {
        (self.position_m, self.facing_yaw, self.speed, self.food)
    }

    fn sees_food(&self, at: Vec3, nav: &NavData) -> bool {
        if !matches!(self.id.as_str(), "dog_green" | "dog_wick") {
            return false;
        }
        let fresh = self.food.is_none();
        let limit = if fresh { NOTICE_M } else { LOSE_SIGHT_M };
        self.position_m.distance_squared(at) <= limit * limit
            && self.position_m.distance(self.base) <= self.leash_m
            && (!fresh || at.distance(self.base) <= self.leash_m)
            && nav.segment_walkable_exact(self.position_m, at)
    }

    fn lose_interest(&mut self) {
        self.food = None;
        self.speed = 0.0;
        self.rest_s = 1.5; // Time to unfold before the next ordinary drift.
    }

    fn follow_food(&mut self, at: Vec3, dt: f64, nav: &NavData) {
        let offset = at - self.position_m;
        let direction = offset.normalize_or(Vec3::NEG_Z);
        if at.distance(self.base) > self.leash_m {
            // Only a dog already following may watch someone leave. No
            // further stride, even if a chase would still be walkable.
            if self.food != Some(FoodFocus::WatchAtEdge) {
                self.food = Some(FoodFocus::WatchAtEdge);
                self.rest_s = 3.0;
            }
            self.speed = 0.0;
            self.face(direction, dt);
            self.rest_s -= dt;
            if self.rest_s <= 1e-9 {
                self.lose_interest();
            }
            return;
        }

        if self.food.is_none() {
            self.path.clear(); // Discard the interrupted drift, including its last leg.
            self.food = Some(FoodFocus::Notice);
            self.rest_s = 0.45;
        }
        if self.food == Some(FoodFocus::Notice) && self.rest_s > 1e-9 {
            self.speed = 0.0;
            self.face(direction, dt);
            self.rest_s -= dt;
            return;
        }

        let gap = offset.length() - SIT_M;
        if self.food == Some(FoodFocus::Sit)
            && gap.abs() <= 0.15
            && yaw_delta((-direction.x).atan2(-direction.z), self.facing_yaw).abs() <= 0.40
        {
            // The head can follow a small shuffle without moving the paws.
            return;
        }

        // Give even a dog already standing at three metres a settling
        // beat. A previous watch at the rim has its own, longer timer.
        if self.food != Some(FoodFocus::Follow) || gap.abs() > 0.01 {
            self.rest_s = 0.35;
        }
        self.food = Some(FoodFocus::Follow);
        if gap.abs() > 0.01 {
            let goal = at - direction * SIT_M;
            // Approaching strides are a subset of the clear sight segment
            // inside a convex leash. If crowded, check behind us as well.
            if gap > 0.0
                || (goal.distance(self.base) <= self.leash_m
                    && nav.segment_walkable_exact(self.position_m, goal))
            {
                self.advance(goal, None, DOG_TROT_MPS, dt);
            } else {
                self.speed = 0.0;
                self.face(direction, dt);
            }
            return;
        }

        self.speed = 0.0;
        if self.face(direction, dt) < 0.01 {
            self.rest_s -= dt;
            if self.rest_s <= 1e-9 {
                self.food = Some(FoodFocus::Sit);
            }
        }
    }

    fn wander(&mut self, dt: f64, nav: &NavData) {
        if self.path.is_empty() {
            self.speed = 0.0;
            self.rest_s -= dt;
            if self.rest_s > 0.0 {
                return;
            }
            self.epoch = self.epoch.wrapping_add(1);
            let Some(path) = drift_path(nav, self) else {
                // Nowhere to go — sit a little and try again.
                self.rest_s = 4.0;
                return;
            };
            self.path = path;
            // Roll the next rest once, leaving room for a complete longer idle.
            self.rest_s = 5.0 + dog_hash01("dog_rest", &self.id, self.epoch) * 14.0;
        }

        // Keep one pace through all waypoint joins of a drift.
        let cruise = if dog_hash01("dog_pace", &self.id, self.epoch) < 0.38 {
            0.65 + f64::from(self.build) * 0.16
        } else {
            DOG_TROT_MPS
        };
        if self.advance(self.path[0], self.path.get(1).copied(), cruise, dt) {
            self.path.remove(0);
        }
    }

    /// A planted turn. Return the angle still to go.
    fn face(&mut self, direction: Vec3, dt: f64) -> f64 {
        let desired = (-direction.x).atan2(-direction.z);
        let turn = yaw_delta(desired, self.facing_yaw);
        self.facing_yaw += turn.clamp(-DOG_TURN_RAD_S * dt, DOG_TURN_RAD_S * dt);
        yaw_delta(desired, self.facing_yaw).abs()
    }

    /// One stride for both kinds of travel. Return true at the waypoint.
    fn advance(&mut self, waypoint: Vec3, next: Option<Vec3>, cruise: f64, dt: f64) -> bool {
        let start = self.position_m;
        let to = Vec3::new(waypoint.x - start.x, 0.0, waypoint.z - start.z);
        let distance = to.length();
        let mut aligned = true;
        let mut stop_at_waypoint = next.is_none();
        if distance > 1e-9 {
            let dir = to / distance;
            // Translation waits until the dog mostly faces its route.
            aligned = self.face(dir, dt) <= TRAVEL_ALIGNMENT_RAD;
            if let Some(next) = next {
                let onward = Vec3::new(next.x - waypoint.x, 0.0, next.z - waypoint.z);
                if onward.length() > 1e-9 {
                    // Slow before a sharp corner so its turn does not
                    // begin with a full-speed sideways or backward step.
                    stop_at_waypoint |=
                        dir.dot(onward / onward.length()) < TRAVEL_ALIGNMENT_RAD.cos();
                }
            }
        }
        let target_speed = if !aligned {
            0.0
        } else if stop_at_waypoint {
            cruise.min((2.0 * DOG_BRAKE_MPS2 * distance).sqrt())
        } else {
            cruise
        };
        let travel_speed = target_speed.min(self.speed + DOG_ACCEL_MPS2 * dt);
        let step = travel_speed * dt;
        if distance <= step {
            self.position_m = Vec3::new(waypoint.x, WALK_Y, waypoint.z);
            self.speed = if dt > 0.0 { distance / dt } else { 0.0 };
        } else {
            let dir = to / distance;
            self.position_m = Vec3::new(start.x + dir.x * step, WALK_Y, start.z + dir.z * step);
            self.speed = travel_speed;
        }
        self.gait_phase += self.speed * dt * DOG_GAIT_CADENCE;
        distance <= step
    }
}

fn yaw_delta(target: f64, current: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    (target - current + PI).rem_euclid(TAU) - PI
}

/// No drift in the terraced city is longer than so many leashes.
const LONGEST_DRIFT: f64 = 2.5;

/// Where the houses and the goods of Maren's Green stand, as boxes `[x0, z0, x1, z1]`. The street
/// net was baked before them and knows none of it, so Pip has to. `src/city/green/tests.rs` holds
/// this list to what stands there. It goes when the net is baked anew.
const GREEN: [[f64; 4]; 25] = [
    [-239.5, -243.8, -231.6, -241.0],
    [-238.3, -241.3, -232.5, -234.3],
    [-237.2, -270.6, -235.9, -267.2],
    [-233.7, -242.3, -221.7, -220.7],
    [-232.3, -249.0, -227.7, -245.8],
    [-228.5, -243.5, -226.9, -242.1],
    [-228.2, -246.5, -223.0, -242.9],
    [-226.9, -269.8, -225.3, -266.4],
    [-225.9, -255.3, -223.0, -249.1],
    [-224.4, -264.0, -222.1, -259.9],
    [-224.2, -250.1, -220.5, -246.0],
    [-223.2, -243.0, -222.0, -241.8],
    [-222.2, -246.9, -220.2, -240.1],
    [-221.3, -251.2, -218.8, -248.2],
    [-220.7, -254.7, -219.9, -254.0],
    [-220.6, -238.3, -218.5, -232.9],
    [-220.5, -248.5, -218.6, -242.6],
    [-213.4, -263.0, -212.2, -261.8],
    [-208.1, -251.7, -206.2, -246.9],
    [-207.3, -256.4, -205.8, -252.4],
    [-207.0, -260.1, -202.0, -256.7],
    [-206.8, -262.0, -205.0, -259.5],
    [-205.7, -243.7, -203.5, -239.6],
    [-203.0, -241.0, -201.2, -239.7],
    [-202.3, -243.8, -200.5, -242.2],
];

/// The boxes that a dog keeps out of, though the net is open there.
fn shut(id: &DogId) -> &'static [[f64; 4]] {
    if id.as_str() == "dog_green" {
        &GREEN
    } else {
        &[]
    }
}

/// Does the straight way from `a` to `b` go through a box?
fn crosses(a: Vec3, b: Vec3, [x0, z0, x1, z1]: [f64; 4]) -> bool {
    let mut within = [0.0_f64, 1.0];
    for (from, to, low, high) in [(a.x, b.x, x0, x1), (a.z, b.z, z0, z1)] {
        let step = to - from;
        if step.abs() < 1e-9 {
            if from <= low || from >= high {
                return false;
            }
            continue;
        }
        let [u, v] = [(low - from) / step, (high - from) / step];
        within = [within[0].max(u.min(v)), within[1].min(u.max(v))];
    }
    within[0] < within[1]
}

/// A drift that keeps out of what the net does not know. `None` when it would go through: then the
/// dog sits a little and thinks of another. One that lies in a box already may leave it.
fn drift_path(nav: &NavData, dog: &Dog) -> Option<Vec<Vec3>> {
    let path = stroll(nav, dog)?;
    let here = dog.position_m;
    let starts = std::iter::once(&here).chain(&path);
    let free = starts.zip(&path).all(|(a, b)| {
        let boxes = shut(&dog.id).iter();
        let mut boxes = boxes.filter(|shut| !crosses(here, here, **shut));
        !boxes.any(|shut| crosses(*a, *b, *shut))
    });
    free.then_some(path)
}

/// A drift: a hashed walkable point within the leash, routed over the street
/// graph, the exact target appended as the final off-graph stride (the
/// `route_path_to_point` idea without the lane offset — dogs hold no lane) —
/// but only when the bitset vouches for the whole stride, not just its ends.
/// `None` when a few tries all land on stone, or when the way to the place that
/// was found is shut and there is no short one round.
fn stroll(nav: &NavData, dog: &Dog) -> Option<Vec<Vec3>> {
    let target = (0..6).find_map(|attempt| {
        let angle = dog_hash01("dog_wander_angle", &dog.id, dog.epoch ^ (attempt as u64))
            * std::f64::consts::TAU;
        // 3 m minimum: a drift to your own feet is a rest, and rests are
        // already the other branch.
        let radius = 3.0
            + dog_hash01(
                "dog_wander_radius",
                &dog.id,
                dog.epoch.wrapping_add(attempt as u64),
            ) * (dog.leash_m - 3.0).max(0.0);
        let candidate = Vec3::new(
            dog.base.x + angle.cos() * radius,
            WALK_Y,
            dog.base.z + angle.sin() * radius,
        );
        nav.is_walkable(candidate.x, candidate.z)
            .then_some(candidate)
    })?;

    // Between the terraces the nearest node can be on the other side of a wall, and
    // what lies near can be a long way round. The level city keeps the walks that its
    // dogs have always had.
    let way_round = || -> Option<Vec<Vec3>> {
        let way = nav.connected_route(dog.position_m, target, 0.0)?;
        let near = way.length_m <= LONGEST_DRIFT * dog.leash_m;
        near.then(|| way.points.into_iter().skip(1).collect())
    };
    if nav.is_terraced() {
        return way_round();
    }

    let mut path: Vec<Vec3> = nav
        .route_between(dog.position_m, target)
        .map(|route| route.points.clone())
        .unwrap_or_default();
    // Trim the leading node when it is where we already stand.
    if path
        .first()
        .is_some_and(|point| planar_close(*point, dog.position_m))
    {
        path.remove(0);
    }
    // The graph ends at a node; the sniff-worthy spot is a stride off it. That
    // stride is a straight line no graph edge vouches for, and a walkable
    // target says nothing about a wall or canal edge between the node and it —
    // so walk the stretch across the bitset first, and let a blocked stride
    // end the drift at the node instead.
    if !path
        .last()
        .is_some_and(|point| planar_close(*point, target))
    {
        let from = path.last().copied().unwrap_or(dog.position_m);
        if nav.segment_walkable(from, target) {
            path.push(target);
        }
    }
    // The way to the nearest node is a straight line as well, and something can stand on it.
    let starts = std::iter::once(&dog.position_m).chain(&path);
    if !starts.zip(&path).all(|(a, b)| nav.segment_walkable(*a, *b)) {
        return way_round();
    }
    (!path.is_empty()).then_some(path)
}

fn planar_close(a: Vec3, b: Vec3) -> bool {
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    dx * dx + dz * dz < 0.25
}

/// [`crate::world::hash01`] for a dog id — the same pure roll, salted by the
/// dog's own id so the pack never moves in lockstep.
fn dog_hash01(salt: &str, id: &DogId, epoch: u64) -> f64 {
    let mut hasher = DefaultHasher::new();
    salt.hash(&mut hasher);
    id.as_str().hash(&mut hasher);
    epoch.hash(&mut hasher);
    (hasher.finish() >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod herring_dog;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pack_ids_are_unique_and_descriptions_read_as_noun_phrases() {
        let mut ids: Vec<&str> = PACK.iter().map(|row| row.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), PACK.len(), "duplicate dog id in the pack");
        for row in PACK {
            assert!(
                row.description.starts_with("a "),
                "'{}' must be an article-led noun phrase",
                row.description
            );
            assert!(row.leash_m > 3.0, "a leash must leave room to drift");
        }
    }

    #[test]
    fn hashed_rolls_are_deterministic_and_in_range() {
        let id = DogId::from_raw("dog_wick");
        for epoch in 0..64 {
            let roll = dog_hash01("dog_rest", &id, epoch);
            assert!((0.0..1.0).contains(&roll));
            assert_eq!(roll, dog_hash01("dog_rest", &id, epoch));
        }
    }

    /// The final off-graph stride is a straight line no graph edge vouches
    /// for: a walkable target across an unwalkable band used to be appended
    /// anyway, and the dog cut straight through. Every sampled point of a
    /// drift must be walkable, not merely its waypoints.
    #[test]
    fn a_drift_never_strides_through_stone() {
        // Two shores of walkable ground with a 3 m unwalkable band between
        // them: a pocket around the dog — deliberately smaller than the 3 m
        // minimum drift radius, so no hashed target can land in it — holding
        // the only graph node, and open ground from x = 6 on. Every accepted
        // target therefore lies across the band with both endpoints walkable:
        // exactly the layout where the old append cut through.
        let (w, h) = (40usize, 40usize);
        let (x0, z0, cell) = (-20.0, -20.0, 1.0);
        let mut bitset = vec![0u8; (w * h).div_ceil(8)];
        for row in 0..h {
            for col in 0..w {
                let cx = x0 + (col as f64 + 0.5) * cell;
                let cz = z0 + (row as f64 + 0.5) * cell;
                let walkable = cx >= 6.0 || ((cx - 0.5).abs() <= 2.0 && (cz - 0.5).abs() <= 1.0);
                if walkable {
                    let idx = row * w + col;
                    bitset[idx >> 3] |= 1 << (7 - (idx & 7));
                }
            }
        }
        let nav_json = format!(
            r#"{{
              "schema_version": 1,
              "grid": {{"x0": {x0}, "z0": {z0}, "cell_m": {cell}, "w": {w}, "h": {h},
                        "agent_radius_m": 0.35, "bitset_file": "x.bin",
                        "bitset_bits": {bits}, "bitset_sha256": ""}},
              "nodes": [[2.5, 0.5]],
              "edges": [],
              "places": [],
              "sites": [],
              "doors": [],
              "reference": {{"forecourt": 0}}
            }}"#,
            bits = w * h
        );
        let nav = NavData::from_parts(&nav_json, &bitset).expect("the two-shore nav validates");
        // The trap is live: both shores walkable, the band between them not.
        assert!(nav.is_walkable(10.0, 0.5), "the far shore must tempt");
        assert!(!nav.is_walkable(4.5, 0.5), "the band must bar the way");

        let mut dog = Dog {
            id: DogId::from_raw("dog_test"),
            name: "Test".to_string(),
            description: "a test dog".to_string(),
            coat: DogCoat::Brindle,
            build: 1.0,
            base: Vec3::new(0.5, WALK_Y, 0.5),
            leash_m: 12.0,
            position_m: Vec3::new(0.5, WALK_Y, 0.5),
            facing_yaw: 0.0,
            speed: 0.0,
            gait_phase: 0.0,
            path: Vec::new(),
            rest_s: 0.0,
            food: None,
            epoch: 0,
        };
        let mut drifts = 0;
        for epoch in 0..64 {
            dog.epoch = epoch;
            let Some(path) = drift_path(&nav, &dog) else {
                continue;
            };
            drifts += 1;
            // Every quarter-metre of every leg, from where the dog stands.
            let mut from = dog.position_m;
            for &to in &path {
                let steps = (to.distance(from) / 0.25).ceil().max(1.0) as usize;
                for s in 0..=steps {
                    let t = s as f64 / steps as f64;
                    let x = from.x + (to.x - from.x) * t;
                    let z = from.z + (to.z - from.z) * t;
                    assert!(
                        nav.is_walkable(x, z),
                        "epoch {epoch}: the drift strides over stone at ({x:.2}, {z:.2})"
                    );
                }
                from = to;
            }
        }
        assert!(drifts > 0, "the fixture never tempted a single drift");
    }

    /// The pack at home in the terraced city: every stride is over open ground and past
    /// no wall, and nobody goes far for a near place.
    #[test]
    fn no_drift_goes_through_a_wall_between_the_terraces() {
        let nav = NavData::terraced().expect("the committed graph of the terraced city");
        let (mut drifts, mut longest) = (0, 0.0_f64);
        for mut dog in seed_pack(&nav) {
            let mut set_off = 0;
            for epoch in 0..60 {
                dog.epoch = epoch;
                let Some(path) = drift_path(&nav, &dog) else {
                    continue;
                };
                set_off += 1;
                let (mut from, mut length) = (dog.position_m, 0.0);
                for &to in &path {
                    let who = &dog.name;
                    assert!(
                        nav.segment_walkable_exact(from, to),
                        "{who}: {from:?} {to:?}"
                    );
                    assert!(!nav.wall_between(from, to), "{who}: {from:?} {to:?}");
                    length += from.distance(to);
                    from = to;
                }
                longest = longest.max(length / dog.leash_m);
                assert!(from.distance(dog.base) <= dog.leash_m + 1e-9);
                dog.position_m = from;
            }
            assert!(set_off >= 30, "{} sets off {set_off} times in 60", dog.name);
            drifts += set_off;
        }
        println!("KAJ_DOGS drifts={drifts} longest={longest:.2} leashes");
        assert!(longest <= LONGEST_DRIFT + 1e-9);
    }

    /// The tick after a dog consumed its last waypoint zeroes its speed, but
    /// used to report nothing dirty — the engine never republished, the host
    /// kept the arrival sample's positive speed latched, and the dog trotted
    /// in place for its whole rest. The stop must go out once; the rest after
    /// it stays quiet.
    #[test]
    fn a_stop_is_published_once_and_the_rest_is_quiet() {
        // An all-walkable pocket: the resting branch never consults the nav
        // (rest_s stays positive throughout), but `step_dogs` wants one.
        let (w, h) = (8usize, 8usize);
        let bitset = vec![0xffu8; (w * h).div_ceil(8)];
        let nav_json = format!(
            r#"{{
              "schema_version": 1,
              "grid": {{"x0": -4.0, "z0": -4.0, "cell_m": 1.0, "w": {w}, "h": {h},
                        "agent_radius_m": 0.35, "bitset_file": "x.bin",
                        "bitset_bits": {bits}, "bitset_sha256": ""}},
              "nodes": [[0.5, 0.5]],
              "edges": [],
              "places": [],
              "sites": [],
              "doors": [],
              "reference": {{"forecourt": 0}}
            }}"#,
            bits = w * h
        );
        let nav = NavData::from_parts(&nav_json, &bitset).expect("the pocket nav validates");

        // A dog exactly as arrival leaves it: path consumed, the last tick's
        // positive speed still on it, the pre-rolled rest ahead.
        let mut dogs = vec![Dog {
            id: DogId::from_raw("dog_test"),
            name: "Test".to_string(),
            description: "a test dog".to_string(),
            coat: DogCoat::Brindle,
            build: 1.0,
            base: Vec3::new(0.5, WALK_Y, 0.5),
            leash_m: 12.0,
            position_m: Vec3::new(0.5, WALK_Y, 0.5),
            facing_yaw: 0.0,
            speed: DOG_TROT_MPS,
            gait_phase: 0.0,
            path: Vec::new(),
            rest_s: 1.0,
            food: None,
            epoch: 0,
        }];

        assert!(
            step_dogs(&mut dogs, 0.05, &nav),
            "the settle to zero speed must mark the tick dirty"
        );
        assert_eq!(dogs[0].speed, 0.0, "the dog must actually stop");
        assert!(
            !step_dogs(&mut dogs, 0.05, &nav),
            "the rest itself is not news — the channel stays edge-triggered"
        );
    }
}

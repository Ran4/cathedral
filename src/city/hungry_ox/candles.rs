//! The candles of the Hungry Ox go out when the house shuts, a group at a time
//! (`cathedral_sim::evening::closing`).
//!
//! The public room has the light of its flames in its corners. `scripts/hungry_ox/candles.py` has worked out how much
//! of that comes from each group, and here so much is taken away while the group goes out: the flames one after the
//! other, and the light on the walls with them. The lamps for those who sit there and what comes to them from every side
//! go down as well. The hearth, the lanterns and the candles of the passage burn on. The games room and the dancing floor
//! are lit at dusk anyway (`rooms.rs`), and here only learn that somebody has put them out.

use super::{rooms, rooms::InSight};
use crate::evening::PlayerEvening;
use bevy::prelude::*;
use cathedral_sim::evening::closing::Candles;

/// Written by `scripts/hungry_ox/candles.py`, for each mesh of `hungry_ox_*.bin` by its name.
static LEVEL: &[u8] = include_bytes!("../../../assets/places/hungry_ox_candles_level.bin");
static TERRACES: &[u8] = include_bytes!("../../../assets/places/hungry_ox_candles_terraces.bin");
const MAGIC: &[u8] = b"OXCANDLE";
/// The groups that the file has, in its order. The light of the games room does not come here.
const SHARED: [Candles; 4] = [
    Candles::Tables,
    Candles::KitchenRing,
    Candles::Dance,
    Candles::LongTable,
];
/// So many seconds it takes to put out a group, or to light it, in the order of [`Candles::ALL`].
const TAKES_S: [f32; 5] = [4.0, 9.0, 4.0, 4.5, 4.5];
/// The light goes down in so many steps, which nobody sees, and no faster than this.
const STEPS: f32 = 48.0;
const EVERY_S: f32 = 0.08;
/// Aldith Lark begins with those round her.
const FROM: Vec2 = vec2(13.56, 21.80);
/// One flame is no wider than this.
const FLAME_M: f32 = 0.13;
/// How much of what comes from every side in the public room each group gives, of [`SHARED`]: the mean of
/// what its timber, its floor and its plaster have of it.
const ALL_ROUND: [f32; 4] = [0.45, 0.09, 0.02, 0.10];

/// How much of each group burns, from nothing to one, in the order of [`Candles::ALL`].
#[derive(Resource, Debug)]
pub(super) struct Lit([f32; 5]);

impl Default for Lit {
    fn default() -> Self {
        Self([1.0; 5])
    }
}

impl Lit {
    pub(super) fn of(&self, candles: Candles) -> f32 {
        self.0[candles as usize]
    }

    /// How much is left of what comes from every side in the public room.
    pub(super) fn all_round(&self) -> f32 {
        let gone = SHARED
            .iter()
            .zip(ALL_ROUND)
            .map(|(group, share)| share * (1.0 - self.of(*group)));
        1.0 - gone.sum::<f32>()
    }
}

/// Which group burns in one of the rooms round the public one.
pub(super) fn group_of(room: usize) -> Option<Candles> {
    match rooms::PLAN.rooms.get(room)?.name {
        "games" => Some(Candles::Games),
        "dance" => Some(Candles::Dance),
        _ => None,
    }
}

/// A lamp that stands for a ring of candles, and how strong it is when they all burn.
#[derive(Component)]
pub(super) struct Ring(pub(super) Candles, pub(super) f32);

/// A mesh with light of the candles in its corners.
#[derive(Component)]
pub(super) struct ByCandles {
    /// Its corners with every candle lit.
    full: Vec<[f32; 4]>,
    from: From,
}

enum From {
    /// What each group of [`SHARED`] gives of the light, in parts of 255.
    Groups(Vec<[u8; 4]>),
    /// Each corner is of a flame: in which group, and as how manieth it goes out, from 0 to 1. Those
    /// in the passage have none.
    Flames(Vec<Option<(Candles, f32)>>),
}

impl ByCandles {
    /// `None` for what has no light of them. The mesh may have got corners at its end since it was read,
    /// where something was cut out of it.
    pub(super) fn new(
        name: &str,
        climbs: bool,
        positions: &[[f32; 3]],
        full: &[[f32; 4]],
    ) -> Option<Self> {
        let mut shares = read(name, climbs)?;
        let known = shares.len();
        assert!(
            known <= positions.len(),
            "{name}: the candles are not for this mesh"
        );
        for new in &positions[known..] {
            let far = |k: &usize| Vec3::from(positions[*k]).distance_squared(Vec3::from(*new));
            let near = (0..known).min_by(|a, b| far(a).total_cmp(&far(b)))?;
            shares.push(shares[near]);
        }
        let from = match name {
            "flame" => From::Flames(turns(positions, &shares)),
            _ => From::Groups(shares),
        };
        Some(Self {
            full: full.to_vec(),
            from,
        })
    }

    /// What is left of the light in a corner.
    fn left(&self, corner: usize, lit: &Lit) -> f32 {
        match &self.from {
            From::Groups(shares) => {
                let gone = SHARED.iter().zip(shares[corner]);
                let gone =
                    gone.map(|(group, share)| f32::from(share) / 255.0 * (1.0 - lit.of(*group)));
                (1.0 - gone.sum::<f32>()).max(0.0)
            }
            From::Flames(turns) => match turns[corner] {
                Some((group, turn)) if lit.of(group) <= 1.0 - turn => 0.0,
                _ => 1.0,
            },
        }
    }

    fn colours(&self, lit: &Lit) -> Vec<[f32; 4]> {
        let corners = self.full.iter().enumerate();
        corners
            .map(|(k, &[r, g, b, a])| {
                let left = self.left(k, lit);
                [r * left, g * left, b * left, a]
            })
            .collect()
    }
}

/// What a mesh has of each group, a corner at a time.
fn read(name: &str, climbs: bool) -> Option<Vec<[u8; 4]>> {
    let bytes = if climbs { TERRACES } else { LEVEL };
    let rest = bytes
        .strip_prefix(MAGIC)
        .expect("hungry_ox_candles_*.bin: fetch it with `git lfs pull`");
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let (meshes, mut rest) = (word(rest), &rest[4..]);
    for _ in 0..meshes {
        let (head, body) = rest.split_at(12);
        let (corners, after) = body.split_at(4 * word(&head[8..]));
        if head[..8].split(|b| *b == 0).next() == Some(name.as_bytes()) {
            return Some(
                corners
                    .chunks_exact(4)
                    .map(|four| four.try_into().unwrap())
                    .collect(),
            );
        }
        rest = after;
    }
    None
}

/// When each flame goes out within its group: those that are nearest first.
fn turns(positions: &[[f32; 3]], shares: &[[u8; 4]]) -> Vec<Option<(Candles, f32)>> {
    let mut flames: Vec<(Vec3, Option<Candles>)> = Vec::new();
    let of: Vec<usize> = positions
        .iter()
        .zip(shares)
        .map(|(at, share)| {
            let at = Vec3::from(*at);
            let near = flames
                .iter()
                .position(|(flame, _)| flame.distance(at) < FLAME_M);
            near.unwrap_or_else(|| {
                let group = share.iter().position(|share| *share > 127);
                flames.push((at, group.map(|k| SHARED[k])));
                flames.len() - 1
            })
        })
        .collect();
    let far = |flame: &Vec3| flame.xz().distance(FROM);
    let turn = |(at, group): &(Vec3, Option<Candles>)| {
        let group = (*group)?;
        let others = flames.iter().filter(|(_, other)| *other == Some(group));
        let (before, all) = others.fold((0, 0), |(before, all), (other, _)| {
            (before + usize::from(far(other) < far(at)), all + 1)
        });
        Some((group, (before as f32 + 0.5) / all as f32))
    };
    let turns: Vec<_> = flames.iter().map(turn).collect();
    of.into_iter().map(|flame| turns[flame]).collect()
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Lit>().add_systems(
        Update,
        (
            snuff.before(rooms::light_the_evening),
            dim.after(super::leave_out_the_room),
        )
            .chain(),
    );
}

/// Somebody puts out a group, or lights it again in the morning.
fn snuff(
    time: Res<Time>,
    sight: Res<InSight>,
    evening: Option<Res<PlayerEvening>>,
    mut lit: ResMut<Lit>,
) {
    let Some(evening) = evening else { return };
    let wanted = evening
        .view
        .closing
        .out
        .map(|out| if out { 0.0 } else { 1.0 });
    if lit.0 == wanted {
        return;
    }
    // Where nobody looks in it is done at once, as when a game begins in the middle of the night.
    let seen = sight.sees_the_taproom()
        || (0..rooms::ROOMS).any(|room| group_of(room).is_some() && sight.sees(room));
    for ((now, wanted), takes) in lit.0.iter_mut().zip(wanted).zip(TAKES_S) {
        let most = if seen { time.delta_secs() / takes } else { 1.0 };
        *now += (wanted - *now).clamp(-most, most);
    }
}

/// Take the light of it out of the public room, as long as anybody sees it.
fn dim(
    time: Res<Time>,
    sight: Res<InSight>,
    lit: Res<Lit>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    room: Query<(&Mesh3d, &ByCandles)>,
    mut lamps: Query<(&Ring, &mut PointLight)>,
    mut last: Local<Option<[f32; 5]>>,
    mut waits: Local<f32>,
) {
    *waits -= time.delta_secs();
    let now = lit.0.map(|now| (now * STEPS).round() / STEPS);
    if *last.get_or_insert([1.0; 5]) == now || *waits > 0.0 || !sight.sees_the_taproom() {
        return;
    }
    let Some(mut meshes) = meshes else { return };
    *last = Some(now);
    *waits = EVERY_S;
    let lit = Lit(now);
    for (mesh, light) in &room {
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, light.colours(&lit));
        }
    }
    for (ring, mut lamp) in &mut lamps {
        lamp.intensity = ring.1 * lit.of(ring.0);
    }
}

#[cfg(test)]
mod tests;

//! A household takes its light upstairs. The sim owns the addresses and
//! clock. No door, puppet, weather input or saved state belongs to this layer.
//! The storeys higher up have a light of their own, for a tall house has more under its roof than
//! the one household. Where nobody lives it is dark all the way up, but for the taverns and the
//! lodging houses.

use super::{
    BUILDING_FLOOR_HEIGHT, Building, CityMaterials, MeshData, WindowGlassMaterial, fronts,
    hungry_ox::{
        loft::{self, ZONES},
        rooms::{self, ROOMS},
    },
    stable_hash,
};
use crate::{
    controller::PlayerCamera,
    smart_actors::{SkyClock, WorldClockState, local_engine::LocalEngine, saving::WorldLoaded},
};
use bevy::{prelude::*, render::storage::ShaderBuffer};
use cathedral_sim::{Office, World as Town};
use std::collections::{BTreeSet, HashMap, HashSet};

#[cfg(test)]
mod tests;

pub(super) fn install(app: &mut App) {
    // Like the sky and the light below a moving door, read the completed
    // bridge poll in Update. This includes the clock on the load message.
    app.add_message::<WorldLoaded>()
        .add_systems(Update, (light_windows, light_streets).chain());
}

#[derive(Clone, Copy, Default)]
struct Bay {
    downstairs: Option<usize>,
    upstairs: Option<usize>,
    gain: f32,
    /// The wall of the house that it is in, if that is one with a front over a street.
    front: Option<usize>,
}

/// The panes that belong together while the houses are read: where the first of them is and the way
/// out.
struct Column {
    at: Vec2,
    out: Vec2,
    /// A front over the Cut has a candle on every storey. In the houses the two lowest go together.
    storey: i32,
    front: Option<usize>,
    /// The bright window of a front is not in the same place on every storey.
    turn: u32,
    bay: Bay,
}

/// A pane at the street: the slot of its candle, where it is and the way out.
#[derive(Clone, Copy)]
struct Pane {
    slot: usize,
    at: Vec3,
    out: Vec3,
}

/// One float per real pane. The address book is independent of the cast,
/// which arrives later and can be different after a load.
#[derive(Default)]
pub(super) struct Layout {
    panes: usize,
    buildings: HashMap<String, Vec<Bay>>,
    /// Those who sit up on the storeys over the two that the household has.
    above: HashMap<String, Vec<Household>>,
    /// The company in each tavern and lodging house.
    taverns: HashMap<String, Household>,
    street: Vec<Pane>,
    /// Those that are lit whenever it is dark.
    late: Vec<usize>,
    /// Those of the newer rooms of the Hungry Ox, and which of them each is in.
    rooms: Vec<(usize, usize)>,
    /// Those of the loft over it, and the zone of it that each is in.
    lodgers: Vec<(usize, usize)>,
}

/// How bright those are. Two of them stand side by side, with a lantern over them.
const LATE: f32 = 0.6;

/// How much of a light in the next room comes through the doorway.
const NEXT_ROOM: f32 = 0.23;

/// A pane over the two lowest storeys: how high up it is and the way out.
struct High {
    storey: i32,
    out: Vec2,
    slot: usize,
}

/// Three in five of the storeys higher up have a light in the evening, each at its own hours. As
/// further down, one window on each side is bright.
fn rooms_above(id: &str, panes: &[High]) -> Vec<Household> {
    let storeys: BTreeSet<i32> = panes.iter().map(|pane| pane.storey).collect();
    let mut homes = Vec::new();
    for storey in storeys {
        let seed = stable_hash(&format!("{storey} over {id}"));
        if seed % 5 > 2 {
            continue;
        }
        let row = || panes.iter().filter(move |pane| pane.storey == storey);
        let rooms = row().map(|pane| {
            let side = row().filter(|other| other.out.dot(pane.out) > 0.999);
            let side: Vec<usize> = side.map(|other| other.slot).collect();
            let bright = side[(seed >> 16) as usize % side.len()] == pane.slot;
            Bay {
                downstairs: Some(pane.slot),
                gain: if bright { 1.0 } else { NEXT_ROOM },
                ..default()
            }
        });
        homes.push(Household {
            seed,
            rooms: rooms.collect(),
        });
    }
    homes
}

impl Layout {
    /// The glass is that of the house on level ground. In the terraced city the house is
    /// lifted afterwards, by `lift`.
    pub(super) fn record(&mut self, building: &Building, base_y: f32, lift: f32, glass: &MeshData) {
        // Look at the actual quads, after jetty offsets, skipped openings
        // and the doorway cut. Jitter is at most 0.7 m between two rows.
        let mut columns: Vec<Column> = Vec::new();
        let mut high: Vec<High> = Vec::new();
        let count = glass.positions.len() / 4;
        for i in self.panes..count {
            let first = i * 4;
            let at = (Vec3::from_array(glass.positions[first])
                + Vec3::from_array(glass.positions[first + 2]))
                * 0.5;
            let floor = ((at.y - base_y) / BUILDING_FLOOR_HEIGHT).floor() as i32;
            // One who walks along the Cut sees its fronts from the side, and least of all their
            // lowest row. So there the storeys above are lit as well.
            let over = fronts::over_the_street(&building.id, at.xz());
            let over = over.filter(|_| floor >= 1);
            let front = over.is_some();
            if floor < 0 {
                continue;
            }
            let out = Vec3::from_array(glass.normals[first]).xz();
            let slot = glass.uvs_b[first][0] as usize;
            if floor > 1 && !front {
                high.push(High {
                    storey: floor,
                    out,
                    slot,
                });
                continue;
            }
            // The fronts have their windows in pairs, and seldom one under them. The first of a
            // pair is that of the hall, and the other that of the chamber.
            let reach = if front { 1.2 } else { 1.0 };
            let storey = if front { floor } else { 0 };
            let index = columns
                .iter()
                .position(|column| {
                    let bay = column.bay;
                    let free = !front || bay.downstairs.is_none() || bay.upstairs.is_none();
                    column.storey == storey
                        && out.dot(column.out) > 0.999
                        && column.at.distance_squared(at.xz()) < reach
                        && free
                })
                .unwrap_or_else(|| {
                    let place = format!("{}-{storey}-{:.1}", building.id, at.z);
                    columns.push(Column {
                        at: at.xz(),
                        out,
                        storey,
                        front: over,
                        turn: if front { stable_hash(&place) } else { 0 },
                        bay: Bay::default(),
                    });
                    columns.len() - 1
                });
            let bay = &mut columns[index].bay;
            // The light of a window higher up does not reach the street.
            if floor <= 1 {
                self.street.push(Pane {
                    slot,
                    at: at + Vec3::Y * lift,
                    out: Vec3::from_array(glass.normals[first]),
                });
            }
            if floor == 0 || (front && bay.downstairs.is_none()) {
                bay.downstairs = Some(slot);
            } else {
                bay.upstairs = Some(slot);
            }
        }
        self.panes = count;
        if !high.is_empty() {
            let homes = rooms_above(&building.id, &high);
            self.above.insert(building.id.clone(), homes);
        }
        if columns.is_empty() {
            return;
        }
        // Give the clearest paired view on each side the direct light.
        // Neighbouring rooms catch a little of it through the doorway.
        columns.sort_by_key(|Column { bay, turn, .. }| {
            (bay.downstairs.is_none() || bay.upstairs.is_none(), *turn)
        });
        let mut bays = Vec::with_capacity(columns.len());
        for (i, column) in columns.iter().enumerate() {
            let secondary = columns[..i]
                .iter()
                .any(|other| column.storey == other.storey && column.out.dot(other.out) > 0.999);
            bays.push(Bay {
                gain: if secondary { NEXT_ROOM } else { 1.0 },
                front: column.front,
                ..column.bay
            });
        }
        if matches!(building.use_name.as_str(), "tavern" | "lodging") {
            // One hall behind all its windows, and at bedtime a guest in every room over it.
            let rooms = bays.iter().map(|bay| Bay { gain: 1.0, ..*bay });
            let company = Household {
                seed: stable_hash(&building.id),
                rooms: rooms.collect(),
            };
            self.taverns.insert(building.id.clone(), company);
        }
        self.buildings.insert(building.id.clone(), bays);
    }

    /// The glass that has come since is that of the Hungry Ox, where the fire never goes out. It is
    /// where it is drawn already.
    pub(super) fn keep_lit(&mut self, glass: &MeshData) {
        let slots = self.keep(glass);
        self.late.extend(slots);
    }

    /// The next is that of its newer rooms, where the house has fires and lamps of its own (`hungry_ox/rooms.rs`).
    pub(super) fn keep_rooms(&mut self, glass: &MeshData, rooms: &[usize]) {
        let slots = self.keep(glass);
        assert_eq!(slots.len(), rooms.len(), "the panes of the rooms");
        self.rooms = slots.into_iter().zip(rooms.iter().copied()).collect();
    }

    /// The last is that of the rooms over it. Behind each pane is a real room, and its candle says
    /// when there is light in it (`hungry_ox/loft.rs`).
    pub(super) fn keep_lodgers(&mut self, glass: &MeshData, zones: &[usize]) {
        let slots = self.keep(glass);
        assert_eq!(slots.len(), zones.len(), "the panes of the loft");
        self.lodgers = slots.into_iter().zip(zones.iter().copied()).collect();
    }

    fn keep(&mut self, glass: &MeshData) -> Vec<usize> {
        let count = glass.positions.len() / 4;
        let mut slots = Vec::new();
        for i in self.panes..count {
            let first = i * 4;
            let [a, b] = [first, first + 2].map(|k| Vec3::from_array(glass.positions[k]));
            let slot = glass.uvs_b[first][0] as usize;
            slots.push(slot);
            self.street.push(Pane {
                slot,
                at: (a + b) * 0.5,
                out: Vec3::from_array(glass.normals[first]),
            });
        }
        self.panes = count;
        slots
    }

    pub(super) fn bind(
        self,
        commands: &mut Commands,
        buffers: &mut Assets<ShaderBuffer>,
        materials: &mut Assets<WindowGlassMaterial>,
        palette: &CityMaterials,
    ) {
        let mut samples = vec![0.0_f32; self.panes + 1];
        samples[0] = 1.0;
        let buffer = buffers.add(ShaderBuffer::from(&samples));
        for handle in [&palette.window, &palette.window_room] {
            materials.get_mut(handle).unwrap().extension.candles = buffer.clone();
        }
        for _ in 0..SPILLS {
            commands.spawn((
                Name::new("Candlelight on the street"),
                Spill,
                SpotLight {
                    color: Color::srgb(1.0, 0.74, 0.43),
                    intensity: 0.0,
                    range: 8.0,
                    radius: 0.2,
                    inner_angle: 0.5,
                    outer_angle: 1.1,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::default(),
                Visibility::Hidden,
            ));
        }
        commands.insert_resource(Candles {
            layout: self,
            lit: Vec::new(),
            samples,
            buffer,
            households: Vec::new(),
            clerks: Vec::new(),
            taverns: Vec::new(),
            above: Vec::new(),
            census: None,
            last: None,
        });
    }

    /// Who lives in each house, by its door.
    fn residents(town: &Town) -> HashMap<&str, Vec<&str>> {
        let Some(nav) = town.nav.as_deref() else {
            return HashMap::new();
        };
        let key = |p: cathedral_sim::Vec3| p.to_array().map(f64::to_bits);
        let mut addresses = HashMap::new();
        for door in nav.doors() {
            addresses
                .entry(key(nav.node_point(door.node)))
                .and_modify(|entry| *entry = None)
                .or_insert(Some(door.building.as_str()));
        }
        let mut residents = HashMap::<&str, Vec<&str>>::new();
        for id in town.characters.keys() {
            if let Some(place) = town.places.home_of(id)
                && let Some(&Some(building)) = addresses.get(&key(place.point))
            {
                residents.entry(building).or_default().push(id.as_str());
            }
        }
        residents
    }

    fn households(&self, residents: HashMap<&str, Vec<&str>>) -> Vec<Household> {
        let mut households = Vec::new();
        for (building, mut people) in residents {
            let Some(bays) = self.buildings.get(building) else {
                continue;
            };
            // Households keep aligned panes together. If there are more
            // households than bays, share a bay at peak (never summed) light.
            people.sort_unstable();
            let count = people.len();
            for (i, owner) in people.into_iter().enumerate() {
                let seed = stable_hash(building) ^ stable_hash(owner).rotate_left(16);
                let mut rooms: Vec<_> = (i..count.max(bays.len()))
                    .step_by(count)
                    .map(|j| bays[j % bays.len()])
                    .collect();
                // A lodger who only got a side room still has a direct light.
                if rooms.iter().all(|bay| bay.gain < 1.) {
                    rooms[0].gain = 1.;
                }
                households.push(Household { seed, rooms });
            }
        }
        households
    }

    /// Most houses along the Cut are of trade, and nobody lives there. Where so many gables in a row
    /// would show no light to the street, somebody sits late over the tallies in the last of those
    /// houses. They go home when others go upstairs. The row is taken from the south, where the
    /// broad houses stand. A house that is nailed up has no window over the street, and then it is
    /// somebody in the last one before it that has.
    fn clerks<'a>(&self, households: impl IntoIterator<Item = &'a Household>) -> Vec<Household> {
        let rooms = households.into_iter().flat_map(|home| &home.rooms);
        let burning: HashSet<usize> = rooms.filter_map(|bay| bay.downstairs).collect();
        let mut clerks = Vec::new();
        for row in fronts::rows() {
            let mut dark = 0;
            // The last house with a window that is still dark, and how many gables came after it.
            let (mut before, mut since) = (None, 0);
            for home in row.iter().rev() {
                let bays = self.buildings.get(home.house).into_iter().flatten();
                let bays = bays.filter(|bay| bay.front == Some(home.edge));
                let front: Vec<_> = bays.copied().collect();
                let mut candles = front.iter().filter_map(|bay| bay.downstairs);
                if candles.any(|slot| burning.contains(&slot)) {
                    (dark, before) = (0, None);
                    continue;
                }
                dark += home.gables;
                since += home.gables;
                let nailed_up = front.is_empty();
                if dark < DARK_GABLES {
                    if !nailed_up {
                        (before, since) = (Some((home.house, front)), 0);
                    }
                    continue;
                }
                let last = before.take();
                let (house, front) = if nailed_up {
                    let Some(last) = last else { continue };
                    dark = since;
                    last
                } else {
                    dark = 0;
                    (home.house, front)
                };
                let rooms = front.into_iter().map(|bay| Bay {
                    upstairs: None,
                    ..bay
                });
                clerks.push(Household {
                    seed: stable_hash(house),
                    rooms: rooms.collect(),
                });
            }
        }
        clerks
    }
}

/// So many dark gables beside each other are too many. A broad house has two.
const DARK_GABLES: usize = 3;

#[derive(Clone)]
struct Household {
    seed: u32,
    rooms: Vec<Bay>,
}

const MINUTES: f64 = 1440.0;

/// All times in game minutes. Each home has regular habits with a few
/// minutes' variation each evening. No timer to restart on a camera cut.
struct Evening {
    strike: f32,
    leave: f32,
    snuff: f32,
}

impl Evening {
    fn new(seed: u32, day: i64) -> Self {
        let mut tonight = seed ^ (day as u32).wrapping_mul(0x9e37_79b9);
        tonight = (tonight ^ (tonight >> 16)).wrapping_mul(0x85eb_ca6b);
        tonight ^= tonight >> 13;
        let unit = |word: u32| (word & 255) as f32 / 255.0;
        let dusk = (Office::Lamplight.start_fraction() * MINUTES) as f32;
        let bell = (Office::Snuffing.start_fraction() * MINUTES) as f32;
        let strike = dusk + 2.0 + 41.0 * unit(seed) + 10.0 * unit(tonight);
        let leave = bell - 20.0 + 30.0 * unit(seed >> 8) + 10.0 * unit(tonight >> 8);
        let snuff = leave + 26.0 + 12.0 * unit(tonight >> 16);
        Self {
            strike,
            leave,
            snuff,
        }
    }

    fn levels(&self, minute: f32) -> [f32; 2] {
        let ease = |start: f32, duration: f32| {
            let t = ((minute - start) / duration).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        [
            ease(self.strike, 3.0) * (1.0 - ease(self.leave, 2.0)),
            ease(self.leave + 10.0, 2.0) * (1.0 - ease(self.snuff, 6.0)),
        ]
    }
}

/// The light of one candle in a room, from nothing to one: lit at dusk, and out at bedtime. `habits`
/// are those of whoever lives there.
pub(super) fn evening(habits: u32, day: i64, fraction: f64) -> f32 {
    if !(Office::Lamplight.start_fraction()..23.0 / 24.0).contains(&fraction) {
        return 0.0;
    }
    Evening::new(habits, day).levels((fraction * MINUTES) as f32)[0]
}

impl Household {
    fn light(&self, day: i64, minute: f32, samples: &mut [f32]) {
        let evening = Evening::new(self.seed, day);
        let levels = evening.levels(minute);
        if levels == [0.0; 2] {
            return;
        }
        // A little draught at the wick. The phase travels with the candle
        // and freezes with the world clock, even across a reload.
        let t = minute - evening.strike;
        let flame = 0.95 + 0.035 * (t * 13.1).sin() + 0.015 * (t * 31.7).sin();
        for bay in &self.rooms {
            for (slot, level) in [bay.downstairs, bay.upstairs].into_iter().zip(levels) {
                if let Some(i) = slot {
                    samples[i] = samples[i].max(level * flame * bay.gain);
                }
            }
        }
    }
}

#[derive(Resource)]
struct Candles {
    layout: Layout,
    /// The panes with a flame behind them now.
    lit: Vec<Pane>,
    households: Vec<Household>,
    clerks: Vec<Household>,
    /// In the taverns and the lodging houses.
    taverns: Vec<Household>,
    /// Higher up in those, and in the houses where somebody lives.
    above: Vec<Household>,
    census: Option<(usize, usize)>,
    buffer: Handle<ShaderBuffer>,
    samples: Vec<f32>,
    last: Option<(i64, f32, f32, Inn)>,
}

/// What burns in the rooms of the Hungry Ox that somebody lights at dusk: on its loft, and in the newer ones.
#[derive(Clone, Copy, Default, PartialEq)]
struct Inn {
    loft: [f32; ZONES],
    rooms: [f32; ROOMS],
}

impl Candles {
    fn project(
        &mut self,
        town: Option<&Town>,
        loaded: bool,
        clock: Option<&WorldClockState>,
        inn: Inn,
    ) -> bool {
        let census = town.map(|t| (t.characters.len(), t.places.len()));
        if loaded || self.census != census {
            let residents = town.map(Layout::residents).unwrap_or_default();
            let inns = town.into_iter().flat_map(|_| &self.layout.taverns);
            let inns: Vec<_> = inns.collect();
            let open = inns.iter().map(|(id, _)| id.as_str());
            let above = residents.keys().copied().chain(open);
            let above = above.filter_map(|id| self.layout.above.get(id));
            self.above = above.flatten().cloned().collect();
            self.taverns = inns.into_iter().map(|(_, home)| home.clone()).collect();
            self.households = self.layout.households(residents);
            let lit = self.households.iter().chain(&self.taverns);
            let clerks = town.map(|_| self.layout.clerks(lit));
            self.clerks = clerks.unwrap_or_default();
            self.census = census;
            self.last = None;
        }
        let clock = clock.filter(|c| c.present);
        let daylight = clock.map_or(1.0, |c| (c.brightness as f32).clamp(0.0, 1.0).powi(2));
        // As the lanterns of the Wickmarket: from a little after six, and full before eight.
        let dark = clock.map_or(0.0, |c| (0.75 - c.brightness as f32) / 0.35);
        let dark = dark.clamp(0.0, 1.0);
        // Collapse the long, fully settled parts of the day and night.
        let (day, minute) = clock
            .filter(|c| (Office::Lamplight.start_fraction()..23.0 / 24.0).contains(&c.fraction))
            .map_or((0, 0.0), |c| (c.day, (c.fraction * MINUTES) as f32));
        let key = (day, minute, daylight, inn);
        if self.last == Some(key) {
            return false;
        }
        self.last = Some(key);
        self.samples.fill(0.0);
        self.samples[0] = daylight;
        if minute > 0.0 {
            let below = self.households.iter().chain(&self.clerks);
            for home in below.chain(&self.taverns).chain(&self.above) {
                home.light(day, minute, &mut self.samples);
            }
        }
        let dark = dark * dark * (3.0 - 2.0 * dark);
        for &slot in &self.layout.late {
            self.samples[slot] = LATE * dark;
        }
        for &(slot, room) in &self.layout.rooms {
            self.samples[slot] = (rooms::ALWAYS[room] * dark).max(rooms::LIT * inn.rooms[room]);
        }
        for &(slot, zone) in &self.layout.lodgers {
            self.samples[slot] = inn.loft[zone];
        }
        let samples = &self.samples;
        let burning = |pane: &&Pane| samples[pane.slot] > 0.0;
        self.lit = self.layout.street.iter().filter(burning).copied().collect();
        true
    }
}

fn light_windows(
    engine: Option<NonSend<LocalEngine>>,
    clock: SkyClock,
    mut loads: MessageReader<WorldLoaded>,
    loft: Option<Res<loft::Candles>>,
    evenings: Option<Res<rooms::Evenings>>,
    mut candles: ResMut<Candles>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let town = engine.as_ref().and_then(|e| e.world());
    let inn = Inn {
        loft: loft.map_or([0.0; ZONES], |loft| loft.burning),
        rooms: evenings.map_or([0.0; ROOMS], |rooms| rooms.burning),
    };
    let changed = candles.project(town, loads.read().count() > 0, clock.as_deref(), inn);
    if changed && clock.is_dreamt() {
        // No window is lit in a dream but the sleeper's own, which the dream has itself.
        candles.samples[1..].fill(0.0);
        candles.lit.clear();
    }
    if changed {
        // Same handle and byte count from the first daylight frame. Bevy
        // updates the existing GPU buffer in place, including the first flame.
        buffers
            .get_mut(&candles.buffer)
            .unwrap()
            .set_data(&candles.samples);
    }
}

/// So many lit windows, those nearest to the player, throw their light on the street.
const SPILLS: usize = 8;
/// Seen at daylight exposure, as is the lantern of a walker.
const SPILL_LUMENS: f32 = 2_000_000.0;
/// From further off the pool before a window is not missed.
const SPILL_REACH_M: f32 = 45.0;

#[derive(Component)]
struct Spill;

/// The light stands in the room and looks out and down, so that the wall round the window
/// stays dark.
fn light_streets(
    candles: Res<Candles>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut spills: Query<(&mut SpotLight, &mut Transform, &mut Visibility), With<Spill>>,
) {
    let mut near: Vec<(f32, f32, Pane)> = Vec::new();
    if let Ok(camera) = camera.single() {
        let eye = camera.translation();
        near.extend(candles.lit.iter().map(|pane| {
            let to_eye = eye - pane.at;
            let flame = candles.samples[pane.slot];
            // One that is just being lit, or that looks away from the player, stands
            // further back in the line. So none comes or goes at one stroke.
            let shown = (flame * 5.0).min(1.0 + to_eye.dot(pane.out) / 3.0);
            let back = SPILL_REACH_M * (1.0 - shown.clamp(0.0, 1.0));
            (to_eye.length() + back, flame, *pane)
        }));
        near.retain(|(distance, ..)| *distance < SPILL_REACH_M);
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    }
    // The last of them has faded out before another takes its place.
    let rim = near.get(SPILLS).map_or(SPILL_REACH_M, |next| next.0);
    let mut near = near.into_iter();
    for (mut light, mut transform, mut visibility) in &mut spills {
        let Some((distance, flame, pane)) = near.next() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        light.intensity = SPILL_LUMENS * flame * ((rim - distance) / 4.0).min(1.0);
        *transform = Transform::from_translation(pane.at - pane.out * 0.7)
            .looking_to(pane.out - Vec3::Y * 0.9, Vec3::Y);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

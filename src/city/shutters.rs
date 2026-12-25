//! A street watches an arrest. Each window has one delay and a mirrored
//! pair of hinges. Doors stay in the static façade batch.

use std::collections::BTreeMap;

use bevy::{mesh::VertexAttributeValues, prelude::*};
use cathedral_sim::custody::Confinement;

use super::{
    BATCH_TILE_M, FacadeOpening, MeshData, add_facade_panel, add_face_member, add_moulding, afar,
    detail_fade_range,
};
use crate::smart_actors::{local_engine::LocalEngine, model::vec3_from_sim};

const NOTICE_M: f32 = 15.0;
const RELEASE_M: f32 = 20.0;
const SWING_S: f32 = 0.9;
const PEEK_DEGREES: f32 = 15.0;
const HINGE_FROM_EDGE: f32 = 0.04;
// The wall's exposed studs stand 12 cm proud. Seat the straps on the
// jambs just beyond them so a folded leaf clears the neighbouring stud.
const JAMB_DEPTH: f32 = 0.127;
const STRAP_OFFSET: f32 = 0.018;

/// Read what `seize` put in custody. The event alone cannot tell us when
/// an escort reaches a gate (only the Stone House sends `commit`), and a
/// saved escort has no fresh event. Both player and NPC arrests live here.
fn escort_positions(world: &cathedral_sim::World) -> impl Iterator<Item = Vec2> + '_ {
    world
        .custody
        .iter()
        .filter_map(move |(prisoner, record)| {
            let officer = record.officer.as_ref()?;
            if record.state != Confinement::InCharge
                || !world.is_present(officer)
                || !world.is_present(prisoner)
            {
                return None;
            }
            Some(
                [officer, prisoner].map(|id| vec3_from_sim(world.characters[id].position_m()).xz()),
            )
        })
        .flatten()
}

#[derive(Default)]
pub(super) struct Shutters(BTreeMap<(i32, i32), Vec<Pair>>);

impl Shutters {
    pub(super) fn trial_starts(&self) -> BTreeMap<(i32, i32), usize> {
        self.0.iter().map(|(&k, v)| (k, v.len())).collect()
    }
    pub(super) fn trial_lift(&mut self, before: &BTreeMap<(i32, i32), usize>, lift: f32) {
        for (k, v) in &mut self.0 {
            let first = before.get(k).copied().unwrap_or_default();
            for pair in &mut v[first..] {
                pair.y += lift;
            }
        }
    }
    pub(super) fn add(
        &mut self,
        frames: &mut MeshData,
        wall: Vec2,
        out: Vec2,
        opening: &FacadeOpening,
    ) {
        let pair = Pair::new(wall, out, opening);
        for side in [-1.0, 1.0] {
            let offset = pair.hinge_offset() * side;
            add_face_member(
                frames,
                wall,
                out.perp(),
                out,
                Vec2::new(offset, opening.min_y()),
                Vec2::new(offset, opening.max_y()),
                // A millimetre over the edge of the opening. Short of it the plaster was a
                // line of bright dots, and flush with it the two sides would flicker.
                HINGE_FROM_EDGE + 0.001,
                JAMB_DEPTH,
                false,
            );
        }
        let tile = (wall / BATCH_TILE_M).floor().as_ivec2();
        self.0.entry((tile.x, tile.y)).or_default().push(pair);
    }

    pub(super) fn spawn(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        timber: &Handle<StandardMaterial>,
    ) {
        for ((x, z), pairs) in self.0 {
            // Like the static batches, keep the translation at the tile
            // centre so the distance fade works at the edges of the city.
            let origin = (Vec2::new(x as f32, z as f32) + 0.5) * BATCH_TILE_M;
            let mut data = MeshData::default();
            for pair in &pairs {
                pair.draw(origin, &mut data);
            }
            // One that opens for an arrest does not move there, more than a hundred metres away.
            let from_afar = data.from_afar().map(|far| afar::Shape::of(far, meshes));
            let mut entity = commands.spawn((
                Name::new(format!("Ombreval shutters [{x},{z}]")),
                Mesh3d(meshes.add(data.into_mesh())),
                MeshMaterial3d(timber.clone()),
                Transform::from_xyz(origin.x, 0.0, origin.y),
                ShutterTile {
                    origin,
                    pairs,
                    active: false,
                },
            ));
            if let Some(fade) = detail_fade_range("Ombreval shutters") {
                entity.insert(fade);
            }
            if let Some(from_afar) = from_afar {
                entity.insert(from_afar);
            }
        }
    }
}

struct Pair {
    wall: Vec2,
    out: Vec2,
    y: f32,
    width: f32,
    height: f32,
    delay: f32,
    watching: bool,
    /// Seconds along the swing. Negative while waiting to start.
    swing: f32,
}

impl Pair {
    fn new(wall: Vec2, out: Vec2, opening: &FacadeOpening) -> Self {
        Self {
            wall,
            out,
            y: opening.center_y,
            width: opening.width,
            height: opening.height - 0.04,
            // Use high bits: the low ones already chose which windows have shutters.
            delay: 0.08 + 0.55 * (opening.hash >> 16) as f32 / u16::MAX as f32,
            watching: false,
            swing: 0.0,
        }
    }

    /// Returns true only if the visible pose changed. Keep the same point
    /// on the easing curve when the street changes its mind mid-swing.
    fn advance(&mut self, people: &[Vec2], dt: f32) -> bool {
        let before = self.swing.max(0.0);
        let nearest_sq = people
            .iter()
            .map(|&at| self.wall.distance_squared(at))
            .fold(f32::INFINITY, f32::min);
        if !self.watching && nearest_sq <= NOTICE_M * NOTICE_M {
            self.watching = true;
            if self.swing == 0.0 {
                self.swing = -self.delay;
            }
        } else if nearest_sq >= RELEASE_M * RELEASE_M {
            self.watching = false;
        }
        self.swing = if self.watching {
            (self.swing + dt).min(SWING_S)
        } else {
            (self.swing - dt).max(0.0)
        };
        before != self.swing.max(0.0)
    }

    fn hinge_offset(&self) -> f32 {
        self.width * 0.5 + HINGE_FROM_EDGE
    }

    fn draw(&self, origin: Vec2, data: &mut MeshData) {
        let t = self.swing.max(0.0) / SWING_S;
        let angle = (180.0 - PEEK_DEGREES).to_radians() * t * t * (3.0 - 2.0 * t);
        let (sin, cos) = angle.sin_cos();
        // Keep the folded panels' original dimensions and lateral offsets.
        // At 15° the two free edges leave about 7 cm of actual daylight.
        let length = self.width * 0.52;
        for side in [-1.0, 1.0] {
            let along = self.out.perp() * side;
            let hinge = self.wall - origin
                + along * self.hinge_offset()
                + self.out * (JAMB_DEPTH + STRAP_OFFSET);
            let board = along * cos + self.out * sin;
            let centre = hinge + board * (length * 0.5);
            let out = Vec3::new(self.out.x, 0.0, self.out.y);
            add_moulding(
                data,
                Vec3::new(centre.x, self.y, centre.y),
                Vec3::new(length * 0.5, self.height * 0.5, 0.014),
                board,
                out,
            );
            // Two dark straps turn out into view as the leaf comes across.
            let face = along * sin - self.out * cos;
            data.set_brush([0.18, 0.19, 0.21]);
            data.finely(|data| {
                for y in [-0.29, 0.29] {
                    add_facade_panel(
                        data,
                        hinge + board * (length * 0.4) + face * STRAP_OFFSET,
                        self.y + self.height * y,
                        -face.perp(),
                        Vec3::new(face.x, 0.0, face.y),
                        length * 0.8,
                        0.045,
                    );
                }
            });
            data.reset_brush();
        }
    }
}

#[derive(Component)]
pub(super) struct ShutterTile {
    origin: Vec2,
    pairs: Vec<Pair>,
    /// Still watching, waiting, or swinging back after the last escort left.
    active: bool,
}

impl ShutterTile {
    fn update(
        &mut self,
        people: &[Vec2],
        dt: f32,
        meshes: &mut Assets<Mesh>,
        handle: &Handle<Mesh>,
        scratch: &mut MeshData,
    ) {
        // Bevy only marks the asset modified on mutable dereference, below
        // the moved check. A stationary escort can wait here indefinitely.
        let Some(mut mesh) = meshes.get_mut(handle) else {
            return;
        };
        self.active = false;
        for (index, pair) in self.pairs.iter_mut().enumerate() {
            let moved = pair.advance(people, dt);
            self.active |= pair.watching || pair.swing > 0.0;
            if !moved {
                continue;
            }
            // Every pair has identical topology. Only positions and normals
            // move. Reuse one pair of buffers and leave the rest of the tile
            // (including UVs, colours and indices) in place.
            pair.draw(self.origin, scratch);
            for (attribute, values) in [
                (Mesh::ATTRIBUTE_POSITION, &scratch.positions),
                (Mesh::ATTRIBUTE_NORMAL, &scratch.normals),
            ] {
                let Some(VertexAttributeValues::Float32x3(vertices)) =
                    mesh.attribute_mut(attribute)
                else {
                    unreachable!("shutter positions and normals are Float32x3");
                };
                let first = index * values.len();
                vertices[first..first + values.len()].copy_from_slice(values);
            }
            scratch.positions.clear();
            scratch.normals.clear();
            scratch.uvs.clear();
            scratch.colors.clear();
            scratch.indices.clear();
            scratch.fine.clear();
        }
    }
}

pub(super) fn animate(
    time: Res<Time>,
    engine: Option<NonSend<LocalEngine>>,
    mut tiles: Query<(&Mesh3d, &mut ShutterTile)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut people: Local<Vec<Vec2>>,
    mut scratch: Local<MeshData>,
) {
    people.clear();
    if let Some(world) = engine.as_ref().and_then(|engine| engine.world()) {
        people.extend(escort_positions(world));
    }
    for (mesh, mut tile) in &mut tiles {
        if !tile.active
            && !people
                .iter()
                .any(|&at| (at - tile.origin).abs().max_element() <= BATCH_TILE_M * 0.5 + NOTICE_M)
        {
            continue;
        }
        tile.update(
            &people,
            time.delta_secs(),
            &mut meshes,
            &mesh.0,
            &mut scratch,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CutMarginProfile, OpeningKind, add_facade_openings_on};
    use super::*;
    use cathedral_sim::{self as sim, ActorId, custody};

    fn window(hash: u32) -> FacadeOpening {
        FacadeOpening {
            along: 3.0,
            center_y: 5.2,
            width: 1.0,
            height: 1.35,
            hash,
            kind: OpeningKind::Window { shutters: true },
        }
    }

    #[test]
    fn the_live_walk_includes_the_player_and_ends_even_at_a_gate() {
        // The base inventory's owners live in the lore sheets. Load the
        // whole cast, including the same two escorts as in the drive.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let seed = cathedral_backends::world_data::load_world_seed(
            &root.join("assets"),
            &root.join("lore"),
        )
        .unwrap();
        let mut world = sim::build_world(&seed, sim::WorldConfig::default());
        let [officer, relief, npc, player, inmate] =
            ["p009x", "p009w", "p0066", "player", "p00b0"].map(ActorId::from_raw);
        world.characters.get_mut(&officer).unwrap().state.position_m =
            sim::Vec3::new(1.0, 0.91, 95.0);
        let gate = custody::Station {
            place_id: sim::PlaceId::from_raw("gate"),
            name: "The Stone Gate".into(),
            point: sim::Vec3::new(35.0, 0.91, 95.0),
            stone_house: false,
        };
        let positions = |world: &sim::World| escort_positions(world).collect::<Vec<_>>();
        world.custody.seed_inmate(inmate, gate.clone());
        assert!(positions(&world).is_empty());
        world
            .custody
            .seize(player.clone(), officer.clone(), None, gate.clone(), 0.0);
        world.characters.get_mut(&player).unwrap().state.position_m =
            sim::Vec3::new(2.0, 0.91, 95.0);
        assert_eq!(
            positions(&world),
            [Vec2::new(1.0, 95.0), Vec2::new(2.0, 95.0)]
        );
        // A handover replaces the escort. A missing officer ends the pair.
        world.characters.get_mut(&relief).unwrap().state.position_m =
            sim::Vec3::new(3.0, 0.91, 95.0);
        world
            .custody
            .seize(player.clone(), relief.clone(), None, gate.clone(), 0.5);
        assert_eq!(
            positions(&world),
            [Vec2::new(3.0, 95.0), Vec2::new(2.0, 95.0)]
        );
        world.characters.get_mut(&relief).unwrap().state.presence = sim::Presence::BeyondTheWalls;
        assert!(positions(&world).is_empty());
        world.characters.get_mut(&relief).unwrap().state.presence = sim::Presence::InCity;
        world.custody.release(&player).unwrap();
        assert!(positions(&world).is_empty());

        world
            .custody
            .seize(npc.clone(), officer.clone(), None, gate.clone(), 1.0);
        world
            .characters
            .get_mut(&officer)
            .unwrap()
            .state
            .position_m
            .x = 14.0;
        custody::follow_escorts(&mut world, 2.0);
        let at = positions(&world);
        assert_eq!(at.len(), 2);
        assert_eq!(at[0], Vec2::new(14.0, 95.0));
        assert_eq!(
            at[1],
            vec3_from_sim(world.characters[&npc].position_m()).xz()
        );
        assert_ne!(at[1], at[0]);
        world.characters.get_mut(&officer).unwrap().state.position_m = gate.point;
        custody::follow_escorts(&mut world, 3.0);
        assert!(world.custody.is_confined(&npc));
        assert!(positions(&world).is_empty());
    }

    #[test]
    fn either_person_can_start_the_watch_and_the_last_one_must_pass() {
        let mut pair = Pair::new(Vec2::ZERO, Vec2::Y, &window(3));
        let at = |x| Vec2::new(x, 0.0);
        assert!(!pair.advance(&[at(16.0), at(15.01)], 2.0));
        assert!(pair.advance(&[at(16.0), at(15.0)], 2.0));
        assert_eq!(pair.swing, SWING_S);
        assert!(!pair.advance(&[at(19.99), at(21.0)], 2.0));
        // A second escort is passing on the other side.
        assert!(!pair.advance(&[at(21.0), at(22.0), at(-12.0), at(-13.0)], 2.0));
        assert!(!pair.advance(&[at(-21.0), at(-19.99)], 2.0));
        assert!(pair.advance(&[at(-21.0), at(-20.0)], SWING_S / 2.0));
        assert_eq!(pair.swing, SWING_S / 2.0);
        assert!(pair.advance(&[], SWING_S));
        assert_eq!(pair.swing, 0.0);
    }

    #[test]
    fn neighbours_stagger_cancel_a_pending_start_and_reverse_without_a_jump() {
        let mut early = Pair::new(Vec2::ZERO, Vec2::Y, &window(0));
        let mut late = Pair::new(Vec2::X, Vec2::Y, &window(u32::MAX));
        let here = [Vec2::Y];
        assert!(early.advance(&here, 0.3));
        assert!(!late.advance(&here, 0.3));
        assert!(late.watching);
        assert!(!late.advance(&[], 2.0));
        assert!(
            !late.advance(&here, 0.3),
            "the next escort gets the whole delay"
        );
        let midway = early.swing;
        assert!(early.advance(&[], 0.1));
        assert!(early.swing > 0.0 && early.swing < midway);
        assert!(early.advance(&here, 0.1));
        assert!((early.swing - midway).abs() < 1e-6);
        assert!(late.advance(&here, 2.0));
        assert_eq!(late.swing, SWING_S);
    }

    #[test]
    fn both_boards_turn_outwards_about_fixed_jambs_and_stop_at_fifteen_degrees() {
        let out = Vec2::new(0.6, 0.8);
        for width in [0.78, 1.0] {
            let mut pair = Pair::new(Vec2::ZERO, out, &FacadeOpening { width, ..window(3) });
            for fraction in [0.0, 0.5, 1.0] {
                pair.swing = SWING_S * fraction;
                let mut data = MeshData::default();
                pair.draw(Vec2::ZERO, &mut data);
                // The first two faces of each oriented box cap its long axis.
                // Measure the hinge and free edge on the actual drawn boards.
                let cap = |face: &[[f32; 3]]| {
                    face.iter().map(|p| Vec2::new(p[0], p[2])).sum::<Vec2>() / 4.0
                };
                let mut gap = 0.0;
                for (leaf, side) in data
                    .positions
                    .chunks_exact(data.positions.len() / 2)
                    .zip([-1.0, 1.0])
                {
                    let along = out.perp() * side;
                    let tip = cap(&leaf[0..4]);
                    let pivot = cap(&leaf[4..8]);
                    let jamb = along * (width * 0.5 + 0.04) + out * 0.145;
                    assert!(pivot.distance(jamb) < 1e-5);
                    assert!(leaf.iter().all(|p| Vec2::new(p[0], p[2]).dot(out) > 0.12));
                    let arm = tip - pivot;
                    assert!((arm.length() - width * 0.52).abs() < 1e-5);
                    let angle = arm.dot(out).atan2(arm.dot(along)).to_degrees();
                    assert!((angle - fraction * 165.0).abs() < 0.001);
                    gap += leaf
                        .iter()
                        .map(|p| Vec2::new(p[0], p[2]).dot(along))
                        .fold(f32::INFINITY, f32::min);
                }
                if fraction == 1.0 {
                    assert!((0.06..0.09).contains(&gap), "gap {gap} m");
                }
            }
        }
    }

    #[test]
    fn only_a_moving_pair_rewrites_the_mesh_and_it_returns_to_the_same_vertices() {
        use bevy::asset::AssetPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .add_systems(
                Startup,
                |mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>| {
                    let mut shutters = Shutters::default();
                    let mut doors = MeshData::default();
                    add_facade_openings_on(
                        &mut MeshData::default(),
                        &mut MeshData::default(),
                        &mut doors,
                        &mut MeshData::default(),
                        &mut shutters,
                        &[[0.0, 0.0], [45.0, 0.0], [45.0, 6.0], [0.0, 6.0]],
                        &[vec![
                            window(3), // formerly one fixed leaf
                            FacadeOpening {
                                along: 9.0,
                                kind: OpeningKind::Window { shutters: false },
                                ..window(0)
                            },
                            FacadeOpening {
                                along: 40.0,
                                ..window(0)
                            },
                        ]],
                        &CutMarginProfile::default(),
                    );
                    assert!(doors.is_empty(), "no fixed leaves left on the façade");
                    shutters.spawn(&mut commands, &mut meshes, &Handle::default());
                },
            );
        app.update();
        let world = app.world_mut();
        let (entity, mesh) = world
            .query_filtered::<(Entity, &Mesh3d), With<ShutterTile>>()
            .single(world)
            .unwrap();
        let handle = mesh.0.clone();
        let mut tile = world.entity_mut(entity).take::<ShutterTile>().unwrap();
        assert_eq!(tile.pairs.len(), 2);
        let positions = |app: &App| {
            let mesh = app.world().resource::<Assets<Mesh>>().get(&handle).unwrap();
            let Some(VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("expected xyz positions");
            };
            p.clone()
        };
        let mut scratch = MeshData::default();
        let mut step = |app: &mut App, people: &[Vec2], dt| {
            let world = app.world_mut();
            tile.update(
                people,
                dt,
                &mut world.resource_mut::<Assets<Mesh>>(),
                &handle,
                &mut scratch,
            );
            app.update();
            app.world_mut()
                .resource_mut::<Messages<AssetEvent<Mesh>>>()
                .drain()
                .filter(|event| matches!(event, AssetEvent::Modified { .. }))
                .count()
        };
        let rest = positions(&app);
        let here = [Vec2::new(40.0, -3.0)];
        assert_eq!(step(&mut app, &[], 2.0), 0);
        assert_eq!(step(&mut app, &here, 0.01), 0);
        assert_eq!(step(&mut app, &here, 2.0), 1);
        let watching = positions(&app);
        let half = rest.len() / 2;
        assert_eq!(rest[..half], watching[..half]);
        assert_ne!(rest[half..], watching[half..]);
        assert_eq!(step(&mut app, &here, 2.0), 0);
        assert_eq!(step(&mut app, &[], 2.0), 1);
        assert_eq!(positions(&app), rest);
        assert_eq!(step(&mut app, &[], 2.0), 0);
    }
}

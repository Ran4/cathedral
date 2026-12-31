//! One travelling gust across all the street and courtyard lines. The meshes
//! stay tiled and immutable. Only the small array of rope poses changes.

use std::f32::consts::TAU;

use bevy::{
    camera::{primitives::MeshAabb, visibility::NoAutoAabb},
    ecs::system::SystemParam,
    light::TransmittedShadowReceiver,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, ShaderType},
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};

use super::{CityPlan, MeshData, sheer, spawn_batch};
use crate::weather::SmoothedWeather;

#[cfg(test)]
mod tests;

type WashingMaterial = ExtendedMaterial<StandardMaterial, WashingExtension>;

#[derive(Asset, Reflect, AsBindGroup, Debug, Clone)]
struct WashingExtension {
    #[storage(100, read_only, visibility(vertex))]
    motion: Handle<ShaderBuffer>,
}

impl MaterialExtension for WashingExtension {
    fn vertex_shader() -> ShaderRef {
        "shaders/laundry.wgsl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }

    fn deferred_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
}

pub(super) fn install(app: &mut App) {
    app.add_plugins(MaterialPlugin::<WashingMaterial>::default())
        .add_systems(PostStartup, allow_for_swing)
        // The weather plugin smooths the simulation sample in Update.
        .add_systems(PostUpdate, blow);
}

/// The last segment of Tanners' Slip dives inside one closed warehouse.
/// Use its street face and the adjacent end wall at the last open corner.
/// Measure in from each outside corner and bury the rope ends by 15 cm.
pub(super) fn slip_seats(plan: &CityPlan, slot: usize) -> Option<(Vec2, Vec2)> {
    let inset = match slot {
        1 => 1.0,
        7 => 5.25,
        14 => 9.5,
        _ => return None,
    };
    let wall = |id: &str, toward: usize| {
        let building = plan.buildings.iter().find(|b| b.id == id).expect(id);
        let corner = Vec2::from_array(building.polygon[3]);
        let end = Vec2::from_array(building.polygon[toward]);
        corner + (end - corner).normalize() * inset
    };
    let a = wall("named_moorings_1", 2);
    let b = wall("named_moorings_4", 0);
    let seat = (b - a).normalize() * 0.15;
    Some((a - seat, b + seat))
}

#[derive(SystemParam)]
pub(super) struct WashingAssets<'w> {
    materials: ResMut<'w, Assets<WashingMaterial>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
}

#[derive(Default)]
pub(super) struct Washing {
    mesh: MeshData,
    lines: Vec<Line>,
}

const COLUMNS: u32 = 5;
const STRIPS: u32 = 8;

impl Washing {
    pub(super) fn begin_line(&mut self, start: Vec3, end: Vec3) {
        self.lines.push(Line {
            center: (start.xz() + end.xz()) * 0.5,
            normal: -(end - start).xz().normalize().perp(),
            swing: Vec2::X,
            previous: Vec2::X,
        });
    }

    /// Keep the old three pegs, stains and slight lean at the middle of
    /// the hem. Subdivide between them so a fold can roll down the sheet.
    pub(super) fn add_cloth_piece(
        &mut self,
        top: [Vec3; 3],
        drop: f32,
        lean: Vec3,
        tint: [f32; 3],
    ) {
        let line = self.lines.len() - 1;
        let side = self.lines[line].normal;
        let normal = Vec3::new(side.x, 0.0, side.y);
        let shift = Vec2::new((top[0].x * 0.37).fract(), (top[0].z * 0.29).fract());
        let mesh = &mut self.mesh;
        mesh.set_brush(tint);
        for row in 0..=STRIPS {
            let weight = row as f32 / STRIPS as f32;
            mesh.brush[3] = weight;
            for col in 0..COLUMNS {
                let u = col as f32 / (COLUMNS - 1) as f32;
                let mid = 1.0 - (2.0 * u - 1.0).abs();
                let edge = if u < 0.5 { top[0] } else { top[2] };
                let peg = edge.lerp(top[1], mid);
                let length = drop + mid * 0.05;
                let point = peg + (lean * mid - Vec3::Y * length) * weight;
                let i = mesh.vertex(point, normal, shift + Vec2::new(u, weight));
                mesh.uvs_b.push([line as f32, length]);
                if row > 0 && col > 0 {
                    let a = i - COLUMNS - 1;
                    mesh.indices.extend([a, a + 1, i, a, i, i - 1]);
                }
            }
        }
    }

    pub(super) fn hang(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        linen: &Handle<StandardMaterial>,
        palette: &Assets<StandardMaterial>,
        assets: Option<WashingAssets>,
    ) {
        let name = "Laundry washing";
        let Some(mut assets) = assets else {
            // City-only collision tests build without a renderer.
            spawn_batch(commands, meshes, linen, self.mesh, name);
            return;
        };
        let motion = Motion {
            lines: self.lines,
            ..default()
        };
        let buffer = assets.buffers.add(ShaderBuffer::from(&motion));
        let mut base = sheer::thin(palette.get(linen).unwrap().clone());
        // Bevy 0.19 omits the material bind group for opaque depth-only
        // draws. A zero cutoff keeps all texels and binds the moving pose
        // for the shadow maps too. Vertex alpha is restored in the shader.
        base.alpha_mode = AlphaMode::Mask(0.0);
        let material = assets.materials.add(ExtendedMaterial {
            base,
            extension: WashingExtension {
                motion: buffer.clone(),
            },
        });
        spawn_batch(commands, meshes, &material, self.mesh, name);
        commands.insert_resource(Lines {
            motion,
            buffer,
            travelled: 0.0,
        });
    }
}

/// A tile containing just the hem of a split sheet can swing into view
/// even when its resting vertices are outside the frustum.
fn allow_for_swing(
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    tiles: Query<(Entity, &Mesh3d), With<MeshMaterial3d<WashingMaterial>>>,
) {
    for (entity, tile) in &tiles {
        let mut bounds = meshes.get(&tile.0).unwrap().compute_aabb().unwrap();
        // Longest drop 1.35 m plus the lean and the travelling fold.
        bounds.half_extents += Vec3A::splat(1.6);
        // The sun does not come through where a house stands before it.
        commands
            .entity(entity)
            .insert((bounds, NoAutoAabb, TransmittedShadowReceiver));
    }
}

/// World XZ, then the current and previous rotations about the rope as
/// (cos, sin). A single sample serves every piece pegged to this line.
#[derive(ShaderType)]
struct Line {
    center: Vec2,
    normal: Vec2,
    swing: Vec2,
    previous: Vec2,
}

#[derive(ShaderType, Default)]
struct Motion {
    flutter: f32,
    previous_flutter: f32,
    #[shader(size(runtime))]
    lines: Vec<Line>,
}

#[derive(Resource)]
struct Lines {
    motion: Motion,
    buffer: Handle<ShaderBuffer>,
    travelled: f32,
}

/// Wide enough for the front to pass the three neighbouring ropes in
/// Crookneck Lane before the next gust arrives.
const WAVELENGTH: f32 = 36.0;

impl Lines {
    fn advance(&mut self, weather: &SmoothedWeather, dt: f32) -> bool {
        let speed = weather.wind.length();
        let downwind = weather.wind.normalize_or_zero();
        // Integrate distance so speeding up never jumps the front forward
        // by the whole session's elapsed time. The fog preset is still air.
        self.travelled = (self.travelled + speed * dt).rem_euclid(WAVELENGTH);
        let pressure = (speed - 0.35).max(0.0) * (0.185 + 0.16 * weather.gust);
        let settle = 1.0 - (-dt / 0.15).exp();
        let mut moving = false;
        for line in &mut self.motion.lines {
            let distance = self.travelled - line.center.dot(downwind);
            let wave = (TAU * distance / WAVELENGTH).cos();
            let t = ((wave + 0.22) / 1.16).clamp(0.0, 1.0);
            let pulse = t * t * (3.0 - 2.0 * t);
            // A wind down the length of the rope has little to push on.
            let peak = (pressure * downwind.dot(line.normal)).clamp(-1.5, 1.5);
            let target = Vec2::from_angle(peak * (0.08 + 0.92 * pulse));
            let swing = line.swing.lerp(target, settle).normalize_or(Vec2::X);
            // Upload the last stationary pair too, so no old motion vector
            // survives the transition into still air.
            moving |= line.previous != Vec2::X;
            line.previous = line.swing;
            line.swing = if swing.abs_diff_eq(Vec2::X, 0.0001) {
                Vec2::X
            } else {
                swing
            };
            moving |= line.swing != Vec2::X || line.previous != Vec2::X;
        }
        self.motion.previous_flutter = self.motion.flutter;
        self.motion.flutter = (self.motion.flutter + (4.0 + 0.75 * speed) * dt).rem_euclid(TAU);
        moving
    }
}

fn blow(
    time: Res<Time>,
    weather: Res<SmoothedWeather>,
    mut lines: ResMut<Lines>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    if lines.advance(&weather, time.delta_secs()) {
        // Same buffer size every frame. Bevy can update it in place,
        // without invalidating the material or re-binning the tiles.
        buffers
            .get_mut(&lines.buffer)
            .unwrap()
            .set_data(&lines.motion);
    }
}

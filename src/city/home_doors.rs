//! Domestic leaves share a single hinged mesh. Stonework, collision and the
//! lightless metre behind the sill stay in the city's ordinary tiled batches.

use super::{
    Building, CutMarginProfile, FacadeOpening, MeshData, OPENING_DEPTH, OpeningKind,
    add_oriented_box, detail_fade_range, oven, plan,
};
use crate::mesh_batch::{BatchScratch, batch_mesh};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    mesh::UvChannel,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use cathedral_sim::{NavData, Vec3 as Point};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[cfg(test)]
pub(crate) mod tests;

const STEP: f32 = 0.095;
const WIDTH: f32 = 1.35;
const HEIGHT: f32 = 2.5 - STEP;
const HINGE: f32 = WIDTH * 0.5 - 0.035;
const RECESS: f32 = OPENING_DEPTH - 0.03;
const DEPTH: f32 = 1.68;

#[derive(Component)]
pub(crate) struct HomeLeaf;

/// Keep the same StandardMaterial pipeline key from the very first
/// closed frame. Switching to Bevy's Lightmap at the first approach
/// can leave a depth-only silhouette while the colour pass compiles.
pub(crate) fn leaf_material(timber: &StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        emissive_channel: UvChannel::Uv1,
        emissive_exposure_weight: 1.,
        ..timber.clone()
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Threshold {
    pub node: usize,
    /// Centre of the wall opening at the top of the stone step.
    pub sill: Vec3,
    pub out: Vec3,
    pub height: f32,
}

impl Threshold {
    pub fn pose(self, swing: f32) -> Transform {
        let yaw = self.out.x.atan2(self.out.z);
        let hinge = self.sill - Vec3::Y.cross(self.out) * HINGE - self.out * (RECESS + 0.034);
        let eased = swing * swing * (3.0 - 2.0 * swing);
        Transform::from_translation(hinge)
            .with_rotation(Quat::from_rotation_y(yaw + 89_f32.to_radians() * eased))
            .with_scale(Vec3::new(1.0, self.height / HEIGHT, 1.0))
    }

    /// Where `firelit_room` stands.
    pub fn room(self) -> Transform {
        Transform::from_translation(self.sill)
            .with_rotation(Quat::from_rotation_y(self.out.x.atan2(self.out.z)))
            .with_scale(Vec3::new(1.0, self.height / HEIGHT, 1.0))
    }

    pub fn latch(self) -> Vec3 {
        self.pose(0.0).transform_point(Vec3::new(1.145, 1.08, 0.06))
    }
}

#[derive(Resource, Default)]
pub(crate) struct Thresholds(HashMap<[u64; 2], (Entity, Threshold)>);

impl Thresholds {
    pub fn get(&self, point: Point) -> Option<(Entity, Threshold)> {
        self.0.get(&[point.x.to_bits(), point.z.to_bits()]).copied()
    }
}

#[derive(Deserialize)]
struct Register {
    homes: HashMap<String, Address>,
}

#[derive(Deserialize)]
struct Address {
    building: String,
    edge: usize,
    door_node: usize,
    point: [f64; 2],
}

#[derive(Default)]
pub(super) struct Builder {
    eligible: HashMap<String, Address>,
    ready: Vec<([u64; 2], Threshold)>,
}

impl Builder {
    /// Leaves marked after `from` belong to a house that is lifted as one.
    pub(super) fn trial_lift(&mut self, from: usize, height: f32) {
        for (_, leaf) in &mut self.ready[from..] {
            leaf.sill.y += height;
        }
    }
    pub(super) fn trial_count(&self) -> usize {
        self.ready.len()
    }
    pub(super) fn new(nav: Option<&NavData>) -> Self {
        let mut builder = Self::default();
        let Some(nav) = nav else { return builder };
        let register: Register =
            serde_json::from_str(include_str!("../../assets/world/homes.json"))
                .expect("the baked home register parses");
        let mut buildings = HashSet::new();
        for address in register.homes.into_values() {
            if let Some(door) = nav.door(&address.building)
                && door.edge == address.edge
                && door.node == address.door_node
                && nav.node_xz(door.node) == address.point
            {
                buildings.insert(address.building);
            }
        }
        buildings.extend(
            nav.resident_places()
                .patches
                .iter()
                .filter_map(|p| p.home_building.clone()),
        );
        let mut points = HashSet::new();
        let mut ambiguous = HashSet::new();
        for door in nav.doors() {
            let point = nav.node_xz(door.node);
            if !points.insert(point.map(f64::to_bits)) {
                ambiguous.insert(point.map(f64::to_bits));
            }
            if !buildings.contains(&door.building)
                // The oven, a mortared entrance, a squint and three freight
                // gate pivots all have nav nodes. None has a free house door.
                || matches!(door.building.as_str(),
                    oven::BUILDING | "named_ilvane_chapel" | "named_anchorhold"
                    | "gate_stone_1" | "gate_river_1" | "gate_river_2")
            {
                continue;
            }
            builder.eligible.insert(
                door.building.clone(),
                Address {
                    building: door.building.clone(),
                    edge: door.edge,
                    door_node: door.node,
                    point,
                },
            );
        }
        builder
            .eligible
            .retain(|_, a| !ambiguous.contains(&a.point.map(f64::to_bits)));
        builder
    }

    /// The ground band of a jetty always lies on the cadastral edge.
    /// Mark only a real, full-height cut after the special façades have
    /// taken theirs. The same opening still emits the reveal and step.
    pub(super) fn mark(
        &mut self,
        building: &Building,
        openings: &mut [Vec<FacadeOpening>],
        profile: &CutMarginProfile,
    ) {
        let Some(address) = self.eligible.remove(&building.id) else {
            return;
        };
        let edge = address.edge;
        let Some(door) = openings
            .get_mut(edge)
            .and_then(|row| row.iter_mut().find(|o| o.kind == OpeningKind::Door))
        else {
            return;
        };
        // On a slope the foot of the door goes to the landing outside. Its head
        // stays, unlike on a half door.
        if (door.max_y() - 2.5).abs() > 0.001 || door.width != WIDTH {
            return;
        }
        let poly = &building.polygon;
        let a = Vec2::from_array(poly[edge]);
        let along = (Vec2::from_array(poly[(edge + 1) % poly.len()]) - a).normalize();
        let out = -along.perp() * plan::signed_area(poly).signum();
        let wall = a + along * door.along;
        // A re-bake must not turn a remote or sideways stop into a walk
        // across the jamb. All current doorstep cells face the opening.
        let approach = Vec2::from_array(address.point.map(|v| v as f32)) - wall;
        if !(0.45..=1.1).contains(&approach.dot(out)) || approach.dot(along).abs() > 0.45 {
            return;
        }
        let step = wall + out * 0.3;
        let lift = profile.ground_lift(step.x, step.y);
        let threshold = Threshold {
            node: address.door_node,
            sill: Vec3::new(wall.x, door.min_y() + lift + STEP, wall.y),
            out: Vec3::new(out.x, 0., out.y),
            height: door.height - STEP - lift,
        };
        door.kind = OpeningKind::HomeDoor;
        self.ready
            .push((address.point.map(f64::to_bits), threshold));
    }

    pub(super) fn spawn(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        timber: &Handle<StandardMaterial>,
    ) {
        let mut thresholds = Thresholds::default();
        let leaf = meshes.add(plank_door().into_mesh());
        for (point, door) in self.ready {
            let mut entity = commands.spawn((
                Name::new(format!("Home door {}", door.node)),
                HomeLeaf,
                Mesh3d(leaf.clone()),
                MeshMaterial3d(timber.clone()),
                door.pose(0.0),
            ));
            if let Some(fade) = detail_fade_range("Ombreval doors") {
                entity.insert(fade);
            }
            thresholds.0.insert(point, (entity.id(), door));
        }
        commands.insert_resource(thresholds);
    }
}

/// Five inward-facing returns. No view into a hollow building, even at
/// grazing angles. The recess stays completely separate from window rooms.
pub(super) fn recess(
    wood: &mut MeshData,
    seat: Vec2,
    base: f32,
    out: Vec3,
    width: f32,
    height: f32,
) {
    let right = Vec3::Y.cross(out);
    let half = right * (width * 0.5);
    let top = Vec3::Y * (height - STEP);
    let start = Vec3::new(seat.x, base + STEP, seat.y);
    let back = start - out * DEPTH;
    let mut panel = |a, b, c, d, normal, shade| {
        wood.set_brush([shade; 3]);
        wood.quad(
            [a, b, c, d],
            normal,
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
        );
    };
    panel(
        back - half,
        back + half,
        back + half + top,
        back - half + top,
        out,
        0.018,
    );
    // The stone slab ends 0.10 m behind the façade. Meet its rear edge.
    let floor = start + out * (RECESS - 0.10);
    panel(
        floor - half,
        floor + half,
        back + half,
        back - half,
        Vec3::Y,
        0.48,
    );
    panel(
        start + half + top,
        start - half + top,
        back - half + top,
        back + half + top,
        -Vec3::Y,
        0.1,
    );
    for side in [-1., 1.] {
        let a = start + half * side;
        let b = back + half * side;
        let (a, b) = if side < 0. { (a, b) } else { (b, a) };
        panel(a, b, b + top, a + top, -right * side, 0.16);
    }
    wood.reset_brush();
}

/// What one sees of the room in the dark while the door stands open: the five
/// returns of `recess` once more, a finger's breadth within them, in the light
/// of a fire round the corner. The light has the colours and the falloff that
/// it has behind the panes next to the door (`candlelight` in
/// `window_glass.wgsl`). It is only added to the recess, which so looks the
/// same by day. Counted from the sill, with +Z towards the street and the
/// latch on +X, as high as the leaf.
pub(crate) fn firelit_room() -> Mesh {
    const WITHIN: f32 = 0.012;
    /// Beyond the wall on the side of the latch, so that nobody sees the fire.
    const FIRE: Vec3 = Vec3::new(0.95, 0.75, -1.35);
    const AMBER: Vec3 = Vec3::new(1.0, 0.39, 0.075);
    const CORE: Vec3 = Vec3::new(1.0, 0.72, 0.32);
    let side = WIDTH * 0.5 - WITHIN;
    let back = -RECESS - DEPTH + WITHIN;
    let [foot, top, sill] = [WITHIN, HEIGHT - WITHIN, 0.02 - RECESS];
    let mut room = BatchScratch::default();
    // A panel from `from` along `u` and `v`, which has `shade` of the light that is there.
    let mut panel = |from: Vec3, u: Vec3, v: Vec3, shade: f32| {
        let cells = [u, v].map(|way| (way.length() / 0.2).ceil());
        let first = room.positions.len() as u32;
        let normal = u.cross(v).normalize();
        for j in 0..=cells[1] as u32 {
            for i in 0..=cells[0] as u32 {
                let [a, b] = [i as f32 / cells[0], j as f32 / cells[1]];
                let at = from + u * a + v * b;
                let pool = 1.0 / (1.0 + 7.5 * at.distance_squared(FIRE));
                let light = AMBER * (0.085 + 1.55 * pool) + CORE * (1.3 * pool * pool);
                room.positions.push(at.to_array());
                room.normals.push(normal.to_array());
                room.uvs.push([a, b]);
                room.colors.push((light * shade).extend(1.0).to_array());
            }
        }
        let row = cells[0] as u32 + 1;
        for j in 0..cells[1] as u32 {
            for i in 0..cells[0] as u32 {
                let a = first + j * row + i;
                let quad = [a, a + 1, a + row + 1, a, a + row + 1, a + row];
                room.indices.extend_from_slice(&quad);
            }
        }
    };
    let (across, up) = (Vec3::X * 2.0 * side, Vec3::Y * (top - foot));
    let inward = Vec3::Z * (back - sill);
    let corner = |x: f32, y: f32, z: f32| Vec3::new(x * side, y, z);
    // The plaster of the back wall, in two bays between the posts and the rail of its timber.
    const POST: f32 = 0.11;
    const RAIL: f32 = 0.13;
    let rail = 1.02;
    for [low, high, shade] in [
        [foot, rail, 1.0],
        [rail, rail + RAIL, 0.16],
        [rail + RAIL, top, 1.0],
    ] {
        let up = Vec3::Y * (high - low);
        let posts = [-side, -0.17, side - POST];
        for (k, x) in posts.into_iter().enumerate() {
            panel(Vec3::new(x, low, back), Vec3::X * POST, up, 0.16);
            if let Some(next) = posts.get(k + 1) {
                let bay = Vec3::X * (next - x - POST);
                panel(Vec3::new(x + POST, low, back), bay, up, shade);
            }
        }
    }
    panel(corner(-1.0, foot, sill), across, inward, 0.78);
    panel(corner(-1.0, top, back), across, -inward, 0.35);
    panel(corner(1.0, foot, back), -inward, up, 0.58);
    panel(corner(-1.0, foot, sill), inward, up, 0.58);
    batch_mesh(
        room.positions,
        room.normals,
        room.uvs,
        room.colors,
        room.indices,
    )
}

/// Local +Z faces the street. The pivot passes through the first plank,
/// so the butt of the board stays seated as its free end swings inward.
fn plank_door() -> MeshData {
    let mut data = MeshData::default();
    let plank = 1.34 / 6.;
    for (i, shade) in [0.54, 0.42, 0.49, 0.57, 0.46, 0.51].into_iter().enumerate() {
        data.set_brush([shade, shade * 0.86, shade * 0.72]);
        add_oriented_box(
            &mut data,
            Vec3::new(HINGE + (i as f32 - 2.5) * plank, HEIGHT * 0.5, 0.),
            Vec3::new(plank * 0.5 - 0.004, HEIGHT * 0.5 - 0.004, 0.034),
            Vec2::X,
        );
    }
    // UV0 remains the real timber grain. One patch of reflected light
    // spans all six fronts in UV1. The sides, gaps and hardware sample
    // the black corner, so the door has no luminous outline.
    for (&[x, y, _], normal) in data.positions.iter().zip(&data.normals) {
        data.uvs_b.push(if normal[2] > 0. {
            [(x - HINGE) / WIDTH + 0.5, y / HEIGHT]
        } else {
            [0.; 2]
        });
    }
    let mut block = |centre, half, tint| {
        data.set_brush(tint);
        add_oriented_box(&mut data, centre, half, Vec2::X);
    };
    block(
        Vec3::new(HINGE, HEIGHT * 0.5, 0.),
        Vec3::new(0.674, HEIGHT * 0.5, 0.022),
        [0.09; 3],
    );
    let iron = [0.05, 0.075, 0.1];
    for y in [0.38, HEIGHT - 0.38] {
        block(
            Vec3::new(0.43, y, 0.044),
            Vec3::new(0.46, 0.034, 0.011),
            iron,
        );
        for x in [0.08, 0.32, 0.56, 0.8] {
            block(
                Vec3::new(x, y, 0.059),
                Vec3::splat(0.013),
                [0.37, 0.35, 0.29],
            );
        }
    }
    block(
        Vec3::new(1.145, 1.08, 0.047),
        Vec3::new(0.049, 0.066, 0.017),
        iron,
    );
    block(
        Vec3::new(1.145, 1.08, 0.08),
        Vec3::new(0.017, 0.016, 0.03),
        iron,
    );
    // A small forged ring hung from the latch pin.
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::PI / 6.;
        let (s, c) = a.sin_cos();
        let radial = Vec3::new(c, s, 0.);
        let tangent = Vec3::new(-s, c, 0.);
        let at = Vec3::new(1.145, 1.006, 0.1) + radial * 0.075;
        let side = tangent * 0.021;
        let up = radial * 0.011;
        data.set_brush(iron);
        data.quad(
            [
                at - side - up,
                at - side + up,
                at + side + up,
                at + side - up,
            ],
            Vec3::Z,
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
        );
    }
    data.uvs_b.resize(data.positions.len(), [0.; 2]);
    data
}

/// Bake the diffuse bounce once, at the resolution of the original
/// grain on six boards. Read both UV sets from the actual mesh so the
/// reflected grain, streaks and plank tints line up with the daylight
/// surface. The material still supplies the weather-dependent colour.
pub(crate) fn reflected_grain(grain: &Image) -> Option<Image> {
    grain.get_color_at(0, 0).ok()?;
    let data = plank_door();
    let mut image = Image::new_fill(
        Extent3d {
            width: 192,
            height: 352,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    let size = image.size().as_vec2();
    for (face, quad) in data.uvs_b.chunks_exact(4).enumerate() {
        let a = Vec2::from_array(quad[0]);
        let b = Vec2::from_array(quad[2]);
        if a == b {
            continue; // iron, edges and backing all read the black corner
        }
        let i = face * 4;
        let start = Vec2::from_array(data.uvs[i]);
        let span = Vec2::from_array(data.uvs[i + 2]) - start;
        let [red, green, blue, _] = data.colors[i];
        let lo = (a.min(b) * size).floor().as_uvec2();
        let hi = (a.max(b) * size).ceil().as_uvec2();
        for y in lo.y..hi.y {
            // The iron and edges use UV1 (0, 0). Leave the first
            // column black even with a linearly filtered sampler.
            for x in lo.x.max(1)..hi.x {
                let uv = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / size;
                let t = ((uv - a) / (b - a)).clamp(Vec2::ZERO, Vec2::ONE);
                let texel = ((start + span * t) * grain.size().as_vec2()).as_uvec2();
                let color = grain.get_color_at(texel.x, texel.y).ok()?.to_linear();
                let offset = Vec2::new(uv.x - 0.79, (uv.y - 0.40) * 1.65);
                let power = (1. - 0.9 * offset.length_squared()).max(0.).powi(2);
                let reflected = Color::linear_rgb(
                    color.red * red * power,
                    color.green * green * power * 0.725,
                    color.blue * blue * power * 0.42,
                );
                image.set_color_at(x, y, reflected).ok()?;
            }
        }
    }
    Some(image)
}

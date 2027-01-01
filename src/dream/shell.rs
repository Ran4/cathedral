//! What a raven can fly into and stand on: every face of the city that is drawn, in small cells. Before
//! this it was told of boxes, of the roofs as the rain knows them and of a list of the church's heights,
//! and flew through whatever was in none of these, or was stopped by air.
//!
//! The cells lie in blocks, and only those blocks are kept that something goes through. What is
//! inside a wall is empty here, but nobody gets there: the skin is thicker than a step of the bird.
//! The city is laid in the dark before the eyes open, a share with every frame, and is gone again when
//! the sleeper wakes.

use super::{
    Dreamt, PutAway, Stays,
    air::{MIDDLE, WORLD_M},
};
use crate::{
    city::{drapers::loft::UpThere, hungry_ox::Within},
    controller::PlayerController,
    scene::glimpse::Room,
};
use bevy::{
    camera::visibility::{NoFrustumCulling, VisibilityRange},
    math::{Affine3A, Vec3Swizzles, ivec3, vec2, vec3},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues, skinning::SkinnedMesh},
    platform::collections::HashMap,
    prelude::*,
    tasks::ComputeTaskPool,
};

/// As large as a cell is, in metres, and how many cells a block has each way. They are low, for a bird
/// that sits is seen to sit on what is under it.
const CELL: Vec3 = Vec3::new(0.25, 0.125, 0.25);
const WIDE: i32 = 8;

/// Nobody gets further out than this, and the country goes on for miles.
const LOW: Vec3 = vec3(MIDDLE.x - WORLD_M, -60.0, MIDDLE.y - WORLD_M);
const HIGH: Vec3 = vec3(MIDDLE.x + WORLD_M, 220.0, MIDDLE.y + WORLD_M);

/// A bit for each cell, in layers from below.
type Block = [u64; WIDE as usize];

/// So many faces are laid with a frame, which is some fifty frames for the city, and so many with
/// one task.
const WITH_A_FRAME: usize = 200_000;
const WITH_A_TASK: usize = 12_000;

/// Something that is drawn, where it stands, and the corners of the room that it takes.
struct Thing {
    mesh: AssetId<Mesh>,
    stands: Affine3A,
    low: Vec3,
    high: Vec3,
    faces: usize,
}

#[derive(Resource, Default)]
pub(super) struct Shell {
    blocks: HashMap<IVec3, Block>,
    /// All of it, once it has been looked for, and the next face of them to be laid.
    things: Option<Vec<Thing>>,
    next: [usize; 2],
}

fn place(cell: IVec3) -> (IVec3, usize, u32) {
    let own = cell & IVec3::splat(WIDE - 1);
    (cell >> 3, own.y as usize, (own.z * WIDE + own.x) as u32)
}

fn cell(at: Vec3) -> IVec3 {
    (at / CELL).floor().as_ivec3()
}

impl Shell {
    /// A floor is as thick as a wall, downwards from its face.
    pub fn is_solid(&self, at: Vec3) -> bool {
        let own = cell(at);
        [own, own + IVec3::Y].into_iter().any(|cell| {
            let (block, layer, bit) = place(cell);
            let block = self.blocks.get(&block);
            block.is_some_and(|block| block[layer] >> bit & 1 == 1)
        })
    }

    /// Whether all of the city is in it.
    pub fn is_laid(&self) -> bool {
        let all = self.things.as_ref().map(Vec::len);
        all.is_some_and(|all| self.next[0] >= all)
    }

    /// The highest face under this place, if there is one within so many metres.
    pub fn floor(&self, from: Vec3, deep: f32, meshes: &Assets<Mesh>) -> Option<f32> {
        let to = from - Vec3::Y * deep;
        let things = self.things.iter().flatten();
        let near = things.filter(|thing| to.cmple(thing.high).all() && from.cmpge(thing.low).all());
        let mut floor = f32::NEG_INFINITY;
        for thing in near {
            let Some(faces) = meshes.get(thing.mesh).and_then(Faces::of) else {
                continue;
            };
            // A flame or a flag may have another shape by now.
            for n in 0..thing.faces.min(faces.count()) {
                let corners = faces.get(n).map(|at| thing.stands.transform_point3(at));
                floor = floor.max(
                    height(corners, from.xz())
                        .filter(|y| *y <= from.y)
                        .unwrap_or(floor),
                );
            }
        }
        (floor >= to.y).then_some(floor)
    }

    /// All that is in it, as it is drawn.
    #[cfg(test)]
    pub fn faces(&self, meshes: &Assets<Mesh>) -> impl Iterator<Item = [Vec3; 3]> {
        self.things.iter().flatten().flat_map(|thing| {
            let faces = meshes.get(thing.mesh).and_then(Faces::of);
            let faces = faces.expect("it is drawn");
            (0..thing.faces).map(move |n| faces.get(n).map(|at| thing.stands.transform_point3(at)))
        })
    }

    /// Whatever the other has too.
    fn take(&mut self, other: HashMap<IVec3, Block>) {
        if self.blocks.is_empty() {
            self.blocks = other;
            return;
        }
        for (at, block) in other {
            let own = self.blocks.entry(at).or_default();
            for (own, more) in own.iter_mut().zip(block) {
                *own |= more;
            }
        }
    }
}

/// How high a face is over or under this place.
fn height([a, b, c]: [Vec3; 3], at: Vec2) -> Option<f32> {
    let [one, other, own] = [b - a, c - a, at.extend(0.0).xzy() - a].map(Vec3::xz);
    let whole = one.perp_dot(other);
    let [along, aside] = [own.perp_dot(other) / whole, one.perp_dot(own) / whole];
    let within = along >= 0.0 && aside >= 0.0 && along + aside <= 1.0;
    within.then(|| a.y + (b.y - a.y) * along + (c.y - a.y) * aside)
}

/// The triangles of a mesh.
struct Faces<'a> {
    corners: &'a [[f32; 3]],
    order: Option<&'a Indices>,
}

impl<'a> Faces<'a> {
    fn of(mesh: &'a Mesh) -> Option<Self> {
        let corners = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?;
        let VertexAttributeValues::Float32x3(corners) = corners else {
            return None;
        };
        let order = mesh.try_indices_option().ok()?;
        let whole = mesh.primitive_topology() == PrimitiveTopology::TriangleList;
        whole.then_some(Self { corners, order })
    }

    fn count(&self) -> usize {
        self.order.map_or(self.corners.len(), Indices::len) / 3
    }

    fn get(&self, n: usize) -> [Vec3; 3] {
        [0, 1, 2].map(|corner| {
            let corner = n * 3 + corner;
            let corner = match self.order {
                None => corner,
                Some(Indices::U16(order)) => order[corner].into(),
                Some(Indices::U32(order)) => order[corner] as usize,
            };
            Vec3::from_array(self.corners[corner])
        })
    }
}

type Drawn = (
    Entity,
    &'static Mesh3d,
    &'static GlobalTransform,
    Option<&'static MeshMaterial3d<StandardMaterial>>,
    Option<&'static VisibilityRange>,
);
/// Smoke and flies, sparks and rain are in no place, and are never left out of the picture.
type Stands = (
    Without<NoFrustumCulling>,
    Without<SkinnedMesh>,
    Or<(Without<Dreamt>, With<Stays>)>,
    Without<PutAway>,
);
type IsRoom = Or<(With<Room>, With<Within>, With<UpThere>)>;

/// Lays a share of the city, until all of it is there.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay(
    shell: Option<ResMut<Shell>>,
    meshes: Res<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    drawn: Query<Drawn, Stands>,
    above: Query<&ChildOf>,
    sleeper: Query<(), With<PlayerController>>,
    seen: Query<&Visibility>,
    rooms: Query<(), IsRoom>,
) {
    // What the dream has put there stands in its place from the next frame on.
    let Some(mut shell) = shell.filter(|shell| !shell.is_added() && !shell.is_laid()) else {
        return;
    };
    let shell = &mut *shell;
    let things = shell.things.get_or_insert_with(|| {
        let solid = |(entity, material, range): (
            _,
            Option<&MeshMaterial3d<_>>,
            Option<&VisibilityRange>,
        )| {
            // What is drawn only from afar is the same thing once more.
            if range.is_some_and(|range| range.start_margin.end > 0.0) {
                return false;
            }
            let own = material.and_then(|material| materials.get(&material.0));
            if own.is_some_and(|own| matches!(own.alpha_mode, AlphaMode::Add | AlphaMode::Blend)) {
                return false;
            }
            let all = || std::iter::once(entity).chain(above.iter_ancestors(entity));
            // A room is left out of the picture for those who do not look in through its door.
            let hidden = |at| seen.get(at) == Ok(&Visibility::Hidden) && !rooms.contains(at);
            !all().any(|at| hidden(at) || sleeper.contains(at))
        };
        let things = drawn
            .iter()
            .filter_map(|(entity, mesh, stands, material, range)| {
                if !solid((entity, material, range)) {
                    return None;
                }
                let (mesh, stands) = (mesh.0.id(), stands.affine());
                let faces = Faces::of(meshes.get(mesh)?)?;
                let corners = faces.corners.iter().map(|at| Vec3::from_array(*at));
                let corners = corners.map(|at| stands.transform_point3(at));
                let empty = (Vec3::INFINITY, Vec3::NEG_INFINITY);
                let (low, high) =
                    corners.fold(empty, |(low, high), at| (low.min(at), high.max(at)));
                let near = low.cmple(HIGH).all() && high.cmpge(LOW).all();
                near.then(|| Thing {
                    mesh,
                    stands,
                    low,
                    high,
                    faces: faces.count(),
                })
            });
        things.collect()
    });
    let [mut thing, mut face] = shell.next;
    let (mut left, mut shares) = (WITH_A_FRAME, Vec::new());
    while left > 0 && thing < things.len() {
        let some = (things[thing].faces - face).min(left);
        shares.extend((0..some).step_by(WITH_A_TASK).map(|n| {
            let from = face + n;
            (thing, from..(from + WITH_A_TASK).min(face + some))
        }));
        left -= some;
        face += some;
        if face == things[thing].faces {
            (thing, face) = (thing + 1, 0);
        }
    }
    shell.next = [thing, face];
    let (things, meshes) = (&*things, &*meshes);
    // Small things go together in a task.
    let mut tasks: Vec<Vec<_>> = Vec::new();
    let mut room = 0;
    for share in shares {
        if room < share.1.len() || tasks.is_empty() {
            tasks.push(Vec::new());
            room = WITH_A_TASK;
        }
        room -= share.1.len();
        tasks.last_mut().expect("there is one").push(share);
    }
    let parts = ComputeTaskPool::get().scope(|scope| {
        for shares in tasks {
            scope.spawn(async move {
                let mut mason = Mason::default();
                for (thing, share) in shares {
                    let thing = &things[thing];
                    let Some(faces) = meshes.get(thing.mesh).and_then(Faces::of) else {
                        continue;
                    };
                    for n in share.filter(|n| *n < faces.count()) {
                        let corners = faces.get(n);
                        mason.lay(corners.map(|at| thing.stands.transform_point3(at)));
                    }
                }
                mason.done()
            });
        }
    });
    for part in parts {
        shell.take(part);
    }
    if shell.is_laid() {
        info!(
            "[dream] the raven knows the city: {} blocks of {} things",
            shell.blocks.len(),
            shell.things.as_ref().map_or(0, Vec::len)
        );
    }
}

/// So many blocks are at hand for a mason: the next cell is mostly in one of the last.
const AT_HAND: usize = 64;

/// Lays faces into a shell.
struct Mason {
    blocks: HashMap<IVec3, Block>,
    at_hand: Box<[(IVec3, Block); AT_HAND]>,
}

impl Default for Mason {
    fn default() -> Self {
        Self {
            blocks: default(),
            at_hand: Box::new([(IVec3::ZERO, Block::default()); AT_HAND]),
        }
    }
}

impl Mason {
    #[inline]
    fn mark(&mut self, cell: IVec3) {
        let (at, layer, bit) = place(cell);
        let own = &mut self.at_hand[((at.x & 3) | (at.y & 3) << 2 | (at.z & 3) << 4) as usize];
        if own.0 != at {
            put_down(&mut self.blocks, own);
            own.0 = at;
        }
        own.1[layer] |= 1 << bit;
    }

    fn done(mut self) -> HashMap<IVec3, Block> {
        for own in self.at_hand.iter_mut() {
            put_down(&mut self.blocks, own);
        }
        self.blocks
    }

    /// Every cell that the face goes through, and perhaps one more at a slanting edge.
    fn lay(&mut self, corners: [Vec3; 3]) {
        let cells = corners.map(cell);
        if cells[0] == cells[1] && cells[0] == cells[2] {
            self.mark(cells[0]);
            return;
        }
        let [a, b, c] = corners.map(|corner| corner / CELL);
        let out = (b - a).cross(c - a);
        let flat = out.abs();
        // Seen from the side where it is broadest, so that the way through it is the last of the three.
        let side = match () {
            () if flat.x >= flat.y && flat.x >= flat.z => 0,
            () if flat.y >= flat.z => 1,
            () => 2,
        };
        let turn = |at: Vec3| [at.yzx(), at.zxy(), at][side];
        let back = |at: IVec3| [at.zxy(), at.yzx(), at][side];
        let edges = [LOW, HIGH].map(|edge| turn(edge / CELL));
        let [a, b, c, out] = [a, b, c, out].map(turn);
        if out.z == 0.0 {
            // No wider than a line.
            let long = (b - a).abs().max((c - a).abs()).max_element();
            for n in 0..=(long * 2.0) as u32 {
                let share = n as f32 / (long * 2.0).max(1.0);
                for to in [b, c] {
                    self.mark(back(a.lerp(to, share).floor().as_ivec3()));
                }
            }
            return;
        }
        let low = a.min(b).min(c).max(edges[0]);
        let high = a.max(b).max(c).min(edges[1]);
        let way = out.z.signum();
        // Each edge with half a cell to spare, or a narrow face would have gaps.
        let edges = [(a, b), (b, c), (c, a)].map(|(from, to)| {
            let along = (to - from).xy() * way;
            let inwards = vec2(-along.y, along.x);
            let spare = 0.5 * (inwards.x.abs() + inwards.y.abs());
            (inwards, spare - from.xy().dot(inwards))
        });
        let slope = -out.xy() / out.z;
        let thick = 0.5 * (slope.x.abs() + slope.y.abs());
        let [from, to] = [low, high].map(|at| at.xy().floor().as_ivec2());
        for v in from.y..=to.y {
            // The part of this row that lies within all three edges.
            let middle = v as f32 + 0.5;
            let (mut begins, mut ends) = (from.x as f32 + 0.5, to.x as f32 + 0.5);
            for (inwards, more) in edges {
                let rest = middle * inwards.y + more;
                if inwards.x > 0.0 {
                    begins = begins.max(-rest / inwards.x);
                } else if inwards.x < 0.0 {
                    ends = ends.min(-rest / inwards.x);
                } else if rest < 0.0 {
                    ends = f32::NEG_INFINITY;
                }
            }
            if begins > ends {
                continue;
            }
            for u in (begins - 0.5).ceil() as i32..=(ends - 0.5).floor() as i32 {
                let deep = a.z + (vec2(u as f32 + 0.5, middle) - a.xy()).dot(slope);
                let [near, far] = [deep - thick, deep + thick]
                    .map(|deep| deep.clamp(low.z, high.z).floor() as i32);
                for deep in near..=far {
                    self.mark(back(ivec3(u, v, deep)));
                }
            }
        }
    }
}

fn put_down(blocks: &mut HashMap<IVec3, Block>, (at, block): &mut (IVec3, Block)) {
    if *block != Block::default() {
        let own = blocks.entry(*at).or_default();
        for (own, more) in own.iter_mut().zip(std::mem::take(block)) {
            *own |= more;
        }
    }
}

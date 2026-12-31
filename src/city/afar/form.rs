//! The shape that a mesh has from far away: the same thing in fewer corners.
//!
//! A mesh here is many things side by side, boards, stones and candles. Each of them is made
//! simpler by itself, along its own axes, so that a board that leans is still a board. Corners
//! that stand close together become one of them, which stays where it is. A stone that lies in a
//! wall and stands out by a finger's breadth is no more than its face, as wide as the stone. Then
//! the faces that are
//! too narrow to be seen are left out, unless many of them side by side make up something that is
//! not. What is broad both ways, a wall or a roof, keeps every corner, for its neighbours go on
//! where it ends and a gap would be seen.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

/// Corners become one within a box of at most this size. A thing always keeps two sides.
const GRAIN_M: f32 = 0.25;
/// What is wider than this in two directions is not touched.
const BROAD_M: f32 = 3.0;
/// What stands out by less than this from what is behind it, and has no back, has no sides either.
const FLAT_M: f32 = 0.06;
/// A face narrower than this is left out. From 120 m away it is two thirds of a pixel on a screen
/// of 1080 lines.
const LEAST_M: f32 = 0.10;
/// Unless it lies side by side with others that cover this much of a square of [`PATCH_M`].
const COVERED: f32 = 0.4;
const PATCH_M: f32 = 0.5;
/// Triangles of less than this, in square metres, are no faces.
const NOTHING: f32 = 1e-6;
/// Faces that meet at less than about 60 degrees belong to the same round surface.
const ROUND: f32 = 0.5;
/// With how many others at a corner a triangle is compared.
const BESIDE: usize = 15;

/// What is left of a mesh.
pub(super) struct Form {
    /// For each corner the one of the mesh that it looks like, and the one where it stands.
    pub(super) corners: Vec<[u32; 2]>,
    /// Those of the corners that stand where none of the mesh does, and where that is.
    pub(super) moved: Vec<(u32, Vec3)>,
    pub(super) triangles: Vec<[u32; 3]>,
}

/// Things that belong together, each group by the number of one of them.
struct Groups(Vec<u32>);

impl Groups {
    fn new(count: usize) -> Self {
        Self((0..count as u32).collect())
    }

    fn of(&mut self, thing: u32) -> usize {
        let mut thing = thing as usize;
        while self.0[thing] as usize != thing {
            let next = self.0[thing] as usize;
            self.0[thing] = self.0[next];
            thing = next;
        }
        thing
    }

    fn join(&mut self, a: u32, b: u32) {
        let [a, b] = [a, b].map(|thing| self.of(thing));
        self.0[a] = b as u32;
    }
}

#[derive(Clone, Copy)]
struct Face {
    /// The places of its corners, and the corners of the mesh that tell how it looks there.
    places: [u32; 3],
    told: [u32; 3],
    normal: Vec3,
    area: f32,
}

impl Face {
    fn new(places: [u32; 3], told: [u32; 3], at: &impl Fn(u32) -> Vec3) -> Option<Self> {
        let [a, b, c] = places.map(at);
        let twice = (b - a).cross(c - a);
        let area = twice.length() * 0.5;
        (area > NOTHING).then(|| Self {
            places,
            told,
            normal: twice / (2.0 * area),
            area,
        })
    }

    /// The axes of a thing that this is the largest face of: along its middle edge, across that
    /// and out of the face. The longest edge is only where a face with four corners was cut.
    fn axes(&self, at: &impl Fn(u32) -> Vec3) -> Mat3 {
        let [a, b, c] = self.places.map(at);
        let mut edges = [b - a, c - b, a - c];
        edges.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        let along = edges[1].normalize_or_zero();
        Mat3::from_cols(along, self.normal.cross(along), self.normal)
    }

    /// How high it stands on its longest edge.
    fn height(&self, at: &impl Fn(u32) -> Vec3) -> f32 {
        let [a, b, c] = self.places.map(at);
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        2.0 * self.area / longest
    }
}

/// The lowest and highest corner of something.
#[derive(Clone, Copy)]
struct Bounds([Vec3; 2]);

impl Bounds {
    const NONE: Self = Self([Vec3::INFINITY, Vec3::NEG_INFINITY]);

    fn take_in(&mut self, at: Vec3) {
        self.0 = [self.0[0].min(at), self.0[1].max(at)];
    }

    fn size(self) -> Vec3 {
        self.0[1] - self.0[0]
    }

    fn middle(self) -> Vec3 {
        (self.0[0] + self.0[1]) * 0.5
    }

    fn is_broad(self) -> bool {
        let size = self.size().to_array();
        size.into_iter().filter(|side| *side > BROAD_M).count() > 1
    }

    /// The box that a corner of the thing is in. They are equally large, or a post would lose
    /// more on one side than on the other. What is `flat` has one box from its face inward.
    fn slot(self, at: Vec3, flat: bool) -> [i32; 3] {
        let (size, from) = (self.size(), at - self.0[0]);
        [0, 1, 2].map(|axis| {
            let least = if flat && axis == 2 { 1.0 } else { 2.0 };
            let boxes = (size[axis] / GRAIN_M - 1e-3).ceil().max(least);
            let part = from[axis] / size[axis].max(0.001);
            (part * boxes).floor().min(boxes - 1.0) as i32
        })
    }

    /// How far out in the thing a corner is, from its middle.
    fn out(self, at: Vec3) -> f32 {
        let from = at - self.middle();
        (from / self.size().max(Vec3::splat(0.001)))
            .abs()
            .element_sum()
    }
}

pub(super) fn simple(points: &[Vec3], normals: &[Vec3], triangles: &[[u32; 3]]) -> Form {
    // Every face has corners of its own. In the same place, to a millimetre, they are one.
    let mut known = HashMap::new();
    let mut stands = Vec::<u32>::new();
    let place: Vec<u32> = (0..)
        .zip(points)
        .map(|(corner, point)| {
            let key = (point * 1000.0).round().as_ivec3();
            *known.entry(key).or_insert_with(|| {
                stands.push(corner);
                stands.len() as u32 - 1
            })
        })
        .collect();
    let at = |place: u32| points[stands[place as usize] as usize];
    let faces: Vec<Face> = triangles
        .iter()
        .filter_map(|&told| Face::new(told.map(|corner| place[corner as usize]), told, &at))
        .collect();

    let places = gather(&faces, stands.len(), &at);
    let at = |place: u32| places[place as usize].at;
    let mut seen = HashSet::new();
    let joined: Vec<Face> = faces
        .iter()
        .filter_map(|face| {
            let places = face.places.map(|place| places[place as usize].goes);
            let face = Face::new(places, face.told, &at)?;
            let first = (0..3).min_by_key(|&k| places[k])?;
            let turned = [0, 1, 2].map(|k| places[(first + k) % 3]);
            seen.insert(turned).then_some(face)
        })
        .collect();

    let mut made = HashMap::new();
    let (mut corners, mut moved) = (Vec::new(), Vec::new());
    let triangles = visible(&joined, &places, &at)
        .into_iter()
        .map(|face| {
            [0, 1, 2].map(|k| {
                let (place, told) = (face.places[k], face.told[k]);
                // A corner for each side that it is seen from.
                let side = (normals[told as usize] * 2.0).round().as_ivec3();
                *made.entry((place, side)).or_insert_with(|| {
                    let corner = corners.len() as u32;
                    let stands = stands[place as usize];
                    if at(place) != points[stands as usize] {
                        moved.push((corner, at(place)));
                    }
                    corners.push([told, stands]);
                    corner
                })
            })
        })
        .collect();
    Form {
        corners,
        moved,
        triangles,
    }
}

/// What becomes of a place where corners stand.
struct Place {
    /// The place that they go to.
    goes: u32,
    /// Where it is itself, once all have gone.
    at: Vec3,
    /// It is in a thing that is not touched.
    broad: bool,
}

fn gather(faces: &[Face], count: usize, at: &impl Fn(u32) -> Vec3) -> Vec<Place> {
    let mut things = Groups::new(count);
    for face in faces {
        let [a, b, c] = face.places;
        things.join(a, b);
        things.join(b, c);
    }
    let thing: Vec<usize> = (0..count as u32).map(|place| things.of(place)).collect();
    let mut largest = vec![None::<&Face>; count];
    let mut carries = vec![0.0_f32; count];
    for face in faces {
        let own = &mut largest[thing[face.places[0] as usize]];
        if own.is_none_or(|own| own.area < face.area) {
            *own = Some(face);
        }
        for place in face.places {
            carries[place as usize] += face.area;
        }
    }
    let axes: Vec<Mat3> = largest
        .iter()
        .map(|face| face.map_or(Mat3::IDENTITY, |face| face.axes(at).transpose()))
        .collect();
    let own = |place: usize| axes[thing[place]] * at(place as u32);
    let mut bounds = vec![Bounds::NONE; count];
    for place in 0..count {
        bounds[thing[place]].take_in(own(place));
    }
    let broad: Vec<bool> = bounds.iter().map(|bounds| bounds.is_broad()).collect();
    let flat = flat(faces, &thing, &axes, &bounds);
    let slot = |place: usize| {
        let thing = thing[place];
        let slot = if broad[thing] {
            // One of its own.
            [-1, -1, place as i32]
        } else {
            bounds[thing].slot(own(place), flat[thing])
        };
        (thing, slot)
    };
    let slots: Vec<_> = (0..count).map(slot).collect();

    // Of those that carry the large faces of a box, the outermost stays where it is.
    let mut most = HashMap::new();
    for (slot, carried) in slots.iter().zip(&carries) {
        let most = most.entry(slot).or_insert(0.0_f32);
        *most = most.max(*carried);
    }
    // Of those of a flat thing the outermost on its face, and it comes forward as far as any.
    let mut front = HashMap::new();
    for (place, slot) in slots.iter().enumerate() {
        if flat[slot.0] {
            let front = front.entry(slot).or_insert(f32::NEG_INFINITY);
            *front = front.max(own(place).z);
        }
    }
    let mut stays = HashMap::new();
    for (place, slot) in slots.iter().enumerate() {
        let front = front.get(slot);
        if front.is_some() || carries[place] >= most[slot] * 0.5 {
            let own = own(place);
            let out = bounds[slot.0].out(front.map_or(own, |front| own.with_z(*front)));
            let best = stays.entry(slot).or_insert((out, place as u32));
            if best.0 < out {
                *best = (out, place as u32);
            }
        }
    }
    slots
        .iter()
        .enumerate()
        .map(|(place, slot)| Place {
            goes: stays[slot].1,
            at: front.get(slot).map_or(at(place as u32), |front| {
                axes[slot.0].transpose() * own(place).with_z(*front)
            }),
            broad: broad[slot.0],
        })
        .collect()
}

/// Which things are the face of something in a wall: they stand out by less than [`FLAT_M`], and
/// next to nothing of them is turned to what is behind.
fn flat(faces: &[Face], thing: &[usize], axes: &[Mat3], bounds: &[Bounds]) -> Vec<bool> {
    let mut turned = vec![[0.0_f32; 2]; bounds.len()];
    for face in faces {
        let thing = thing[face.places[0] as usize];
        let away = (axes[thing] * face.normal).z < -0.1;
        turned[thing][usize::from(away)] += face.area;
    }
    turned
        .iter()
        .zip(bounds)
        .map(|([out, back], bounds)| {
            !bounds.is_broad() && bounds.size().z < FLAT_M && *back < 0.02 * out
        })
        .collect()
}

/// The faces that belong to something wide enough to be seen: to a surface, for the triangles of
/// a round jar are narrow but not the jar, or to a row of others.
fn visible<'a>(faces: &'a [Face], places: &[Place], at: &impl Fn(u32) -> Vec3) -> Vec<&'a Face> {
    let mut surfaces = Groups::new(faces.len());
    let mut round: Vec<(u32, u32)> = (0..)
        .zip(faces)
        .flat_map(|(face, Face { places, .. })| places.map(|place| (place, face)))
        .collect();
    round.sort_unstable();
    for (k, &(place, face)) in round.iter().enumerate() {
        let others = round[k + 1..].iter().take(BESIDE);
        for &(_, other) in others.take_while(|(other, _)| *other == place) {
            let [a, b] = [face, other].map(|face| faces[face as usize].normal);
            if a.dot(b) > ROUND {
                surfaces.join(face, other);
            }
        }
    }
    let surface: Vec<usize> = (0..faces.len() as u32)
        .map(|face| surfaces.of(face))
        .collect();
    let mut sizes = vec![(Bounds::NONE, 0.0, 0.0_f32); faces.len()];
    for (face, &surface) in faces.iter().zip(&surface) {
        let (bounds, area, height) = &mut sizes[surface];
        for place in face.places {
            bounds.take_in(at(place));
        }
        *area += face.area;
        *height = height.max(face.height(at));
    }

    // Boards side by side have their middles in the same square and are turned the same way.
    let mut rows = HashMap::new();
    let mut looks = HashMap::new();
    for (k, (bounds, area, height)) in sizes.into_iter().enumerate() {
        if surface[k] != k {
            continue;
        }
        let long = bounds.size().length();
        let wide = height.max(area / long) >= LEAST_M;
        let normal = faces[k].normal;
        let axis = normal.abs().max_position();
        let square = (bounds.middle() / PATCH_M).floor().as_ivec3();
        let row = (square, axis, normal[axis] > 0.0);
        if !wide {
            *rows.entry(row).or_insert(0.0) += area / long.max(PATCH_M);
        }
        looks.insert(k, (wide, row));
    }
    let seen = |surface: usize| {
        let (wide, row) = looks[&surface];
        wide || rows[&row] >= COVERED * PATCH_M
    };
    faces
        .iter()
        .zip(surface)
        .filter(|(face, surface)| places[face.places[0] as usize].broad || seen(*surface))
        .map(|(face, _)| face)
        .collect()
}

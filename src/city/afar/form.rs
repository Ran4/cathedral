//! The shape that a mesh has from far away: the same thing in fewer corners.
//!
//! A mesh here is many things side by side, boards, stones and candles. Each of them is made
//! simpler by itself, along its own axes, so that a board that leans is still a board. Corners
//! that stand close together become the one of them that carries most, and it stays where it is:
//! the large faces of a wall lie as they lay. Then whatever is too narrow to be seen is left out.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

/// Corners become one within a box of this size. A thing that is thinner still keeps two sides.
const GRAIN_M: f32 = 0.25;
/// A face narrower than this is left out. From 120 m away it is three quarters of a pixel on a
/// screen of 1080 lines.
const LEAST_M: f32 = 0.12;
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

    /// The box that a corner of the thing is in.
    fn slot(self, at: Vec3) -> [i32; 3] {
        let (size, from) = (self.size(), at - self.0[0]);
        [0, 1, 2].map(|axis| {
            if size[axis] > GRAIN_M {
                (from[axis] / GRAIN_M).floor() as i32
            } else {
                i32::from(size[axis] > 0.001 && from[axis] > size[axis] * 0.5)
            }
        })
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

    let stays = gather(&faces, stands.len(), &at);
    let mut seen = HashSet::new();
    let moved: Vec<Face> = faces
        .iter()
        .filter_map(|face| {
            let places = face.places.map(|place| stays[place as usize]);
            let face = Face::new(places, face.told, &at)?;
            let first = (0..3).min_by_key(|&k| places[k])?;
            let turned = [0, 1, 2].map(|k| places[(first + k) % 3]);
            seen.insert(turned).then_some(face)
        })
        .collect();

    let mut made = HashMap::new();
    let mut corners = Vec::new();
    let triangles = wide(&moved, &at)
        .map(|face| {
            [0, 1, 2].map(|k| {
                let (place, told) = (face.places[k], face.told[k]);
                // A corner for each side that it is seen from.
                let side = (normals[told as usize] * 2.0).round().as_ivec3();
                *made.entry((place, side)).or_insert_with(|| {
                    corners.push([told, stands[place as usize]]);
                    corners.len() as u32 - 1
                })
            })
        })
        .collect();
    Form { corners, triangles }
}

/// For each place the one that its corners go to.
fn gather(faces: &[Face], count: usize, at: &impl Fn(u32) -> Vec3) -> Vec<u32> {
    let mut things = Groups::new(count);
    for face in faces {
        let [a, b, c] = face.places;
        things.join(a, b);
        things.join(b, c);
    }
    let thing: Vec<usize> = (0..count as u32).map(|place| things.of(place)).collect();
    let mut largest = vec![None::<&Face>; count];
    let mut carries = vec![0.0; count];
    for face in faces {
        let own = &mut largest[thing[face.places[0] as usize]];
        if own.is_none_or(|own| own.area < face.area) {
            *own = Some(face);
        }
        for place in face.places {
            carries[place as usize] += face.area;
        }
    }
    let axes: Vec<Option<Mat3>> = largest
        .iter()
        .map(|face| face.map(|face| face.axes(at).transpose()))
        .collect();
    // A place without a face has no axes, and nobody asks for it.
    let own = |place: u32| Some(axes[thing[place as usize]]? * at(place));
    let mut bounds = vec![Bounds::NONE; count];
    for place in 0..count as u32 {
        if let Some(own) = own(place) {
            bounds[thing[place as usize]].take_in(own);
        }
    }
    let slots: Vec<_> = (0..count as u32)
        .map(|place| {
            let thing = thing[place as usize];
            Some((thing, bounds[thing].slot(own(place)?)))
        })
        .collect();
    let mut stays = HashMap::new();
    for (place, slot) in (0..).zip(&slots) {
        let best = stays.entry(slot).or_insert(place);
        if carries[*best as usize] < carries[place as usize] {
            *best = place;
        }
    }
    slots.iter().map(|slot| stays[slot]).collect()
}

/// The faces that belong to a surface wide enough to be seen. The triangles of a round jar are
/// narrow, but not the jar, and a strip of a wall is no gap in it.
fn wide<'a>(faces: &'a [Face], at: &impl Fn(u32) -> Vec3) -> impl Iterator<Item = &'a Face> {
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
    faces
        .iter()
        .zip(surface)
        .filter_map(move |(face, surface)| {
            let (bounds, area, height) = sizes[surface];
            (height.max(area / bounds.size().length()) >= LEAST_M).then_some(face)
        })
}

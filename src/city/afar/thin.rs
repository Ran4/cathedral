//! Even ground in fewer and larger pieces.
//!
//! The ground is cut into squares of two metres, also where it is flat for fifty. Here a corner
//! goes to one of its neighbours wherever the faces that are left then lie as the old ones did, to
//! a centimetre or two. A corner on the edge of the mesh stays: the next piece of the city goes on
//! from there with corners of its own, and there must be no gap between them.

use super::form::Form;
use bevy::{
    mesh::VertexAttributeValues::{Float32x2, Float32x3, Float32x4},
    platform::collections::HashMap,
    prelude::*,
};

/// All that a corner tells: its place, its normal, two places in pictures and a colour.
pub(super) type Told = [f32; 14];

/// How far the ground may move, in metres. The soil, the yards and the streets lie over each other,
/// four centimetres apart where it is least, and none may come up through the next.
const HEIGHT_M: f32 = 0.015;
/// How far a normal, a place in a picture or a part of a colour may be from what it was. Where the
/// ground is level enough for a puddle the shader draws one.
const LOOK: f32 = 0.03;
/// No corner may get more faces than this round it. On level ground all would go to the same.
const MOST: usize = 20;
/// So many times it looks at every corner, at most.
const ROUNDS: usize = 12;

/// What the corners of a mesh tell. None if they tell anything else.
pub(super) fn told(mesh: &Mesh) -> Option<Vec<Told>> {
    let mut told = vec![[0.0; 14]; mesh.count_vertices()];
    let places = [
        (Mesh::ATTRIBUTE_POSITION, 0),
        (Mesh::ATTRIBUTE_NORMAL, 3),
        (Mesh::ATTRIBUTE_UV_0, 6),
        (Mesh::ATTRIBUTE_UV_1, 8),
        (Mesh::ATTRIBUTE_COLOR, 10),
    ];
    for (attribute, values) in mesh.try_attributes().ok()? {
        let mut known = places.iter().filter(|(known, _)| known.id == attribute.id);
        let (_, first) = *known.next()?;
        match values {
            Float32x2(all) => write(&mut told, first, all),
            Float32x3(all) => write(&mut told, first, all),
            Float32x4(all) => write(&mut told, first, all),
            _ => return None,
        }
    }
    Some(told)
}

fn write<const N: usize>(told: &mut [Told], first: usize, all: &[[f32; N]]) {
    for (told, own) in told.iter_mut().zip(all) {
        told[first..first + N].copy_from_slice(own);
    }
}

pub(super) fn form(told: &[Told], triangles: &[[u32; 3]]) -> Form {
    // Corners that tell the same are one.
    let mut known = HashMap::new();
    let mut first = Vec::<u32>::new();
    let number: Vec<u32> = (0..)
        .zip(told)
        .map(|(corner, told)| {
            *known.entry(told.map(f32::to_bits)).or_insert_with(|| {
                first.push(corner);
                first.len() as u32 - 1
            })
        })
        .collect();
    let all: Vec<Told> = first.iter().map(|k| told[*k as usize]).collect();
    let faces: Vec<[u32; 3]> = triangles
        .iter()
        .map(|face| face.map(|corner| number[corner as usize]))
        .collect();

    let mut used = HashMap::new();
    let mut corners = Vec::new();
    let triangles = thinned(&all, &faces)
        .into_iter()
        .map(|face| {
            face.map(|corner| {
                *used.entry(corner).or_insert_with(|| {
                    corners.push([first[corner as usize]; 2]);
                    corners.len() as u32 - 1
                })
            })
        })
        .collect();
    Form {
        corners,
        moved: Vec::new(),
        triangles,
    }
}

struct Ground<'a> {
    told: &'a [Told],
    faces: Vec<Option<[u32; 3]>>,
    /// The faces round each corner. Some of them are gone.
    round: Vec<Vec<u32>>,
    /// How much of what is allowed has been used up near a corner.
    spent: Vec<f32>,
}

fn place(told: &Told) -> Vec3 {
    Vec3::new(told[0], told[1], told[2])
}

fn normal(told: &Told) -> Vec3 {
    Vec3::new(told[3], told[4], told[5])
}

/// The triangles that are left, between corners that were there.
fn thinned(told: &[Told], faces: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let mut sides = HashMap::<[u32; 2], u32>::new();
    let mut round = vec![Vec::new(); told.len()];
    for (k, &[a, b, c]) in (0..).zip(faces) {
        for [a, b] in [[a, b], [b, c], [c, a]] {
            *sides.entry([a.min(b), a.max(b)]).or_default() += 1;
            round[a as usize].push(k);
        }
    }
    let mut stays = vec![false; told.len()];
    for ([a, b], count) in sides {
        if count != 2 {
            stays[a as usize] = true;
            stays[b as usize] = true;
        }
    }
    let mut ground = Ground {
        told,
        faces: faces.iter().copied().map(Some).collect(),
        round,
        spent: vec![0.0; told.len()],
    };
    for _ in 0..ROUNDS {
        let mut moved = 0;
        for corner in 0..told.len() as u32 {
            if !stays[corner as usize] && ground.take_away(corner) {
                stays[corner as usize] = true;
                moved += 1;
            }
        }
        if moved * 100 < told.len() {
            break;
        }
    }
    ground.faces.into_iter().flatten().collect()
}

impl Ground<'_> {
    /// Lets a corner go to the best of its neighbours, if there is one that will do.
    fn take_away(&mut self, corner: u32) -> bool {
        let mut own = std::mem::take(&mut self.round[corner as usize]);
        own.retain(|k| self.faces[*k as usize].is_some_and(|face| face.contains(&corner)));
        let old: Vec<[u32; 3]> = own.iter().filter_map(|k| self.faces[*k as usize]).collect();
        let neighbours: Vec<u32> = old
            .iter()
            .filter_map(|face| {
                face.iter()
                    .position(|k| *k == corner)
                    .map(|k| face[(k + 1) % 3])
            })
            .collect();
        let best = neighbours
            .iter()
            .filter_map(|&to| Some((self.cost(corner, to, &old, &neighbours)?, to)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((cost, to)) = best else {
            self.round[corner as usize] = own;
            return false;
        };
        for k in own {
            let face = self.faces[k as usize].take().unwrap_or_default();
            if !face.contains(&to) {
                self.faces[k as usize] = Some(moved(face, corner, to));
                self.round[to as usize].push(k);
            }
        }
        // Nobody has to go past those that are gone again.
        let mut round = std::mem::take(&mut self.round[to as usize]);
        round.retain(|k| self.faces[*k as usize].is_some_and(|face| face.contains(&to)));
        self.round[to as usize] = round;
        for near in neighbours {
            let spent = &mut self.spent[near as usize];
            *spent = spent.max(cost);
        }
        true
    }

    /// How much of what is allowed is used up if a corner goes to this neighbour. None if that is
    /// too much, or if a face would be turned over.
    fn cost(&self, corner: u32, to: u32, old: &[[u32; 3]], neighbours: &[u32]) -> Option<f32> {
        // Two faces go, one on either side. A third would mean that the ground meets itself.
        if old.iter().filter(|face| face.contains(&to)).count() != 2 {
            return None;
        }
        let there: Vec<[u32; 3]> = self.round[to as usize]
            .iter()
            .filter_map(|k| self.faces[*k as usize])
            .filter(|face| face.contains(&to))
            .collect();
        if there.len() + old.len() > MOST + 4 {
            return None;
        }
        let meets = |other: u32| other != to && there.iter().any(|face| face.contains(&other));
        if neighbours.iter().filter(|other| meets(**other)).count() != 2 {
            return None;
        }
        let at = |k: u32| place(&self.told[k as usize]);
        let across = |[a, b, c]: [u32; 3]| (at(b) - at(a)).cross(at(c) - at(a));
        let mut new = Vec::with_capacity(old.len());
        for &face in old.iter().filter(|face| !face.contains(&to)) {
            let face_now = moved(face, corner, to);
            let [before, now] = [face, face_now].map(across);
            // It may not be turned over little by little either.
            let turned = before.y * now.y < 0.0
                || face_now
                    .iter()
                    .any(|k| normal(&self.told[*k as usize]).dot(now) <= 0.0);
            if now.length_squared() < 1e-6 || before.dot(now) <= 0.0 || turned {
                return None;
            }
            new.push(face_now);
        }
        // The new faces against the old ones at the corner that goes, and halfway from there to
        // each of its neighbours, where the edges of the two cross.
        let own = &self.told[corner as usize];
        let mut worst = self.off(own, &new)?;
        for &near in neighbours.iter().filter(|near| **near != to) {
            let other = &self.told[near as usize];
            let halfway = std::array::from_fn(|k| (own[k] + other[k]) * 0.5);
            worst = worst.max(self.off(&halfway, &new)?);
        }
        let cost = worst + self.spent[corner as usize];
        (cost <= 1.0).then_some(cost)
    }

    /// How far these faces are from something that the old ones had, as a part of what is allowed.
    fn off(&self, was: &Told, faces: &[[u32; 3]]) -> Option<f32> {
        let from = place(was);
        faces
            .iter()
            .filter_map(|face| {
                let told = face.map(|k| &self.told[k as usize]);
                let [a, b, c] = told.map(place);
                let across = (b - a).cross(c - a);
                let whole = across.length_squared();
                let part = |p: Vec3, q: Vec3| (p - from).cross(q - from).dot(across) / whole;
                let parts = [part(b, c), part(c, a), part(a, b)];
                if parts.iter().any(|part| *part < -1e-3) {
                    return None;
                }
                let now: Told = std::array::from_fn(|k| {
                    (0..3).map(|corner| parts[corner] * told[corner][k]).sum()
                });
                let look = (3..now.len()).map(|k| (now[k] - was[k]).abs() / LOOK);
                let height = place(&now).distance(from) / HEIGHT_M;
                Some(look.fold(height, f32::max))
            })
            .min_by(f32::total_cmp)
    }
}

fn moved(face: [u32; 3], from: u32, to: u32) -> [u32; 3] {
    face.map(|corner| if corner == from { to } else { corner })
}

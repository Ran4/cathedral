//! What one sees of the wall of the city and of the towers on it: the stone of the gates, mended for four
//! hundred years, and on each side of the city one thing that no other side has. `scripts/wall` builds the forms
//! and shades them.
//!
//! What stops a body, the walk and the roofs of the towers are as before, in `build_fortifications` for the city
//! on level ground and in `wall_ground` for the one that climbs. The forms count their heights from the line that
//! the wall follows, so one file does for both.

#[cfg(test)]
pub(super) mod tests;

use super::{
    CityMaterials, MeshData,
    afar::{dyed, near_and_far},
    drapers::pack::{Batch, Hall, Rest},
    gates::postern::{self, TOWER as POSTERN},
    plan::CityPlan,
    tally,
    terrain_trial::View,
    wall_ground::{Form, Masonry, Part, stand},
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::{collections::BTreeMap, sync::OnceLock};

static FILE: &[u8] = include_bytes!("../../assets/places/wall.bin");
const MAGIC: &[u8] = b"WALLS001";
const PATH: &str = "assets/places/wall.bin";

/// From here on a piece is only its plain form. The holes of the scaffolds are gone before that.
const NEAR_M: f32 = 120.0;
const SMALL_M: f32 = 75.0;
/// Half as long as a piece of the wall. How far off it is, is measured from its middle.
const REACH_M: f32 = 36.0;

/// For measuring, or to lay two pictures side by side: the wall and its towers are the plain boxes that they were.
pub(super) fn old() -> bool {
    static OLD: OnceLock<bool> = OnceLock::new();
    *OLD.get_or_init(|| std::env::var_os("CATHEDRAL_OLD_WALL").is_some())
}

/// What a part of the file is: a few bays of one side of the wall, by the number of that side in the plan, a tower
/// by its number, the tower at the Reed Postern, or the leaf in it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Of {
    Side(u32),
    Tower(u32),
    Postern,
    Leaf,
}

/// Whether the walls of this house are drawn here. The tower at the Reed Postern is a house of the plan: the city hangs its
/// windows and its door in the holes of this stone, and lays its roof.
pub(super) fn carves(house: &str) -> bool {
    !old() && house == POSTERN
}

fn parts(meshes: bool) -> Vec<(Of, Hall)> {
    let mut rest = Rest::of(FILE, MAGIC, PATH);
    let parts = (0..rest.word())
        .map(|_| {
            let part = rest.hall(meshes);
            let mut words = part.house.split(' ');
            let kind = words.next();
            let number = words.next().and_then(|number| number.parse().ok());
            let of = match (kind, number) {
                (Some("wall"), Some(side)) => Of::Side(side),
                (Some("tower"), Some(number)) => Of::Tower(number),
                (Some("postern"), Some(1)) => Of::Postern,
                (Some("postern"), Some(2)) => Of::Leaf,
                _ => panic!("no part of the wall is called {}", part.house),
            };
            (of, part)
        })
        .collect();
    rest.end(PATH);
    parts
}

/// The line that the wall follows: how high it lies over the plan at the ends of every bay, and at every tower. It is
/// level in the one city, and straight from one end of a bay to the other.
#[derive(Default)]
pub(super) struct Line {
    /// By the side in the plan: both ends of each bay.
    bays: BTreeMap<u32, Vec<[(Vec2, f32); 2]>>,
    towers: BTreeMap<u32, f32>,
    /// The floor of the tower at the postern.
    postern: f32,
}

impl Line {
    pub(super) fn of(masonry: &[Masonry]) -> Self {
        let mut line = Self::default();
        for body in masonry {
            let end = |a: usize, b: usize| {
                let [x, z] = [0, 1].map(|k| (body.outline[a][k] + body.outline[b][k]) * 0.5);
                (Vec2::new(x as f32, z as f32), body.datum[a] as f32)
            };
            match (body.part, body.form) {
                (Part::Curtain { edge, .. }, Form::Curtain { .. }) => {
                    let bays = line.bays.entry(edge).or_default();
                    bays.push([end(0, 3), end(1, 2)]);
                }
                (Part::Tower(number), _) => {
                    line.towers.insert(number, body.datum[0] as f32);
                }
                _ => {}
            }
        }
        line
    }

    /// Over a place at this side of the wall. Past its ends it goes on level.
    pub(super) fn along(&self, side: u32, at: Vec2) -> f32 {
        let Some(bays) = self.bays.get(&side) else {
            return 0.0;
        };
        // How far a place is before or behind a bay, and how high the bay is there.
        let near = bays.iter().map(|[(a, low), (b, high)]| {
            let way = *b - *a;
            let share = (at - *a).dot(way) / way.length_squared();
            let past = (share - share.clamp(0.0, 1.0)).abs() * way.length();
            (past, low + (high - low) * share.clamp(0.0, 1.0))
        });
        let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
        nearest.map_or(0.0, |(_, height)| height)
    }

    pub(super) fn tower(&self, number: u32) -> f32 {
        self.towers.get(&number).copied().unwrap_or(0.0)
    }

    fn at(&self, of: Of, place: Vec2) -> f32 {
        match of {
            Of::Side(side) => self.along(side, place),
            Of::Tower(number) => self.tower(number),
            Of::Postern => self.postern,
            // From the hinge, that is there already.
            Of::Leaf => 0.0,
        }
    }
}

/// The bays of the wall and its towers in the city that there is.
pub(super) fn masonry(plan: &CityPlan, trial: Option<&View>) -> Vec<Masonry> {
    let ground = |at: Vec2| trial.map_or(0.0, |view| view.ground(at));
    let lift = |id: &str| trial.map_or(0.0, |view| view.town_lift(id));
    let ring = stand::ring(plan, &ground, &lift);
    ring.unwrap_or_else(|fault| panic!("{fault}")).masonry
}

pub(super) fn line(plan: &CityPlan, trial: Option<&View>) -> Line {
    let Some(view) = trial else {
        return Line::default();
    };
    Line {
        postern: view.town_lift(POSTERN),
        ..Line::of(&masonry(plan, trial))
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &tally::Stuff,
    plan: &CityPlan,
    trial: Option<&View>,
) {
    if old() {
        info!("[wall] CATHEDRAL_OLD_WALL: the wall of the city is drawn as the boxes it was");
        return;
    }
    let line = line(plan, trial);
    let hinge = postern::spawn(commands, line.postern);
    for (of, part) in parts(true) {
        let reach = match of {
            Of::Side(_) => REACH_M,
            Of::Tower(_) | Of::Postern | Of::Leaf => 0.0,
        };
        let [near, afar] = near_and_far(NEAR_M + reach, f32::INFINITY);
        let [small, _] = near_and_far(SMALL_M + reach, SMALL_M + reach);
        for batch in in_one_stone(part.batches) {
            let Batch {
                name,
                mut mesh,
                tangents,
                ..
            } = batch;
            let kind = name.trim_start_matches('~');
            let far = kind != name;
            let range = match kind {
                _ if far => afar.clone(),
                "iron" => small.clone(),
                _ => near.clone(),
            };
            // When all is drawn as near by, the plain form is not.
            let Some(range) = range else {
                continue;
            };
            for at in &mut mesh.positions {
                at[1] += line.at(of, part.place + Vec2::new(at[0], at[2]));
            }
            // What is finer than a wall throws no shadow.
            let (material, title, shadow) = match kind {
                "wall" => (&city.limestone, "stone", true),
                "stone" => (&city.rubble, "rubble", true),
                // The lime of the old Stone House, and the leaves and the pears on the leases.
                "plaster" => (&city.plaster, "lime and leaves", false),
                "oak" => (&stuff.oak, "oak", true),
                "cut" => (&stuff.cut, "cut stones", false),
                // The rain makes them dark, and the cut stones it leaves as they are.
                "paving" => (&stuff.flags, "flags", false),
                "iron" => (&city.iron, "ironwork", false),
                "dark" => (&stuff.dark, "dark", false),
                other => panic!("no material for {other}"),
            };
            let mesh = mesh
                .into_mesh()
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            let mut stone = commands.spawn((
                Name::new(named(of, part.house, kind, title, far)),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(part.place.x, 0.0, part.place.y),
                range,
            ));
            if !shadow {
                stone.insert(NotShadowCaster);
            }
            if of == Of::Leaf {
                stone.insert(ChildOf(hinge));
            }
        }
    }
}

/// From far away the stone of the wall does for the cut stones, for the rubble that it is mended with and for its
/// slits: some seventy pieces had four meshes there, of a few dozen faces each.
pub(super) fn in_one_stone(batches: Vec<Batch>) -> Vec<Batch> {
    let mut all = Vec::<Batch>::new();
    for mut batch in batches {
        let dye = batch
            .name
            .strip_prefix('~')
            .and_then(|kind| dyed(kind, "wall"));
        if let Some(dye) = dye {
            for colour in &mut batch.mesh.colors {
                for (light, times) in colour.iter_mut().zip(dye) {
                    *light *= times;
                }
            }
            batch.name = "~wall";
        }
        let Some(k) = all.iter().position(|other| other.name == batch.name) else {
            all.push(batch);
            continue;
        };
        let before = &mut all[k];
        let first = before.mesh.positions.len() as u32;
        let MeshData {
            positions,
            normals,
            uvs,
            colors,
            indices,
            ..
        } = batch.mesh;
        before.mesh.positions.extend(positions);
        before.mesh.normals.extend(normals);
        before.mesh.uvs.extend(uvs);
        before.mesh.colors.extend(colors);
        let indices = indices.into_iter().map(|k| k + first);
        before.mesh.indices.extend(indices);
        before.tangents.extend(batch.tangents);
        before.rise.extend(batch.rise);
    }
    all
}

/// The stone of a tower that one sees close by is the tower, as its box was.
fn named(of: Of, part: &str, kind: &str, title: &str, far: bool) -> String {
    let part = match of {
        Of::Postern => "Reed Postern tower",
        Of::Leaf => "Reed Postern leaf",
        _ => part,
    };
    match of {
        Of::Tower(number) if !far && kind == "wall" => format!("Wall tower {number:02}"),
        _ if far => format!("The far {part}, {title}"),
        _ => format!("The {part}, {title}"),
    }
}

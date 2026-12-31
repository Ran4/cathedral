//! Tanners' Slip: thirteen houses along the lane from the crossing to the warehouses, where the
//! plan has an empty field. An open workroom, two walls that stopped a fire, a bark store, houses
//! that lean over the lane, a shed with vats, and what hangs on the two stone houses that the
//! city has there. `scripts/tanners` makes the form, shades it and writes it with its solids and
//! its lights.
//!
//! Each house has two forms, one for near by and a plain one, and the surfaces are those of the
//! Draper's Reach and the Wickmarket. The houses stand where no way goes and
//! nobody has a place, in either city (`tests.rs`), and the walking net is baked round them.
//!
//! In the city that climbs a wall with a parapet holds the street at the bend over the yard. The
//! two houses there stand on it, with the parapet in their ground floors. In the level city
//! people walk where that is, so there they stand a little farther back.

mod pack;
#[cfg(test)]
mod tests;

use super::{
    Building, CollisionWorld, FacadeOpening, MeshData, OpeningKind, afar::near_and_far, drapers,
    hung_lanterns, terrain_trial::View, wickmarket,
};
use bevy::{light::NotShadowCaster, math::vec2, prelude::*};
use drapers::pack::{Batch, Lamp};
use std::{collections::BTreeMap, sync::OnceLock};

/// The houses that are drawn together, by material: along the lane, round its bend, and at the
/// place of the tanners.
const GROUPS: [&[&str]; 3] = [
    &["S1", "S2", "S3", "N1", "N2"],
    &["S4", "S5", "N3", "E1", "W1"],
    &["E2", "E3", "W2"],
];
/// So far from the middle of a group its plain form takes over.
const NEAR_M: f32 = 80.0;
/// The wares and the small ironwork are gone before that.
const WARES_M: f32 = 55.0;
/// The panes of a lantern are nearer to its flame than this, and those of every window farther off.
const PANE_M: f32 = 0.25;

/// All their roofs are over this part of the plan.
const OVER: Rect = Rect {
    min: Vec2::new(-316.0, -243.0),
    max: Vec2::new(-254.0, -179.0),
};

/// The windows of the city's own houses that the bays are built before: the house, which of its
/// walls, and from where to where along that.
const BEHIND: [(&str, usize, [f32; 2]); 2] = [
    ("omb_f0165", 0, [2.05, 11.65]),
    ("omb_f0166", 0, [0.46, 8.66]),
];

/// Takes these windows away before anything is built from them.
pub(super) fn wall_up(building: &Building, openings: &mut [Vec<FacadeOpening>]) {
    for (house, edge, [from, to]) in BEHIND {
        if building.id == house {
            openings[edge].retain(|opening| {
                let half = opening.width * 0.5;
                let beside = opening.along + half < from || opening.along - half > to;
                beside || !matches!(opening.kind, OpeningKind::Window { .. })
            });
        }
    }
}

/// What stops a body here.
pub(super) fn stand(collision_world: &mut CollisionWorld, trial: Option<&View>) {
    let climbs = trial.is_some();
    for house in pack::houses(false) {
        let stands = house.stands(climbs);
        for solid in &house.form.solids {
            let ring = solid.ring.iter();
            let ring: Vec<_> = ring.map(|&[x, z]| [stands.x + x, stands.z + z]).collect();
            let up = if climbs { stands.y + solid.rise } else { 0.0 };
            collision_world.add_convex_prism(&ring, solid.low + up, solid.high + up);
        }
    }
}

/// How high the rain ends on these houses, in the city that climbs or in the level one.
pub(crate) fn roof(x: f32, z: f32, climbs: bool) -> Option<f32> {
    static ROOFS: OnceLock<[Vec<[Vec3; 3]>; 2]> = OnceLock::new();
    if !OVER.contains(vec2(x, z)) {
        return None;
    }
    let roofs = ROOFS.get_or_init(|| [false, true].map(tiles));
    let faces = roofs[usize::from(climbs)].iter();
    faces
        .filter_map(|face| over(face, vec2(x, z)))
        .reduce(f32::max)
}

/// The tiles and the crowns of the walls that burned, as they are drawn from afar.
fn tiles(climbs: bool) -> Vec<[Vec3; 3]> {
    let mut faces = Vec::new();
    for house in pack::houses(true) {
        let stands = house.stands(climbs);
        let own = house.form.batches.iter();
        for batch in own.filter(|batch| ["~tile", "~curb"].contains(&batch.name)) {
            let corners = batch.mesh.indices.chunks_exact(3);
            faces.extend(corners.map(|face| {
                [0, 1, 2].map(|k| {
                    let corner = face[k] as usize;
                    let up = if climbs { batch.rise[corner] } else { 0.0 };
                    stands + Vec3::from(batch.mesh.positions[corner]) + Vec3::Y * up
                })
            }));
        }
    }
    faces
}

/// How high a face is over a place in the plan, if it is there at all.
fn over(&[a, b, c]: &[Vec3; 3], at: Vec2) -> Option<f32> {
    let part = |p: Vec3, q: Vec3| (q.xz() - p.xz()).perp_dot(at - p.xz());
    let parts = vec3(part(b, c), part(c, a), part(a, b));
    let all = parts.element_sum();
    if all.abs() < 1e-6 {
        return None;
    }
    let parts = parts / all;
    (parts.min_element() >= 0.0).then(|| parts.dot(vec3(a.y, b.y, c.y)))
}

/// The glass that the evening lights, that of the windows and that of the lanterns. The lanterns are
/// put out at the Snuffing, and somebody is up behind the windows until the morning. The plain form
/// has no lanterns.
fn apart(glass: &Batch, lamps: &[Lamp]) -> [Batch; 2] {
    let mesh = &glass.mesh;
    let hangs = |at: [f32; 3]| {
        let mut flames = lamps.iter().map(|lamp| lamp.at);
        flames.any(|flame| flame.distance(at.into()) < PANE_M)
    };
    [false, true].map(|lantern| {
        let mut own = MeshData::default();
        let (mut tangents, mut rise) = (Vec::new(), Vec::new());
        let mut number = vec![None; mesh.positions.len()];
        for (k, &at) in mesh.positions.iter().enumerate() {
            if hangs(at) != lantern {
                continue;
            }
            number[k] = Some(own.positions.len() as u32);
            own.positions.push(at);
            own.normals.push(mesh.normals[k]);
            own.uvs.push(mesh.uvs[k]);
            own.colors.push(mesh.colors[k]);
            tangents.push(glass.tangents[k]);
            rise.push(glass.rise[k]);
        }
        for face in mesh.indices.chunks_exact(3) {
            let face = [0, 1, 2].map(|k| number[face[k] as usize]);
            if let [Some(a), Some(b), Some(c)] = face {
                own.indices.extend([a, b, c]);
            }
        }
        Batch {
            name: if lantern { "lantern" } else { glass.name },
            mesh: own,
            tangents,
            rise,
        }
    })
}

/// `evening` is the glass of the lanterns that are put out at the Snuffing.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    cloths: &drapers::Stuff,
    chandlery: &wickmarket::Stuff,
    evening: &Handle<StandardMaterial>,
    trial: Option<&View>,
) {
    // For measuring only: what stops a body is there all the same.
    if std::env::var_os("CATHEDRAL_NO_TANNERS").is_some() {
        info!("[tanners] CATHEDRAL_NO_TANNERS: the houses of Tanners' Slip are not drawn");
        return;
    }
    let houses = pack::houses(true);
    let middles = GROUPS.map(|group| {
        let own = houses.iter().filter(|h| group.contains(&h.form.house));
        own.map(|h| h.stands(trial.is_some())).sum::<Vec3>() / group.len() as f32
    });
    let mut whole: BTreeMap<(usize, &str), (MeshData, Vec<[f32; 4]>)> = BTreeMap::new();
    for house in houses {
        let stands = house.stands(trial.is_some());
        let group = GROUPS.iter().position(|g| g.contains(&house.form.house));
        let group = group.expect("a group for every house");
        let lamps = house.form.lamps;
        let batches = house.form.batches.into_iter().flat_map(|batch| {
            if batch.name == "lit" {
                Vec::from(apart(&batch, &lamps))
            } else {
                vec![batch]
            }
        });
        for batch in batches.filter(|batch| !batch.mesh.is_empty()) {
            let Batch {
                name,
                mesh,
                tangents,
                rise,
            } = batch;
            let (all, along) = whole.entry((group, name)).or_default();
            let first = all.positions.len() as u32;
            let corners = mesh.positions.into_iter().zip(rise);
            all.positions.extend(corners.map(|(at, rise)| {
                let up = trial.map_or(0.0, |_| rise);
                (Vec3::from(at) + Vec3::Y * up + stands - middles[group]).to_array()
            }));
            all.normals.extend(mesh.normals);
            all.uvs.extend(mesh.uvs);
            all.colors.extend(mesh.colors);
            all.indices.extend(mesh.indices.iter().map(|k| first + k));
            along.extend(tangents);
        }
        for Lamp { at, reach, strong } in lamps {
            let mut lantern = commands.spawn(hung_lanterns::lantern(stands + at, reach, strong));
            lantern.insert(Name::new("Tanners' Slip lantern light"));
        }
    }
    let [near, afar] = near_and_far(NEAR_M, f32::INFINITY);
    let [wares, _] = near_and_far(WARES_M, WARES_M);
    for ((group, name), (mesh, tangents)) in whole {
        let kind = name.trim_start_matches('~');
        let range = match kind {
            _ if kind != name => afar.clone(),
            "ware" | "small" => wares.clone(),
            _ => near.clone(),
        };
        // When all is drawn as near by, the plain form is not.
        let Some(range) = range else {
            continue;
        };
        // What is finer than a wall throws no shadow.
        let (material, shadow) = match kind {
            "core" => (&cloths.oak, true),
            "oak" | "ware" => (&cloths.oak, false),
            "wool" => (&cloths.cloth, false),
            "small" => (&cloths.small, false),
            "stone" | "curb" => (&chandlery.stone, false),
            "plaster" => (&chandlery.plaster, true),
            "rubble" => (&chandlery.rubble, true),
            "tile" => (&chandlery.tile, true),
            "pane" => (&chandlery.pane, false),
            "lit" => (&chandlery.lit, false),
            "lantern" => (evening, false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mut thing = commands.spawn((
            Name::new(format!("Tanners' Slip {name}")),
            Mesh3d(meshes.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(middles[group]),
            range,
        ));
        if !shadow {
            thing.insert(NotShadowCaster);
        }
    }
}

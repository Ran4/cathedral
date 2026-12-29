//! What one sees of a great gate: its arches, the store over them, the walls of its towers, and the
//! leaves and the bar as they are made. `scripts/gates` builds the forms, with a table of measures for each
//! gate, and shades them.
//!
//! What moves, and what stops a body, is as before. `gates.rs` hangs the plain leaves and the bar, and
//! here they get another face when all of it stands. The city goes on laying the roofs of the towers and
//! hanging their windows and doors, and lights them.

#[cfg(test)]
mod tests;

use super::{GateKind, GateLeaf, RiverGateBar, trial::RiverSocket};
use crate::city::{
    CityMaterials,
    afar::near_and_far,
    drapers::pack::{Batch, Hall, Rest},
    tally,
    terrain_trial::View,
};
use bevy::{
    camera::visibility::{VisibilityClass, VisibilityRange},
    light::NotShadowCaster,
    prelude::*,
};
use std::sync::OnceLock;

static FILE: &[u8] = include_bytes!("../../../assets/places/gates.bin");
const MAGIC: &[u8] = b"GATES001";
const PATH: &str = "assets/places/gates.bin";

/// From here on a gate is only its plain form, counted from the middle of its passage.
const NEAR_M: f32 = 120.0;
/// The nails, the chains and the ropes are gone before that.
const SMALL_M: f32 = 75.0;

/// Every part of every gate, as "river stone", "river south", "river north" and "river bar". The masonry
/// counts from the middle of the passage. A leaf counts from its hinge as it hangs when it is shut, and
/// the bar from its middle.
fn parts() -> Vec<Hall> {
    let mut rest = Rest::of(FILE, MAGIC, PATH);
    let parts = (0..rest.word()).map(|_| rest.hall(true)).collect();
    rest.end(PATH);
    parts
}

/// For measuring, or to lay two pictures side by side: the gates are the boxes that they were.
fn old() -> bool {
    static OLD: OnceLock<bool> = OnceLock::new();
    *OLD.get_or_init(|| std::env::var_os("CATHEDRAL_OLD_GATES").is_some())
}

/// Whether the walls of this house in the plan are a gate's own.
pub(in crate::city) fn carves(house: &str) -> bool {
    !old() && house.starts_with("gate_river_")
}

/// Whether the store of this name is drawn here, and not as a box.
pub(in crate::city) fn covers(store: &str) -> bool {
    !old() && store.starts_with("River Gate")
}

/// Something that is drawn on a thing that moves.
struct Piece {
    part: &'static str,
    name: String,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    range: VisibilityRange,
    shadow: bool,
}

pub(in crate::city) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &tally::Stuff,
    trial: Option<&View>,
) {
    if old() {
        info!("[gates] CATHEDRAL_OLD_GATES: the River Gate is drawn as the boxes it was");
        return;
    }
    let foot = trial.map_or(0.0, |view| view.river.gate.bottom_y);
    let [near, afar] = near_and_far(NEAR_M, f32::INFINITY);
    let [small, _] = near_and_far(SMALL_M, SMALL_M);
    let mut moving = Vec::new();
    for part in parts() {
        let Hall { house, place, .. } = part;
        for batch in part.batches {
            let Batch {
                name,
                mesh,
                tangents,
                ..
            } = batch;
            let kind = name.trim_start_matches('~');
            let range = match kind {
                _ if kind != name => afar.clone(),
                "iron" | "rope" | "sack" => small.clone(),
                _ => near.clone(),
            };
            // When all is drawn as near by, the plain form is not.
            let Some(range) = range else {
                continue;
            };
            // What is finer than a wall throws no shadow.
            let (material, title, shadow) = match kind {
                "wall" => (&city.limestone, "walls", true),
                "stone" => (&city.rubble, "rubble", true),
                "slate" => (&city.slate, "slates", true),
                "oak" => (&stuff.oak, "oak", true),
                "cut" => (&stuff.cut, "cut stones", false),
                "iron" => (&city.iron, "ironwork", false),
                "dark" => (&stuff.dark, "dark", false),
                "rope" => (&city.linen, "ropes", false),
                "sack" => (&stuff.sacking, "bale", false),
                other => panic!("no material for {other}"),
            };
            let mesh = mesh
                .into_mesh()
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            let piece = Piece {
                part: house,
                name: titled(house, title, kind != name),
                mesh: meshes.add(mesh),
                material: material.clone(),
                range,
                shadow,
            };
            if house == "river stone" {
                let mut stone = commands.spawn((
                    Name::new(piece.name),
                    Mesh3d(piece.mesh),
                    MeshMaterial3d(piece.material),
                    Transform::from_xyz(place.x, foot, place.y),
                    piece.range,
                ));
                if !piece.shadow {
                    stone.insert(NotShadowCaster);
                }
            } else {
                moving.push(piece);
            }
        }
    }
    commands.queue(move |world: &mut World| dress(world, moving));
}

fn titled(part: &str, title: &str, afar: bool) -> String {
    let what = match part {
        "river stone" => "River Gate",
        "river south" => "River Gate south leaf",
        "river north" => "River Gate north leaf",
        "river bar" => "River Gate bar",
        other => panic!("no gate has {other}"),
    };
    let far = if afar { ", far away" } else { "" };
    format!("{what} {title}{far}")
}

/// Hang what is seen of the leaves and the bar on the hinges and the bar that the clock moves, in the place of
/// their planks.
fn dress(world: &mut World, pieces: Vec<Piece>) {
    let mut hinges = world.query::<(Entity, &GateLeaf)>();
    let river = hinges
        .iter(world)
        .filter(|(_, leaf)| leaf.gate == GateKind::River);
    let hinges: Vec<(Entity, &str)> = river
        .map(|(hinge, leaf)| {
            let south = leaf.open_yaw > 0.0;
            (hinge, if south { "river south" } else { "river north" })
        })
        .collect();
    assert_eq!(hinges.len(), 2, "the River Gate has two leaves");
    let mut bars = world.query_filtered::<(Entity, &Transform), With<RiverGateBar>>();
    let (bar, scale) = bars
        .single(world)
        .map(|(bar, at)| (bar, at.scale))
        .expect("the River Gate has a bar");
    // The irons that it rests in are behind the stones that the arches come down on.
    let mut sockets = world.query_filtered::<Entity, With<RiverSocket>>();
    let sockets: Vec<Entity> = sockets.iter(world).collect();
    for socket in sockets {
        world.entity_mut(socket).insert(Visibility::Hidden);
    }
    for &(hinge, _) in &hinges {
        world.entity_mut(hinge).despawn_related::<Children>();
    }
    // With the class left the renderer would go on asking for its mesh.
    world
        .entity_mut(bar)
        .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>, VisibilityClass)>();
    for piece in pieces {
        // The bar is a cube that is drawn out. What hangs on it is not.
        let (parent, pose) = if piece.part == "river bar" {
            (bar, Transform::from_scale(scale.recip()))
        } else {
            let hinge = hinges.iter().find(|(_, part)| *part == piece.part);
            let (hinge, _) = hinge.unwrap_or_else(|| panic!("nothing holds {}", piece.part));
            (*hinge, Transform::default())
        };
        let mut thing = world.spawn((
            Name::new(piece.name),
            Mesh3d(piece.mesh),
            MeshMaterial3d(piece.material),
            pose,
            piece.range,
            ChildOf(parent),
        ));
        if !piece.shadow {
            thing.insert(NotShadowCaster);
        }
    }
}

/// `CATHEDRAL_RIVER_GATE=0.5` holds the leaves of the River Gate half open, for a picture: 1 is open and 0 is shut,
/// with the bar down. The clock, the sounds and what stops a body do not ask.
pub(super) fn held() -> Option<f32> {
    static HELD: OnceLock<Option<f32>> = OnceLock::new();
    *HELD.get_or_init(|| {
        let asked = std::env::var("CATHEDRAL_RIVER_GATE").ok()?;
        let open = asked
            .parse::<f32>()
            .ok()
            .filter(|open| (0.0..=1.0).contains(open));
        match open {
            Some(open) => info!("[gates] CATHEDRAL_RIVER_GATE: the leaves are held at {open}"),
            None => warn!("[gates] CATHEDRAL_RIVER_GATE is from 0 to 1, not {asked}"),
        }
        open
    })
}

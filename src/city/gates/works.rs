//! What one sees of the great gates: their arches, the stores over them, the walls of their towers, and the
//! leaves and the bar as they are made. `scripts/gates` builds the forms, with a table of measures for each
//! gate, and shades them.
//!
//! `gates.rs` hangs the plain leaves and the bar, and `grates.rs` moves what stops a body in the two gates without
//! leaves. Here all of that gets its face when it stands. The city goes on laying the roofs of the towers and
//! hanging their windows and doors, and lights them.

#[cfg(test)]
pub(in crate::city) mod tests;

use super::{
    GateKind, GateLeaf, RiverGateBar,
    grates::{self, Grate},
    trial::RiverSocket,
};
use crate::city::{
    CityMaterials,
    afar::near_and_far,
    drapers::pack::{Batch, Hall, Rest},
    smoke, stable_hash, tally,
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

/// A gate that is drawn here.
struct Site {
    /// As its parts are called, and its towers in the plan: `gate_river_1`.
    key: &'static str,
    title: &'static str,
    /// How far its forms are turned from the plan, in degrees. In them X goes from the country to the city.
    turn: f32,
    /// Whose leaves it has, if the clock shuts it.
    leaves: Option<GateKind>,
}

const SITES: [Site; 4] = [
    Site {
        key: "river",
        title: "River Gate",
        turn: 0.0,
        leaves: Some(GateKind::River),
    },
    Site {
        key: "stone",
        title: "Stone Gate",
        turn: 180.0,
        leaves: Some(GateKind::Stone),
    },
    // These two have no leaves, but a grate each (`grates.rs`).
    Site {
        key: "wool",
        title: "Wool Gate",
        turn: 90.0,
        leaves: None,
    },
    Site {
        key: "harne",
        title: "Harne Gate",
        turn: -90.0,
        leaves: None,
    },
];

impl Site {
    fn of(key: &str) -> &'static Self {
        let site = SITES.iter().find(|site| site.key == key);
        site.unwrap_or_else(|| panic!("no gate {key}"))
    }

    /// The first of its towers, in the plan.
    fn tower(&self) -> String {
        format!("gate_{}_1", self.key)
    }

    fn turned(&self) -> Quat {
        Quat::from_rotation_y(self.turn.to_radians())
    }

    fn named(&self, what: &str, title: &str, afar: bool) -> String {
        let own = match what {
            "stone" => "",
            "south" => " south leaf",
            "north" => " north leaf",
            "bar" => " bar",
            "grate" => " grate",
            other => panic!("no gate has {other}"),
        };
        let far = if afar { ", far away" } else { "" };
        format!("{}{own} {title}{far}", self.title)
    }
}

/// Every part of every gate, as "river stone", "river south", "river north", "river bar" and "wool grate". The masonry
/// counts from the middle of the passage. A leaf counts from its hinge as it hangs when it is shut, and
/// the bar from its middle. A grate counts from the ground right under it, as it stands when it is down. South and north are those of the forms: at the Stone Gate they are turned round.
/// Without `meshes` they have only their places and their smoke.
fn parts(meshes: bool) -> Vec<(&'static Site, &'static str, Hall)> {
    let mut rest = Rest::of(FILE, MAGIC, PATH);
    let parts = (0..rest.word())
        .map(|_| {
            let hall = rest.hall(meshes);
            let (key, what) = hall.house.split_once(' ').expect("a gate and a part");
            (Site::of(key), what, hall)
        })
        .collect();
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
    let tower = house
        .strip_prefix("gate_")
        .and_then(|id| id.split_once('_'));
    !old() && tower.is_some_and(|(key, _)| SITES.iter().any(|site| site.key == key))
}

/// Whether the store of this name is drawn here, and not as a box.
pub(in crate::city) fn covers(store: &str) -> bool {
    !old() && SITES.iter().any(|site| store.starts_with(site.title))
}

/// The hearth of the watch in its hut on the wall at the Harne Gate, for the smoke.
pub(in crate::city) fn chimneys(trial: Option<&View>) -> Vec<smoke::ChimneyAnchor> {
    if old() {
        return Vec::new();
    }
    let parts = parts(false).into_iter();
    let flues = parts.flat_map(|(site, _, part)| {
        let foot = trial.map_or(0.0, |view| view.town_lift(&site.tower()));
        let middle = Vec3::new(part.place.x, foot, part.place.y);
        let out = part.flues.into_iter();
        out.map(move |at| middle + site.turned() * at)
    });
    let anchor = |(k, top): (usize, Vec3)| smoke::ChimneyAnchor {
        top,
        // Only a seed that four divides is lit.
        seed: stable_hash(&format!("smoke-gates-{k}")) & !3,
        early: false,
        cold: false,
        size: 1.0,
    };
    flues.enumerate().map(anchor).collect()
}

/// Something that is drawn on a thing that moves.
struct Piece {
    site: &'static Site,
    what: &'static str,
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
        info!("[gates] CATHEDRAL_OLD_GATES: the gates are drawn as the boxes they were");
    }
    grates::spawn(commands, trial);
    let [near, afar] = near_and_far(NEAR_M, f32::INFINITY);
    let [small, _] = near_and_far(SMALL_M, SMALL_M);
    let mut moving = Vec::new();
    // The boxes had no grates, but what stops a body is to be seen.
    let parts = parts(true).into_iter();
    for (site, what, part) in parts.filter(|&(_, what, _)| !old() || what == "grate") {
        let foot = trial.map_or(0.0, |view| view.town_lift(&site.tower()));
        let stands = Transform::from_xyz(part.place.x, foot, part.place.y);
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
                // The rain makes them dark, and the cut stones it leaves as they are.
                "paving" => (&stuff.flags, "flags", false),
                "slate" => (&city.slate, "slates", true),
                "tile" => (&stuff.tile, "tiles", true),
                "plaster" => (&city.plaster, "plaster", true),
                "oak" => (&stuff.oak, "oak", true),
                // Over the gap between the leaves, on one of them.
                "lath" => (&stuff.oak, "cover strip", true),
                "cut" => (&stuff.cut, "cut stones", false),
                "iron" => (&city.iron, "ironwork", false),
                "dark" => (&stuff.dark, "dark", false),
                "rope" => (&city.linen, "ropes", false),
                "sack" => (&stuff.sacking, "sacking", false),
                other => panic!("no material for {other}"),
            };
            let mesh = mesh
                .into_mesh()
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            let piece = Piece {
                site,
                what,
                name: site.named(what, title, kind != name),
                mesh: meshes.add(mesh),
                material: material.clone(),
                range,
                shadow,
            };
            if what == "stone" {
                let mut stone = commands.spawn((
                    Name::new(piece.name),
                    Mesh3d(piece.mesh),
                    MeshMaterial3d(piece.material),
                    stands.with_rotation(site.turned()),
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

/// What holds a part that moves, and how the part hangs on it.
struct Holder {
    key: &'static str,
    what: &'static str,
    entity: Entity,
    pose: Transform,
}

/// Hang what is seen of the leaves and the bar on the hinges and the bar that the clock moves, in the place of
/// their planks.
fn dress(world: &mut World, pieces: Vec<Piece>) {
    let mut holders = Vec::new();
    let mut grates = world.query::<(Entity, &Grate)>();
    holders.extend(grates.iter(world).map(|(entity, grate)| {
        Holder {
            key: grate.site.key,
            what: "grate",
            entity,
            pose: Transform::from_xyz(0.0, grate.sole(), 0.0)
                .with_rotation(Site::of(grate.site.key).turned()),
        }
    }));
    if !old() {
        dress_the_leaves(world, &mut holders);
    }
    for piece in pieces {
        let own = holders
            .iter()
            .find(|own| own.key == piece.site.key && own.what == piece.what);
        let own = own.unwrap_or_else(|| panic!("nothing holds {}", piece.name));
        let mut thing = world.spawn((
            Name::new(piece.name),
            Mesh3d(piece.mesh),
            MeshMaterial3d(piece.material),
            own.pose,
            piece.range,
            ChildOf(own.entity),
        ));
        if !piece.shadow {
            thing.insert(NotShadowCaster);
        }
    }
}

fn dress_the_leaves(world: &mut World, holders: &mut Vec<Holder>) {
    let mut hinges = world.query::<(Entity, &GateLeaf)>();
    for site in &SITES {
        let own = hinges
            .iter(world)
            .filter(|(_, leaf)| site.leaves == Some(leaf.gate));
        let before = holders.len();
        holders.extend(own.map(|(entity, leaf)| Holder {
            key: site.key,
            // The one in the south of the forms turns this way, however they are turned.
            what: if leaf.open_yaw > 0.0 {
                "south"
            } else {
                "north"
            },
            entity,
            pose: Transform::from_rotation(site.turned()),
        }));
        let leaves = if site.leaves.is_some() { 2 } else { 0 };
        assert_eq!(
            holders.len() - before,
            leaves,
            "the leaves of {}",
            site.title
        );
    }
    for hinge in holders.iter().filter(|own| own.what != "grate") {
        world.entity_mut(hinge.entity).despawn_related::<Children>();
    }
    let mut bars = world.query_filtered::<(Entity, &Transform), With<RiverGateBar>>();
    let (bar, scale) = bars
        .single(world)
        .map(|(bar, at)| (bar, at.scale))
        .expect("the River Gate has a bar");
    holders.push(Holder {
        key: "river",
        what: "bar",
        entity: bar,
        // It is a cube that is drawn out. What hangs on it is not.
        pose: Transform::from_scale(scale.recip()),
    });
    // With the class left the renderer would go on asking for its mesh.
    world
        .entity_mut(bar)
        .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>, VisibilityClass)>();
    // The irons that it rests in are behind the stones that the arches come down on.
    let mut sockets = world.query_filtered::<Entity, With<RiverSocket>>();
    let sockets: Vec<Entity> = sockets.iter(world).collect();
    for socket in sockets {
        world.entity_mut(socket).insert(Visibility::Hidden);
    }
}

/// `CATHEDRAL_RIVER_GATE=0.5` holds the leaves of the River Gate half open, for a picture: 1 is open and 0 is shut,
/// with the bar down. `CATHEDRAL_STONE_GATE` does the same at the Stone Gate. The clock, the sounds and what stops
/// a body do not ask. `CATHEDRAL_WOOL_GATE` and `CATHEDRAL_HARNE_GATE` hold the grates of those, and what stops a body with
/// them, and so does `CATHEDRAL_REED_POSTERN`.
pub(super) fn held(lever: &str) -> Option<f32> {
    const LEVERS: [&str; 5] = [
        "CATHEDRAL_RIVER_GATE",
        "CATHEDRAL_STONE_GATE",
        "CATHEDRAL_WOOL_GATE",
        "CATHEDRAL_HARNE_GATE",
        "CATHEDRAL_REED_POSTERN",
    ];
    static HELD: OnceLock<[Option<f32>; 5]> = OnceLock::new();
    let held = HELD.get_or_init(|| LEVERS.map(asked));
    let which = LEVERS.iter().position(|own| *own == lever);
    which.and_then(|which| held[which])
}

fn asked(lever: &str) -> Option<f32> {
    let asked = std::env::var(lever).ok()?;
    let open = asked
        .parse::<f32>()
        .ok()
        .filter(|open| (0.0..=1.0).contains(open));
    match open {
        Some(open) => info!("[gates] {lever}: held at {open}"),
        None => warn!("[gates] {lever} is from 0 to 1, not {asked}"),
    }
    open
}

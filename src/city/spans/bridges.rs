//! The bridge shells and the malt house over Malt Passage: the piers they
//! stand on, the boarded underside a road-goer crosses beneath, and the
//! masonry of the mouths.

use super::{Ground, Lift, SUNK, footing};
use crate::city::{
    CityMaterials, CityMeshes, MeshData, add_facade_panel, add_mouth_arch, add_oriented_box,
    add_rotated_box_collider_at, alder, building_tint, building_verticals,
    plan::{Building, CityPlan},
    point_in_polygon, spawn_batch, spawn_rotated_box_named, stable_hash, tally,
};
use crate::controller::CollisionWorld;
use bevy::prelude::*;

/// The spine pier standing in every bridge mouth, in plan: `WIDTH` across the
/// mouth (the flanks the two half-mouth arches spring off) and `DEPTH` back
/// into the passage. The depth is the shell's to give — a mouth 27 m wide is
/// still only a mouth, and a pier sized from it would be a wall laid across the
/// road it is meant to leave open.
const BRIDGE_PIER_WIDTH: f32 = 1.25;
pub(in crate::city) const BRIDGE_PIER_DEPTH: f32 = 1.25;
/// The top of a pier over the shell's own zero.
const PIER_TOP: f32 = 4.2;

/// A building raised over a road, with the road running through it the long
/// way. The mouths are the two short edges.
struct Shell<'a> {
    index: usize,
    building: &'a Building,
    corners: [Vec2; 4],
    ends: [Vec2; 2],
    /// The length of a mouth.
    width: f32,
    /// From the first mouth to the second.
    along: Vec2,
}

fn shells(plan: &CityPlan) -> impl Iterator<Item = Shell<'_>> {
    plan.buildings
        .iter()
        .enumerate()
        .filter(|(_, building)| building.use_name == "bridge" || building.id == "named_malt_house")
        .filter_map(|(index, building)| {
            let corners: [Vec2; 4] = building
                .polygon
                .iter()
                .map(|point| Vec2::from_array(*point))
                .collect::<Vec<_>>()
                .try_into()
                .ok()?;
            let p = corners;
            let edge_01 = p[0].distance(p[1]);
            let edge_12 = p[1].distance(p[2]);
            let (ends, width) = if edge_01 >= edge_12 {
                ([(p[0] + p[3]) * 0.5, (p[1] + p[2]) * 0.5], edge_12)
            } else {
                ([(p[0] + p[1]) * 0.5, (p[2] + p[3]) * 0.5], edge_01)
            };
            Some(Shell {
                index,
                building,
                corners,
                ends,
                width,
                along: (ends[1] - ends[0]).normalize_or_zero(),
            })
        })
}

/// The shape of a pier in one mouth.
pub(super) struct Pier {
    pub center: Vec3,
    pub size: Vec3,
    yaw: f32,
}

impl Shell<'_> {
    /// Into the passage from a mouth.
    fn inward(&self, end_index: usize) -> Vec2 {
        if end_index == 0 {
            self.along
        } else {
            -self.along
        }
    }

    /// Set the pier back half its depth, so its outer face is flush with the
    /// mouth rather than half of it standing out in the street: this stone runs
    /// from the ground to the shell, straight through the walk band, and
    /// everything outside the footprint is road.
    fn pier_foot(&self, end_index: usize) -> Vec2 {
        self.ends[end_index] + self.inward(end_index) * (BRIDGE_PIER_DEPTH * 0.5)
    }

    fn pier(&self, end_index: usize, ground: Ground, lift: Lift) -> Pier {
        let foot = self.pier_foot(end_index);
        let bottom = footing(
            ground,
            foot,
            self.along,
            Vec2::new(BRIDGE_PIER_DEPTH, BRIDGE_PIER_WIDTH) * 0.5,
        );
        let top = lift(&self.building.id) + PIER_TOP;
        Pier {
            center: Vec3::new(foot.x, (bottom + top) * 0.5, foot.y),
            size: Vec3::new(BRIDGE_PIER_WIDTH, top - bottom, BRIDGE_PIER_DEPTH),
            yaw: self.along.x.atan2(self.along.y),
        }
    }
}

/// Every pier in the city.
#[cfg(test)]
pub(super) fn piers(plan: &CityPlan, ground: Ground, lift: Lift) -> Vec<Pier> {
    shells(plan)
        .flat_map(|shell| [0, 1].map(|end_index| shell.pier(end_index, ground, lift)))
        .collect()
}

pub(in crate::city) fn build_bridge_supports(
    commands: &mut Commands,
    meshes: &CityMeshes,
    materials: &CityMaterials,
    plan: &CityPlan,
    collision_world: &mut CollisionWorld,
    ground: Ground,
    lift: Lift,
) {
    for shell in shells(plan) {
        let building = shell.building;
        for end_index in 0..2 {
            let Pier { center, size, yaw } = shell.pier(end_index, ground, lift);
            add_rotated_box_collider_at(collision_world, center, size, yaw);
            // The one of the Eel Bridge is of single stones (`alder/bridge.rs`).
            if building.id == alder::BRIDGE {
                continue;
            }
            spawn_rotated_box_named(
                commands,
                meshes,
                if building.material == "limestone" {
                    &materials.limestone
                } else {
                    &materials.timber
                },
                center,
                size,
                yaw,
                format!(
                    "{} support",
                    building.name.as_deref().unwrap_or(&building.id)
                ),
            );
        }
    }
}

/// The worn stone doorstep of one mouth, in slabs that each lie on the ground
/// under them: middle, top and half their length across the road.
pub(super) fn doorstep(
    end: Vec2,
    across: Vec2,
    half: f32,
    ground: Ground,
) -> Vec<(Vec2, f32, f32)> {
    let heights = [-1.0, 0.0, 1.0].map(|side: f32| ground(end + across * half * side));
    let fall = heights.into_iter().fold(f32::NEG_INFINITY, f32::max)
        - heights.into_iter().fold(f32::INFINITY, f32::min);
    let slabs = if fall < 0.02 {
        1
    } else {
        (half * 2.0 / 1.3).ceil() as usize
    };
    let slab = half / slabs as f32;
    (0..slabs)
        .map(|index| {
            let center = end + across * (slab * (2 * index + 1) as f32 - half);
            (center, ground(center) + 0.09, slab)
        })
        .collect()
}

/// Dress the underside of every space a road-goer crosses beneath a building —
/// two bridge upper storeys and the malt-house over Malt Passage — after
/// `bellfoot_passage_001.png`: a boarded ceiling with joists, a fascia over
/// each mouth, hanging lanterns that burn day and night, posted notices on the
/// spine piers, and a worn stone doorstep strip at each end.
pub(in crate::city) fn build_covered_passages(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    ground: Ground,
    lift: Lift,
) {
    let mut boards = MeshData::default();
    let mut ironwork = MeshData::default();
    let mut glass = MeshData::default();
    let mut notices = MeshData::default();
    let mut steps = MeshData::default();

    // The Tally Bridge has arches of its own, and the Eel Bridge joists and a lantern.
    let own = [tally::HOUSE, alder::BRIDGE];
    for shell in shells(plan).filter(|shell| !own.contains(&shell.building.id.as_str())) {
        let Shell {
            building,
            corners: p,
            ends,
            width,
            along: long_dir,
            ..
        } = shell;
        let base_y = lift(&building.id) + building_verticals(building).0;
        let across = Vec2::new(-long_dir.y, long_dir.x);
        let run = ends[0].distance(ends[1]);
        let hash = stable_hash(&building.id);

        // Boarded ceiling, dark as the soffits, joists slung across it.
        let ceiling_y = base_y - 0.03;
        let first = boards.positions.len() as u32;
        for corner in p {
            boards.vertex_shaded(
                Vec3::new(corner.x, ceiling_y, corner.y),
                Vec3::NEG_Y,
                Vec2::new(corner.x / 3.5, corner.y / 3.5),
                0.45,
            );
        }
        boards.indices.extend_from_slice(&[
            first,
            first + 1,
            first + 2,
            first,
            first + 2,
            first + 3,
        ]);
        let joists = ((run - 1.6) / 1.7).floor().max(1.0) as usize;
        for index in 0..joists {
            let t = (index as f32 + 1.0) / (joists as f32 + 1.0);
            let center = ends[0].lerp(ends[1], t);
            add_oriented_box(
                &mut boards,
                Vec3::new(center.x, ceiling_y - 0.07, center.y),
                Vec3::new(width * 0.5 - 0.15, 0.075, 0.09),
                across,
            );
        }

        for (end_index, end) in ends.iter().enumerate() {
            let inward = shell.inward(end_index);
            // Fascia board across the head of the mouth.
            let fascia = *end + inward * 0.12;
            add_oriented_box(
                &mut boards,
                Vec3::new(fascia.x, base_y - 0.19, fascia.y),
                Vec3::new(width * 0.5, 0.20, 0.055),
                across,
            );
            // A worn stone doorstep strip where the covered dark begins.
            for (center, top, half) in doorstep(*end, across, width * 0.5 - 0.35, ground) {
                let thick = 0.09 + SUNK;
                add_oriented_box(
                    &mut steps,
                    Vec3::new(center.x, top - thick * 0.5, center.y),
                    Vec3::new(half, thick * 0.5, 0.42),
                    across,
                );
            }

            // Posted notices on both faces of the spine pier at this mouth —
            // set back with the pier, and sharing out its depth, since that
            // narrow flank is all the board there is to nail them to.
            let pier_center = shell.pier_foot(end_index);
            let street = ground(pier_center);
            for side in [-1.0, 1.0] {
                let face_normal = across * side;
                let count = 1 + (hash >> (end_index as u32 * 4 + (side as i32 + 1) as u32)) % 3;
                let slot = BRIDGE_PIER_DEPTH / count as f32;
                for notice in 0..count {
                    let notice_hash = hash
                        ^ (end_index as u32 * 41)
                        ^ ((side as i32 + 2) as u32 * 97)
                        ^ notice.wrapping_mul(0x9E37_79B9);
                    let notice_width = (0.28 + (notice_hash % 18) as f32 / 100.0).min(slot - 0.06);
                    let margin = (BRIDGE_PIER_DEPTH - notice_width) * 0.5;
                    let along = ((notice as f32 - (count as f32 - 1.0) * 0.5) * slot
                        + ((notice_hash >> 5) % 9) as f32 / 100.0
                        - 0.04)
                        .clamp(-margin, margin);
                    let spot = pier_center
                        + long_dir * along
                        + face_normal * (BRIDGE_PIER_WIDTH * 0.5 + 0.04);
                    add_facade_panel(
                        &mut notices,
                        spot,
                        street + 1.45 + ((notice_hash >> 7) % 50) as f32 / 100.0,
                        long_dir,
                        Vec3::new(face_normal.x, 0.0, face_normal.y),
                        notice_width,
                        0.36 + ((notice_hash >> 3) % 22) as f32 / 100.0,
                    );
                }
            }
        }

        // Lanterns down the centreline, chained to the boards.
        let lantern_count = if run > 26.0 { 3 } else { 2 };
        for index in 0..lantern_count {
            let t = (index as f32 + 1.0) / (lantern_count as f32 + 1.0);
            let drift = (((hash >> (index * 5)) % 3) as f32 - 1.0) * 0.35;
            let spot = ends[0].lerp(ends[1], t) + across * drift;
            let head_y = base_y - 0.78;
            add_oriented_box(
                &mut ironwork,
                Vec3::new(spot.x, (ceiling_y + head_y + 0.14) * 0.5, spot.y),
                Vec3::new(0.02, (ceiling_y - head_y - 0.14) * 0.5, 0.02),
                long_dir,
            );
            add_oriented_box(
                &mut ironwork,
                Vec3::new(spot.x, head_y + 0.13, spot.y),
                Vec3::new(0.10, 0.025, 0.10),
                long_dir,
            );
            add_oriented_box(
                &mut ironwork,
                Vec3::new(spot.x, head_y - 0.13, spot.y),
                Vec3::new(0.085, 0.025, 0.085),
                long_dir,
            );
            add_oriented_box(
                &mut glass,
                Vec3::new(spot.x, head_y, spot.y),
                Vec3::new(0.065, 0.105, 0.065),
                long_dir,
            );
            commands.spawn((
                Name::new(format!(
                    "Passage lantern: {}",
                    building.name.as_deref().unwrap_or(&building.id)
                )),
                PointLight {
                    color: Color::srgb(1.0, 0.62, 0.28),
                    intensity: 20_000.0,
                    range: 11.0,
                    radius: 0.1,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(spot.x, head_y - 0.25, spot.y),
            ));
        }
    }

    spawn_batch(
        commands,
        meshes,
        &materials.dark_wood,
        boards,
        "Passage ceilings and boards",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.iron,
        ironwork,
        "Passage lantern ironwork",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.lantern_glass,
        glass,
        "Passage lantern panes",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.cloth_ochre,
        notices,
        "Passage posted notices",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.limestone,
        steps,
        "Passage doorsteps",
    );
}

/// The masonry face of every visible bridge-mouth, after reference image A:
/// each open half of a mouth gets a segmental voussoir ring whose crown tucks
/// just under the shell base and whose springings land on the spine pier and
/// the abutment corner, spandrel infill up to the shell base line, and an
/// impost band where the ring meets the pier. Face dressing only: no
/// colliders, and nothing below the 3.2 m road clearance except the impost
/// hugging the existing pier head.
pub(in crate::city) fn build_bridge_arches(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    lift: Lift,
) {
    let mut limestone = MeshData::default();
    let mut fieldstone = MeshData::default();
    for shell in shells(plan).filter(|shell| shell.building.id != alder::BRIDGE) {
        let Shell {
            index: building_index,
            building,
            ends,
            width,
            along: long_dir,
            ..
        } = shell;
        let lift = lift(&building.id);
        let base_y = lift + building_verticals(building).0;
        let across = Vec2::new(-long_dir.y, long_dir.x);

        // The spine pier `build_bridge_supports` stands in every mouth: each
        // half-mouth arch springs off its flank and the mouth corner.
        let pier_half = BRIDGE_PIER_WIDTH * 0.5;
        let spring_y = lift + 3.2;
        let ring = 0.3;
        // Intrados crown; the ring riding 0.01 + `ring` outside it tucks its
        // extrados 0.09 under the shell base. The crown must stay below the
        // passage fascia's underside (base_y - 0.39) so the board never pokes
        // through the stone soffit.
        let crown_y = base_y - 0.40;
        let inner = pier_half - 0.01;
        let outer = width * 0.5 - 0.05;
        // A segmental circle needs more half-span than rise.
        if outer - inner < 2.0 * (crown_y - spring_y) + 0.2 {
            continue;
        }

        let mesh = if building.material == "limestone" {
            &mut limestone
        } else {
            &mut fieldstone
        };
        mesh.set_brush(building_tint(building));

        for (end_index, end) in ends.iter().enumerate() {
            let outward = if end_index == 0 { -long_dir } else { long_dir };
            let mut dressed = false;
            for side in [-1.0_f32, 1.0] {
                let u_dir = across * side;
                // A half-mouth buried in a neighbour stays undressed: both
                // Tally mouths, the Chain Bridge's north-west half and the
                // Eel Bridge's south end vanish into adjoining buildings.
                let buried = [0.05_f32, 0.25, 0.5, 0.75, 0.95].into_iter().any(|t| {
                    let probe = *end + u_dir * (inner + (outer - inner) * t) + outward * 0.35;
                    plan.buildings.iter().enumerate().any(|(index, other)| {
                        index != building_index && point_in_polygon(probe, &other.polygon)
                    })
                });
                if buried {
                    continue;
                }
                add_mouth_arch(
                    mesh, *end, u_dir, outward, inner, outer, spring_y, crown_y, ring, base_y,
                );
                dressed = true;
            }
            // A modest impost band wrapping the pier head at springing
            // height; it alone may dip under 3.2 m, merged into the pier.
            if dressed {
                add_oriented_box(
                    mesh,
                    Vec3::new(end.x, spring_y - 0.09, end.y),
                    Vec3::new(pier_half + 0.08, 0.09, 0.40),
                    across,
                );
            }
        }
        mesh.reset_brush();
    }

    spawn_batch(
        commands,
        meshes,
        &materials.limestone,
        limestone,
        "Bridge mouth arches (limestone)",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.fieldstone,
        fieldstone,
        "Bridge mouth arches (fieldstone)",
    );
}

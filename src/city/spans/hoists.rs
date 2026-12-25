//! Hoist gantries: a beam high on a wall, and a load on a rope over the street.

use super::{Ground, Lift, galleries::plan_galleries};
use crate::city::{
    CityMaterials, JETTY_STEP, MeshData, add_hoist_beam, add_hoist_load, alder, building_verticals,
    fronts, jetty_face_offset,
    plan::{self, CityPlan, Site},
    point_in_polygon, spawn_batch, stable_hash,
};
use bevy::prelude::*;
use std::collections::HashMap;

/// The rope a load needs between its lowest point and the beam.
const ROPE: f32 = 1.7;

/// One beam and what hangs from it, in world heights.
pub(super) struct Gantry {
    anchor: Vec2,
    normal: Vec2,
    direction: Vec2,
    face_offset: f32,
    reach: f32,
    pub beam_y: f32,
    pub hang: Vec2,
    /// The lowest point of the load.
    pub bottom_y: f32,
    variant: u32,
    hash: u32,
}

/// The signature overhead-life prop of the references: a squared beam
/// projecting high from a wall, a pulley block at the tip, and a rope with a
/// load swinging over the street. Rigged on a hash-picked eighth of the taller
/// trade and storage houses, on a mouth gable of each bridge shell and the
/// malt house, and on a few street galleries. The beam belongs to its house;
/// the load bottoms out at 3.5 m or more over the road under it, far above the
/// walk band. Everything is batched and nothing collides.
pub(in crate::city) fn build_hoist_gantries(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    door_edges: &HashMap<String, usize>,
    ground: Ground,
    lift: Lift,
) {
    let mut dark_wood = MeshData::default();
    let mut timber = MeshData::default();
    let mut iron = MeshData::default();
    let mut ochre = MeshData::default();
    let mut russet = MeshData::default();
    let mut sacks = MeshData::default();
    let gantries = plan_gantries(plan, door_edges, ground, lift);
    for gantry in &gantries {
        add_hoist_beam(
            &mut dark_wood,
            gantry.anchor,
            gantry.normal,
            gantry.direction,
            gantry.face_offset,
            gantry.reach,
            gantry.beam_y,
        );
        add_hoist_load(
            &mut dark_wood,
            &mut timber,
            &mut iron,
            &mut ochre,
            &mut russet,
            &mut sacks,
            gantry.hang,
            gantry.beam_y - 0.31,
            gantry.bottom_y,
            gantry.normal,
            gantry.variant,
            gantry.hash,
        );
    }

    spawn_batch(
        commands,
        meshes,
        &materials.dark_wood,
        dark_wood,
        "Hoist gantries and ropes",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.timber,
        timber,
        "Hoist loads: crates and pails",
    );
    spawn_batch(commands, meshes, &materials.iron, iron, "Hoist ironwork");
    spawn_batch(
        commands,
        meshes,
        &materials.cloth_ochre,
        ochre,
        "Hoist loads: bales",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.cloth_russet,
        russet,
        "Hoist loads: more bales",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.canvas,
        sacks,
        "Hoist loads: sacks",
    );
    info!("rigged {} hoist gantries", gantries.len());
}

pub(super) fn plan_gantries(
    plan: &CityPlan,
    door_edges: &HashMap<String, usize>,
    ground: Ground,
    lift: Lift,
) -> Vec<Gantry> {
    let galleries = plan_galleries(plan);
    let gallery_blocked = |point: Vec2| {
        galleries.iter().any(|gallery| {
            gallery.shifted.distance_squared(point) < (gallery.span * 0.5 + 1.0).powi(2)
        })
    };
    // The overhead shells (bridges, malt house) with room for the load to
    // swing clear of their walls.
    let shell_boxes: Vec<(Vec2, Vec2)> = plan
        .buildings
        .iter()
        .filter(|building| building_verticals(building).0 > 0.1)
        .map(|building| {
            let mut min = Vec2::splat(f32::INFINITY);
            let mut max = Vec2::splat(f32::NEG_INFINITY);
            for point in &building.polygon {
                min = min.min(Vec2::from_array(*point));
                max = max.max(Vec2::from_array(*point));
            }
            (min - Vec2::splat(1.2), max + Vec2::splat(1.2))
        })
        .collect();
    let overhead_blocked = |point: Vec2| {
        gallery_blocked(point)
            || shell_boxes.iter().any(|(min, max)| {
                point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y
            })
    };
    let squares: Vec<&Site> = plan
        .sites
        .iter()
        .filter(|site| site.kind == "square")
        .collect();
    let bounds: Vec<(Vec2, Vec2)> = plan
        .buildings
        .iter()
        .map(|building| {
            let mut min = Vec2::splat(f32::INFINITY);
            let mut max = Vec2::splat(f32::NEG_INFINITY);
            for point in &building.polygon {
                min = min.min(Vec2::from_array(*point));
                max = max.max(Vec2::from_array(*point));
            }
            (min, max)
        })
        .collect();
    let building_at = |point: Vec2, skip: usize| {
        plan.buildings.iter().enumerate().any(|(index, other)| {
            index != skip
                && point.x >= bounds[index].0.x
                && point.y >= bounds[index].0.y
                && point.x <= bounds[index].1.x
                && point.y <= bounds[index].1.y
                && point_in_polygon(point, &other.polygon)
        })
    };

    let mut gantries = Vec::new();

    // (a) Street facades of the working trade and storage houses: the beam
    // rides just under the eave — or up in the gable where the door edge is a
    // clear short face — over the same street the door serves.
    for (building_index, building) in plan.buildings.iter().enumerate() {
        if !matches!(building.use_name.as_str(), "trade" | "storage") || building.levels < 2 {
            continue;
        }
        let (base_y, eave_y) = building_verticals(building);
        if base_y > 0.1 {
            continue;
        }
        let hash = stable_hash(&format!("gantry-{}", building.id));
        if hash % 8 != 0 {
            continue;
        }
        let Some(&edge_index) = door_edges.get(&building.id) else {
            continue;
        };
        let polygon = &building.polygon;
        let a = Vec2::from_array(polygon[edge_index]);
        let b = Vec2::from_array(polygon[(edge_index + 1) % polygon.len()]);
        let edge = b - a;
        let length = edge.length();
        if length < 5.0 {
            continue;
        }
        let direction = edge / length;
        let orientation = plan::signed_area(polygon).signum();
        let mut normal = Vec2::new(edge.y, -edge.x).normalize() * orientation;
        // `plan` polygons wind either way; the beam must project outward.
        if point_in_polygon(a + direction * (length * 0.5) + normal * 0.5, polygon) {
            normal = -normal;
        }
        let along = (length * 0.5 + (((hash >> 5) % 31) as f32 / 30.0 - 0.5) * 0.3 * length)
            .clamp(1.5, length - 1.5);
        let anchor2 = a + direction * along;
        // Square-fronting facades carry arcade pentices at exactly the height
        // the load would swing through.
        if squares
            .iter()
            .any(|square| point_in_polygon(anchor2 + normal * 1.6, &square.polygon))
        {
            continue;
        }
        // Window heads stop at eave−0.875 and the drooping eave overhang
        // bottoms out near eave−0.6: the beam threads between them. A clearly
        // short quad edge is a gable, where the beam climbs to the peak;
        // near-square footprints stay on the safe eave line because the roof
        // may read their long axis either way.
        let beam_y = if polygon.len() == 4 {
            let edge_01 = Vec2::from_array(polygon[0]).distance(Vec2::from_array(polygon[1]));
            let edge_12 = Vec2::from_array(polygon[1]).distance(Vec2::from_array(polygon[2]));
            let gable = (edge_01 + 1.5 < edge_12 && edge_index % 2 == 0)
                || (edge_12 + 1.5 < edge_01 && edge_index % 2 == 1);
            if gable { eave_y + 0.45 } else { eave_y - 0.75 }
        } else {
            eave_y - 0.45
        };
        let front = fronts::depth(&building.id, anchor2, [beam_y - 0.1, beam_y + 0.1]);
        let face_offset = jetty_face_offset(building, beam_y).max(front);
        // The beam wants open air in front: step outward until a neighbouring
        // footprint answers, then let that neighbour's possible jetty and a
        // swing margin eat into what the probes proved clear.
        let clear_out = [0.6_f32, 1.05, 1.5, 1.95, 2.4, 2.85, 3.3]
            .into_iter()
            .take_while(|out| !building_at(anchor2 + normal * *out, building_index))
            .last();
        let Some(clear_out) = clear_out else {
            continue;
        };
        let max_reach = clear_out - JETTY_STEP * 2.0 - 0.2 - face_offset;
        if max_reach < 1.0 {
            continue;
        }
        let reach = (1.05 + ((hash >> 9) % 56) as f32 / 100.0).min(max_reach.min(1.6));
        let hang2 = anchor2 + normal * (face_offset + reach - 0.1);
        if overhead_blocked(hang2) {
            continue;
        }

        let lift = lift(&building.id);
        let world_beam_y = beam_y + lift;
        gantries.push(Gantry {
            anchor: anchor2,
            normal,
            direction,
            face_offset,
            reach,
            beam_y: world_beam_y,
            hang: hang2,
            bottom_y: (ground(hang2) + 3.65 + ((hash >> 13) % 15) as f32 * 0.1)
                .min(world_beam_y - ROPE),
            variant: if hash % 7 == 0 { 4 } else { (hash >> 3) % 4 },
            hash,
        });
    }

    // (b) The bridge shells and the malt house: one beam high on a mouth
    // gable, its load swinging over the road that runs beneath — the
    // bridge-house hoist of reference image A.
    for (building_index, building) in plan.buildings.iter().enumerate() {
        // The Eel Bridge is lower than its house in the plan, and has a stair before its mouth.
        if !(building.use_name == "bridge" || building.id == "named_malt_house")
            || building.polygon.len() != 4
            || building.id == alder::BRIDGE
        {
            continue;
        }
        let (_, eave_y) = building_verticals(building);
        let p: Vec<Vec2> = building
            .polygon
            .iter()
            .map(|point| Vec2::from_array(*point))
            .collect();
        let edge_01 = p[0].distance(p[1]);
        let edge_12 = p[1].distance(p[2]);
        // The mouths are the two short edges — the same reading the passage
        // dressing and the bridge piers stand on.
        let (ends, width) = if edge_01 >= edge_12 {
            ([(p[0] + p[3]) * 0.5, (p[1] + p[2]) * 0.5], edge_12)
        } else {
            ([(p[0] + p[1]) * 0.5, (p[2] + p[3]) * 0.5], edge_01)
        };
        let long_dir = (ends[1] - ends[0]).normalize_or_zero();
        let across = Vec2::new(-long_dir.y, long_dir.x);
        let hash = stable_hash(&format!("gantry-{}", building.id));
        let jitter = across * ((((hash >> 4) % 21) as f32 / 20.0 - 0.5) * width * 0.24);
        let reach = 1.25 + ((hash >> 11) % 26) as f32 / 100.0;
        let beam_y = lift(&building.id) + eave_y + 0.5;
        for mouth in 0..2 {
            let end_index = (hash as usize + mouth) % 2;
            let outward = if end_index == 0 { -long_dir } else { long_dir };
            let anchor2 = ends[end_index] + jitter;
            let hang2 = anchor2 + outward * (reach - 0.1);
            // A bridge mouth can butt straight into its neighbour (the Tally
            // Bridge serves the toll house door to door): the beam needs open
            // air, not a facade.
            if gallery_blocked(hang2)
                || [0.4_f32, 0.9, reach + 0.5]
                    .into_iter()
                    .any(|out| building_at(anchor2 + outward * out, building_index))
            {
                continue;
            }
            gantries.push(Gantry {
                anchor: anchor2,
                normal: outward,
                direction: across,
                face_offset: 0.0,
                reach,
                beam_y,
                hang: hang2,
                bottom_y: (ground(hang2) + 3.7 + ((hash >> 13) % 8) as f32 * 0.1)
                    .min(beam_y - ROPE),
                variant: (hash >> 3) % 4,
                hash,
            });
            break;
        }
    }

    // (c) A few of the street galleries carry a small side gantry with a pail
    // on the rope — the footbridge hoist of reference image B.
    let mut side_gantries = 0;
    for gallery in &galleries {
        if side_gantries >= 4 || gallery.hash.rotate_left(13) % 5 != 0 {
            continue;
        }
        let side = if (gallery.hash >> 3) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        let window = (gallery.road_width * 0.5 - 0.7).max(0.0);
        let lateral =
            ((((gallery.hash >> 16) % 33) as f32 / 32.0 - 0.5) * 1.6).clamp(-window, window);
        let base2 = gallery.shifted + gallery.across * lateral;
        let out_dir = gallery.street_dir * side;
        // Anchored in the parapet (faces 1.01–1.25 m out, top 6.53 m), the
        // beam ducks under the slate hood (underside 6.82 m, edge 1.55 m out)
        // and drops its rope past it.
        let beam_y = gallery.deck(lift).floor_at(lateral) + 1.53;
        let anchor2 = base2 + out_dir * 1.13;
        let hang2 = anchor2 + out_dir * 0.85;
        gantries.push(Gantry {
            anchor: anchor2,
            normal: out_dir,
            direction: gallery.across,
            face_offset: 0.0,
            reach: 0.95,
            beam_y,
            hang: hang2,
            bottom_y: (ground(hang2) + 3.6 + ((gallery.hash >> 19) % 6) as f32 * 0.1)
                .min(beam_y - ROPE),
            variant: 3,
            hash: gallery.hash,
        });
        side_gantries += 1;
    }
    gantries
}

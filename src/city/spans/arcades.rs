//! Ground-floor arcade strips on the buildings that front the town squares.

use super::{Ground, Lift, footing};
use crate::city::{
    CityMaterials, MeshData, add_oriented_box, building_tint, building_verticals, green,
    plan::{self, CityPlan, Site},
    point_in_polygon, spawn_batch, tally,
};
use bevy::prelude::*;
use std::collections::HashMap;

/// The top of the posts, and the beam and the lower edge of the hood on them.
const HEAD: f32 = 3.24;
const BEAM: f32 = 3.33;
const HOOD: f32 = 3.78;

/// Timber posts at ~2.4 m spacing carrying a beam and a slate pentice roof,
/// with the walkable colonnade between the posts and the façade. The posts are
/// scenery like the street props — the baked navigation predates them, so they
/// must not collide — and the roof rides above head height, so nothing at
/// street level changes. The roof hangs level on its house; each post is as
/// long as the ground under it asks for.
pub(in crate::city) fn build_square_arcades(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    door_edges: &HashMap<String, usize>,
    ground: Ground,
    lift: Lift,
) {
    let Arcades {
        woodwork,
        hoods,
        strips,
        ..
    } = square_arcades(plan, door_edges, ground, lift);
    spawn_batch(
        commands,
        meshes,
        &materials.dark_wood,
        woodwork,
        "Square arcade posts",
    );
    spawn_batch(
        commands,
        meshes,
        &materials.slate,
        hoods,
        "Square arcade hoods",
    );
    info!("raised {strips} arcade strips on the squares");
}

#[derive(Default)]
pub(super) struct Arcades {
    woodwork: MeshData,
    hoods: MeshData,
    strips: usize,
    /// The foot and the head of every post.
    #[cfg(test)]
    pub posts: Vec<[Vec3; 2]>,
}

pub(super) fn square_arcades(
    plan: &CityPlan,
    door_edges: &HashMap<String, usize>,
    ground: Ground,
    lift: Lift,
) -> Arcades {
    let squares: Vec<&Site> = plan
        .sites
        .iter()
        .filter(|site| site.kind == "square")
        .collect();
    let mut arcades = Arcades::default();
    let Arcades {
        woodwork,
        hoods,
        strips,
        #[cfg(test)]
        posts,
    } = &mut arcades;

    for building in &plan.buildings {
        let (base_y, eave_y) = building_verticals(building);
        // Towers, gates, churches and the overhead shells keep their bare
        // faces; the arcade belongs to the ordinary fabric around a square.
        if base_y > 0.1
            || eave_y < 6.0
            || building.use_name == "bridge"
            || building.id == "named_bellstand_tower"
            || building.id == "named_saint_marens"
            || building.id == "named_old_sluice"
            || building.id.starts_with("gate_")
            || building.id.starts_with("reserve_church_")
        {
            continue;
        }
        let tint = building_tint(building);
        let door_edge = door_edges.get(&building.id).copied();
        let orientation = plan::signed_area(&building.polygon).signum();
        for (edge_index, (a, b)) in building
            .polygon
            .iter()
            .zip(building.polygon.iter().cycle().skip(1))
            .enumerate()
        {
            let a2 = Vec2::from_array(*a);
            let b2 = Vec2::from_array(*b);
            let edge = b2 - a2;
            let length = edge.length();
            if length < 4.5 {
                continue;
            }
            let direction = edge / length;
            let mut normal2 = Vec2::new(edge.y, -edge.x).normalize();
            if orientation < 0.0 {
                normal2 = -normal2;
            }
            // The colonnade must stand on the square itself.
            let probe = a2 + direction * (length * 0.5) + normal2 * 1.6;
            if !squares
                .iter()
                .any(|square| point_in_polygon(probe, &square.polygon))
            {
                continue;
            }

            // Asked once for each strip, so the beam and the hood stay level.
            let lift = lift(&building.id);
            woodwork.set_brush(tint);
            hoods.set_brush(tint);
            let door_here = door_edge == Some(edge_index);
            // The toll tower stands before a part of its house, and Maren's Green has a gate.
            let runs = green::arcade(building, edge_index)
                .unwrap_or_else(|| tally::arcade(building, edge_index, length));
            let count = ((length - 1.6) / 2.4).floor().max(1.0) as usize;
            for index in 0..count {
                let along = length * (index as f32 + 1.0) / (count as f32 + 1.0);
                // Never plant a post in front of the doorway.
                if door_here && (along - length * 0.5).abs() < 1.6 {
                    continue;
                }
                if !runs.iter().any(|run| (run[0]..=run[1]).contains(&along)) {
                    continue;
                }
                let foot = a2 + direction * along + normal2 * 1.35;
                let bottom = footing(ground, foot, direction, Vec2::splat(0.09));
                let half = (lift + HEAD - bottom) * 0.5;
                add_oriented_box(
                    woodwork,
                    Vec3::new(foot.x, bottom + half, foot.y),
                    Vec3::new(0.09, half, 0.09),
                    direction,
                );
                #[cfg(test)]
                posts.push([bottom, lift + HEAD].map(|y| Vec3::new(foot.x, y, foot.y)));
            }
            for [from, to] in runs {
                let long = to - from;
                // The beam the posts carry.
                let beam_center = a2 + direction * ((from + to) * 0.5) + normal2 * 1.35;
                add_oriented_box(
                    woodwork,
                    Vec3::new(beam_center.x, lift + BEAM, beam_center.y),
                    Vec3::new(long * 0.5 - 0.55, 0.09, 0.11),
                    direction,
                );

                // The pentice: a slate strip pitched off the façade over the walk.
                let inner_a = a2 + direction * (from + 0.25);
                let inner_b = a2 + direction * (to - 0.25);
                let outer_a = inner_a + normal2 * 1.62;
                let outer_b = inner_b + normal2 * 1.62;
                let slope = Vec3::new(normal2.x * 1.62, -0.45, normal2.y * 1.62);
                let mut roof_normal = slope
                    .cross(Vec3::new(direction.x, 0.0, direction.y))
                    .normalize_or(Vec3::Y);
                if roof_normal.y < 0.0 {
                    roof_normal = -roof_normal;
                }
                hoods.quad(
                    [
                        Vec3::new(inner_a.x, lift + HOOD, inner_a.y),
                        Vec3::new(inner_b.x, lift + HOOD, inner_b.y),
                        Vec3::new(outer_b.x, lift + BEAM, outer_b.y),
                        Vec3::new(outer_a.x, lift + BEAM, outer_a.y),
                    ],
                    roof_normal,
                    [
                        Vec2::ZERO,
                        Vec2::new(long / 7.0, 0.0),
                        Vec2::new(long / 7.0, 0.25),
                        Vec2::new(0.0, 0.25),
                    ],
                );
            }
            woodwork.reset_brush();
            hoods.reset_brush();
            *strips += 1;
        }
    }
    arcades
}

//! The ropewalk beside the Cut: a row of posts and three lines along it.

use super::{Ground, SUNK};
use crate::city::{CityMaterials, CityMeshes, spawn_box_named, spawn_mesh_named};
use bevy::prelude::*;

const POSTS_X: f32 = -182.0;
const POST_HEIGHT: f32 = 2.7;
const LINES_X: [f32; 3] = [-182.8, -182.25, -181.7];
const LINE_HEIGHT: f32 = 1.9;
/// How far the lines reach past the first and the last post.
const PAST: f32 = 0.3;

/// The middle of every post on the ground.
pub(super) fn posts(ground: Ground) -> Vec<Vec3> {
    (162..=202)
        .step_by(8)
        .map(|z| {
            let at = Vec2::new(POSTS_X, z as f32);
            Vec3::new(at.x, ground(at), at.y)
        })
        .collect()
}

/// The pieces of one line, post to post, so it keeps its height over the
/// ground all the way along.
pub(super) fn line(x: f32, posts: &[Vec3]) -> Vec<[Vec3; 2]> {
    let last = posts.len() - 2;
    posts
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let [a, b] = [pair[0], pair[1]].map(|post| Vec3::new(x, post.y + LINE_HEIGHT, post.z));
            let along = (b - a).normalize();
            [
                if index == 0 { a - along * PAST } else { a },
                if index == last { b + along * PAST } else { b },
            ]
        })
        .collect()
}

pub(in crate::city) fn build_ropewalk(
    commands: &mut Commands,
    meshes: &CityMeshes,
    materials: &CityMaterials,
    ground: Ground,
) {
    let posts = posts(ground);
    for &foot in &posts {
        spawn_box_named(
            commands,
            meshes,
            &materials.timber,
            foot + Vec3::Y * (POST_HEIGHT - SUNK) * 0.5,
            Vec3::new(0.18, POST_HEIGHT + SUNK, 0.18),
            "The Cut ropewalk post",
        );
    }
    for x in LINES_X {
        for [a, b] in line(x, &posts) {
            spawn_mesh_named(
                commands,
                &meshes.cube,
                &materials.dark_wood,
                Transform::from_translation((a + b) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Z, (b - a).normalize()))
                    .with_scale(Vec3::new(0.035, 0.035, a.distance(b))),
                "The Cut ropewalk line",
            );
        }
    }
}

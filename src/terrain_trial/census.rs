//! What is drawn and how high, by name and four-metre cell. The table from the
//! flat city is compared with the one from the terraces afterwards, so nothing can
//! keep its old height unseen. A mesh whose data has left for the renderer is
//! listed without heights.

use super::output;
use crate::controller::DynamicBarrier;
use bevy::{
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use std::{collections::BTreeMap, io::Write};

const CELL_M: f32 = 4.;

/// Lowest and highest corner, and the number of triangles or things.
struct Span {
    low: f32,
    high: f32,
    count: usize,
}

type Rows = BTreeMap<(&'static str, String, [i32; 2]), Span>;

/// Its own name or that of the thing it is part of.
fn name(world: &World, mut entity: Entity) -> String {
    loop {
        if let Some(name) = world.get::<Name>(entity) {
            return name.to_string();
        }
        match world.get::<ChildOf>(entity) {
            Some(child) => entity = child.parent(),
            None => return "-".into(),
        }
    }
}

fn add(rows: &mut Rows, kind: &'static str, name: &str, corners: &[Vec3]) {
    let middle = corners.iter().sum::<Vec3>() / corners.len() as f32;
    let cell = [middle.x, middle.z].map(|v| (v / CELL_M).floor() as i32);
    let span = rows.entry((kind, name.to_owned(), cell)).or_insert(Span {
        low: f32::INFINITY,
        high: f32::NEG_INFINITY,
        count: 0,
    });
    for corner in corners {
        span.low = span.low.min(corner.y);
        span.high = span.high.max(corner.y);
    }
    span.count += 1;
}

fn mesh_rows(rows: &mut Rows, name: &str, mesh: &Mesh, at: &GlobalTransform) -> bool {
    let Ok(VertexAttributeValues::Float32x3(points)) = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return false;
    };
    let points = points
        .iter()
        .map(|&point| at.transform_point(Vec3::from_array(point)))
        .collect::<Vec<_>>();
    let order = match mesh.try_indices() {
        Ok(indices) => Indices::iter(indices).collect::<Vec<_>>(),
        Err(_) => (0..points.len()).collect(),
    };
    let size = if mesh.primitive_topology() == PrimitiveTopology::TriangleList {
        3
    } else {
        1
    };
    for corners in order.chunks_exact(size) {
        let corners = corners.iter().map(|&i| points[i]).collect::<Vec<_>>();
        add(rows, "mesh", name, &corners);
    }
    true
}

pub(super) fn write(world: &mut World, label: &str) {
    let mut drawn = world.query::<(Entity, &Mesh3d, &GlobalTransform)>();
    let mut lamps = world
        .query_filtered::<(Entity, &GlobalTransform), Or<(With<PointLight>, With<SpotLight>)>>();
    let mut barriers = world.query_filtered::<(Entity, &GlobalTransform), With<DynamicBarrier>>();
    let world = &*world;
    let meshes = world.resource::<Assets<Mesh>>();
    let mut rows = Rows::new();
    let mut unread = 0;
    for (entity, mesh, at) in drawn.iter(world) {
        let name = name(world, entity);
        let read = meshes
            .get(&mesh.0)
            .is_some_and(|mesh| mesh_rows(&mut rows, &name, mesh, at));
        if !read {
            unread += 1;
            add(&mut rows, "oläst", &name, &[at.translation()]);
        }
    }
    for (entity, at) in lamps.iter(world) {
        add(&mut rows, "ljus", &name(world, entity), &[at.translation()]);
    }
    for (entity, at) in barriers.iter(world) {
        add(
            &mut rows,
            "hinder",
            &name(world, entity),
            &[at.translation()],
        );
    }
    let mut table = output(
        &format!("{label}-ting"),
        "slag namn cell_x cell_z lag hog antal",
    );
    for ((kind, name, [x, z]), span) in &rows {
        let name = name.replace(['\t', '\n'], " ");
        let Span { low, high, count } = span;
        writeln!(table, "{kind}\t{name}\t{x}\t{z}\t{low}\t{high}\t{count}").unwrap();
    }
    table.flush().unwrap();
    eprintln!("M2_CENSUS {label} rows={} unread={unread}", rows.len());
}

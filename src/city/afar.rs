//! What is far away is drawn in fewer corners.
//!
//! The city is cut finely, down to the nails, and the renderer takes every corner of it again for
//! the eye, for the depth before it and for the shadows. Most of what one sees is more than a
//! hundred metres away, where a nail is a tenth of a pixel. So here, when all is built and in one
//! place for all of it, each large mesh gets a second shape without what is too small to be seen
//! from there (`form`). The two change places over the same twenty metres, dot by dot, and no part
//! of the mesh is then nearer than [`NEAR_M`]. What the sun throws a shadow of follows the eye.
//!
//! The walls of the houses and the ground have kinds of their own and are left as they are: they
//! are large faces already, and a gap in them would be seen. Only the rails of the terraces, of the
//! kind of the walls, are rods and boards. The Lanthorn is left too, which one looks at from
//! everywhere, and what glows, for that is small and seen at night from far away. A shutter that
//! opens for an arrest is seen to do so only near by.

mod form;
#[cfg(test)]
mod tests;

use super::gator::{LeftPlain, Walls};
use bevy::{
    camera::{
        primitives::{Aabb, MeshAabb},
        visibility::{NoAutoAabb, VisibilityRange},
    },
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{
        Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues,
        skinning::SkinnedMesh,
    },
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::ComputeTaskPool,
};
use form::Form;
use std::sync::OnceLock;

/// Nearer than this every part of a mesh is as it was built.
const NEAR_M: f32 = 120.0;
/// Over so many metres the simple shape takes over.
const CHANGE_M: f32 = 20.0;
/// A mesh of fewer triangles is left alone.
const LEAST: usize = 400;
/// Neither is it worth a second mesh if more than this part of them is left.
const WORTH: f32 = 0.7;
/// Things with these in their names are left as they are: one looks at the church from everywhere,
/// and panes light up when it gets dark.
const KEPT: [&str; 5] = ["Lanthorn", "Lantern", "lantern", "window", "glass"];
/// The dots go by the place of a thing and not by its middle. If that is further than this from
/// where it would have to be, the shapes change places at once.
const ASIDE_M: f32 = 10.0;

pub(super) fn install(app: &mut App) {
    if fine_everywhere() {
        info!("[afar] CATHEDRAL_FINE_EVERYWHERE: all is drawn as finely far away as near by");
    } else {
        // Everything stands, and no mesh has left for the renderer yet.
        app.add_systems(PreUpdate, stand_in.run_if(run_once));
    }
}

/// For measuring only: with `CATHEDRAL_FINE_EVERYWHERE` nothing has a simple shape.
fn fine_everywhere() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("CATHEDRAL_FINE_EVERYWHERE").is_some())
}

/// From where to where one sees a thing and the simple shape that it was given by hand, both
/// measured from where they stand. The second takes over at `change`, and nothing is left from
/// `gone` on. No range, no mesh: when all is to be fine, the first is seen everywhere.
#[allow(dead_code)] // The Wickmarket is about to ask for it.
pub(super) fn near_and_far(change: f32, gone: f32) -> [Option<VisibilityRange>; 2] {
    ranges(change, gone, fine_everywhere())
}

fn ranges(change: f32, gone: f32, fine: bool) -> [Option<VisibilityRange>; 2] {
    if fine {
        [Some(VisibilityRange::abrupt(0.0, f32::INFINITY)), None]
    } else {
        let far = (change < gone).then(|| VisibilityRange::abrupt(change, gone));
        [Some(VisibilityRange::abrupt(0.0, change.min(gone))), far]
    }
}

/// What a mesh looks like from far away.
struct Afar {
    triangles: usize,
    /// None where nothing is left.
    mesh: Option<Mesh>,
}

impl Afar {
    /// None if it had better stay as it is.
    fn of(mesh: &Mesh) -> Option<Self> {
        let read = |attribute: MeshVertexAttribute| match mesh.try_attribute(attribute) {
            Ok(VertexAttributeValues::Float32x3(all)) => {
                Some(all.iter().copied().map(Vec3::from).collect::<Vec<_>>())
            }
            _ => None,
        };
        let points = read(Mesh::ATTRIBUTE_POSITION)?;
        let normals = read(Mesh::ATTRIBUTE_NORMAL)?;
        let indices = mesh.try_indices().ok()?;
        let told: Vec<u32> = indices.iter().map(|corner| corner as u32).collect();
        let before: Vec<[u32; 3]> = told.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        let Form { corners, triangles } = form::simple(&points, &normals, &before);
        if triangles.is_empty() {
            return Some(Self {
                triangles: 0,
                mesh: None,
            });
        }
        if triangles.len() as f32 > WORTH * before.len() as f32 {
            return None;
        }
        let mut simple = Mesh::new(PrimitiveTopology::TriangleList, mesh.asset_usage);
        for (attribute, values) in mesh.try_attributes().ok()? {
            // A corner looks like one of the mesh, and may stand where another does.
            let from = usize::from(attribute.id == Mesh::ATTRIBUTE_POSITION.id);
            let corners = corners.iter().map(|corner| corner[from] as usize);
            simple.insert_attribute(*attribute, picked(values, corners)?);
        }
        let told = triangles.iter().flatten();
        // The same width as before, for the renderer keeps the two apart.
        simple.insert_indices(match indices {
            Indices::U16(_) => Indices::U16(told.map(|&corner| corner as u16).collect()),
            Indices::U32(_) => Indices::U32(told.copied().collect()),
        });
        Some(Self {
            triangles: triangles.len(),
            mesh: Some(simple),
        })
    }
}

fn picked(
    values: &VertexAttributeValues,
    corners: impl Iterator<Item = usize>,
) -> Option<VertexAttributeValues> {
    use VertexAttributeValues::{Float32, Float32x2, Float32x3, Float32x4};
    Some(match values {
        Float32(all) => Float32(corners.map(|corner| all[corner]).collect()),
        Float32x2(all) => Float32x2(corners.map(|corner| all[corner]).collect()),
        Float32x3(all) => Float32x3(corners.map(|corner| all[corner]).collect()),
        Float32x4(all) => Float32x4(corners.map(|corner| all[corner]).collect()),
        _ => return None,
    })
}

fn triangles(mesh: &Mesh) -> usize {
    match mesh.try_indices() {
        Ok(corners) if mesh.primitive_topology() == PrimitiveTopology::TriangleList => {
            corners.len() / 3
        }
        _ => 0,
    }
}

/// Whether nothing of a material is lost with what is small: no light, no pane and no picture
/// with holes in it.
fn is_plain(material: &StandardMaterial) -> bool {
    material.alpha_mode == AlphaMode::Opaque
        && material.emissive == LinearRgba::BLACK
        && !material.unlit
}

/// From where to where one sees a thing and its simple shape. None if it is gone before that, or
/// has another shape for far away already.
fn change(
    place: &GlobalTransform,
    bounds: &Aabb,
    now: Option<&VisibilityRange>,
) -> Option<[VisibilityRange; 2]> {
    let gone = match now {
        None => f32::MAX..f32::MAX,
        Some(now) if now.start_margin.end > 0.0 => return None,
        Some(now) => now.end_margin.clone(),
    };
    // The shapes are made for a thing in its own size.
    let (scale, ..) = place.to_scale_rotation_translation();
    if scale.distance(Vec3::ONE) > 0.1 {
        return None;
    }
    let [low, high] = [bounds.min(), bounds.max()].map(Vec3::from);
    let reach = |from: Vec3| {
        (0..8)
            .map(|corner| {
                let side = BVec3::new(corner & 1 != 0, corner & 2 != 0, corner & 4 != 0);
                let corner = Vec3::select(side, high, low);
                place.transform_point(corner).distance(from)
            })
            .fold(0.0, f32::max)
    };
    let own = reach(place.translation());
    let least = reach(place.transform_point(bounds.center.into()));
    let centred = own < least + ASIDE_M;
    let start = NEAR_M + if centred { own } else { least };
    let start = (start / 5.0).ceil() * 5.0;
    let margin = if centred {
        start..start + CHANGE_M
    } else {
        start + CHANGE_M..start + CHANGE_M
    };
    // Dots that go by the wrong place would leave a gap between the two.
    let whole = centred || gone.is_empty();
    let range = |start_margin, end_margin| VisibilityRange {
        start_margin,
        end_margin,
        use_aabb: !centred,
    };
    (whole && margin.end <= gone.start)
        .then(|| [range(0.0..0.0, margin.clone()), range(margin, gone)])
}

#[allow(clippy::type_complexity)]
fn stand_in(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    drawn: Query<
        (
            Entity,
            &Name,
            &Mesh3d,
            Option<&MeshMaterial3d<StandardMaterial>>,
            Option<&MeshMaterial3d<Walls>>,
            &GlobalTransform,
            Option<&VisibilityRange>,
            Has<NotShadowCaster>,
            Has<NotShadowReceiver>,
            Has<LeftPlain>,
        ),
        Without<SkinnedMesh>,
    >,
) {
    let all = &*meshes;
    let mut things = Vec::new();
    for (thing, name, mesh, material, wall, place, now, .., left) in &drawn {
        // The same things in a run that measures the city in its plain materials.
        let laid = wall.is_some() || left;
        let plain = material.is_some_and(|own| materials.get(&own.0).is_some_and(is_plain));
        let fits = if laid {
            name.starts_with("Terrace rail")
        } else {
            plain && !KEPT.iter().any(|kept| name.contains(kept))
        };
        if !fits {
            continue;
        }
        if let Some(shape) = all.get(&mesh.0).filter(|mesh| triangles(mesh) >= LEAST)
            && let Some(bounds) = shape.compute_aabb()
            && let Some(ranges) = change(place, &bounds, now)
        {
            things.push((thing, bounds, ranges));
        }
    }
    let shapes: HashSet<AssetId<Mesh>> = things
        .iter()
        .filter_map(|(thing, ..)| Some(drawn.get(*thing).ok()?.2.0.id()))
        .collect();
    let shapes: Vec<_> = shapes.into_iter().collect();
    let simple = ComputeTaskPool::get().scope(|scope| {
        for shape in &shapes {
            scope.spawn(async move { Afar::of(all.get(*shape)?) });
        }
    });
    let simple: HashMap<_, _> = shapes
        .into_iter()
        .zip(simple)
        .filter_map(|(shape, afar)| {
            let Afar { triangles, mesh } = afar?;
            Some((shape, (triangles, mesh.map(|mesh| meshes.add(mesh)))))
        })
        .collect();

    let mut count = [0; 3];
    for (thing, bounds, [near, far]) in things {
        let Ok((_, name, shape, material, wall, .., no_shadow, unshaded, _)) = drawn.get(thing)
        else {
            continue;
        };
        let Some((after, mesh)) = simple.get(&shape.0.id()) else {
            continue;
        };
        let before = meshes.get(&shape.0).map_or(0, triangles);
        count = [count[0] + 1, count[1] + before, count[2] + after];
        commands.entity(thing).insert(near);
        let Some(mesh) = mesh else { continue };
        // It goes where the thing goes, and is hidden with it.
        let mut simple = commands.spawn((
            Name::new(format!("{name} from afar")),
            Mesh3d(mesh.clone()),
            Transform::IDENTITY,
            far,
            // The distance is measured to the middle of these.
            bounds,
            NoAutoAabb,
            ChildOf(thing),
        ));
        if let Some(material) = material {
            simple.insert(material.clone());
        }
        if let Some(wall) = wall {
            simple.insert(wall.clone());
        }
        if no_shadow {
            simple.insert(NotShadowCaster);
        }
        if unshaded {
            simple.insert(NotShadowReceiver);
        }
    }
    let [things, before, after] = count;
    info!(
        "[afar] {things} things have a simple shape from {NEAR_M} m on: {after} triangles in \
         place of {before}"
    );
}

//! What is far away is drawn in fewer corners.
//!
//! The city is cut finely, down to the nails, and the renderer takes every corner of it again for
//! the eye, for the depth before it and for the shadows. Most of what one sees is more than a
//! hundred metres away, where a nail is a tenth of a pixel. So here, when all is built and in one
//! place for all of it, each large mesh gets a second shape, and no part of the mesh is nearer than
//! [`NEAR_M`] when that takes over. What the sun throws a shadow of follows the eye.
//!
//! Things lose what is too small to be seen (`form`), and the two shapes change places over the
//! same twenty metres, dot by dot. The ground keeps its form in larger pieces (`thin`), and
//! changes at once, for nobody sees that. Whoever builds the houses says himself what of them is
//! small (`MeshData::finely`).
//!
//! The walls of the houses are left as they are: they are large faces already, and a gap in them
//! would be seen. Only the rails of the terraces, of the same kind, are rods and boards. The
//! Lanthorn is left too, which one looks at from everywhere: it is cut a second time for far away,
//! with the same tools (`cathedral`). So is what glows, for that is small and seen at night from
//! far away. A shutter that opens for an arrest is seen to do so only near by.

#[cfg(test)]
mod dump;
mod form;
#[cfg(test)]
mod tests;
mod thin;

use super::{
    MeshData,
    gator::{Ground, LeftPlain, Walls},
};
use crate::start;
use bevy::{
    camera::{
        primitives::{Aabb, MeshAabb},
        visibility::{NoAutoAabb, VisibilityRange},
    },
    ecs::query::QueryData,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{
        Indices, MeshTag, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues,
        skinning::SkinnedMesh,
    },
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::ComputeTaskPool,
};
use form::Form;
use std::{cmp::Reverse, sync::OnceLock};

/// Nearer than this every part of a mesh is as it was built.
const NEAR_M: f32 = 120.0;
/// Over so many metres the simple shape takes over.
const CHANGE_M: f32 = 20.0;
/// A mesh of fewer triangles is left alone.
const LEAST: usize = 400;
/// Neither is it worth a second mesh if more than this part of them is left. Of the ground, which
/// looks the same in its larger pieces, more may be.
const WORTH: f32 = 0.7;
const GROUND_WORTH: f32 = 0.85;
/// Things with these in their names are left as they are: one looks at the church from everywhere,
/// and panes light up when it gets dark. The poles round its north tower are poles like any others.
const KEPT: [&str; 5] = ["Lanthorn", "Lantern", "lantern", "window", "glass"];
const NOT_KEPT: &str = "Lanthorn scaffold";
/// The dots go by the place of a thing and not by its middle. If that is further than this from
/// where it would have to be, the shapes change places at once and go by the middle. But what fades
/// out later on does so by the same dots, so there the change goes by the place as well, however far
/// that is. It only comes a little later.
const ASIDE_M: f32 = 10.0;

pub(super) fn install(app: &mut App) {
    if Fine::asked() == Fine::Everything {
        info!("[afar] CATHEDRAL_FINE_EVERYWHERE: all is drawn as finely far away as near by");
    } else {
        // Everything stands, and no mesh has left for the renderer yet.
        app.add_systems(PreUpdate, stand_in.run_if(run_once));
    }
}

/// For measuring only: what `CATHEDRAL_FINE_EVERYWHERE` has drawn as finely far away as near by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fine {
    Nothing,
    /// With 1.
    Everything,
    /// With 2: the ground, and the houses but for what the rule for all things makes of them. That
    /// is what came after the rest, so that each can be measured in the same program.
    GroundAndHouses,
    /// With 3: the stone of the Lanthorn and the poles round its north tower.
    Church,
}

impl Fine {
    fn of(asked: Option<&str>) -> Self {
        match asked {
            None => Self::Nothing,
            Some("2") => Self::GroundAndHouses,
            Some("3") => Self::Church,
            Some(_) => Self::Everything,
        }
    }

    fn asked() -> Self {
        static ASKED: OnceLock<Fine> = OnceLock::new();
        *ASKED.get_or_init(|| Self::of(std::env::var("CATHEDRAL_FINE_EVERYWHERE").ok().as_deref()))
    }
}

/// From where to where one sees a thing and the simple shape that it was given by hand, both
/// measured from where they stand. The second takes over at `change`, and nothing is left from
/// `gone` on. No range, no mesh: when all is to be fine, the first is seen everywhere.
#[allow(dead_code)] // The Wickmarket is about to ask for it.
pub(super) fn near_and_far(change: f32, gone: f32) -> [Option<VisibilityRange>; 2] {
    ranges(change, gone, Fine::asked() == Fine::Everything)
}

/// The same for the stone of the Lanthorn, which can be measured by itself.
pub(super) fn of_the_church(change: f32) -> [Option<VisibilityRange>; 2] {
    let fine = matches!(Fine::asked(), Fine::Everything | Fine::Church);
    ranges(change, f32::INFINITY, fine)
}

fn ranges(change: f32, gone: f32, fine: bool) -> [Option<VisibilityRange>; 2] {
    if fine {
        [Some(VisibilityRange::abrupt(0.0, f32::INFINITY)), None]
    } else {
        let far = (change < gone).then(|| VisibilityRange::abrupt(change, gone));
        [Some(VisibilityRange::abrupt(0.0, change.min(gone))), far]
    }
}

/// Which material does for this one from far away, and times what its colours are to be there. A picture is no
/// more than its colour then, and what has few faces is not worth a mesh of its own. It is the tint of the one
/// times its picture on average, by that of the other (`scripts/tally/tints.py`).
pub(super) fn dyed(kind: &str, into: &str) -> Option<[f32; 3]> {
    match (kind, into) {
        ("dark", "oak") => Some([0.674, 0.675, 0.666]),
        ("dark", "wall") => Some([0.267, 0.282, 0.344]),
        ("cut", "wall") => Some([1.177, 1.241, 1.332]),
        ("stone", "wall") => Some([0.122, 0.116, 0.116]),
        _ => None,
    }
}

/// What a thing looks like from far away, where its builder has said so. None is nothing at all.
#[derive(Component)]
pub(super) struct Shape(Option<Handle<Mesh>>);

impl Shape {
    pub(super) fn of(data: MeshData, meshes: &mut Assets<Mesh>) -> Self {
        Self((!data.is_empty()).then(|| meshes.add(data.into_mesh())))
    }
}

/// How a mesh is made simpler.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Cut {
    Things,
    Ground,
}

/// A mesh that needs a shape for far away: the one that its builder gave it, if any, or its own.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Source {
    mesh: AssetId<Mesh>,
    given: Option<Option<AssetId<Mesh>>>,
    cut: Cut,
}

/// What is left of it.
struct Afar {
    triangles: usize,
    /// None where nothing is.
    mesh: Option<Mesh>,
}

impl Afar {
    /// None if it had better stay as it is.
    fn of(source: Source, meshes: &Assets<Mesh>) -> Option<Self> {
        let worth = match source.cut {
            Cut::Things => WORTH,
            Cut::Ground => GROUND_WORTH,
        };
        let most = worth * triangles(meshes.get(source.mesh)?) as f32;
        let from = match source.given {
            None => meshes.get(source.mesh)?,
            Some(Some(given)) => meshes.get(given)?,
            Some(None) => {
                return Some(Self {
                    triangles: 0,
                    mesh: None,
                });
            }
        };
        let few = |count: &usize| *count as f32 <= most;
        let form = Self::form(from, source.cut).filter(|form| few(&form.triangles.len()));
        let Some(Form {
            corners,
            moved,
            triangles,
        }) = form
        else {
            let given = source.given.is_some().then(|| self::triangles(from));
            return Some(Self {
                triangles: given.filter(few)?,
                mesh: Some(from.clone()),
            });
        };
        let mut simple = Mesh::new(PrimitiveTopology::TriangleList, from.asset_usage);
        for (attribute, values) in from.try_attributes().ok()? {
            // A corner looks like one of the mesh, and may stand where another does.
            let place = usize::from(attribute.id == Mesh::ATTRIBUTE_POSITION.id);
            let corners = corners.iter().map(|corner| corner[place] as usize);
            let mut picked = picked(values, corners)?;
            if place == 1
                && let VertexAttributeValues::Float32x3(places) = &mut picked
            {
                for &(corner, at) in &moved {
                    places[corner as usize] = at.to_array();
                }
            }
            simple.insert_attribute(*attribute, picked);
        }
        let told = triangles.iter().flatten();
        // The same width as before, for the renderer keeps the two apart.
        simple.insert_indices(match from.try_indices().ok()? {
            Indices::U16(_) => Indices::U16(told.map(|&corner| corner as u16).collect()),
            Indices::U32(_) => Indices::U32(told.copied().collect()),
        });
        Some(Self {
            triangles: triangles.len(),
            mesh: (!triangles.is_empty()).then_some(simple),
        })
    }

    fn form(mesh: &Mesh, cut: Cut) -> Option<Form> {
        let told: Vec<u32> = mesh.try_indices().ok()?.iter().map(|k| k as u32).collect();
        let triangles: Vec<[u32; 3]> = told.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        if cut == Cut::Ground {
            return Some(thin::form(&thin::told(mesh)?, &triangles));
        }
        let read = |attribute: MeshVertexAttribute| match mesh.try_attribute(attribute) {
            Ok(VertexAttributeValues::Float32x3(all)) => {
                Some(all.iter().copied().map(Vec3::from).collect::<Vec<_>>())
            }
            _ => None,
        };
        let points = read(Mesh::ATTRIBUTE_POSITION)?;
        let normals = read(Mesh::ATTRIBUTE_NORMAL)?;
        Some(form::simple(&points, &normals, &triangles))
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
    cut: Cut,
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
    let fades = !gone.is_empty();
    let by_place = cut == Cut::Things && (fades || own < least + ASIDE_M);
    let start = NEAR_M + if by_place { own } else { least };
    let start = (start / 5.0).ceil() * 5.0;
    let margin = if by_place {
        start..start + CHANGE_M
    } else {
        start + CHANGE_M..start + CHANGE_M
    };
    // Dots that go by the wrong place would leave a gap between the two.
    let whole = by_place || !fades;
    let range = |start_margin, end_margin| VisibilityRange {
        start_margin,
        end_margin,
        use_aabb: !by_place,
    };
    (whole && margin.end <= gone.start)
        .then(|| [range(0.0..0.0, margin.clone()), range(margin, gone)])
}

/// Something that the city has built.
#[derive(QueryData)]
pub(super) struct Built {
    thing: Entity,
    name: &'static Name,
    mesh: &'static Mesh3d,
    /// What it is made of: one of these.
    plain: Option<&'static MeshMaterial3d<StandardMaterial>>,
    walls: Option<&'static MeshMaterial3d<Walls>>,
    ground: Option<&'static MeshMaterial3d<Ground>>,
    /// Which of the kinds of ground.
    tag: Option<&'static MeshTag>,
    /// The same things in a run that measures the city in its plain materials.
    left: Option<&'static LeftPlain>,
    place: &'static GlobalTransform,
    now: Option<&'static VisibilityRange>,
    given: Option<&'static Shape>,
    no_shadow: Has<NotShadowCaster>,
    unshaded: Has<NotShadowReceiver>,
}

impl BuiltItem<'_, '_> {
    /// How it is to be made simpler. None if it is one of those that stay as they are.
    fn cut(&self, materials: &Assets<StandardMaterial>, fine: Fine) -> Option<Cut> {
        let rail = self.name.starts_with("Terrace rail");
        match self.left {
            Some(LeftPlain::Ground) => return Some(Cut::Ground),
            Some(LeftPlain::Walls) => return rail.then_some(Cut::Things),
            None if self.ground.is_some() => return Some(Cut::Ground),
            None if self.walls.is_some() => return rail.then_some(Cut::Things),
            None => {}
        }
        let kept = KEPT.iter().any(|kept| self.name.contains(kept))
            && (fine == Fine::Church || !self.name.starts_with(NOT_KEPT));
        let plain = is_plain(materials.get(&self.plain?.0)?);
        (plain && !kept).then_some(Cut::Things)
    }

    fn source(&self, cut: Cut, fine: Fine) -> Source {
        let given = self.given.filter(|_| fine != Fine::GroundAndHouses);
        Source {
            mesh: self.mesh.0.id(),
            given: given.map(|shape| shape.0.as_ref().map(Handle::id)),
            cut,
        }
    }
}

pub(super) fn stand_in(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    built: Query<Built, Without<SkinnedMesh>>,
) {
    let fine = Fine::asked();
    let all = &*meshes;
    let mut things = Vec::new();
    for own in &built {
        if let Some(cut) = own.cut(&materials, fine)
            && (cut, fine) != (Cut::Ground, Fine::GroundAndHouses)
            && let Some(shape) = all.get(&own.mesh.0).filter(|mesh| triangles(mesh) >= LEAST)
            && let Some(bounds) = shape.compute_aabb()
            && let Some(ranges) = change(own.place, &bounds, own.now, cut)
        {
            things.push((own.thing, own.source(cut, fine), bounds, ranges));
        }
    }
    let sources: HashSet<Source> = things.iter().map(|(_, source, ..)| *source).collect();
    let mut sources: Vec<Source> = sources.into_iter().collect();
    // The longest first, or all would wait for one of them at the end.
    sources.sort_by_cached_key(|source| Reverse(all.get(source.mesh).map_or(0, triangles)));
    let simple = ComputeTaskPool::get().scope(|scope| {
        for &source in &sources {
            scope.spawn(async move { Afar::of(source, all) });
        }
    });
    let simple: HashMap<_, _> = sources
        .into_iter()
        .zip(simple)
        .filter_map(|(source, afar)| {
            let Afar { triangles, mesh } = afar?;
            Some((source, (triangles, mesh.map(|mesh| meshes.add(mesh)))))
        })
        .collect();

    let mut count = [0; 3];
    for (thing, source, bounds, [near, far]) in things {
        let (Some((after, mesh)), Ok(own)) = (simple.get(&source), built.get(thing)) else {
            continue;
        };
        let before = meshes.get(source.mesh).map_or(0, triangles);
        count = [count[0] + 1, count[1] + before, count[2] + after];
        // The shape that its builder gave it has done its work.
        commands.entity(thing).insert(near).remove::<Shape>();
        let Some(mesh) = mesh else { continue };
        // It goes where the thing goes, and is hidden with it.
        let mut simple = commands.spawn((
            Name::new(format!("{} from afar", own.name)),
            Mesh3d(mesh.clone()),
            Transform::IDENTITY,
            far,
            // The distance is measured to the middle of these.
            bounds,
            NoAutoAabb,
            ChildOf(thing),
        ));
        if let Some(plain) = own.plain {
            simple.insert(plain.clone());
        }
        if let Some(walls) = own.walls {
            simple.insert(walls.clone());
        }
        if let Some(ground) = own.ground {
            simple.insert(ground.clone());
        }
        if let Some(tag) = own.tag {
            simple.insert(tag.clone());
        }
        if own.no_shadow {
            simple.insert(NotShadowCaster);
        }
        if own.unshaded {
            simple.insert(NotShadowReceiver);
        }
    }
    let [things, before, after] = count;
    info!(
        "[afar] {things} things have a simple shape from {NEAR_M} m on: {after} triangles in \
         place of {before}. Drawn finely all the way: {fine:?}"
    );
    start::done("simple shapes");
}

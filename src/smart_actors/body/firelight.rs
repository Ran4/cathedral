//! Whoever is in the room of the Hungry Ox stands in the light of its fires and candles.
//!
//! The room carries its light in its corners (`city/hungry_ox.rs`), so the light that the camera has
//! for the shade of the whole city does not reach it. But it did reach the people there, and they
//! stood blue among the candles. The Lanthorn dims that light for all that one sees from within
//! (`weather/render.rs`). Here the street goes on in the doors, and one sees the people from there as
//! well. So it is each of them who leaves the sky outside: within, they and what they hold wear a
//! twin of their own material. It takes only that share of the sky that comes in at the doors to
//! where they stand, and what the part of the house that they are in throws back from all sides
//! (`city/hungry_ox/all_round.rs`). The candles, the hearth and the windows are lamps of the room.
//!
//! What lies about there and belongs to no body, such as a blanket, has the same light as [`Loose`].
//!
//! A twin is the same kind of material with other numbers and one more picture, so the renderer
//! needs no new pipeline for it.
use super::{at_work::Tool, figures::ClothesMaterial, *};
use crate::{
    city::hungry_ox::{
        self,
        all_round::{AllRound, Part},
    },
    ground::Land,
    smart_actors::{SmartActorSet, hands::ItemPropAssets},
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    // The house fills in the second one, where there is a house.
    app.init_resource::<Loose>()
        .init_resource::<AllRound>()
        .add_systems(PostUpdate, light_the_loose.after_ignore_deferred(SmartActorSet::Present));
    if hungry_ox::sky_goes_within() {
        return;
    }
    app.add_systems(
        PostUpdate,
        (light_those_within, light_their_tools.before(light_the_loose))
            .after_ignore_deferred(SmartActorSet::Present),
    );
}

/// How much of the sky is left to somebody, from the depth of the room to its doors.
pub(in crate::smart_actors) const SKY_LEFT: [f32; 5] = [0.03, 0.07, 0.15, 0.32, 0.65];
/// So often it is looked who is within. It is also the time that the renderer has to make a new
/// twin ready, for a mesh is not drawn while its material is not.
const EVERY_SECONDS: f32 = 0.12;

/// Somebody within, and the step in [`SKY_LEFT`] that they stand on.
#[derive(Component)]
struct Within(usize);

/// The material that a part of somebody has outside, while it wears a twin of that.
#[derive(Component)]
pub(crate) struct FireLit<M: Material>(Handle<M>);

/// A kind of material that somebody wears or holds.
trait Worn: Material {
    fn surface(&mut self) -> &mut StandardMaterial;

    /// Give back what comes from every side in its own colour, where that is known.
    fn glow(&mut self, all_round: Vec3, skin: bool);
}

impl Worn for StandardMaterial {
    fn surface(&mut self) -> &mut StandardMaterial {
        self
    }

    fn glow(&mut self, all_round: Vec3, skin: bool) {
        // A thing with a picture has its colours in its corners, and the glow has not. It would lie
        // on it like a mist.
        if skin || self.base_color_texture.is_none() {
            let own = self.base_color.to_linear().to_vec3();
            self.emissive = LinearRgba::from_vec3(all_round * own);
            self.emissive_texture = self.base_color_texture.clone();
        }
    }
}

impl Worn for ClothesMaterial {
    fn surface(&mut self) -> &mut StandardMaterial {
        &mut self.0.base
    }

    /// Its shader knows the colour of the cloth, and gives the glow that.
    fn glow(&mut self, all_round: Vec3, _: bool) {
        self.0.base.emissive = LinearRgba::from_vec3(all_round);
    }
}

/// Where somebody is: the step in [`SKY_LEFT`], the part of the house, and the light from every side there.
type Spot = (usize, Part, Vec3);

/// A twin, and whether it is one of skin.
struct Twin<M: Worn>(Handle<M>, bool);

/// The twins of one kind of material, by the first of them, the step and the part of the house.
struct Twins<M: Worn> {
    of: HashMap<(AssetId<M>, usize, Part), Twin<M>>,
    all: HashSet<AssetId<M>>,
    /// Those that were made this time.
    fresh: HashSet<AssetId<M>>,
}

impl<M: Worn> Default for Twins<M> {
    fn default() -> Self {
        Self {
            of: HashMap::new(),
            all: HashSet::new(),
            fresh: HashSet::new(),
        }
    }
}

impl<M: Worn> Twins<M> {
    /// The twin for a step. The first who asks has it made, and everybody wears it from the next time
    /// on. What shines of itself has none.
    fn of(
        &mut self,
        own: &Handle<M>,
        (step, part, all_round): Spot,
        materials: &mut Assets<M>,
        shade: &Handle<Image>,
        skin: impl Fn(AssetId<M>) -> bool,
    ) -> Option<Handle<M>> {
        if let Some(Twin(twin, _)) = self.of.get(&(own.id(), step, part)) {
            return (!self.fresh.contains(&twin.id())).then(|| twin.clone());
        }
        let mut twin = materials.get(own)?.clone();
        let surface = twin.surface();
        if surface.unlit || surface.emissive != LinearRgba::BLACK {
            return None;
        }
        surface.occlusion_texture = Some(shade.clone());
        let skin = skin(own.id());
        twin.glow(all_round, skin);
        let twin = materials.add(twin);
        self.all.insert(twin.id());
        self.fresh.insert(twin.id());
        self.of.insert((own.id(), step, part), Twin(twin, skin));
        None
    }

    /// Somebody has lit a candle there, or the sky is another one.
    fn light_anew(&self, materials: &mut Assets<M>, all: &AllRound) {
        for ((_, _, part), Twin(twin, skin)) in &self.of {
            if let Some(mut twin) = materials.get_mut(twin) {
                twin.glow(all.on(*part), *skin);
            }
        }
    }

    /// Put one part of somebody into its twin, or into its own material where there is no step.
    #[allow(clippy::too_many_arguments)]
    fn dress(
        &mut self,
        commands: &mut Commands,
        part: Entity,
        worn: &mut Mut<MeshMaterial3d<M>>,
        marked: Option<&FireLit<M>>,
        materials: &mut Assets<M>,
        light: Option<(Spot, &Handle<Image>)>,
        skin: impl Fn(AssetId<M>) -> bool,
    ) {
        // Somebody else may have given it another one meanwhile.
        let own = match marked {
            Some(marked) if self.all.contains(&worn.0.id()) => marked.0.clone(),
            _ => worn.0.clone(),
        };
        let Some((spot, shade)) = light else {
            if marked.is_some() {
                worn.set_if_neq(MeshMaterial3d(own));
                commands.entity(part).try_remove::<FireLit<M>>();
            }
            return;
        };
        if let Some(twin) = self.of(&own, spot, materials, shade, skin) {
            worn.set_if_neq(MeshMaterial3d(twin));
            if marked.is_none_or(|marked| marked.0 != own) {
                // A lantern may be put out in this very frame.
                commands.entity(part).try_insert(FireLit(own));
            }
        }
    }
}

/// The step for a share of the sky. Who stands between two keeps the one they had.
fn step_for(sky: f32, last: Option<usize>) -> usize {
    let [first, .., end] = SKY_LEFT;
    let steps = SKY_LEFT.len() - 1;
    let place = (sky.max(first) / first).ln() / (end / first).ln() * steps as f32;
    match last {
        Some(last) if (place - last as f32).abs() < 0.7 => last,
        _ => (place.round() as usize).min(steps),
    }
}

/// A picture of a single point: how much of the light from all around comes to a surface.
pub(in crate::smart_actors) fn shade(left: f32) -> Image {
    let left = (left * 255.0).round() as u8;
    Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[left, left, left, 255],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

#[derive(Default)]
struct Wardrobe {
    wait: f32,
    shades: Vec<Handle<Image>>,
    cloths: Twins<ClothesMaterial>,
    things: Twins<StandardMaterial>,
}

type Parts<'w, 's, M> =
    Query<'w, 's, (&'static mut MeshMaterial3d<M>, Option<&'static FireLit<M>>)>;

#[allow(clippy::too_many_arguments)]
fn light_those_within(
    mut commands: Commands,
    time: Res<Time>,
    mut wardrobe: Local<Wardrobe>,
    body: Option<Res<BodyAssets>>,
    images: Option<ResMut<Assets<Image>>>,
    clothes: Option<ResMut<Assets<ClothesMaterial>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    people: Query<(Entity, &Transform, Option<&Within>), With<ActorView>>,
    (land, all_round): (Land, Res<AllRound>),
    children: Query<&Children>,
    mut cloths: Parts<ClothesMaterial>,
    mut things: Parts<StandardMaterial>,
) {
    let (Some(body), Some(mut images), Some(mut clothes), Some(mut materials)) =
        (body, images, clothes, materials)
    else {
        return;
    };
    let wardrobe = &mut *wardrobe;
    if all_round.is_changed() {
        wardrobe.cloths.light_anew(&mut clothes, &all_round);
        wardrobe.things.light_anew(&mut materials, &all_round);
    }
    wardrobe.wait -= time.delta_secs();
    if wardrobe.wait > 0.0 {
        return;
    }
    wardrobe.wait = EVERY_SECONDS;
    wardrobe.cloths.fresh.clear();
    wardrobe.things.fresh.clear();
    if wardrobe.shades.is_empty() {
        wardrobe.shades = SKY_LEFT.map(|left| images.add(shade(left))).to_vec();
    }
    let skin = |id: AssetId<StandardMaterial>| {
        let mut sitters = body.portraits.iter();
        sitters.any(|sitter| sitter.face.id() == id || sitter.skin.id() == id)
    };
    for (root, at, within) in &people {
        let last = within.map(|within| within.0);
        let place = land.level(at.translation);
        let sky = hungry_ox::sky_within(place);
        let step = sky.map(|sky| step_for(sky, last));
        if step.is_none() && last.is_none() {
            continue;
        }
        if step != last {
            let mut somebody = commands.entity(root);
            match step {
                Some(step) => somebody.try_insert(Within(step)),
                None => somebody.try_remove::<Within>(),
            };
        }
        let light = step.zip(Part::of(place)).map(|(step, part)| ((step, part, all_round.on(part)), &wardrobe.shades[step]));
        for part in children.iter_descendants::<Children>(root) {
            if let Ok((mut worn, marked)) = cloths.get_mut(part) {
                wardrobe.cloths.dress(
                    &mut commands,
                    part,
                    &mut worn,
                    marked,
                    &mut clothes,
                    light,
                    |_| false,
                );
            }
            if let Ok((mut worn, marked)) = things.get_mut(part) {
                wardrobe.things.dress(
                    &mut commands,
                    part,
                    &mut worn,
                    marked,
                    &mut materials,
                    light,
                    skin,
                );
            }
        }
    }
}

/// What lies about in the house and belongs to no body: what it is made of, where it lies, and its colour from far off. Its own
/// colours are in its corners, and what shines of itself takes only one.
#[derive(Resource, Default)]
pub(in crate::smart_actors) struct Loose(Vec<(Handle<StandardMaterial>, Part, Vec3)>);

impl Loose {
    /// From now on it has the light of that part of the house. The material must not be one of something elsewhere.
    pub(in crate::smart_actors) fn lie(&mut self, stuff: Handle<StandardMaterial>, part: Part, colour: Vec3) {
        self.0.push((stuff, part, colour));
    }
}

fn light_the_loose(loose: Res<Loose>, all_round: Res<AllRound>, materials: Option<ResMut<Assets<StandardMaterial>>>) {
    if !loose.is_changed() && !all_round.is_changed() {
        return;
    }
    let Some(mut materials) = materials else { return };
    for (stuff, part, colour) in &loose.0 {
        if let Some(mut stuff) = materials.get_mut(stuff) {
            stuff.emissive = LinearRgba::from_vec3(all_round.on(*part) * *colour);
            // The grain of the wood and the weave are in the picture.
            if stuff.emissive_texture != stuff.base_color_texture {
                stuff.emissive_texture = stuff.base_color_texture.clone();
            }
        }
    }
}

/// What somebody plays, stirs or chops with lies at the work and is no part of who has it in hand
/// (`at_work.rs`). Without this it kept the sky, and a fiddle was blue beside the sleeve that
/// bowed it.
///
/// The work never goes to another room, so this is done once, when the tool is laid there.
fn light_their_tools(
    mut lit: Local<HashMap<(&'static str, usize, Part), Handle<StandardMaterial>>>,
    props: Option<Res<ItemPropAssets>>,
    mut loose: ResMut<Loose>,
    images: Option<ResMut<Assets<Image>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut tools: Query<(&Tool, &mut MeshMaterial3d<StandardMaterial>), Added<Tool>>,
) {
    let (Some(props), Some(mut images), Some(mut materials)) = (props, images, materials) else {
        return;
    };
    for (tool, mut drawn) in &mut tools {
        let Some((sky, part)) = hungry_ox::sky_within(tool.at).zip(Part::of(tool.at)) else {
            continue;
        };
        let step = step_for(sky, None);
        let of_the_room = lit.entry((tool.key, step, part)).or_insert_with(|| {
            let own = materials.get(&drawn.0).cloned().unwrap_or_default();
            let of_the_room = materials.add(StandardMaterial {
                occlusion_texture: Some(images.add(shade(SKY_LEFT[step]))),
                ..own
            });
            loose.lie(of_the_room.clone(), part, props.colour(tool.key));
            of_the_room
        });
        drawn.0 = of_the_room.clone();
    }
}

/// The colour of a mesh from far off, whose colours are in its corners.
pub(in crate::smart_actors) fn colour(mesh: &Mesh) -> Vec3 {
    let (Some(VertexAttributeValues::Float32x3(at)), Some(VertexAttributeValues::Float32x4(colours)), Some(faces)) =
        (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_COLOR), mesh.indices())
    else {
        return Vec3::ONE;
    };
    let corners: Vec<usize> = faces.iter().collect();
    let faces = corners.chunks_exact(3).map(|face| {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(at[face[k]]));
        let own: Vec3 = face.iter().map(|&k| Vec4::from(colours[k]).xyz() / 3.0).sum();
        ((b - a).cross(c - a).length(), own)
    });
    let (all, sum) = faces.fold((0.0, Vec3::ZERO), |(all, sum), (by, own)| (all + by, sum + own * by));
    sum / all.max(1e-9)
}

//! Whoever is in the room of the Hungry Ox stands in the light of its fires and candles.
//!
//! The room carries its light in its corners (`city/hungry_ox.rs`), so the light that the camera has
//! for the shade of the whole city does not reach it. But it did reach the people there, and they
//! stood blue among the candles. The Lanthorn dims that light for all that one sees from within
//! (`weather/render.rs`). Here the street goes on in the doors, and one sees the people from there as
//! well. So it is each of them who leaves the sky outside: within, they and what they hold wear a
//! twin of their own material. It takes only that share of the sky that comes in at the doors to
//! where they stand, and a little of the glow of the room from all sides. The candles and the hearth
//! are lamps of the room.
//!
//! A twin is the same kind of material with other numbers and one more picture, so the renderer
//! needs no new pipeline for it.
use super::{at_work::Tool, figures::ClothesMaterial, *};
use crate::{
    city::hungry_ox,
    ground::Land,
    smart_actors::{SmartActorSet, hands::ItemPropAssets},
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    if hungry_ox::sky_goes_within() {
        return;
    }
    app.add_systems(
        PostUpdate,
        (light_those_within, light_their_tools).after_ignore_deferred(SmartActorSet::Present),
    );
}

/// How much of the sky is left to somebody, from the depth of the room to its doors.
const SKY_LEFT: [f32; 5] = [0.03, 0.07, 0.15, 0.32, 0.65];
/// What the room throws back on a white wall from every side, as the camera has it. The lamps come
/// on top of it. Worked out from the lights that `scripts/hungry_ox/bake.py` has.
const GLOW: Vec3 = Vec3::new(0.240, 0.175, 0.110);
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

    /// Give back the glow of the room in its own colour, where that is known.
    fn glow(&mut self, skin: bool);
}

impl Worn for StandardMaterial {
    fn surface(&mut self) -> &mut StandardMaterial {
        self
    }

    fn glow(&mut self, skin: bool) {
        // A thing with a picture has its colours in its corners, and the glow has not. It would lie
        // on it like a mist.
        if skin || self.base_color_texture.is_none() {
            let own = self.base_color.to_linear().to_vec3();
            self.emissive = LinearRgba::from_vec3(GLOW * own);
            self.emissive_texture = self.base_color_texture.clone();
        }
    }
}

impl Worn for ClothesMaterial {
    fn surface(&mut self) -> &mut StandardMaterial {
        &mut self.0.base
    }

    /// Its shader knows the colour of the cloth, and gives the glow that.
    fn glow(&mut self, _: bool) {
        self.0.base.emissive = LinearRgba::from_vec3(GLOW);
    }
}

/// The twins of one kind of material, by the first of them and the step.
struct Twins<M: Worn> {
    of: HashMap<(AssetId<M>, usize), Handle<M>>,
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
        step: usize,
        materials: &mut Assets<M>,
        shade: &Handle<Image>,
        skin: impl Fn(AssetId<M>) -> bool,
    ) -> Option<Handle<M>> {
        if let Some(twin) = self.of.get(&(own.id(), step)) {
            return (!self.fresh.contains(&twin.id())).then(|| twin.clone());
        }
        let mut twin = materials.get(own)?.clone();
        let surface = twin.surface();
        if surface.unlit || surface.emissive != LinearRgba::BLACK {
            return None;
        }
        surface.occlusion_texture = Some(shade.clone());
        twin.glow(skin(own.id()));
        let twin = materials.add(twin);
        self.all.insert(twin.id());
        self.fresh.insert(twin.id());
        self.of.insert((own.id(), step), twin);
        None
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
        light: Option<(usize, &Handle<Image>)>,
        skin: impl Fn(AssetId<M>) -> bool,
    ) {
        // Somebody else may have given it another one meanwhile.
        let own = match marked {
            Some(marked) if self.all.contains(&worn.0.id()) => marked.0.clone(),
            _ => worn.0.clone(),
        };
        let Some((step, shade)) = light else {
            if marked.is_some() {
                worn.set_if_neq(MeshMaterial3d(own));
                commands.entity(part).try_remove::<FireLit<M>>();
            }
            return;
        };
        if let Some(twin) = self.of(&own, step, materials, shade, skin) {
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

/// What somebody plays, stirs or chops with lies at the work and is no part of who has it in hand
/// (`at_work.rs`). Without this it kept the sky, and a fiddle was blue beside the sleeve that
/// bowed it. It has its colours in its corners, where no glow can take them up, so it gives the glow
/// back in its colour as a whole.
///
/// The work never goes to another room, so this is done once, when the tool is laid there.
fn light_their_tools(
    mut lit: Local<HashMap<(&'static str, usize), Handle<StandardMaterial>>>,
    props: Option<Res<ItemPropAssets>>,
    images: Option<ResMut<Assets<Image>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut tools: Query<(&Tool, &mut MeshMaterial3d<StandardMaterial>), Added<Tool>>,
) {
    let (Some(props), Some(mut images), Some(mut materials)) = (props, images, materials) else {
        return;
    };
    for (tool, mut drawn) in &mut tools {
        let Some(sky) = hungry_ox::sky_within(tool.at) else {
            continue;
        };
        let step = step_for(sky, None);
        let of_the_room = lit.entry((tool.key, step)).or_insert_with(|| {
            let own = materials.get(&drawn.0).cloned().unwrap_or_default();
            materials.add(StandardMaterial {
                occlusion_texture: Some(images.add(shade(SKY_LEFT[step]))),
                emissive: LinearRgba::from_vec3(GLOW * props.colour(tool.key)),
                ..own
            })
        });
        drawn.0 = of_the_room.clone();
    }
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
    land: Land,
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
        let sky = hungry_ox::sky_within(land.level(at.translation));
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
        let light = step.map(|step| (step, &wardrobe.shades[step]));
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

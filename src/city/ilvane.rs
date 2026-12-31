//! The Ilvane Chapel, mortared shut since F.290, and the anchoress's cell in its north
//! wall. Whoever comes along the lane sees one high wall in which every arch has been
//! walled up, an iron cross, and one small opening with a light behind it.
//!
//! The two houses keep their places in the plan, and so do their nodes and solids at the
//! height of people. Their heights are counted from their own floors, and on the terraces
//! the chapel stands 0.7 m over the cell.

mod cell;
mod chapel;
mod courses;
mod lane;
pub(super) mod stone;
#[cfg(test)]
mod tests;
mod verses;

use super::{
    Building, CityMaterials, MeshData,
    cathedral::carve::{Span, Wall, lathe, weather},
    foundations::{FLOORS, TERRACED, column},
    maren,
    plan::{self, CityPlan},
    skinners, terrain_trial,
};
use crate::{
    controller::CollisionWorld,
    materials::{Layer, Over, OwnKinds, load_repeating_texture},
    weather::WeatherReactiveMaterials,
};
use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::vec2,
    pbr::MaterialExtension,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use stone::{Works, join, moss};

pub(super) const CHAPEL: &str = "named_ilvane_chapel";
pub(super) const CELL: &str = "named_anchorhold";
const FLAGS: &str = "Ilvane flags";
/// So many times their picture, the flags are nearly as light as the stone of the streets that
/// they lie beside, and never lighter than that in the sun.
const FLAGS_LIGHT: f32 = 1.3;
/// And so many times more of the light in the shade do they give back, by day and in the dark. The
/// streets do the same (`LIFT` and `lift_dark` in `street_ground.wgsl`), or one sees where the
/// flags end. In the dark they come up to the stone beyond them, and no further.
const LIFTED: [(&str, [f32; 2]); 1] = [(FLAGS, [1.8, 1.7])];
/// The lane has little sun. So many times lighter the walls in it come out as light as those in the
/// picture of the lore, measured in pictures from the game.
const LANE_LIGHT: [f32; 3] = [1.40, 1.43, 1.54];
/// The pictures of its two kinds of masonry, each with its relief.
pub(super) const ASHLAR: [&str; 2] = [
    "textures/ilvane_ashlar.ktx2",
    "textures/ilvane_ashlar_relief.ktx2",
];
pub(super) const RUBBLE: [&str; 2] = [
    "textures/ilvane_rubble.ktx2",
    "textures/ilvane_rubble_relief.ktx2",
];

/// These two are carved here. The builder of the ordinary houses leaves out their walls,
/// windows, doors and roofs, and still gives them their names and their solids.
pub(super) fn carves(id: &str) -> bool {
    id == CHAPEL || id == CELL
}

/// The walls of a house as they are seen from outside, one to an edge of its plan, with
/// the floor at 0.
fn walls(house: &Building) -> Vec<Wall> {
    let ring = &house.polygon;
    let edges = ring.iter().zip(ring.iter().cycle().skip(1));
    edges
        .map(|(a, b)| {
            let along = (Vec2::from_array(*b) - Vec2::from_array(*a)).normalize();
            let out = Vec3::new(along.y, 0., -along.x);
            Wall::new(Vec3::new(b[0], 0., b[1]), out)
        })
        .collect()
}

fn houses(plan: &CityPlan) -> [&Building; 2] {
    [CHAPEL, CELL].map(|id| {
        let mut all = plan.buildings.iter();
        all.find(|house| house.id == id).expect(id)
    })
}

/// Where the cat of Crookneck Lane has the last sun: on the stone on the tip of the west
/// gable, with the way it looks.
pub(super) fn tip(house: &Building) -> (Vec3, Vec2) {
    let west = walls(house)[2];
    (west.at(chapel::WIDE / 2., chapel::TIP, -0.6), west.out.xz())
}

/// The top of the one flue. The anchoress has a hearth, and the chapel is cold.
pub(super) fn flue(house: &Building) -> Vec3 {
    let [u, y, d] = cell::STACK;
    walls(house)[1].at((u[0] + u[1]) / 2., y[1] + 0.05, (d[0] + d[1]) / 2.)
}

/// How high the rain ends on the slates of the chapel and of the house of the cell, in the level city
/// or in the one that climbs. They lie as `roofs` in either file lays them, the sunk ridges too.
pub(crate) fn roof(x: f32, z: f32, climbs: bool) -> Option<f32> {
    /// Both houses with a little round them.
    const ROUND: Rect = Rect {
        min: vec2(103.0, -92.0),
        max: vec2(148.0, -37.0),
    };
    type Roofs = ([Wall; 2], [[f32; 2]; 2]);
    static KNOWN: std::sync::OnceLock<Roofs> = std::sync::OnceLock::new();
    let at = vec2(x, z);
    if !ROUND.contains(at) {
        return None;
    }
    let (fronts, floors) = KNOWN.get_or_init(|| {
        let plan = plan::load();
        let [chapel, cell] = houses(&plan).map(walls);
        let floors = column(TERRACED, "floor", FLOORS);
        let floors = [CHAPEL, CELL].map(|id| floors[id] as f32);
        ([chapel[2], cell[1]], [[0.0; 2], floors])
    });
    let of = |wall: &Wall| {
        let from = at.extend(0.0).xzy() - wall.at(0.0, 0.0, 0.0);
        [from.dot(wall.along), from.dot(wall.out)]
    };
    let [floor, low] = floors[usize::from(climbs)];
    let chapel = chapel::over(of(&fronts[0])).map(|y| floor + y);
    let cell = cell::over(of(&fronts[1])).map(|y| low + y);
    chapel.into_iter().chain(cell).reduce(f32::max)
}

/// Both houses in one batch to a material, with the floor of the chapel at 0 and that of
/// the cell `step` higher.
fn carved(plan: &CityPlan, step: f32) -> Works {
    let [at_chapel, at_cell] = houses(plan).map(walls);
    let mut all = Works::new();
    chapel::build(&mut all, &at_chapel);
    let mut low = Works::new();
    cell::build(&mut low, &at_cell);
    brighten(&mut low.ashlar.mesh, LANE_LIGHT);
    brighten(&mut low.rubble.mesh, [1.18, 1.20, 1.28]);
    // Rain runs black from the eaves.
    for stone in [&mut all.ashlar, &mut all.rubble] {
        weather(&mut stone.mesh, &[chapel::LOW_EAVES, chapel::EAVES]);
        moss(&mut stone.mesh);
    }
    for stone in [&mut low.ashlar, &mut low.rubble] {
        weather(&mut stone.mesh, &[cell::STOREY[0], cell::EAVES]);
        moss(&mut stone.mesh);
    }
    for (all, low) in all.batches().into_iter().zip(low.batches()) {
        join(&mut all.mesh, std::mem::take(&mut low.mesh), step);
    }
    all
}

pub(super) fn brighten(mesh: &mut MeshData, by: [f32; 3]) {
    for colour in &mut mesh.colors {
        for (value, by) in colour.iter_mut().zip(by) {
            *value *= by;
        }
    }
}

/// One solid: its corners in the plan, and from where to where it stands.
pub(super) type Solid = ([[f32; 2]; 4], Span);

/// A box in front of a wall or behind it: along the wall, up and out of it.
pub(super) fn solid(w: &Wall, [u, y, d]: [Span; 3]) -> Solid {
    let corner = |u: f32, d: f32| w.at(u, 0., d).xz().to_array();
    let ring = [
        corner(u[0], d[0]),
        corner(u[1], d[0]),
        corner(u[1], d[1]),
        corner(u[0], d[1]),
    ];
    (ring, y)
}

/// What stands before the walls of the cell at the height of people. It is all within the
/// quarter of a metre by the wall that the walking net leaves free.
fn low_solids(plan: &CityPlan) -> Vec<Solid> {
    let cell = walls(houses(plan)[1]);
    let north = lane::LOW_SOLIDS.map(|part| solid(&cell[1], part));
    let east = lane::EAST_SOLIDS.map(|part| solid(&cell[0], part));
    north.into_iter().chain(east).collect()
}

/// All over the eaves of the two plain houses that the plan knows. Those of the chapel come
/// first.
fn high_solids(plan: &CityPlan) -> [Vec<Solid>; 2] {
    let [chapel, cell] = houses(plan).map(walls);
    let west = &chapel[2];
    let long = [-chapel::LONG, 0.];
    let half = chapel::WIDE / 2.;
    let nave = half - chapel::AISLE;
    // Roofs in steps, each inside the slates.
    let up = |from: f32, to: f32, y: Span| solid(west, [[half - from, half + to], y, long]);
    let rise = chapel::RIDGE - chapel::EAVES;
    let mut high = vec![up(nave, nave, [6., chapel::EAVES])];
    for (share, reach) in [(0.35, 0.65), (0.7, 0.3), (0.95, 0.05)] {
        let y = [chapel::EAVES, chapel::EAVES + rise * share];
        high.push(up(nave * reach, nave * reach, y));
    }
    for (inset, top) in [(2.8, 7.6), (5.6, 8.5)] {
        let reach = half - inset;
        high.push(up(reach, reach, [6., top]));
    }
    let north = &cell[1];
    let mut low = Vec::new();
    let storey = [cell::LOW[0] - cell::JETTY, cell::LOW[1]];
    let floor = [cell::STOREY[0] - 0.1, cell::STOREY[1]];
    low.push(solid(north, [cell::LOW, [3., floor[0]], [-6., 0.]]));
    low.push(solid(north, [storey, floor, [-6., cell::JETTY]]));
    let back = [cell::WING_BACK, 0.];
    low.push(solid(north, [cell::WING, [3., cell::EAVES], back]));
    let half = (cell::WING[1] - cell::WING[0]) / 2.;
    for (share, reach) in [(0.35, 0.65), (0.7, 0.3), (0.95, 0.05)] {
        let u = [cell::MIDDLE - half * reach, cell::MIDDLE + half * reach];
        let top = cell::EAVES + (cell::RIDGE - cell::EAVES) * share;
        low.push(solid(north, [u, [cell::EAVES, top], back]));
    }
    low.push(solid(
        north,
        [cell::SHED, [3., cell::SHED_EAVES], [-6., 0.]],
    ));
    let ridge = cell::SHED_RIDGE - 0.6;
    low.push(solid(north, [cell::SHED, [3., ridge], [-4.8, -3.6]]));
    [high, low]
}

/// The pictures that `scripts/generate_ilvane_stone.py` makes, with what they lie on.
struct Stuff {
    ashlar: Handle<StandardMaterial>,
    rubble: Handle<StandardMaterial>,
    /// The rubble of the cell, where no sky is.
    room: Handle<StandardMaterial>,
    flags: Handle<StandardMaterial>,
    growth: Handle<StandardMaterial>,
    soot: Handle<StandardMaterial>,
    /// The strokes round the squint. `scripts/generate_ilvane_verses.py` cuts them.
    verses: Handle<StandardMaterial>,
}

/// A picture of numbers and not of colours: a relief, or how wet the flags are.
fn table(assets: &AssetServer, path: &'static str) -> Option<Handle<Image>> {
    let load = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler
                .set_address_mode(ImageAddressMode::Repeat)
                .set_anisotropic_filter(8);
            settings.sampler = ImageSampler::Descriptor(sampler);
        });
    Some(load.load(path))
}

/// Old stone with a relief.
pub(super) fn masonry(assets: &AssetServer, [face, relief]: [&'static str; 2]) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(load_repeating_texture(assets, face)),
        normal_map_texture: table(assets, relief),
        perceptual_roughness: 0.94,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// The wet flags of the lane. Those in Skinners' Court are the same.
pub(super) fn flagstones(assets: &AssetServer) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgb(FLAGS_LIGHT, FLAGS_LIGHT, FLAGS_LIGHT),
        perceptual_roughness: 1.,
        metallic_roughness_texture: table(assets, "textures/ilvane_flags_wet.ktx2"),
        reflectance: 0.15,
        ..masonry(
            assets,
            [
                "textures/ilvane_flags.ktx2",
                "textures/ilvane_flags_relief.ktx2",
            ],
        )
    }
}

impl Stuff {
    fn new(assets: &AssetServer, materials: &mut Assets<StandardMaterial>) -> Self {
        let picture = |path: &'static str| Some(load_repeating_texture(assets, path));
        let rubble = masonry(assets, RUBBLE);
        Self {
            ashlar: materials.add(masonry(assets, ASHLAR)),
            // As in the Lanthorn: the light of the sky knows of no roof.
            room: materials.add(StandardMaterial {
                occlusion_texture: picture("textures/indoors_shade.png"),
                reflectance: 0.,
                ..rubble.clone()
            }),
            rubble: materials.add(rubble),
            flags: materials.add(flagstones(assets)),
            growth: materials.add(StandardMaterial {
                base_color_texture: picture("textures/ilvane_growth.ktx2"),
                perceptual_roughness: 0.95,
                reflectance: 0.1,
                alpha_mode: AlphaMode::Mask(0.5),
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            soot: materials.add(StandardMaterial {
                base_color_texture: picture("textures/lanthorn_soot.ktx2"),
                perceptual_roughness: 1.,
                reflectance: 0.1,
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            verses: materials.add(StandardMaterial {
                base_color_texture: picture("textures/ilvane_verses.ktx2"),
                normal_map_texture: table(assets, "textures/ilvane_verses_relief.ktx2"),
                perceptual_roughness: 0.94,
                reflectance: 0.2,
                alpha_mode: AlphaMode::Blend,
                ..default()
            }),
        }
    }
}

/// A mesh for a material with a relief.
pub(super) fn embossed(data: MeshData) -> Mesh {
    let mesh = data.into_mesh().with_generated_tangents();
    mesh.expect("every corner has its place on the picture")
}

/// The walking net is baked from the solids of `build_city`, less a margin round each. These
/// stand in that margin already, so they come afterwards and leave the net as it is.
pub(super) fn stand(
    mut collision_world: ResMut<CollisionWorld>,
    trial: Option<Res<terrain_trial::View>>,
) {
    let floor = trial.map_or(0., |view| view.town_lift(CELL));
    for (ring, y) in low_solids(&plan::load()) {
        collision_world.add_convex_prism(&ring, y[0] + floor, y[1] + floor);
    }
}

/// The flags as they are drawn, with `ilvane_flags.wgsl` over the plain stone, and what lies in
/// the shade elsewhere.
type Flags = Over<Shaded>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[data(100, ShadedNumbers, binding_array(111))]
#[bindless(index_table(range(100..101), binding(110)))]
pub(super) struct Shaded {
    /// How many times the light of the shade they give back: by day, and then in the dark.
    lift: Vec4,
}

/// `Shaded` in the shader.
#[derive(ShaderType)]
struct ShadedNumbers {
    lift: Vec4,
}

impl From<&Shaded> for ShadedNumbers {
    fn from(own: &Shaded) -> Self {
        Self { lift: own.lift }
    }
}

impl MaterialExtension for Shaded {
    fn fragment_shader() -> ShaderRef {
        "shaders/ilvane_flags.wgsl".into()
    }
}

impl Layer for Shaded {}

/// The plain stone under the flags, which is the one that the weather knows.
#[derive(Component)]
struct Plain(Handle<StandardMaterial>);

pub(super) fn install(app: &mut App) {
    let kinds = OwnKinds::asked();
    if kinds != OwnKinds::Unknown {
        app.add_plugins(MaterialPlugin::<Flags>::default());
    }
    if kinds == OwnKinds::Worn {
        app.add_systems(Update, mirror);
    }
}

/// What would be black in the shade gets a material of its own: the flags here and in Skinners'
/// Court, and the churchyard of Saint Maren's. The flags are wet in any weather too. By day the
/// pools show the sky, and by night there is none for them to show.
pub(super) fn wet(
    mut commands: Commands,
    mut weather: ResMut<WeatherReactiveMaterials>,
    materials: Res<Assets<StandardMaterial>>,
    mut flags: ResMut<Assets<Flags>>,
    batches: Query<(Entity, &Name, &MeshMaterial3d<StandardMaterial>)>,
) {
    for (batch, name, stone) in &batches {
        let mut lifted = LIFTED.iter().chain(&maren::LIFTED).chain(&skinners::LIFTED);
        let Some((_, [day, dark])) = lifted.find(|(lies, _)| name.as_str() == *lies) else {
            continue;
        };
        let Some(base) = materials.get(&stone.0) else {
            continue;
        };
        if [FLAGS, skinners::FLAGS].contains(&name.as_str()) {
            weather.mirror_by_day(&materials, &stone.0);
        }
        let own = flags.add(Flags::new(
            base.clone(),
            Shaded {
                lift: Vec4::new(*day, *dark, 0., 0.),
            },
        ));
        commands
            .entity(batch)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((MeshMaterial3d(own), Plain(stone.0.clone())));
    }
}

/// Hands on what the weather has told the plain stone. It moves in steps, a few times an hour.
fn mirror(
    materials: Res<Assets<StandardMaterial>>,
    mut flags: ResMut<Assets<Flags>>,
    batches: Query<(&MeshMaterial3d<Flags>, &Plain)>,
) {
    for (own, plain) in &batches {
        let Some(told) = materials.get(&plain.0).map(|stone| stone.reflectance) else {
            continue;
        };
        if flags
            .get(&own.0)
            .is_some_and(|flags| flags.base.reflectance != told)
            && let Some(mut flags) = flags.get_mut(&own.0)
        {
            flags.base.reflectance = told;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    plan: &CityPlan,
    collision_world: &mut CollisionWorld,
    ground: &dyn Fn(Vec2) -> f32,
    lift: &dyn Fn(&str) -> f32,
) {
    let [floor, low] = [CHAPEL, CELL].map(lift);
    for (all, floor) in high_solids(plan).into_iter().zip([floor, low]) {
        for (ring, y) in all {
            collision_world.add_convex_prism(&ring, y[0] + floor, y[1] + floor);
        }
    }
    let stuff = Stuff::new(assets, materials);
    let mut works = carved(plan, low - floor);
    let [at_chapel, at_cell] = houses(plan).map(walls);
    let street = |at: Vec2| ground(at) - floor;
    let lane = lane::build(&at_cell, &at_chapel, &street);
    lane::basket(&mut works, &at_cell[1], &street);
    // They have the rain and the moss of the wall that they are cut in.
    let mut cut = cell::verses(&at_cell[1]).mesh;
    weather(&mut cut, &[cell::STOREY[0], cell::EAVES]);
    moss(&mut cut);
    let mut verses = MeshData::default();
    join(&mut verses, cut, low - floor);
    let place = Transform::from_xyz(0., floor, 0.);
    let relief = |part: MeshData| embossed(part);
    let plain = |part: MeshData| part.into_mesh();
    for (mesh, material, name, shadow) in [
        (
            relief(works.ashlar.mesh),
            &stuff.ashlar,
            "Ilvane ashlar",
            true,
        ),
        (
            relief(works.rubble.mesh),
            &stuff.rubble,
            "Ilvane rubble",
            true,
        ),
        (plain(works.wood.mesh), &city.timber, "Ilvane timber", true),
        (
            plain(works.plaster.mesh),
            &city.plaster,
            "Ilvane lime",
            true,
        ),
        (plain(works.slate.mesh), &city.slate, "Ilvane slates", true),
        (plain(works.iron.mesh), &city.iron, "Ilvane ironwork", false),
        (relief(works.room.mesh), &stuff.room, "Ilvane cell", false),
        (relief(lane.flags.mesh), &stuff.flags, FLAGS, false),
        (
            plain(lane.growth.mesh),
            &stuff.growth,
            "Ilvane leaves",
            false,
        ),
        (plain(works.soot.mesh), &stuff.soot, "Ilvane soot", false),
        (relief(verses), &stuff.verses, "Ilvane verses", false),
    ] {
        let mut batch = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
    }
    candle(commands, meshes, city, &at_cell[1], low);
}

/// It burns behind the squint by day and by night. No wall stops its light, so that ends
/// before it reaches the lane.
fn candle(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    north: &Wall,
    floor: f32,
) {
    let mut flame = super::cathedral::carve::Carving::new(1.);
    let rings = [[0., 0.], [0.011, 0.012], [0.009, 0.03], [0., 0.062]];
    lathe(&mut flame, Vec3::ZERO, &rings, 6);
    let [u, y, d] = cell::CANDLE;
    commands.spawn((
        Name::new("Ilvane candle"),
        Mesh3d(meshes.add(flame.mesh.into_mesh())),
        MeshMaterial3d(city.lantern_glass.clone()),
        NotShadowCaster,
        PointLight {
            color: Color::srgb(1., 0.62, 0.28),
            intensity: 420_000.,
            range: -d - 0.05,
            radius: 0.05,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(north.at(u, y + floor, d)),
    ));
}

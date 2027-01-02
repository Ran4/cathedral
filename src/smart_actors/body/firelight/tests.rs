use super::*;
use crate::smart_actors::hands::setup_item_prop_assets;
use bevy::time::TimeUpdateStrategy;
use cathedral_sim::round::{ox_staff, players};
use std::time::Duration;

/// By the post in the middle of the room, inside the door to the Cut, and in the Cut before it.
const DEEP: Vec3 = Vec3::new(-232.82, 0.91, -330.98);
const DOOR: Vec3 = Vec3::new(-227.42, 0.91, -331.25);
const OUTSIDE: Vec3 = Vec3::new(-224.83, 0.91, -331.48);

/// Somebody in a coat, with a face and a loaf in the hand.
struct Somebody {
    app: App,
    root: Entity,
    coat: Entity,
    head: Entity,
    loaf: Entity,
}

type Look = (Handle<ClothesMaterial>, [Handle<StandardMaterial>; 2]);

impl Somebody {
    fn at(place: Vec3) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<ClothesMaterial>()
            .init_resource::<AllRound>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                200,
            )))
            .add_systems(Startup, setup_body_assets)
            .add_systems(Update, light_those_within);
        app.update();
        let world = app.world_mut();
        let body = world.resource::<BodyAssets>();
        let cloth = body.clothes(&AppearanceSnapshot::default()).1;
        let face = MeshMaterial3d(body.portraits[0].face.clone());
        let brown = StandardMaterial {
            base_color: Color::linear_rgb(0.5, 0.3, 0.1),
            ..default()
        };
        let brown = MeshMaterial3d(world.resource_mut::<Assets<StandardMaterial>>().add(brown));
        let root = world
            .spawn((ActorView, Transform::from_translation(place)))
            .id();
        let coat = world.spawn((cloth, ChildOf(root))).id();
        let head = world.spawn((face, ChildOf(coat))).id();
        let loaf = world.spawn((brown, ChildOf(head))).id();
        Self {
            app,
            root,
            coat,
            head,
            loaf,
        }
    }

    fn walk(&mut self, place: Vec3) {
        let mut root = self.app.world_mut().entity_mut(self.root);
        root.insert(Transform::from_translation(place));
    }

    fn look(&self) -> Look {
        let world = self.app.world();
        let thing = |part: Entity| {
            let worn = world.get::<MeshMaterial3d<StandardMaterial>>(part);
            worn.unwrap().0.clone()
        };
        let cloth = world.get::<MeshMaterial3d<ClothesMaterial>>(self.coat);
        (
            cloth.unwrap().0.clone(),
            [thing(self.head), thing(self.loaf)],
        )
    }

    /// The coat, the face and the loaf as they are drawn.
    fn surfaces(&self) -> [StandardMaterial; 3] {
        let world = self.app.world();
        let (cloth, [face, loaf]) = self.look();
        let things = world.resource::<Assets<StandardMaterial>>();
        let cloth = world.resource::<Assets<ClothesMaterial>>().get(&cloth);
        [
            cloth.unwrap().0.base.clone(),
            things.get(&face).unwrap().clone(),
            things.get(&loaf).unwrap().clone(),
        ]
    }

    /// How much of the sky each of them takes.
    fn sky(&self) -> [f32; 3] {
        let images = self.app.world().resource::<Assets<Image>>();
        self.surfaces().map(|surface| {
            surface.occlusion_texture.map_or(1.0, |shade| {
                let data = images.get(&shade).unwrap().data.as_ref().unwrap();
                f32::from(data[0]) / 255.0
            })
        })
    }
}

/// Within, all that somebody is made of has the light of the room and hardly any of the sky, and at the
/// door more of it. Outside it is as it was.
#[test]
fn whoever_comes_in_leaves_the_sky_outside() {
    let mut one = Somebody::at(OUTSIDE);
    let own = one.look();
    one.app.update();
    assert_eq!(one.look(), own);
    let before = one.surfaces();

    // The renderer gets the time of a step to make the new ones ready.
    one.walk(DEEP);
    one.app.update();
    assert_eq!(one.look(), own);
    one.app.update();
    assert_ne!(one.look(), own);
    assert!(one.sky().iter().all(|&left| left < 0.1), "{:?}", one.sky());
    for (then, now) in before.iter().zip(one.surfaces()) {
        let warm = now.emissive;
        assert!(warm.red > warm.green && warm.green > warm.blue && warm.blue > 0.0);
        // With all else as it was there is no other pipeline either.
        assert_eq!(now.base_color, then.base_color);
        assert_eq!(now.base_color_texture, then.base_color_texture);
        assert_eq!(now.cull_mode, then.cull_mode);
        assert_eq!(now.alpha_mode, then.alpha_mode);
        assert_eq!(now.perceptual_roughness, then.perceptual_roughness);
    }
    // The loaf gives back what a loaf does.
    let [_, _, loaf] = one.surfaces();
    let taproom = one.app.world().resource::<AllRound>().on(Part::of(DEEP).unwrap());
    assert!((loaf.emissive.red / taproom.x - 0.5).abs() < 0.01);

    one.walk(DOOR);
    one.app.update();
    one.app.update();
    assert!(one.sky().iter().all(|&left| left > 0.3), "{:?}", one.sky());

    one.walk(OUTSIDE);
    one.app.update();
    assert_eq!(one.look(), own);
    let mut marked = one.app.world_mut().query::<&FireLit<StandardMaterial>>();
    assert_eq!(marked.iter(one.app.world()).count(), 0);
}

/// What somebody takes up in there is lit as they are, and what gets another material keeps that one.
#[test]
fn what_is_taken_up_within_is_lit_like_the_hand() {
    let mut one = Somebody::at(DEEP);
    one.app.update();
    one.app.update();
    let world = one.app.world_mut();
    let red = StandardMaterial::from(Color::linear_rgb(0.4, 0.0, 0.0));
    let red = world.resource_mut::<Assets<StandardMaterial>>().add(red);
    let apple = world.spawn((MeshMaterial3d(red.clone()), ChildOf(one.head)));
    let apple = apple.id();
    one.app
        .world_mut()
        .entity_mut(one.loaf)
        .insert(MeshMaterial3d(red.clone()));
    one.app.update();
    one.app.update();
    let [cup, loaf] = [apple, one.loaf].map(|part| {
        let worn = one
            .app
            .world()
            .get::<MeshMaterial3d<StandardMaterial>>(part);
        worn.unwrap().0.clone()
    });
    assert_eq!(cup, loaf);
    assert_ne!(cup, red);
    one.walk(OUTSIDE);
    one.app.update();
    assert_eq!(one.look().1[1], red);
}

/// The tools are no part of who uses them, and the instruments stood blue in the hands of the band. All
/// that is used in the house is lit as the sleeve beside it is, and in the street nothing changes.
#[test]
fn what_is_played_within_is_as_warm_as_who_plays_it() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<Loose>()
        .init_resource::<AllRound>()
        .add_systems(Startup, setup_item_prop_assets)
        .add_systems(Update, (light_their_tools, light_the_loose).chain());
    app.update();
    let lay = |app: &mut App, key, at| {
        let painted = app.world().resource::<ItemPropAssets>().painted.clone();
        let tool = app
            .world_mut()
            .spawn((Tool { key, at }, MeshMaterial3d(painted)));
        let tool = tool.id();
        app.update();
        let world = app.world();
        let drawn = world.get::<MeshMaterial3d<StandardMaterial>>(tool).unwrap();
        world
            .resource::<Assets<StandardMaterial>>()
            .get(drawn)
            .unwrap()
            .clone()
    };
    let outside = lay(&mut app, "work_hammer", OUTSIDE);
    assert!(outside.occlusion_texture.is_none() && outside.emissive == LinearRgba::BLACK);

    let mut within = 0;
    let places = players::PLACES.iter().chain(ox_staff::PLACES.iter());
    for place in places.filter(|place| hungry_ox::sky_within(place.at.as_vec3()).is_some()) {
        for key in super::super::at_work::tools(place).into_iter().flatten() {
            within += 1;
            let lit = lay(&mut app, key, place.at.as_vec3());
            let images = app.world().resource::<Assets<Image>>();
            let shade = images.get(lit.occlusion_texture.as_ref().unwrap()).unwrap();
            assert!(shade.data.as_ref().unwrap()[0] < 90, "{key}");
            // Its own colours, in the light of the room that it is in.
            let warm = lit.emissive.to_vec3();
            let part = Part::of(place.at.as_vec3()).expect("a part of the house");
            let world = app.world();
            let colour = world.resource::<ItemPropAssets>().colour(key);
            assert!(colour != Vec3::ONE && colour.min_element() > 0.0, "{key}: {colour}");
            assert!((warm - world.resource::<AllRound>().on(part) * colour).length() < 1e-6, "{key}: {warm}");
            assert!(warm.x > warm.z, "{key}: {warm}");
            assert_eq!(lit.emissive_texture, lit.base_color_texture);
            assert_eq!(lit.base_color_texture, outside.base_color_texture);
        }
    }
    assert!(within >= 7, "{within}");
}

/// Beside the bed of Gude Mere, over the floor of the house.
const BY_GUDES_BED: Vec3 = Vec3::new(-230.16, 4.81, -340.75);

/// Up there nobody glows but by a candle that burns, or by day, and the blanket has the same light as the face over it.
#[test]
fn a_sleeper_has_the_light_of_their_own_room() {
    let part = Part::of(BY_GUDES_BED).expect("her room");
    assert_ne!(Some(part), Part::of(DEEP));
    let mut one = Somebody::at(BY_GUDES_BED);
    one.app.init_resource::<Loose>().add_systems(Update, light_the_loose);
    let wool = Vec3::new(0.1, 0.2, 0.4);
    let world = one.app.world_mut();
    let blanket = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
    world.resource_mut::<Loose>().lie(blanket.clone(), part, wool);
    let mut under = |burning: f32, outside: Vec3| {
        one.app.insert_resource(AllRound::when(burning, outside));
        for _ in 0..3 {
            one.app.update();
        }
        let things = one.app.world().resource::<Assets<StandardMaterial>>();
        let blanket = things.get(&blanket).unwrap().emissive.to_vec3();
        (one.surfaces().map(|part| part.emissive.to_vec3()), blanket, one.look())
    };
    let (dark, blanket, look) = under(0.0, Vec3::ZERO);
    assert_eq!((dark, blanket), ([Vec3::ZERO; 3], Vec3::ZERO));
    // Nobody is dressed anew for it, for then they would not be drawn for a moment.
    let (lit, blanket, same) = under(1.0, Vec3::ZERO);
    assert_eq!(look, same);
    assert!(lit.iter().all(|light| light.x > light.y && light.y > light.z && light.z > 0.0), "{lit:?}");
    let all = AllRound::when(1.0, Vec3::ZERO).on(part);
    assert!((blanket - all * wool).length() < 1e-6, "{blanket}");
    let (day, blanket, _) = under(0.0, Vec3::new(0.4, 0.5, 0.6));
    assert!(day.iter().all(|light| light.min_element() > 0.0));
    assert!(blanket.z > blanket.x, "{blanket}");
}

/// A thing of two colours is from far off what most of it is.
#[test]
fn the_colour_of_a_thing_is_that_of_its_faces() {
    let quad = |wide: f32, colour: [f32; 4]| {
        Mesh::from(Rectangle::new(wide, 1.0)).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![colour; 4])
    };
    let mut both = quad(3.0, [0.4, 0.0, 0.0, 1.0]);
    both.merge(&quad(1.0, [0.0, 0.8, 0.0, 1.0])).unwrap();
    assert!((colour(&both) - Vec3::new(0.3, 0.2, 0.0)).length() < 1e-5);
}

#[test]
fn nobody_flickers_between_two_steps() {
    for (n, left) in SKY_LEFT.into_iter().enumerate() {
        assert_eq!(step_for(left, None), n);
    }
    let between = (SKY_LEFT[1] * SKY_LEFT[2]).sqrt();
    assert_eq!(step_for(between, Some(1)), 1);
    assert_eq!(step_for(between, Some(2)), 2);
    assert_eq!(step_for(0.0, Some(3)), 0);
    assert_eq!(step_for(1.0, None), SKY_LEFT.len() - 1);
}

/// The cloth gives the glow back in the colour that it is dyed.
#[test]
fn the_shader_gives_the_glow_the_colour_of_the_cloth() {
    let shader = include_str!("../../../../assets/shaders/clothes.wgsl");
    let dyed = shader.find("palette.colours[slot]").unwrap();
    let glow = shader
        .find("glow.rgb * pbr_input.material.base_color.rgb")
        .unwrap();
    assert!(dyed < glow && glow < shader.find("deferred_output(in").unwrap());
}

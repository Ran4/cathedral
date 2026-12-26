use super::*;
use bevy::time::TimeUpdateStrategy;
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
    assert!((loaf.emissive.red / GLOW.x - 0.5).abs() < 0.01);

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

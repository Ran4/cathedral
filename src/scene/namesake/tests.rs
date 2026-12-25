use super::*;
use bevy::{
    ecs::system::RunSystemOnce,
    math::vec3,
    render::{
        render_resource::TextureFormat,
        view::{ExtractedView, RenderShadowLodOrigin, RetainedViewEntity},
    },
};

/// Before the west front at seven in the morning, looking away from it. It is where people were
/// once seen without a shadow. The four shadow views of the sun stand here then, and the lamp
/// inside the west door there.
const EYE: Vec3 = vec3(0.0, 1.6, 96.6);
const SUN: [Vec3; 4] = [
    vec3(16.0, 9.0, 103.0),
    vec3(47.0, 24.0, 117.0),
    vec3(133.0, 65.0, 155.0),
    vec3(377.0, 182.0, 263.0),
];
const LAMP: Vec3 = vec3(0.0, 20.0, 50.0);

/// What stands round there, and from where to where it is drawn.
const THINGS: [(&str, Vec3, [f32; 2]); 6] = [
    // `crowd_fade` in `smart_actors/body.rs`, and `dog_fade` in `dogs.rs`.
    ("somebody", vec3(0.0, 1.0, 100.0), [0.0, 150.0]),
    ("a dog", vec3(-0.5, 0.5, 98.0), [0.0, 110.0]),
    // `city/market_stalls.rs`.
    ("the ware of a stall", vec3(10.0, 1.0, 137.0), [0.0, 85.0]),
    // `seen` in `city/monuments.rs`: the shape for the middle distance.
    ("the Dawn Bearer", vec3(-72.0, 10.0, 190.0), [62.0, 205.0]),
    // `range` in `city/fronts.rs`: the timber, and the simple form that takes over from it.
    ("timber", vec3(40.0, 5.0, 150.0), [0.0, 95.0]),
    ("simple timber", vec3(40.0, 5.0, 150.0), [85.0, f32::MAX]),
];

/// As the shader leaves things out (`mesh_preprocess.wgsl`).
fn drawn(place: Vec3, [from, to]: [f32; 2], eye: Vec3) -> bool {
    (from..to).contains(&place.distance(eye))
}

/// The world of the renderer, with the camera, the sun and the lamp.
struct Renderer {
    world: World,
    camera: Entity,
    sun: Entity,
    lamp: Entity,
}

fn number(raw: u32) -> Entity {
    Entity::from_raw_u32(raw).unwrap()
}

fn view(of: Entity, camera: Option<Entity>, index: usize, place: Vec3) -> ExtractedView {
    let camera = camera.map(MainEntity::from);
    ExtractedView {
        retained_view_entity: RetainedViewEntity::new(of.into(), camera, index as u32),
        clip_from_view: Mat4::IDENTITY,
        world_from_view: GlobalTransform::from_translation(place),
        clip_from_world: None,
        target_format: TextureFormat::Depth32Float,
        viewport: UVec4::new(0, 0, 4_096, 4_096),
        color_grading: default(),
        invert_culling: false,
    }
}

impl Renderer {
    /// `called` is the number of the camera in the main world.
    fn new(called: Entity) -> Self {
        let mut world = World::new();
        world.insert_resource(RenderShadowLodOrigin(EYE));
        let camera = world.spawn(view(called, None, 0, EYE)).id();
        let mut renderer = Self {
            camera,
            sun: world.spawn(DirectionalLightViewEntities::default()).id(),
            lamp: world.spawn(PointAndSpotLightViewEntities::default()).id(),
            world,
        };
        renderer.call(called);
        renderer
    }

    fn call(&mut self, called: Entity) {
        let camera = MainEntity::from(called);
        self.world.entity_mut(self.camera).insert(camera);
        self.prepare_lights();
    }

    /// What Bevy's own does with the views: a light that has none gets new ones, and all of them
    /// are told every frame where they stand.
    fn prepare_lights(&mut self) {
        let [camera, sun, lamp] = [self.camera, self.sun, self.lamp];
        let world = &mut self.world;
        let called = world.get::<MainEntity>(camera).unwrap().id();
        let had = world.get::<DirectionalLightViewEntities>(sun).unwrap();
        let had = had.get(&camera).cloned();
        let cascades = had.unwrap_or_else(|| SUN.map(|_| world.spawn_empty().id()).to_vec());
        for (index, (own, place)) in cascades.iter().zip(SUN).enumerate() {
            let view = view(number(9_001), Some(called), index, place);
            world.entity_mut(*own).insert(view);
        }
        let mut views = world.get_mut::<DirectionalLightViewEntities>(sun).unwrap();
        views.insert(camera, cascades);

        let had = world.get::<PointAndSpotLightViewEntities>(lamp).unwrap();
        let mut sides = had.to_vec();
        if sides.is_empty() {
            sides = (0..6).map(|_| world.spawn_empty().id()).collect();
        }
        for (index, own) in sides.iter().enumerate() {
            let view = view(number(9_002), None, index, LAMP);
            world.entity_mut(*own).insert(view);
        }
        let mut views = world
            .get_mut::<PointAndSpotLightViewEntities>(lamp)
            .unwrap();
        **views = sides;
    }

    fn cascades(&self) -> Vec<Entity> {
        let sun = self.world.get::<DirectionalLightViewEntities>(self.sun);
        sun.unwrap()[&self.camera].clone()
    }

    fn sides(&self) -> Vec<Entity> {
        let lamp = self.world.get::<PointAndSpotLightViewEntities>(self.lamp);
        lamp.unwrap().to_vec()
    }

    /// From where the distances are reckoned in a shadow view of the sun: what Bevy does in
    /// `prepare_view_uniforms` (bevy_render 0.19.0, `src/view/mod.rs`, lines 1082 to 1098), which
    /// cannot be run without a graphics card.
    fn reckoned_from(&self, shadow: Entity) -> Vec3 {
        let view = self.world.get::<ExtractedView>(shadow).unwrap();
        let camera = view.retained_view_entity.auxiliary_entity.id();
        match self.world.get::<ExtractedView>(camera) {
            Some(camera_view) => camera_view.world_from_view.translation(),
            None => self.world.resource::<RenderShadowLodOrigin>().0,
        }
    }

    /// What is drawn without its shadow in one of the four maps of the sun, or not drawn and
    /// casts one.
    fn wrong(&self) -> Vec<&'static str> {
        let maps = self
            .cascades()
            .into_iter()
            .map(|map| self.reckoned_from(map));
        let maps: Vec<Vec3> = maps.collect();
        let wrong = THINGS.iter().filter(|(_, place, range)| {
            let seen = drawn(*place, *range, EYE);
            maps.iter().any(|eye| drawn(*place, *range, *eye) != seen)
        });
        wrong.map(|(name, ..)| *name).collect()
    }

    fn part(&mut self) {
        self.world.run_system_once(part).unwrap();
        self.prepare_lights();
    }
}

/// The fault itself, and that it is gone: a shadow view of the sun is given the number of the
/// camera, and nothing near by is right in any of the four maps. Then it is made anew.
#[test]
fn all_that_is_drawn_casts_its_shadow_and_nothing_else_does() {
    let mut renderer = Renderer::new(number(500));
    assert!(renderer.wrong().is_empty(), "{:?}", renderer.wrong());
    let seen = THINGS.map(|(_, place, range)| drawn(place, range, EYE));
    assert_eq!(seen, [true, true, true, true, true, false]);

    assert_eq!(clash(&mut renderer.world), Some(true));
    renderer.prepare_lights();
    assert_eq!(renderer.cascades()[3], number(500));
    assert_eq!(renderer.wrong(), THINGS.map(|(name, ..)| name));
    for map in renderer.cascades() {
        assert_eq!(renderer.reckoned_from(map), SUN[3]);
    }

    renderer.part();
    assert!(!renderer.cascades().contains(&number(500)));
    assert!(renderer.wrong().is_empty(), "{:?}", renderer.wrong());
    for map in renderer.cascades() {
        assert_eq!(renderer.reckoned_from(map), EYE);
    }
}

/// Whichever view it is, only those of the same light are made anew, and the number never comes
/// back.
#[test]
fn no_shadow_view_keeps_the_number_of_the_camera() {
    for which in 0..10 {
        let mut renderer = Renderer::new(number(9_000));
        let before = [renderer.cascades(), renderer.sides()];
        let called = before.concat()[which];
        renderer.call(called);
        assert_ne!(renderer.reckoned_from(before[0][0]), EYE, "view {which}");
        renderer.part();
        let after = [renderer.cascades(), renderer.sides()];
        assert_eq!([after[0].len(), after[1].len()], [4, 6]);
        let kept = [after[0] == before[0], after[1] == before[1]];
        assert_eq!(kept, [which >= 4, which < 4]);
        assert!(!after.concat().contains(&called));
        assert!(renderer.wrong().is_empty(), "{:?}", renderer.wrong());
        for _ in 0..40 {
            assert_ne!(renderer.world.spawn_empty().id(), called);
        }
    }
}

#[test]
fn other_views_are_left_alone() {
    let mut renderer = Renderer::new(number(9_000));
    let before = [renderer.cascades(), renderer.sides()];
    renderer.part();
    assert_eq!([renderer.cascades(), renderer.sides()], before);
}

#[test]
fn the_lever_forces_it_with_and_without_the_cure() {
    let asked = [None, Some("1"), Some("stay")].map(Clash::of);
    assert_eq!(asked, [Clash::Never, Clash::Parted, Clash::Left]);
    // Where something else has the number there is nothing to force.
    let mut renderer = Renderer::new(number(9_000));
    let taken = renderer.world.spawn_empty().id();
    renderer.call(taken);
    let before = renderer.cascades();
    assert_eq!(clash(&mut renderer.world), Some(false));
    assert_eq!(renderer.cascades(), before);
    // Before the first light there is nothing either.
    assert_eq!(clash(&mut World::new()), None);
}

/// A newer Bevy may look for the camera in another way. Then `reckoned_from` is to be read
/// against it again, and perhaps none of this is needed any more.
#[test]
fn bevy_is_still_the_one_that_was_read() {
    let lock = include_str!("../../../Cargo.lock");
    assert!(lock.contains("name = \"bevy_render\"\nversion = \"0.19.0\""));
}

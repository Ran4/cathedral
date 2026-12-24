//! One turnout per visible road party. The sim owns the people and
//! cargo. The walking merchant's interpolated path pulls the whole rig.

#[path = "road_carts/horse.rs"]
mod horse;
#[path = "road_carts/team.rs"]
mod team;
#[path = "road_carts/wagon.rs"]
mod wagon;

use bevy::{
    image::ImageAddressMode, mesh::skinning::SkinnedMeshInverseBindposes, prelude::*,
};

use super::{
    actors::ActorView,
    animals::{self, Animal, JOINTS},
    model::{ActorId, RoadCartSnapshot, WorldMirror},
};
use crate::ground::Land;
use team::{RADIUS, TRACK, Team};
use wagon::Part;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct RoadCartView {
    pub party_id: String,
    load: Vec<cathedral_sim::CartLoadKind>,
}

impl RoadCartView {
    /// The authoritative cargo categories currently represented on this cart.
    /// Presentation layers may choose a matching wheel/load bed, but never
    /// mutate this projection.
    #[allow(
        dead_code,
        reason = "standalone road-cart integration harnesses do not include the soundscape consumer"
    )]
    pub(crate) fn load(&self) -> &[cathedral_sim::CartLoadKind] {
        &self.load
    }
}

/// Semantic marker on each cargo mesh. The cart remains presentation-only,
/// but keeping the category on the child makes the projection inspectable and
/// prevents its visual vocabulary drifting from the sim snapshot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadCartCargo(pub cathedral_sim::CartLoadKind);

#[derive(Resource)]
pub struct RoadCartAssets {
    /// Those of the wagon, in the order of `Part`.
    parts: [Handle<Mesh>; Part::ALL.len()],
    /// Timber, iron, rope and sacking. Each corner has its colour.
    stuff: Handle<StandardMaterial>,
    horse: Animal,
}

impl RoadCartAssets {
    fn seen(&self, part: Part) -> impl Bundle + use<> {
        (
            Mesh3d(self.parts[part as usize].clone()),
            MeshMaterial3d(self.stuff.clone()),
        )
    }
}

pub fn setup_road_cart_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    server: Option<Res<AssetServer>>,
) {
    let server = server.as_deref();
    let horse = Animal::new(
        animals::Kind::Horse,
        &mut meshes,
        &mut binds,
        &mut materials,
        server,
    );
    // The same picture as what people carry.
    let grain = server.map(|server| {
        let path = "textures/npc/things.ktx2".into();
        animals::picture(server, path, ImageAddressMode::Repeat)
    });
    commands.insert_resource(RoadCartAssets {
        parts: Part::ALL.map(|part| meshes.add(part.mesh())),
        stuff: materials.add(StandardMaterial {
            base_color_texture: grain,
            perceptual_roughness: 0.88,
            reflectance: 0.3,
            ..default()
        }),
        horse,
    });
}

#[derive(Component)]
pub(crate) struct CartRig {
    team: Team,
    cargo: Entity,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Joint {
    Wheel(usize, usize),
    Drawbar,
    Shafts,
    Body,
    Neck,
    Head,
    Jaw,
    Ear(usize),
    Tail,
    Switch,
    /// Left fore, right fore, left hind and right hind: the upper part, the lower, the hoof and the
    /// cannon between them.
    Leg(usize, usize),
}

/// Those of the horse, in the order in which `animals.rs` has them.
#[rustfmt::skip]
const HORSE: [Joint; JOINTS] = {
    use Joint::*;
    [
        Body, Neck, Head, Jaw, Ear(0), Ear(1), Tail, Switch,
        Leg(0, 0), Leg(0, 1), Leg(0, 2), Leg(0, 3),
        Leg(1, 0), Leg(1, 1), Leg(1, 2), Leg(1, 3),
        Leg(2, 0), Leg(2, 1), Leg(2, 2), Leg(2, 3),
        Leg(3, 0), Leg(3, 1), Leg(3, 2), Leg(3, 3),
    ]
};

#[derive(Component)]
pub(crate) struct CartPart {
    cart: Entity,
    pub joint: Joint,
}

// Spawn and update use the same poses. In particular a newly visible
// cart never spends its first frame with the horse inside the load.
struct Pose<'a> {
    team: &'a Team,
    horse: [Transform; JOINTS],
    shafts: Transform,
}

impl<'a> Pose<'a> {
    fn new(team: &'a Team, horse: &Animal, now: f32) -> Self {
        Self {
            team,
            horse: horse::pose(&horse.rest, team.phase, team.walk, now),
            shafts: team.horse_in_cart(),
        }
    }

    fn local(&self, joint: Joint) -> Transform {
        match joint {
            Joint::Wheel(side, axle) => {
                let x = [-TRACK, TRACK][side];
                let z = [-1., 1.][axle];
                Transform::from_xyz(x, RADIUS, z)
                    .with_rotation(Quat::from_rotation_x(self.team.roll[side]))
            }
            Joint::Drawbar => {
                let pin = Vec3::new(0., 0.68, -1.34);
                let tree = self.shafts.transform_point(horse::HITCH);
                Transform::from_translation(pin.midpoint(tree))
                    .looking_to(tree - pin, Vec3::Y)
                    .with_scale(Vec3::new(1., 1., pin.distance(tree)))
            }
            Joint::Shafts => self.shafts,
            bone => self.horse[HORSE.iter().position(|&own| own == bone).unwrap()],
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn reconcile_road_carts(
    mut commands: Commands,
    mirror: Res<WorldMirror>,
    assets: Res<RoadCartAssets>,
    time: Res<Time>,
    land: Land,
    leaders: Query<(&ActorId, &Transform), With<ActorView>>,
    mut carts: Query<(Entity, &mut RoadCartView, &mut CartRig, &mut Transform), Without<ActorView>>,
    mut parts: Query<(&CartPart, &mut Transform), (Without<ActorView>, Without<RoadCartView>)>,
) {
    // At most two carts. Don't hash the entire cast to find one merchant.
    let mut desired: Vec<_> = mirror.road_carts().collect();
    if desired.is_empty() && carts.is_empty() {
        return;
    }
    let find = |cart: &RoadCartSnapshot| {
        leaders
            .iter()
            .find(|(id, _)| **id == cart.leader_id)
            .map(|(_, t)| *t)
    };
    let now = time.elapsed_secs();
    let street = |plan| land.y(plan);
    for (entity, mut view, mut rig, mut transform) in &mut carts {
        let Some(index) = desired
            .iter()
            .position(|cart| cart.party_id == view.party_id)
        else {
            commands.entity(entity).despawn();
            continue;
        };
        let cart = desired.swap_remove(index);
        let Some(leader) = find(cart) else {
            commands.entity(entity).despawn();
            continue;
        };
        if view.load != cart.load {
            commands.entity(rig.cargo).despawn();
            rig.cargo = spawn_load(&mut commands, entity, &assets, cart);
            view.load.clone_from(&cart.load);
        }
        rig.team.follow(&leader, time.delta_secs(), &street);
        let pose = Pose::new(&rig.team, &assets.horse, now);
        transform.set_if_neq(rig.team.bed);
        for (part, mut local) in &mut parts {
            if part.cart == entity {
                local.set_if_neq(pose.local(part.joint));
            }
        }
    }
    for cart in desired {
        if let Some(leader) = find(cart) {
            spawn_cart(&mut commands, &assets, cart, &leader, now, &street);
        }
    }
}

fn spawn_cart(
    commands: &mut Commands,
    assets: &RoadCartAssets,
    cart: &RoadCartSnapshot,
    leader: &Transform,
    now: f32,
    street: &impl Fn(Vec2) -> f32,
) {
    let team = Team::new(leader, street);
    let root = commands
        .spawn((
            Name::new(format!("Road cart: {}", cart.party_id)),
            RoadCartView {
                party_id: cart.party_id.clone(),
                load: cart.load.clone(),
            },
            team.bed,
            Visibility::default(),
        ))
        .id();
    let cargo = spawn_load(commands, root, assets, cart);

    commands.spawn((ChildOf(root), Transform::default(), assets.seen(Part::Bed)));

    let pose = Pose::new(&team, &assets.horse, now);
    let mut part = |parent, joint, form| {
        commands
            .spawn((
                ChildOf(parent),
                CartPart { cart: root, joint },
                assets.seen(form),
                pose.local(joint),
            ))
            .id()
    };
    for side in 0..2 {
        for axle in 0..2 {
            part(root, Joint::Wheel(side, axle), Part::Wheel);
        }
    }
    part(root, Joint::Drawbar, Part::Bar);
    let shafts = part(root, Joint::Shafts, Part::Shafts);
    let joints = HORSE.map(|joint| {
        let bone = (ChildOf(shafts), CartPart { cart: root, joint }, pose.local(joint));
        commands.spawn(bone).id()
    });
    // The team of the Lantern Road has a grey.
    let coat = usize::from(cart.party_id.starts_with("lantern"));
    commands.spawn((
        ChildOf(shafts),
        Transform::default(),
        assets.horse.skin(coat, joints.to_vec()),
    ));
    commands.entity(root).insert(CartRig { team, cargo });
}

fn spawn_load(
    commands: &mut Commands,
    parent: Entity,
    assets: &RoadCartAssets,
    cart: &RoadCartSnapshot,
) -> Entity {
    use cathedral_sim::CartLoadKind;
    let rack = commands
        .spawn((ChildOf(parent), Transform::default(), Visibility::default()))
        .id();
    for &load in &cart.load {
        let pieces: &[Part] = match load {
            CartLoadKind::GrainSacks => &[Part::GrainLeft, Part::GrainRight],
            CartLoadKind::WoolBales => &[Part::Wool],
            CartLoadKind::ClothBolts => &[Part::Cloth],
        };
        for &piece in pieces {
            commands.spawn((
                ChildOf(rack),
                RoadCartCargo(load),
                Transform::default(),
                assets.seen(piece),
            ));
        }
    }
    rack
}

//! How the player's lantern is drawn: the lantern in the hand or on the ground, its light and the
//! shadows that it throws, the glow in the air round it and the drops that fall through it.
//!
//! [`super`] says in [`Picture`] what there is to see, and the systems here put it in its place. They
//! know nothing of the city, so a small scene can show the lantern as well as the game can.

use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};

use super::rig::{self, SCALE, WICK};
use crate::{
    map::rig as hands,
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Where {
    #[default]
    Away,
    /// `lean` is how it hangs, in the world, and `up` how far it has been raised, from 0 to 1.
    Held { lean: Quat, up: f32, sway: Vec3 },
    /// Out of the hand: it stands on the ground, or is on its way there or back. The `body` has the grip at its
    /// origin, and `settled` is how far its bow has fallen to the side.
    Loose { body: Transform, settled: f32 },
}

/// A lantern whose foot is at `at`.
pub fn standing(at: Vec3, yaw: f32) -> Transform {
    Transform::from_translation(at + Vec3::Y * rig::FOOT_M)
        .with_rotation(Quat::from_rotation_y(yaw))
}

/// What there is to see of the lantern in this frame.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Picture {
    pub place: Where,
    /// How much is still seen of an arm that has let go of it, from 0 to 1.
    pub arm: f32,
    /// The eye of the player, and how the player and the head are turned.
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// The ground under the player.
    pub ground: f32,
    /// From [`super::flame::Flame`].
    pub power: f32,
    pub ember: f32,
    pub colour: Color,
    pub shift: Vec3,
    /// How much of the arm's length there is room for, from 0 to 1, and how near the closest wall is to
    /// the wick, in metres. Only the light comes home from a wall. What one sees of the lantern is nearer
    /// than that.
    pub reach: f32,
    pub near: f32,
    /// How much of the light the face that one looks at leaves the eye, from 0 to 1.
    pub face: f32,
    /// How much a lantern is worth here: 1 at night, and next to nothing in the sun.
    pub dark: f32,
    /// How thick the air is, and how hard it rains on the lantern, from 0 to 1.
    pub fog: f32,
    pub rain: f32,
    /// How the drops are carried sideways, in metres a second.
    pub drift: Vec3,
}

impl Default for Picture {
    fn default() -> Self {
        Self {
            place: Where::Away,
            arm: 0.0,
            eye: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            ground: 0.0,
            power: 0.0,
            ember: 0.0,
            colour: Color::WHITE,
            shift: Vec3::ZERO,
            reach: 1.0,
            near: 9.0,
            face: 1.0,
            dark: 1.0,
            fog: 0.0,
            rain: 0.0,
            drift: Vec3::ZERO,
        }
    }
}

impl Picture {
    fn turned(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    fn held(&self) -> Option<rig::Held> {
        let (lean, up, sway) = match self.place {
            Where::Held { lean, up, sway } => (lean, up, sway),
            _ if self.arm > 0.0 => (Quat::IDENTITY, self.arm, Vec3::ZERO),
            _ => return None,
        };
        let turned = self.turned();
        Some(rig::held(
            self.pitch,
            turned.inverse() * lean * turned,
            up,
            sway,
        ))
    }

    /// The lantern in the hand, as big as it is and where it is, for one that leaves it.
    pub fn in_the_hand(&self) -> Option<Transform> {
        let held = self.held()?;
        Some(Transform::from_translation(self.eye).with_rotation(self.turned()) * held.lantern)
    }

    /// Where the wick is, in the world, when nothing is in the way of the arm.
    pub fn wick(&self) -> Option<Vec3> {
        match self.place {
            Where::Away => None,
            Where::Held { .. } => Some(self.in_the_hand()?.transform_point(WICK)),
            Where::Loose { body, .. } => Some(body.transform_point(WICK)),
        }
    }

    /// Where the light comes from.
    pub fn light_at(&self) -> Option<Vec3> {
        let wick = self.wick()?;
        let at = match self.place {
            Where::Held { .. } => self.eye + (wick - self.eye) * self.reach.max(rig::LEAST_REACH),
            _ => wick,
        };
        Some(at + self.turned() * self.shift)
    }

    fn lumens(&self) -> f32 {
        let dazzle = match self.place {
            Where::Held { .. } => rig::dazzle(self.near),
            Where::Loose { settled, .. } => {
                rig::dazzle(self.near) * 1.0_f32.lerp(rig::ON_THE_GROUND, settled)
            }
            Where::Away => 0.0,
        };
        rig::LUMENS * self.power * dazzle.min(self.face) * self.dark
    }
}

/// One of the two lanterns that are drawn: the one before the eye and the one on the ground.
struct Body {
    whole: Entity,
    bow: Entity,
    halo: Entity,
}

#[derive(Resource)]
pub struct Shown {
    held: Body,
    standing: Body,
    hand: Entity,
    sleeve: Entity,
    /// The light, what comes back of it, and the little one that shines on the hand.
    light: Entity,
    fill_light: Entity,
    near_light: Entity,
    shade: Entity,
    shield: Entity,
    cloak: Entity,
    drops: Handle<Mesh>,
    horn: Handle<StandardMaterial>,
    vents: Handle<StandardMaterial>,
    halo: Handle<StandardMaterial>,
}

impl Shown {
    /// Its lights, which are no fires to light it at.
    pub fn lights(&self) -> [Entity; 3] {
        [self.light, self.fill_light, self.near_light]
    }
}

/// Everything there is of the lantern, out of sight. What is held hangs under the `camera`.
#[allow(clippy::too_many_arguments)]
pub fn build(
    commands: &mut Commands,
    camera: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    skin: Handle<Image>,
    coat: Color,
    shadows: bool,
) -> Shown {
    let soft = images.add(rig::halo_image());
    let horn = materials.add(rig::horn_material(
        images.add(rig::horn_image()),
        images.add(rig::dull_horn_image()),
    ));
    let vents = materials.add(rig::vent_material());
    let halo = materials.add(rig::halo_material(soft));
    let (iron, leather) = (
        materials.add(rig::iron_material()),
        materials.add(rig::leather_material()),
    );
    let shapes = [
        (meshes.add(rig::frame_mesh()), iron.clone()),
        (meshes.add(rig::panes_mesh()), horn.clone()),
        (meshes.add(rig::vents_mesh()), vents.clone()),
    ];
    let (bow, grip) = (meshes.add(rig::bow_mesh()), meshes.add(rig::grip_mesh()));
    let plane = meshes.add(Rectangle::new(2.0, 2.0));

    let mut body = |name: &str| {
        let whole = commands
            .spawn((
                Name::new(format!("The player's lantern {name}")),
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        for (mesh, material) in &shapes {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
                ChildOf(whole),
            ));
        }
        let bow = commands
            .spawn((
                Mesh3d(bow.clone()),
                MeshMaterial3d(iron.clone()),
                NotShadowCaster,
                ChildOf(whole),
            ))
            .with_child((
                Mesh3d(grip.clone()),
                MeshMaterial3d(leather.clone()),
                NotShadowCaster,
            ))
            .id();
        let halo = commands
            .spawn((
                Name::new("The glow round the player's lantern"),
                Mesh3d(plane.clone()),
                MeshMaterial3d(halo.clone()),
                NotShadowCaster,
                NotShadowReceiver,
                Visibility::Hidden,
            ))
            .id();
        Body { whole, bow, halo }
    };
    let (held, standing) = (body("in the hand"), body("on the ground"));

    let skin = materials.add(hands::skin_material(skin));
    let cloth = materials.add(hands::cloth_material(coat));
    let hand = commands
        .spawn((
            Name::new("The hand with the lantern"),
            Mesh3d(meshes.add(rig::hand_mesh())),
            MeshMaterial3d(skin),
            rig::before_the_eye(),
        ))
        .id();
    let sleeve = commands
        .spawn((
            Name::new("The sleeve of it"),
            Mesh3d(meshes.add(hands::sleeve_mesh(false))),
            MeshMaterial3d(cloth),
            rig::before_the_eye(),
        ))
        .id();
    let near_light = commands
        .spawn((
            Name::new("The lantern on the hand"),
            PointLight {
                intensity: 0.0,
                range: rig::NEAR_RANGE_M,
                radius: 0.01,
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    for part in [held.whole, held.halo, hand, sleeve, near_light] {
        commands.entity(part).insert(ChildOf(camera));
    }

    let light = commands
        .spawn((
            Name::new("The light of the player's lantern"),
            rig::light(shadows),
            rig::sees(),
            Visibility::Hidden,
        ))
        .id();
    let fill_light = commands
        .spawn((
            Name::new("What comes back of the light of the player's lantern"),
            rig::fill_light(),
            Visibility::Hidden,
        ))
        .id();
    let unseen = materials.add(StandardMaterial::default());
    let mut only_shade = |name: &'static str, mesh: Mesh| {
        commands
            .spawn((
                Name::new(name),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(unseen.clone()),
                rig::only_for_the_light(),
                NoFrustumCulling,
                Visibility::Hidden,
            ))
            .id()
    };
    let shade = only_shade("What the lantern shades itself", rig::shade_mesh());
    let shield = only_shade("What keeps the lantern off the hand", rig::shield_mesh());
    let cloak = only_shade("The player before the lantern", rig::cloak_mesh());

    let drops = meshes.add(idle_batch_mesh());
    commands.spawn((
        Name::new("Drops in the light of the player's lantern"),
        Mesh3d(drops.clone()),
        MeshMaterial3d(materials.add(rig::drop_material())),
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));
    Shown {
        held,
        standing,
        hand,
        sleeve,
        light,
        fill_light,
        near_light,
        shade,
        shield,
        cloak,
        drops,
        horn,
        vents,
        halo,
    }
}

fn seen(yes: bool) -> Visibility {
    if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Puts everything where [`Picture`] has it. It runs when the camera has its place and before the places
/// of what hangs under it are told.
pub fn show(
    picture: Res<Picture>,
    shown: Option<Res<Shown>>,
    mut things: Query<(&mut Transform, &mut Visibility)>,
    mut lights: Query<&mut PointLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(shown) = shown else {
        return;
    };
    let mut put = |thing: Entity, place: Option<Transform>| {
        let Ok((mut at, mut visible)) = things.get_mut(thing) else {
            return;
        };
        let want = seen(place.is_some());
        if *visible != want {
            *visible = want;
        }
        if let Some(place) = place
            && *at != place
        {
            *at = place;
        }
    };
    let burns = picture.power > 0.001;
    let turned = picture.turned();
    let held = picture.held();
    let drawn = |pose: Transform| {
        let pose = rig::before_the_camera(pose, picture.pitch);
        Transform {
            translation: pose.translation * SCALE,
            scale: pose.scale * SCALE,
            ..pose
        }
    };
    let in_hand = held
        .as_ref()
        .filter(|_| matches!(picture.place, Where::Held { .. }));
    put(shown.held.whole, in_hand.map(|h| drawn(h.lantern)));
    put(shown.held.bow, Some(Transform::IDENTITY));
    put(shown.hand, held.as_ref().map(|h| drawn(h.hand)));
    put(shown.sleeve, held.as_ref().map(|h| drawn(h.sleeve)));

    let (loose, settled) = match picture.place {
        Where::Loose { body, settled } => (Some(body), settled),
        _ => (None, 0.0),
    };
    put(shown.standing.whole, loose);
    put(shown.standing.bow, Some(rig::bow_laid_down(settled)));

    // The glow in the air is a flat thing that faces the eye. It is drawn so much nearer that it does not
    // go into the ground that the lantern stands on.
    let (wide, glow) = rig::halo(picture.power * picture.dark, picture.fog, picture.rain);
    let wick = picture.wick();
    put(
        shown.held.halo,
        in_hand.filter(|_| burns).map(|h| {
            let place = rig::before_the_camera(
                Transform::from_translation(h.lantern.transform_point(WICK)),
                picture.pitch,
            );
            Transform::from_translation(place.translation * SCALE)
                .with_scale(Vec3::splat(wide * SCALE))
        }),
    );
    put(
        shown.standing.halo,
        loose.zip(wick).filter(|_| burns).map(|(_, wick)| {
            let off = wick - picture.eye;
            let nearer = 1.0 - (0.75 * wide / off.length().max(0.1)).min(0.6);
            Transform::from_translation(picture.eye + off * nearer)
                .with_rotation(turned * Quat::from_rotation_x(picture.pitch))
                .with_scale(Vec3::splat(wide * nearer))
        }),
    );

    let at = picture.light_at().filter(|_| burns);
    // In the sun it throws no light, and a lamp of no light has its six shadow maps drawn all the same.
    let shines = picture.dark > 0.0;
    let light = at.filter(|_| shines).map(Transform::from_translation);
    put(shown.light, light);
    put(shown.fill_light, light);
    put(
        shown.shade,
        at.map(|at| {
            let rotation = match picture.place {
                Where::Held { lean, .. } => lean * turned,
                Where::Loose { body, .. } => body.rotation,
                Where::Away => Quat::IDENTITY,
            };
            Transform::from_translation(at - turned * picture.shift).with_rotation(rotation)
        }),
    );
    let towards = at.zip(in_hand).map(|(at, held)| {
        let middle = held.lantern.transform_point(WICK * 0.4);
        let hand = picture.eye + turned * middle * SCALE;
        Transform::from_translation(at).with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            (hand - at).normalize_or(Vec3::Y),
        ))
    });
    put(shown.shield, towards);
    put(
        shown.cloak,
        at.filter(|_| settled > 0.5).map(|_| {
            Transform::from_xyz(picture.eye.x, picture.ground, picture.eye.z).with_rotation(turned)
        }),
    );
    put(
        shown.near_light,
        in_hand.filter(|_| burns && shines).map(|h| {
            let wick = h.lantern.transform_point(WICK + picture.shift);
            let place = rig::before_the_camera(Transform::from_translation(wick), picture.pitch);
            Transform::from_translation(place.translation * SCALE)
        }),
    );

    let mut shine = |light: Entity, lumens: f32| {
        if let Ok(mut light) = lights.get_mut(light)
            && (light.intensity != lumens || light.color != picture.colour)
        {
            light.intensity = lumens;
            light.color = picture.colour;
        }
    };
    shine(shown.light, picture.lumens());
    shine(shown.fill_light, picture.lumens() * rig::THROWN_BACK);
    shine(
        shown.near_light,
        rig::ON_THE_HAND * SCALE * SCALE * picture.power * picture.dark,
    );

    // By day the horn shines no more than a sheet of paper before a candle.
    let day = 0.35 + 0.65 * picture.dark;
    let mut glows = |material: &Handle<StandardMaterial>, colour: LinearRgba| {
        if materials
            .get(material)
            .is_some_and(|m| m.emissive != colour)
            && let Some(mut material) = materials.get_mut(material)
        {
            material.emissive = colour;
        }
    };
    let horn = rig::horn_glow(picture.power * day, picture.ember);
    glows(&shown.horn, horn);
    glows(&shown.vents, (horn * 1.1).with_alpha(1.0));
    let colour = Color::from((picture.colour.to_linear() * glow).with_alpha(1.0));
    if materials
        .get(&shown.halo)
        .is_some_and(|m| m.base_color != colour)
        && let Some(mut halo) = materials.get_mut(&shown.halo)
    {
        halo.base_color = colour;
    }
}

/// The drops that fall within a couple of metres of the flame catch its light.
pub fn drops(
    picture: Res<Picture>,
    shown: Option<Res<Shown>>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut batch: Local<BatchScratch>,
) {
    let Some(shown) = shown else {
        return;
    };
    let strong = picture.power * picture.dark;
    if let Some(flame) = picture.light_at()
        && picture.rain > 0.02
        && strong > 0.02
    {
        let colour = picture.colour.to_linear();
        for drop in falling(flame, picture.rain, picture.drift, time.elapsed_secs()) {
            let along = drop.along * 0.5;
            let away = drop.middle - picture.eye;
            // None so near the eye that it would be a rod.
            let light = drop.light * strong * ((away.length() - 0.45) * 2.5).clamp(0.0, 1.0);
            let aside =
                along.cross(away).normalize_or(Vec3::X) * (away.length() * 0.0009).max(0.0009);
            let first = batch.positions.len() as u32;
            for (corner, uv) in [
                (drop.middle - along - aside, [0.0, 1.0]),
                (drop.middle - along + aside, [1.0, 1.0]),
                (drop.middle + along + aside, [1.0, 0.0]),
                (drop.middle + along - aside, [0.0, 0.0]),
            ] {
                batch.positions.push(corner.to_array());
                batch.normals.push([0.0, 1.0, 0.0]);
                batch.uvs.push(uv);
                batch.colors.push([
                    colour.red * light,
                    colour.green * light,
                    colour.blue * light,
                    1.0,
                ]);
            }
            batch
                .indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
    write_batch_mesh_reusing(&mut meshes, &shown.drops, &mut batch);
}

struct Drop {
    middle: Vec3,
    along: Vec3,
    light: f32,
}

/// Half the breadth of the box of drops round the flame, and half its height.
const ROUND_M: Vec3 = Vec3::new(1.9, 1.35, 1.9);
const MOST_DROPS: f32 = 260.0;
const FALLS_M_S: f32 = 7.5;

/// The drops keep their places in the world when the lantern moves: those that come out of the box on one
/// side come in on the other.
fn falling(flame: Vec3, rain: f32, drift: Vec3, seconds: f32) -> impl Iterator<Item = Drop> {
    let share = |k: u32, salt: u32| {
        let mut h = k.wrapping_mul(0x9e37_79b1) ^ salt.wrapping_mul(0x85eb_ca77);
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
        (h ^ (h >> 13)) as f32 / u32::MAX as f32
    };
    let fall = drift - Vec3::Y * FALLS_M_S;
    let count = (MOST_DROPS * rain.clamp(0.0, 1.0).sqrt()) as u32;
    (0..count).map(move |k| {
        let size = ROUND_M * 2.0;
        let pace = 0.85 + 0.3 * share(k, 4);
        let at = Vec3::new(share(k, 1), share(k, 2), share(k, 3)) * size + fall * pace * seconds;
        let from = (at - flame + ROUND_M).rem_euclid(size) - ROUND_M;
        let edge = (from / ROUND_M).abs().max_element();
        let fade = ((1.0 - edge) * 5.0).clamp(0.0, 1.0);
        Drop {
            middle: flame + from,
            along: fall * pace * 0.016,
            light: 0.17 * fade / (from.length_squared() + 0.05),
        }
    })
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    fn night() -> Picture {
        Picture {
            place: Where::Held {
                lean: Quat::IDENTITY,
                up: 1.0,
                sway: Vec3::ZERO,
            },
            eye: Vec3::new(10.0, 1.56, -4.0),
            power: 1.0,
            ..default()
        }
    }

    #[test]
    fn the_light_is_an_arm_off_and_comes_home_at_a_wall() {
        let mut picture = night();
        let wick = picture.wick().unwrap();
        let away = wick - picture.eye;
        assert!((0.6..0.95).contains(&away.length()), "{away}");
        // Ahead, to the left and below the eye, whichever way the player is turned.
        assert!(away.z < -0.4 && away.x < -0.2 && away.y < -0.25, "{away}");
        picture.yaw = FRAC_PI_2;
        let away = picture.wick().unwrap() - picture.eye;
        assert!(away.x < -0.4 && away.z > 0.2, "{away}");

        for (reach, share) in [(0.8, 0.8), (0.1, rig::LEAST_REACH)] {
            picture.reach = reach;
            let near = picture.light_at().unwrap().distance(picture.eye);
            assert!((near / away.length() - share).abs() < 0.01, "{near}");
        }
        // Out of the hand it starts from where it was held.
        picture.reach = 1.0;
        let (body, wick) = (picture.in_the_hand().unwrap(), picture.wick().unwrap());
        picture.place = Where::Loose { body, settled: 0.0 };
        assert!(picture.wick().unwrap().distance(wick) < 1.0e-4);
        picture.place = Where::Away;
        assert!(picture.light_at().is_none());
    }

    #[test]
    fn a_lantern_that_hangs_askew_hangs_the_same_way_however_one_is_turned() {
        // The foot swings towards +X of the world.
        let lean = Quat::from_rotation_arc(Vec3::NEG_Y, Vec3::new(0.3, -1.0, 0.0).normalize());
        for yaw in [0.0, 1.0, 2.5, -2.0] {
            let picture = Picture { yaw, ..night() };
            let still = picture.wick().unwrap();
            let Where::Held { up, sway, .. } = picture.place else {
                unreachable!();
            };
            let askew = Picture {
                place: Where::Held { lean, up, sway },
                ..picture
            };
            let moved = askew.wick().unwrap() - still;
            assert!(moved.x > 0.05 && moved.z.abs() < 0.01, "{yaw}: {moved}");
        }
    }

    #[test]
    fn drops_stay_near_the_flame_and_are_brightest_there() {
        let flame = Vec3::new(120.0, 3.0, -240.0);
        let all: Vec<_> = falling(flame, 1.0, Vec3::X, 12.3).collect();
        assert!(all.len() > 200);
        for drop in &all {
            let from = drop.middle - flame;
            assert!(from.abs().cmple(ROUND_M + 1.0e-3).all(), "{from}");
            assert!(drop.light >= 0.0 && drop.light < 3.5);
            assert!(drop.light < 0.2 || from.length() < 1.0, "{from}");
        }
        assert!(falling(flame, 0.1, Vec3::ZERO, 0.0).count() < 100);
    }
}

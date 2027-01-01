//! The two oxen under the yoke on the Tallage. They stand there all day, chew the cud, listen and
//! keep the flies away. The yoke, the chain and the solids that one walks into are the square's own
//! (`scripts/tally/square.py`), and so is the place where the pair stands.

use bevy::{
    camera::visibility::VisibilityRange, mesh::skinning::SkinnedMeshInverseBindposes, prelude::*,
};
use std::f32::consts::{PI, TAU};

use super::animals::{
    Animal, BODY, EARS, HEAD, JAW, JOINTS, Kind, NECK, Pose, Rest, SWITCH, TAIL, now_and_then,
};
use crate::ground::Land;

/// The middle of the yoke's own frame, how far that is turned, and how high it stands on the setts.
const PAIR: Vec2 = Vec2::new(-223.6, 31.7);
const TURN: f32 = -25.0;
const UP: f32 = 0.02;

/// One ox: where it stands in that frame, how far it is turned in it, how low it holds its head and
/// how far it looks to the left.
#[derive(Component, Clone, Copy)]
struct Ox {
    at: Vec2,
    turn: f32,
    nod: f32,
    look: f32,
    /// They do nothing at the same time.
    ahead: f32,
    coat: usize,
}

const OXEN: [Ox; 2] = [
    Ox {
        at: Vec2::new(-0.65, 0.0),
        turn: 4.0,
        nod: 0.04,
        look: -0.16,
        ahead: 0.0,
        coat: 0,
    },
    Ox {
        at: Vec2::new(0.65, -0.04),
        turn: -3.0,
        nod: 0.30,
        look: 0.10,
        ahead: 17.3,
        coat: 1,
    },
];

#[derive(Component)]
struct Bones([Entity; JOINTS]);

#[derive(Resource)]
struct Resting(Rest);

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, lead_out)
        .add_systems(Update, chew.run_if(resource_exists::<Resting>));
}

impl Ox {
    fn place(&self, land: impl Fn(Vec2) -> f32) -> Transform {
        let frame = Quat::from_rotation_y(TURN.to_radians());
        let at = Vec3::new(PAIR.x, UP, PAIR.y) + frame * Vec3::new(self.at.x, 0.0, self.at.y);
        // The square has them look along Z, and the net faces the other way.
        Transform::from_translation(at + Vec3::Y * land(PAIR))
            .with_rotation(frame * Quat::from_rotation_y(self.turn.to_radians() + PI))
    }

    fn pose(&self, rest: &Rest, clock: f32) -> [Transform; JOINTS] {
        let mut pose = Pose::at_rest(rest);
        let clock = clock + self.ahead;
        let sinks = self.nod + 0.025 * (clock * 0.31).sin();
        let looks = self.look + 0.05 * (clock * 0.17).sin();
        // Its neck stays up under the yoke, so the head does nearly all of the bowing.
        let turned = |look: f32, bow: f32| {
            Quat::from_rotation_y(looks * look) * Quat::from_rotation_x(-sinks * bow)
        };
        pose.turn(NECK, BODY, turned(0.3, 0.1));
        pose.turn(HEAD, NECK, turned(0.7, 0.9));
        // Round and round to one side, and now and then it swallows and waits for the next.
        let chews = 1.0 - now_and_then(clock / 41.0, 0.12);
        let round = clock * TAU * 0.95;
        pose.turn(
            JAW,
            HEAD,
            Quat::from_rotation_y(0.045 * round.sin() * chews)
                * Quat::from_rotation_x(-0.035 * (1.0 - round.cos()) * chews),
        );
        for (side, ear) in EARS.into_iter().enumerate() {
            let out = [-1.0, 1.0][side];
            let flick =
                now_and_then(clock * [0.11, 0.15][side], 0.10) * (0.6 + 0.4 * (clock * 23.0).sin());
            pose.turn(
                ear,
                HEAD,
                Quat::from_rotation_z(out * 0.35 * flick)
                    * Quat::from_rotation_y(out * 0.4 * flick),
            );
        }
        let swish = |clock: f32| now_and_then(clock * 0.083, 0.30) * (clock * 3.1).sin();
        pose.turn(
            TAIL,
            BODY,
            Quat::from_rotation_z(0.03 * (clock * 0.9).sin() + 0.24 * swish(clock)),
        );
        pose.turn(
            SWITCH,
            TAIL,
            Quat::from_rotation_z(0.45 * swish(clock - 0.35)),
        );
        pose.joints
    }
}

fn lead_out(
    mut commands: Commands,
    land: Land,
    mut meshes: ResMut<Assets<Mesh>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Option<Res<AssetServer>>,
) {
    let animal = Animal::new(
        Kind::Ox,
        &mut meshes,
        &mut binds,
        &mut materials,
        server.as_deref(),
    );
    for ox in OXEN {
        let root = commands
            .spawn((
                Name::new("Tallage ox"),
                ox.place(|plan| land.y(plan)),
                Visibility::default(),
            ))
            .id();
        let bones = ox
            .pose(&animal.rest, 0.0)
            .map(|at| commands.spawn((ChildOf(root), at)).id());
        commands.spawn((
            ChildOf(root),
            ox,
            Bones(bones),
            Transform::default(),
            animal.skin(ox.coat, bones.to_vec()),
            // Gone where the haze has them, as the goods about them are.
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 190.0..220.0,
                use_aabb: false,
            },
        ));
    }
    commands.insert_resource(Resting(animal.rest));
}

/// Only while somebody could see it.
fn chew(
    time: Res<Time>,
    rest: Res<Resting>,
    oxen: Query<(&Ox, &Bones, &ViewVisibility)>,
    mut bones: Query<&mut Transform>,
) {
    for (ox, own, seen) in &oxen {
        if !seen.get() {
            continue;
        }
        for (bone, now) in own.0.into_iter().zip(ox.pose(&rest.0, time.elapsed_secs())) {
            if let Ok(mut at) = bones.get_mut(bone) {
                at.set_if_neq(now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smart_actors::animals::leg;

    /// They stand as the square has the yoke, on their feet, and their heads stay out of the street.
    #[test]
    fn the_oxen_stand_under_their_yoke_and_only_chew() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<SkinnedMeshInverseBindposes>>();
        install(&mut app);
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Ox>().iter(world).count(), 2);
        let rest = world.resource::<Resting>().0.clone();
        // The bar lies across both necks, 1.02 m before the middle of the frame.
        let frame = Quat::from_rotation_y(TURN.to_radians());
        let middle = Vec3::new(PAIR.x, UP, PAIR.y) + frame * Vec3::Z * 1.02;
        for ox in OXEN {
            let place = ox.place(|_| 7.0);
            assert!((place.translation.y - 7.0 - UP).abs() < 1e-5);
            let neck = place.transform_point(Vec3::NEG_Z * (1.02 - ox.at.y)) - Vec3::Y * 7.0;
            assert!(
                (neck.distance(middle) - 0.65).abs() < 0.08,
                "{neck} {middle}"
            );
            let mut jaws: Vec<Quat> = Vec::new();
            for k in 0..400 {
                let now = ox.pose(&rest, k as f32 * 0.173);
                for which in 0..4 {
                    for part in 0..4 {
                        let joint = leg(which, part);
                        assert_eq!(now[joint], Transform::from_translation(rest.joints[joint]));
                    }
                }
                assert!(now[JAW].translation.y > 0.8, "{}", now[JAW].translation);
                let open = now[HEAD].rotation.angle_between(now[JAW].rotation);
                assert!(open < 0.12, "{open}");
                jaws.push(now[HEAD].rotation.inverse() * now[JAW].rotation);
            }
            assert!(jaws.iter().any(|jaw| jaw.angle_between(jaws[0]) > 0.05));
        }
    }
}

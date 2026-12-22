//! A low, broad barrel, a long rooting face and a curled tail. Coordinates
//! are in metres above the road, facing -Z, as on the cart horse.
use super::super::dogs::geometry::{Section as S, Surface};
use super::{
    PigView,
    route::{COUNT, HOUSES, Pig, STRIDE, Way},
};
use bevy::{camera::visibility::VisibilityRange, prelude::*};
use std::f32::consts::{PI, TAU};

const ROSE: Vec3 = Vec3::new(0.94, 0.635, 0.535);
const EAR: Vec3 = Vec3::new(0.74, 0.335, 0.29);
const BRISTLE: Vec3 = Vec3::new(0.34, 0.206, 0.17);
const HORN: Vec3 = Vec3::new(0.18, 0.12, 0.105);
const NECK: Vec3 = Vec3::new(0., 0.425, -0.29);
const DOCK: Vec3 = Vec3::new(0., 0.48, 0.392);

fn oval(s: &mut Surface, p: Vec3, radii: Vec3, color: Vec3) {
    s.ellipsoid(p, radii, Quat::IDENTITY, 12, 8, |_| color);
}

fn barrel(coat: usize) -> Surface {
    let mut s = Surface::default();
    s.tube(
        &[
            S::new(0., 0.393, -0.39, 0.105, 0.124),
            S::new(0., 0.407, -0.29, 0.180, 0.205),
            S::new(0., 0.405, -0.13, 0.214, 0.230),
            S::new(0., 0.387, 0.045, 0.23, 0.256),
            S::new(0., 0.396, 0.21, 0.224, 0.244),
            S::new(0., 0.40, 0.35, 0.195, 0.214),
            S::new(0., 0.411, 0.427, 0.125, 0.131),
            S::new(0., 0.422, 0.45, 0.050, 0.064),
        ],
        Vec3::X,
        Vec3::Y,
        32,
        6,
        |p| {
            let spot = |y, z, r: f32| p.yz().distance_squared(Vec2::new(y, z)) < r * r;
            let patch = match coat {
                0 => {
                    spot(0.47, -0.09, 0.082)
                        || spot(0.34, 0.03, 0.056)
                        || spot(0.43, 0.22, 0.094)
                        || spot(0.63, 0.29, 0.069)
                }
                1 => p.z > 0.14 + 0.08 * (p.y * 16. + p.x * 2.).cos(),
                _ => false,
            };
            let hide = if patch { BRISTLE * 1.21 } else { ROSE };
            hide * (0.74 + 0.49 * p.y + 0.025 * (94. * p.z + 27. * p.y).sin())
        },
    );
    for i in 0..15 {
        let z = -0.167 + 0.028 * i as f32;
        let y = 0.64 - 0.21 * (z - 0.07).powi(2);
        s.tube(
            &[
                S::new(0., y - 0.016, z, 0.006, 0.006),
                S::new(
                    0.,
                    y + 0.018 + 0.004 * (i % 3) as f32,
                    z + 0.012,
                    0.001,
                    0.001,
                ),
            ],
            Vec3::X,
            Vec3::Z,
            5,
            1,
            |_| BRISTLE,
        );
    }
    s
}

fn face() -> Surface {
    let mut s = Surface::default();
    s.tube(
        &[
            S::new(0., 0., 0.07, 0.104, 0.122),
            S::new(0., -0.007, -0.048, 0.173, 0.179),
            S::new(0., -0.014, -0.139, 0.158, 0.155),
            S::new(0., -0.046, -0.218, 0.118, 0.105),
            S::new(0., -0.066, -0.284, 0.082, 0.070),
            S::new(0., -0.059, -0.309, 0.079, 0.064),
        ],
        Vec3::X,
        Vec3::Y,
        24,
        4,
        |p| ROSE * (0.95 + 0.53 * p.y),
    );
    // Upper lip, dark mouth seam and the moist, flat end of the snout.
    oval(
        &mut s,
        Vec3::new(0., -0.122, -0.212),
        Vec3::new(0.088, 0.037, 0.083),
        ROSE * 0.89,
    );
    oval(
        &mut s,
        Vec3::new(0., -0.117, -0.247),
        Vec3::new(0.079, 0.008, 0.053),
        BRISTLE,
    );
    s.tube(
        &[
            S::new(0., -0.059, -0.288, 0.079, 0.058),
            S::new(0., -0.056, -0.317, 0.097, 0.07),
            S::new(0., -0.053, -0.34, 0.086, 0.062),
        ],
        Vec3::X,
        Vec3::Y,
        20,
        3,
        |p| if p.z < -0.33 { EAR * 1.18 } else { EAR },
    );
    for side in [-1., 1.] {
        oval(
            &mut s,
            Vec3::new(side * 0.038, -0.05, -0.340),
            Vec3::new(0.017, 0.025, 0.005),
            HORN,
        );
        let eye = Vec3::new(0.136 * side, 0.038, -0.166);
        oval(&mut s, eye, Vec3::new(0.021, 0.021, 0.022), HORN * 0.42);
        oval(
            &mut s,
            eye + Vec3::new(0.014 * side, 0.008, -0.012),
            Vec3::splat(0.0045),
            Vec3::splat(0.94),
        );
        // Wide ear root and a folded tip. Leave a pale rim round the cup.
        s.tube(
            &[
                S::new(0.090 * side, 0.088, -0.067, 0.053, 0.06),
                S::new(0.145 * side, 0.165, -0.069, 0.083, 0.045),
                S::new(0.187 * side, 0.238, -0.087, 0.062, 0.027),
                S::new(0.215 * side, 0.282, -0.122, 0.012, 0.009),
            ],
            Vec3::X,
            Vec3::Z,
            16,
            4,
            |p| {
                if p.z < -0.092 && p.y > 0.124 && p.y < 0.25 {
                    EAR
                } else {
                    ROSE
                }
            },
        );
    }
    s
}

fn curl() -> Surface {
    // A tapered coil raised clear of the rump, visible from the back and side.
    let mut s = Surface::default();
    const STEPS: u32 = 32;
    const SIDES: u32 = 8;
    let centre = |t: f32| {
        let theta = 1.32 * TAU * t;
        let r = 0.059 - 0.031 * t;
        Vec3::new(r * theta.sin(), 0.06 - r * theta.cos(), 0.025 + 0.159 * t)
    };
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let along = (centre(t + 0.001) - centre(t - 0.001)).normalize();
        let u = along.cross(Vec3::Z).normalize();
        let v = along.cross(u);
        for j in 0..SIDES {
            let (y, x) = (TAU * j as f32 / SIDES as f32).sin_cos();
            let n = u * x + v * y;
            s.vertex(centre(t) + n * (0.018 - 0.011 * t), n, ROSE * 0.88);
            if i < STEPS {
                let a = i * SIDES + j;
                let b = i * SIDES + (j + 1) % SIDES;
                s.indices.extend([a, b, a + SIDES, b, b + SIDES, a + SIDES]);
            }
        }
    }
    oval(&mut s, centre(1.), Vec3::splat(0.0075), EAR);
    s
}

const UPPER: f32 = 0.158;
const LOWER: f32 = 0.135;

fn leg(upper: bool) -> Surface {
    let mut s = Surface::default();
    let (a, b, len) = if upper {
        (0.078, 0.052, UPPER)
    } else {
        (0.052, 0.037, LOWER)
    };
    s.tube(
        &[
            S::new(0., 0.055, 0., a * 0.86, a),
            S::new(0., 0., 0., a, a * 1.29),
            S::new(0., -len * 0.73, 0., b, b * 1.15),
            S::new(0., -len, 0., b, b),
            S::new(0., -len - 0.032, 0., b * 0.7, b * 0.74),
        ],
        Vec3::X,
        Vec3::Z,
        12,
        2,
        |p| ROSE * (if upper { 0.92 } else { 0.81 } + p.y * 0.52),
    );
    s
}

fn hoof() -> Surface {
    let mut s = Surface::default();
    for x in [-0.023, 0.023] {
        s.tube(
            &[
                S::new(x, 0., -0.01, 0.021, 0.056),
                S::new(x, 0.023, -0.009, 0.022, 0.056),
                S::new(x * 0.82, 0.071, 0., 0.021, 0.037),
            ],
            Vec3::X,
            Vec3::Z,
            10,
            1,
            |p| HORN * (0.82 + p.y * 5.),
        );
    }
    s
}

/// A diagonal trot. In stance the hoof moves backwards by exactly the
/// ground covered, then the knee folds for the return arc. As on the
/// cart horse, the front knee and the hind hock bend opposite ways.
fn step(i: usize, phase: f32, walk: f32, rise: f32) -> [Transform; 3] {
    const DUTY: f32 = 0.53;
    let rear = i >= 2;
    let x = if i.is_multiple_of(2) { -0.116 } else { 0.116 };
    let z = if rear { 0.265 } else { -0.228 };
    let p = (phase + [0., 0.5, 0.5, 0.][i]).fract();
    let t = ((p - DUTY) / (1. - DUTY)).max(0.);
    let stroke = if p < DUTY {
        p - 0.5 * DUTY
    } else {
        DUTY * (0.5 - t * t * (3. - 2. * t))
    };
    let sweep = STRIDE * walk * stroke;
    let lift = 0.081 * walk * (PI * t).sin().powi(2);
    let hoof = Vec3::new(x, lift, z + sweep);
    let ankle = hoof + Vec3::Y * 0.067;
    let hip = Vec3::new(x, 0.335 + rise - 0.48 * sweep * sweep, z + 0.52 * sweep);
    let span = ankle - hip;
    let axis = span.normalize();
    let reach = (UPPER * UPPER - LOWER * LOWER + span.length_squared()) / (2. * span.length());
    let bend = (UPPER * UPPER - reach * reach).max(0.).sqrt();
    let knee = hip + axis * reach + Vec3::X.cross(axis) * if rear { -bend } else { bend };
    let bone = |a: Vec3, b: Vec3| {
        Transform::from_translation(a)
            .with_rotation(Quat::from_rotation_arc(Vec3::NEG_Y, (b - a).normalize()))
    };
    [
        bone(hip, knee),
        bone(knee, ankle),
        Transform::from_translation(hoof),
    ]
}

pub(super) struct Pose {
    root: Transform,
    body: Transform,
    head: Transform,
    tail: Transform,
    legs: [[Transform; 3]; 4],
}

impl Pose {
    /// `climb` is how much the ground rises for every metre ahead.
    pub fn new(pig: &Pig, ground: f32, climb: f32, now: f32) -> Self {
        let beat = pig.phase * TAU;
        let walk = pig.walk;
        let idle = 1. - walk;
        let rise = 0.012 * (2. * beat).sin() * walk + 0.003 * (now * 2.7).sin() * idle;
        let snort = if let Way::Home(seconds) = pig.way {
            super::GRUNTS
                .iter()
                .map(|&(start, duration, gain)| {
                    let t = ((seconds * pig.pitch() - start) / duration).clamp(0., 1.);
                    gain * (PI * t).sin()
                })
                .sum::<f32>()
        } else {
            0.
        };
        let nod = -0.084
            + 0.071 * (2. * beat).cos() * walk
            + idle * (0.053 * (2.5 * now).sin() + 0.295 * snort);
        let mut point = pig.at.as_vec3();
        point.y = ground;
        let mut ahead = pig.forward.as_vec3();
        if climb != 0. {
            ahead.y = climb;
        }
        Self {
            root: Transform::from_translation(point)
                .looking_to(ahead, Vec3::Y)
                .with_scale(Vec3::splat(pig.size)),
            body: Transform::from_xyz(0., rise, 0.)
                .with_rotation(Quat::from_rotation_z(0.029 * walk * beat.sin())),
            head: Transform::from_translation(NECK).with_rotation(
                Quat::from_rotation_y(0.055 * idle * (now * 1.41).sin())
                    * Quat::from_rotation_x(nod),
            ),
            tail: Transform::from_translation(DOCK).with_rotation(Quat::from_rotation_y(
                0.32 * walk * beat.sin() + idle * (0.16 + 0.32 * snort) * (now * 6.4).sin(),
            )),
            legs: std::array::from_fn(|i| step(i, pig.phase, walk, rise)),
        }
    }

    fn local(&self, joint: Joint) -> Transform {
        match joint {
            Joint::Root => self.root,
            Joint::Body => self.body,
            Joint::Head => self.head,
            Joint::Tail => self.tail,
            Joint::Leg(i, j) => self.legs[i][j],
        }
    }
}

#[derive(Clone, Copy)]
enum Joint {
    Root,
    Body,
    Head,
    Tail,
    Leg(usize, usize),
}

#[derive(Component)]
pub(super) struct Part(usize, Joint);

impl Part {
    pub fn pose(&self, poses: &[Pose; COUNT]) -> Transform {
        poses[self.0].local(self.1)
    }
}

#[derive(Resource)]
pub(super) struct Forms {
    barrel: [Handle<Mesh>; 3],
    head: Handle<Mesh>,
    tail: Handle<Mesh>,
    leg: [Handle<Mesh>; 3],
    hide: [Handle<StandardMaterial>; 3],
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Forms {
        barrel: std::array::from_fn(|i| meshes.add(barrel(i).finish())),
        head: meshes.add(face().finish()),
        tail: meshes.add(curl().finish()),
        leg: [leg(true), leg(false), hoof()].map(|s| meshes.add(s.finish())),
        hide: [
            Color::WHITE,
            Color::srgb(0.98, 0.77, 0.58),
            Color::srgb(1., 0.90, 0.82),
        ]
        .map(|base_color| {
            materials.add(StandardMaterial {
                base_color,
                perceptual_roughness: 0.84,
                ..default()
            })
        }),
    });
}

impl Forms {
    pub fn spawn(&self, commands: &mut Commands, i: usize, pose: &Pose) {
        let root = commands
            .spawn((
                Name::new(format!("Petronel's pig for {}", HOUSES[i].building)),
                PigView(i),
                Part(i, Joint::Root),
                pose.root,
                Visibility::default(),
            ))
            .id();
        let mut part = |parent, joint, mesh: &Handle<Mesh>| {
            commands
                .spawn((
                    ChildOf(parent),
                    Part(i, joint),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(self.hide[(i + i / 3) % 3].clone()),
                    pose.local(joint),
                    VisibilityRange {
                        start_margin: 0.0..0.0,
                        end_margin: 80.0..100.0,
                        use_aabb: false,
                    },
                ))
                .id()
        };
        let body = part(root, Joint::Body, &self.barrel[i % 3]);
        part(body, Joint::Head, &self.head);
        part(body, Joint::Tail, &self.tail);
        for limb in 0..4 {
            for (bone, mesh) in self.leg.iter().enumerate() {
                part(root, Joint::Leg(limb, bone), mesh);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Drive, Point};
    use super::*;

    #[test]
    fn planted_cloven_feet_then_a_diagonal_trot_and_a_silent_snout_lift() {
        for i in 0..4 {
            let at = step(i, 0.21, 1., 0.)[2].translation;
            let later = step(i, 0.26, 1., 0.)[2].translation - Vec3::Z * (0.05 * STRIDE);
            if i == 0 || i == 3 {
                assert!(at.y == 0. && at.distance(later) < 1e-5);
            } else {
                assert!(at.y > 0.05 && later.y > 0.05);
            }
            for j in 0..100 {
                let [thigh, shin, foot] = step(i, j as f32 * 0.01, 1., 0.012);
                let joint = thigh.transform_point(-Vec3::Y * UPPER);
                let ankle = shin.transform_point(-Vec3::Y * LOWER);
                assert!(joint.distance(shin.translation) < 1e-5);
                assert!(ankle.distance(foot.translation + Vec3::Y * 0.067) < 1e-5);
                assert!(foot.translation.y >= 0.);
            }
        }
        let mut drive = Drive::new(Point::ZERO);
        let pig = &mut drive.pigs[0];
        let quiet = Pose::new(pig, 0., 0., 0.);
        pig.way = Way::Home(0.25 / pig.pitch());
        let greeting = Pose::new(pig, 0., 0., 0.);
        let nose = Vec3::new(0., -0.053, -0.34);
        assert!(greeting.head.transform_point(nose).y > quiet.head.transform_point(nose).y + 0.08);
        // Uphill the whole pig leans about the ground that it stands on.
        let climbing = Pose::new(pig, 0., 0.2, 0.).root;
        let flat = quiet.root;
        assert_eq!(climbing.translation, flat.translation);
        let ahead = climbing.transform_point(Vec3::NEG_Z) - climbing.translation;
        assert!(
            (ahead.y / ahead.xz().length() - 0.2).abs() < 1e-5,
            "{ahead}"
        );
        // On level ground nothing is rounded off, not even what the trail leaves in Y.
        pig.forward = Point::new(0.99505, -1.542e-16, -0.09935);
        let turned = Transform::default().looking_to(pig.forward.as_vec3(), Vec3::Y);
        let flat = Pose::new(pig, 0., 0., 0.).root.rotation;
        assert_eq!(
            flat.to_array().map(f32::to_bits),
            turned.rotation.to_array().map(f32::to_bits)
        );
        assert_eq!(quiet.legs, greeting.legs);
        assert_ne!(barrel(0).colors, barrel(2).colors);
        for mesh in [barrel(1), face(), curl(), leg(true), leg(false), hoof()] {
            assert!(
                mesh.positions
                    .iter()
                    .all(|&p| Vec3::from_array(p).is_finite())
            );
            assert!(
                mesh.normals
                    .iter()
                    .all(|&n| Vec3::from_array(n).is_normalized())
            );
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len())
            );
        }
    }
}

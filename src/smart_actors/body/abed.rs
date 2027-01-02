//! The four who live over the Hungry Ox lie in their beds at night, under blankets of their own
//! (`features/implemented/eget_rum.md`, R5).
//!
//! The round has them stand beside the bed, and there the simulation keeps them. Only the hips move
//! from that root, as for whoever sits. Under the blanket nothing of them is drawn but the head.

use super::*;
use super::firelight::{self, Loose};
use crate::city::hungry_ox::{all_round::Part, loft};
use crate::smart_actors::{
    SmartActorSet,
    actors::{NAME_ANCHOR_Y, NameAnchor, SPEECH_ANCHOR_Y, SpeechAnchor},
    interaction::ROOMS,
    keepsakes,
    local_engine::LocalEngine,
    targeting::ActorTarget,
};
use bevy::math::{vec2, vec3};
use cathedral_sim::neighbours::{self, NEIGHBOURS};

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<Abed>().add_systems(
        PostUpdate,
        (look, lie)
            .chain()
            .after_ignore_deferred(animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
}

/// Who of [`NEIGHBOURS`] is in bed.
#[derive(Resource, Default)]
struct Abed([bool; NEIGHBOURS.len()]);

/// One of them.
#[derive(Component)]
pub(crate) struct Sleeper {
    who: usize,
    /// From beside the bed, 0, to in it, 1.
    down: f32,
    blanket: Option<Entity>,
    /// What that is made of, from the first night on.
    cloth: Option<Handle<StandardMaterial>>,
    /// Where the eye finds them when they are up.
    target: ActorTarget,
}

impl Sleeper {
    pub(super) fn of(id: &ActorId) -> Option<Self> {
        let who = NEIGHBOURS.iter().position(|one| one.id == id.0)?;
        Some(Self {
            who,
            down: 0.0,
            blanket: None,
            cloth: None,
            target: default(),
        })
    }

    /// How closed their eyes are for it, 0 to 1.
    pub(super) fn lids(&self) -> f32 {
        smoothstep(0.5, 1.0, self.down)
    }
}

/// A bed in `scripts/hungry_ox/loft.py`.
struct Bed {
    /// The middle of its head end, in the house, and which way from there its foot is.
    head: [f32; 2],
    way: [f32; 2],
    long: f32,
    wide: f32,
    /// The blanket, and two kinds of stripes in it.
    colours: [[f32; 3]; 3],
}

const BONE: [f32; 3] = [0.68, 0.61, 0.47];
/// In the order of [`NEIGHBOURS`].
const BEDS: [Bed; NEIGHBOURS.len()] = [
    Bed {
        head: [18.50, 13.41],
        way: [-1.0, 0.0],
        long: 1.95,
        wide: 0.92,
        colours: [[0.061, 0.165, 0.374], BONE, [0.40, 0.045, 0.028]],
    },
    Bed {
        head: [16.20, 9.915],
        way: [1.0, 0.0],
        long: 1.80,
        wide: 0.85,
        colours: [[0.30, 0.36, 0.50], [0.055, 0.15, 0.34], [0.72, 0.43, 0.07]],
    },
    Bed {
        head: [17.43, 19.01],
        way: [1.0, 0.0],
        long: 2.0,
        wide: 0.92,
        colours: [[0.091, 0.273, 0.111], [0.576, 0.344, 0.056], BONE],
    },
    Bed {
        head: [9.56, 15.48],
        way: [0.0, -1.0],
        long: 1.90,
        wide: 0.88,
        colours: [[0.40, 0.216, 0.04], [0.19, 0.026, 0.022], BONE],
    },
];
/// The straw in them, over the boards, and how far the linen swells over it.
const STRAW: f32 = 0.44;
const PUFF: f32 = 0.055;
/// Where the middle of a head is on the pillow, from the head end and over the boards.
const PILLOW: Vec2 = vec2(0.24, 0.655);
/// The blanket begins here under the chin.
const CHIN: f32 = 0.17;
/// From the hips to the middle of the head, and to the soles, of a grown person.
const TO_HEAD: f32 = TORSO_JOINT_Y + NECK_JOINT_Y + HEAD_CENTER_ABOVE_NECK;
/// So long does it take to lie down or to get up, and nobody lies down in sight from farther off.
const DOWN_S: f32 = 1.7;
const IN_SIGHT_M: f32 = 14.0;
const WHOLE: [usize; 2] = [22, 12];

impl Bed {
    /// The head end on the boards, with X to the foot and Y up, over boards at this height.
    fn frame(&self, floor: f32) -> Transform {
        let house = ROOMS.spaces.iter().find_map(|space| space.frame);
        let house = house.expect("the Ox has a frame");
        let at = |[u, v]: [f32; 2]| house.place(vec3(u, 0.0, v).as_dvec3()).as_vec3();
        let head = at(self.head);
        let way = at([self.head[0] + self.way[0], self.head[1] + self.way[1]]) - head;
        Transform::from_translation(head.with_y(floor)).with_rotation(Quat::from_mat3(
            &Mat3::from_cols(way, Vec3::Y, way.cross(Vec3::Y)),
        ))
    }

    /// The room that it stands in, which has the light for what lies in it.
    fn part(&self) -> Part {
        Part::of(self.frame(loft::FLOOR).transform_point(Vec3::Y)).expect("the bed is in a room")
    }

    /// Whoever lies there on their back, seen from that frame: the hips.
    fn hips(stature: f32) -> Transform {
        // The head lies to -X, and what is before a body when it stands is over it.
        let turn = Mat3::from_cols(Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y);
        Transform::from_xyz(PILLOW.x + TO_HEAD * stature, PILLOW.y, 0.0)
            .with_rotation(Quat::from_mat3(&turn))
    }

    /// How far down the bed the feet are. Whoever is too long for it draws up the knees.
    fn soles(&self, stature: f32) -> f32 {
        let straight = PILLOW.x + (TO_HEAD - GROUND_Y) * stature;
        straight.min(self.long - 0.06)
    }

    /// How high the blanket is over the boards at a place of the bed.
    fn cover(&self, x: f32, z: f32, stature: f32) -> f32 {
        let hips = PILLOW.x + TO_HEAD * stature;
        let soles = self.soles(stature);
        let knees = (soles - hips) * 0.5;
        let raised = ((GROUND_Y * stature * 0.5).powi(2) - knees * knees).max(0.0);
        // The chest, the belly, the knees and the toes of whoever lies under it.
        let form = [
            (PILLOW.x + CHIN, 0.20, 0.21),
            (hips - 0.34 * stature, 0.24, 0.27),
            (hips, 0.21, 0.23),
            (hips + knees * 1.06, 0.145 + 0.5 * raised.sqrt(), 0.19),
            (soles - 0.03, 0.215, 0.15),
            (soles + 0.10, 0.0, 0.14),
        ];
        let next = form.iter().position(|(at, ..)| *at > x);
        let (high, half) = match next {
            Some(0) => (form[0].1, form[0].2),
            None => (0.0, form[5].2),
            Some(k) => {
                let (a, b) = (form[k - 1], form[k]);
                let t = smoothstep(a.0, b.0, x);
                (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
            }
        };
        let side = (z.abs() / (half * 1.75)).min(1.0);
        let mattress = PUFF * (PI * (z / self.wide + 0.5)).sin().max(0.0).powf(0.45);
        STRAW + mattress + 0.03 + high * (side * FRAC_PI_2).cos().max(0.0).powf(1.3)
    }

    fn blanket(&self, stature: f32) -> Mesh {
        let [rows, across] = WHOLE;
        let from = PILLOW.x + CHIN;
        let (mut at, mut colours, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..rows {
            // Every row of cloth has corners of its own, for its stripe ends there.
            let stripe = match i {
                0 => [0.66, 0.60, 0.48],
                _ => self.colours[[0, 0, 1, 0, 2, 0, 1][i % 7]],
            };
            for end in [i, i + 1] {
                let x = from + (self.long - 0.05 - from) * end as f32 / rows as f32;
                for j in 0..=across {
                    let z = (j as f32 / across as f32 - 0.5) * (self.wide - 0.09);
                    let edge = j == 0 || j == across;
                    // It is tucked in behind the boards of the bed.
                    let high = self.cover(x, z, stature) - if edge { 0.10 } else { 0.0 };
                    at.push(vec3(x, high, z));
                    colours.push([stripe[0], stripe[1], stripe[2], 1.0]);
                }
            }
            let (a, n) = ((2 * i * (across + 1)) as u32, across as u32 + 1);
            for j in a..a + n - 1 {
                indices.extend([j, j + 1, j + n, j + 1, j + n + 1, j + n]);
            }
        }
        // And it has a thickness there, which one sees from the pillow.
        let a = at.len() as u32;
        for j in 0..=across {
            let top = at[j];
            at.extend([top, top - Vec3::Y * 0.05]);
            colours.extend([[0.60, 0.54, 0.43, 1.0]; 2]);
        }
        for j in (a..a + 2 * across as u32).step_by(2) {
            indices.extend([j, j + 1, j + 2, j + 2, j + 1, j + 3]);
        }
        let flat = vec![[0.0, 0.0]; at.len()];
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, flat)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices));
        mesh.compute_smooth_normals();
        mesh
    }
}

fn look(engine: Option<NonSend<LocalEngine>>, mut abed: ResMut<Abed>) {
    let mut now = [false; NEIGHBOURS.len()];
    if let Some(world) = engine.as_ref().and_then(|engine| engine.world()) {
        for (who, _) in neighbours::sleepers(world) {
            now[who] = true;
        }
    }
    if abed.0 != now {
        abed.0 = now;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn lie(
    mut commands: Commands,
    time: Res<Time>,
    abed: Res<Abed>,
    (assets, shapes, mut meshes, mut materials, mut loose): (
        Option<Res<BodyAssets>>,
        Option<Res<keepsakes::Shapes>>,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        ResMut<Loose>,
    ),
    eyes: Query<&GlobalTransform, With<PlayerCamera>>,
    mut people: Query<
        (
            Entity,
            &Transform,
            &BodyRig,
            &BodyPoseState,
            &Children,
            &mut ActorTarget,
            &mut Sleeper,
        ),
        With<ActorView>,
    >,
    anchors: Query<Has<NameAnchor>, Or<(With<NameAnchor>, With<SpeechAnchor>)>>,
    mut heads: Query<(&mut heads::HeadForm, &mut Mesh3d)>,
    (mut parts, mut seen): (
        Query<&mut Transform, Without<ActorView>>,
        Query<&mut Visibility>,
    ),
) {
    let eye = eyes.single().ok().map(GlobalTransform::translation);
    for (entity, root, rig, state, children, mut target, mut sleeper) in &mut people {
        let (want, was) = (abed.0[sleeper.who], sleeper.down);
        if !want && was == 0.0 {
            continue;
        }
        let near = eye.is_some_and(|eye| eye.distance(root.translation) < IN_SIGHT_M);
        let step = if near {
            time.delta_secs() / DOWN_S
        } else {
            1.0
        };
        let down = move_toward(was, f32::from(u8::from(want)), step);
        let rest = state.rest.pelvis;
        let stature = rest.scale.y;
        let drop = head_drop(stature);
        let bed = &BEDS[sleeper.who];
        if was == 0.0 {
            sleeper.target = *target;
        }
        sleeper.down = down;
        // What one wears is not on in bed, and the hat hangs on its peg.
        let show = |on: bool| {
            if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        };
        for (part, on) in [
            (Some(rig.body), down < 1.0),
            (Some(rig.left_upper_arm), down < 1.0),
            (Some(rig.right_upper_arm), down < 1.0),
            (rig.headgear, down < 0.4),
        ] {
            if let Some(mut seen) = part.and_then(|part| seen.get_mut(part).ok()) {
                seen.set_if_neq(show(on));
            }
        }
        // There is hair under it.
        if rig.headgear.is_some()
            && let (Some(assets), Ok((mut form, mut mesh))) = (&assets, heads.get_mut(rig.head))
            && form.covered != (down < 0.4)
        {
            form.covered = down < 0.4;
            mesh.0 = assets.heads.mesh(*form);
        }
        // All from the root, which stands beside the bed.
        let to_root = |at: Transform| {
            let back = root.rotation.inverse();
            Transform {
                translation: back * (at.translation - root.translation),
                rotation: back * at.rotation,
                scale: at.scale,
            }
        };
        let frame = bed.frame(root.translation.y + GROUND_Y);
        let hips = to_root(frame * Bed::hips(stature));
        let t = smoothstep(0.0, 1.0, down);
        if let Ok(mut pelvis) = parts.get_mut(rig.pelvis) {
            *pelvis = Transform {
                // Over the edge of the bed, and not through it.
                translation: rest.translation.lerp(hips.translation, t)
                    + Vec3::Y * 0.22 * (PI * t).sin(),
                rotation: rest.rotation.slerp(hips.rotation, t),
                scale: rest.scale,
            };
        }
        // The blanket comes up over them at the last.
        let over = smoothstep(0.62, 1.0, down);
        let breath = 1.0 + 0.012 * over * (time.elapsed_secs() * 1.35 + sleeper.who as f32).sin();
        match (sleeper.blanket, &shapes) {
            (None, Some(shapes)) if over > 0.0 => {
                let mesh = bed.blanket(stature);
                let cloth = sleeper.cloth.get_or_insert_with(|| {
                    let cloth = materials.add(shapes.stuff());
                    loose.lie(cloth.clone(), bed.part(), firelight::colour(&mesh));
                    cloth
                });
                let blanket = commands.spawn((
                    Name::new("Blanket over a sleeper"),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(cloth.clone()),
                    to_root(frame),
                    ChildOf(entity),
                ));
                sleeper.blanket = Some(blanket.id());
            }
            (Some(blanket), _) if over == 0.0 => {
                commands.entity(blanket).despawn();
                sleeper.blanket = None;
            }
            (Some(blanket), _) => {
                if let Ok(mut at) = parts.get_mut(blanket) {
                    let high = (0.72 + 0.28 * over) * breath;
                    *at = to_root(frame * Transform::from_scale(vec3(1.0, high, 1.0)));
                }
            }
            _ => {}
        }
        let face = to_root(frame * Transform::from_xyz(PILLOW.x, PILLOW.y, 0.0)).translation;
        let found = if down == 0.0 {
            sleeper.target
        } else {
            let middle = hips.translation.lerp(face, 0.5);
            ActorTarget {
                center: sleeper.target.center.lerp(middle, t),
                half_extents: sleeper.target.half_extents.lerp(vec3(0.55, 0.32, 0.55), t),
            }
        };
        target.set_if_neq(found);
        for child in children.iter() {
            let Ok(name) = anchors.get(child) else {
                continue;
            };
            let high = if name { NAME_ANCHOR_Y } else { SPEECH_ANCHOR_Y };
            if let Ok(mut part) = parts.get_mut(child) {
                // As far over the crown as it is over whoever stands.
                let over = high - HEAD_TOP;
                let up = Vec3::Y * (high - drop);
                part.translation = up.lerp(face + Vec3::Y * (0.14 + over), t);
            }
        }
    }
}

/// The crown of a grown person, from the root.
const HEAD_TOP: f32 = TO_HEAD + HEAD_HALF_HEIGHT;

#[cfg(test)]
mod tests;

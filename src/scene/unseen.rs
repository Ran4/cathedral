//! What the shadow maps leave out while the player stands in the Lanthorn.
//!
//! The sun casts shadows as far as 320 m from the eye, and for that the outermost of its four
//! maps holds the whole city. Within the church one sees nothing of it but a strip through the
//! west door: every window is painted and lets nothing through. So whatever casts its shadow
//! neither into the room nor into that strip is not drawn into the maps. The lamps with shadows
//! leave out the sides on which nothing in sight stands in their light.
//!
//! No shadow that is seen is changed by it, and from outside everything is drawn as before.

use bevy::{
    camera::{
        primitives::{CascadesFrusta, CubemapFrusta, Frustum},
        visibility::{CubemapVisibleEntities, NoCpuCulling, VisibleMeshEntities},
    },
    light::{CascadeShadowConfig, Cascades, SimulationLightSystems},
    math::{
        primitives::{HalfSpace, ViewFrustum},
        vec3,
    },
    prelude::*,
};
use std::sync::OnceLock;

use super::{InteriorShadowLight, Sun, glimpse::Room};
use crate::{city::cathedral::inside::VEIL, controller::PlayerCamera};

#[cfg(test)]
mod tests;

/// Blocks round all that is seen within the church, in its own coordinates: the nave with its
/// aisles and the choir, the arms, and the dome.
const ROOM: [[Vec3; 2]; 3] = [
    [vec3(-46.0, -1.0, -108.0), vec3(46.0, 46.0, VEIL[0].z)],
    [vec3(-69.0, -1.0, -41.0), vec3(69.0, 46.0, -5.0)],
    [vec3(-19.0, 40.0, -42.0), vec3(19.0, 82.0, -4.0)],
];
/// Further than any corner of the view at the distance where the shadows end.
const FAR_M: f32 = 1_000.0;
/// Beside the edge of one side of a lamp its soft shadows are read from the next.
const LAMP_EDGE_M: f32 = 1.0;

/// A convex piece of space: its faces, each with its corners in order.
#[derive(Clone)]
struct Solid(Vec<Vec<Vec3>>);

/// All that the eye may see from within the church, in convex pieces. None of it outside.
#[derive(Resource, Default)]
struct InSight(Option<Vec<Solid>>);

pub(super) fn install(app: &mut App) {
    if let Some(asked) = asked_for_whole() {
        info!("[unseen] CATHEDRAL_WHOLE_SHADOWS={asked}: also what nobody sees casts its shadow");
    }
    app.init_resource::<InSight>().add_systems(
        PostUpdate,
        (
            (look_around, spare_the_sun)
                .chain()
                .after(SimulationLightSystems::UpdateLightFrusta)
                .before(SimulationLightSystems::CheckLightVisibility),
            spare_the_lamps.after(SimulationLightSystems::CheckLightVisibility),
        ),
    );
}

/// `CATHEDRAL_WHOLE_SHADOWS=1` draws everything into the maps, to measure what this saves and
/// to lay two pictures side by side. `sun` or `lamps` does so for those alone.
fn asked_for_whole() -> Option<&'static str> {
    static ASKED: OnceLock<Option<String>> = OnceLock::new();
    let asked = ASKED.get_or_init(|| std::env::var("CATHEDRAL_WHOLE_SHADOWS").ok());
    asked
        .as_deref()
        .filter(|asked| ["1", "sun", "lamps"].contains(asked))
}

fn drawn_whole(which: &str) -> bool {
    asked_for_whole().is_some_and(|asked| asked == "1" || asked == which)
}

impl Solid {
    fn block([low, high]: [Vec3; 2]) -> Self {
        let corner = |i: usize| {
            let pick = |bit: usize, axis: usize| if i & bit == 0 { low[axis] } else { high[axis] };
            vec3(pick(1, 0), pick(2, 1), pick(4, 2))
        };
        let faces = [
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ];
        Self(faces.map(|face| face.map(corner).to_vec()).to_vec())
    }

    /// Leaves what lies on the side of the plane that its normal points to.
    fn cut(&mut self, plane: Vec4) {
        let height = |at: Vec3| plane.dot(at.extend(1.0));
        if self.0.iter().flatten().all(|&at| height(at) >= 0.0) {
            return;
        }
        let mut rim: Vec<Vec3> = Vec::new();
        for face in &mut self.0 {
            let whole = std::mem::take(face);
            for (i, &at) in whole.iter().enumerate() {
                let next = whole[(i + 1) % whole.len()];
                let [here, there] = [at, next].map(height);
                if here >= 0.0 {
                    face.push(at);
                }
                if (here >= 0.0) != (there >= 0.0) {
                    let edge = at.lerp(next, here / (here - there));
                    face.push(edge);
                    rim.push(edge);
                }
            }
        }
        self.0.retain(|face| face.len() > 2);
        // The cut is a face of its own, with its corners in order round their middle.
        if rim.len() > 2 {
            let middle = rim.iter().sum::<Vec3>() / rim.len() as f32;
            let normal = plane.truncate().normalize();
            let ahead = normal.any_orthonormal_vector();
            let aside = normal.cross(ahead);
            let turn = |at: &Vec3| {
                let out = *at - middle;
                out.dot(aside).atan2(out.dot(ahead))
            };
            rim.sort_by(|a, b| turn(a).total_cmp(&turn(b)));
            self.0.push(rim);
        }
    }
}

/// Is the eye in the room, in the coordinates of the church? Under the vaults, that is: above
/// those of the aisles one would see out below the roof.
fn within(eye: Vec3) -> bool {
    let (x, z) = (eye.x.abs(), eye.z);
    let along = (-81.5..77.2).contains(&z);
    let low = along && x < 42.5 || z <= -81.5 && Vec2::new(x, z + 82.0).length() < 21.5;
    let high = along && x < 13.0 || (-37.5..-8.5).contains(&z) && x < 65.5;
    (0.05..9.4).contains(&eye.y) && low || (0.05..27.5).contains(&eye.y) && high
}

/// The room as far as the view reaches, and last the town through the door.
fn in_sight(eye: Vec3, lift: Vec3, view: &ViewFrustum) -> Vec<Solid> {
    let mut seen: Vec<Solid> = ROOM
        .iter()
        .map(|block| Solid::block(block.map(|corner| corner + lift)))
        .collect();
    let [low, high] = VEIL.map(|corner| corner + lift);
    let mut town = Solid::block([
        (eye - Vec3::splat(FAR_M)).with_z(low.z),
        eye + Vec3::splat(FAR_M),
    ]);
    let door = [low, low.with_x(high.x), high, high.with_x(low.x)];
    for (i, corner) in door.iter().enumerate() {
        let normal = (corner - eye).cross(door[(i + 1) % 4] - eye).normalize();
        town.cut(normal.extend(-normal.dot(eye)));
    }
    seen.push(town);
    for solid in &mut seen {
        for side in &view.half_spaces[..=ViewFrustum::NEAR_PLANE_IDX] {
            solid.cut(side.normal_d());
        }
    }
    seen.retain(|solid| !solid.0.is_empty());
    seen
}

/// Behind the opening picture everything is drawn once, for the card to have all of it ready:
/// who loads a game within the church walks out of it later.
fn look_around(
    camera: Single<(&GlobalTransform, &Frustum, Has<NoCpuCulling>), With<PlayerCamera>>,
    church: Query<&GlobalTransform, With<Room>>,
    mut sight: ResMut<InSight>,
) {
    let (pose, view, opening) = camera.into_inner();
    let eye = pose.translation();
    let lift = church.iter().next().map(GlobalTransform::translation);
    sight.0 = lift
        .filter(|&lift| !opening && within(eye - lift))
        .map(|lift| in_sight(eye, lift, view));
}

/// Draws in the bounds within which Bevy looks for what to draw into each map of the sun. The
/// maps themselves lie as they did.
fn spare_the_sun(
    camera: Single<(Entity, &GlobalTransform), With<PlayerCamera>>,
    sight: Res<InSight>,
    mut sun: Query<(&Cascades, &CascadeShadowConfig, &mut CascadesFrusta), With<Sun>>,
) {
    let Some(seen) = &sight.0 else { return };
    if drawn_whole("sun") {
        return;
    }
    let (view, pose) = camera.into_inner();
    let ahead = pose.forward().as_vec3();
    let eye = ahead.dot(pose.translation());
    for (cascades, config, mut frusta) in &mut sun {
        let (Some(cascades), Some(frusta)) =
            (cascades.cascades.get(&view), frusta.frusta.get_mut(&view))
        else {
            continue;
        };
        let mut near = 0.0;
        for ((cascade, frustum), &far) in cascades.iter().zip(frusta).zip(&config.bounds) {
            let slice = [ahead.extend(-eye - near), (-ahead).extend(eye + far)];
            // The next map takes over little by little before this one ends.
            near = far * (1.0 - config.overlap_proportion);
            let mut corners: Vec<Vec3> = Vec::new();
            for solid in seen {
                let mut solid = solid.clone();
                for plane in slice {
                    solid.cut(plane);
                }
                corners.extend(solid.0.iter().flatten());
            }
            // A soft edge is read from three grains to either side, and before that Bevy moves
            // the place by two or three, and in fog by a tenth of a metre.
            let spare = 8.0 * cascade.texel_size + 0.1;
            for (i, bound) in frustum.half_spaces.iter_mut().enumerate() {
                // Whatever stands nearer to the sun may still cast its shadow here.
                if i != ViewFrustum::NEAR_PLANE_IDX {
                    draw_in(bound, &corners, spare);
                }
            }
        }
    }
}

/// Moves the bound in as far as these corners allow. Without any of them nothing is within it.
fn draw_in(bound: &mut HalfSpace, corners: &[Vec3], spare: f32) {
    let normal = Vec3::from(bound.normal());
    let lowest = corners
        .iter()
        .map(|corner| normal.dot(*corner))
        .fold(1.0e9, f32::min);
    *bound = HalfSpace::new(normal.extend(bound.d().min(spare - lowest)));
}

fn spare_the_lamps(
    sight: Res<InSight>,
    mut points: Query<
        (&PointLight, &CubemapFrusta, &mut CubemapVisibleEntities),
        With<InteriorShadowLight>,
    >,
    mut spots: Query<(&SpotLight, &Frustum, &mut VisibleMeshEntities), With<InteriorShadowLight>>,
) {
    let Some(seen) = &sight.0 else { return };
    if drawn_whole("lamps") {
        return;
    }
    let spare = |side: &Frustum, range: f32, drawn: &mut VisibleMeshEntities| {
        if !seen.iter().any(|solid| falls_on(solid, side, range)) {
            drawn.entities.clear();
        }
    };
    for (light, sides, mut drawn) in &mut points {
        for (side, drawn) in sides.iter().zip(drawn.iter_mut()) {
            spare(side, light.range, drawn);
        }
    }
    for (light, side, mut drawn) in &mut spots {
        spare(side, light.range, &mut drawn);
    }
}

/// Does the light of a lamp through this side of it reach any of the solid?
fn falls_on(solid: &Solid, side: &ViewFrustum, range: f32) -> bool {
    let mut solid = solid.clone();
    let bounds = side.half_spaces.map(|bound| bound.normal_d());
    let ahead = bounds[ViewFrustum::NEAR_PLANE_IDX];
    for plane in &bounds[..=ViewFrustum::NEAR_PLANE_IDX] {
        solid.cut(plane + Vec4::W * LAMP_EDGE_M);
    }
    solid.cut(Vec4::W * (range + LAMP_EDGE_M) - ahead);
    !solid.0.is_empty()
}

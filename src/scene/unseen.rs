//! What the shadow maps leave out while the player stands in the Lanthorn, or in the Hungry Ox.
//!
//! The sun casts shadows as far as 320 m from the eye, and for that the outermost of its four
//! maps holds the whole city. Within the church one sees nothing of it but a strip through the
//! west door: every window is painted and lets nothing through. So whatever casts its shadow
//! neither into the room nor into that strip is not drawn into the maps. The lamps with shadows
//! leave out the sides on which nothing in sight stands in their light.
//!
//! From the taproom of the Hungry Ox one sees out by five doors, and through three of them hardly
//! more than the front of the warehouse on the other side of the lane.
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
use crate::{
    city::{
        cathedral::inside::VEIL,
        hungry_ox::{Prospect, Taproom},
    },
    controller::PlayerCamera,
};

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
/// So deep behind the front of a house its doors and windows may lie.
const FRONT_M: f32 = 1.0;
/// Beside the edge of one side of a lamp its soft shadows are read from the next.
const LAMP_EDGE_M: f32 = 1.0;

/// A convex piece of space: its faces, each with its corners in order.
#[derive(Clone)]
struct Solid(Vec<Vec<Vec3>>);

/// All that the eye may see from within one of the two, in convex pieces. None of it outside.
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
/// to lay two pictures side by side. `sun` or `lamps` does so for those alone, and `ox` only within
/// the Hungry Ox.
fn asked_for_whole() -> Option<&'static str> {
    static ASKED: OnceLock<Option<String>> = OnceLock::new();
    let asked = ASKED.get_or_init(|| std::env::var("CATHEDRAL_WHOLE_SHADOWS").ok());
    asked
        .as_deref()
        .filter(|asked| ["1", "sun", "lamps", "ox"].contains(asked))
}

fn drawn_whole(which: &str) -> bool {
    asked_for_whole().is_some_and(|asked| asked == "1" || asked == which)
}

impl Solid {
    fn block([low, high]: [Vec3; 2]) -> Self {
        Self::of(std::array::from_fn(|i| {
            let pick = |bit: usize, axis: usize| if i & bit == 0 { low[axis] } else { high[axis] };
            vec3(pick(1, 0), pick(2, 1), pick(4, 2))
        }))
    }

    /// A block that may stand askew. Each bit of the number of a corner is for one of its ways.
    fn of(corners: [Vec3; 8]) -> Self {
        let faces = [
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ];
        Self(faces.map(|face| face.map(|i| corners[i]).to_vec()).to_vec())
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

/// The town through an opening with these corners in order round it, and beyond the wall that it is in.
fn through(eye: Vec3, opening: [Vec3; 4], out: Vec3) -> Solid {
    let mut town = Solid::block([-FAR_M, FAR_M].map(|far| eye + Vec3::splat(far)));
    town.cut(out.extend(-out.dot(opening[0])));
    let middle = opening.iter().sum::<Vec3>() / 4.0;
    for (i, &corner) in opening.iter().enumerate() {
        let normal = (corner - eye).cross(opening[(i + 1) % 4] - eye).normalize();
        let normal = normal * normal.dot(middle - eye).signum();
        town.cut(normal.extend(-normal.dot(eye)));
    }
    town
}

/// What one sees of it past a house on the other side of the street: what is before its front, round
/// its corner, and over its eaves, which run from `afar` to that corner.
fn past(eye: Vec3, town: Solid, [afar, corner]: [Vec3; 2]) -> [Solid; 3] {
    let along = (corner - afar).normalize();
    // Nothing hangs on the last few inches of its corner.
    let corner = corner - along * 0.1;
    let front = along.cross(Vec3::Y);
    let front = front * front.dot(eye - afar).signum();
    let round = Vec3::Y.cross(corner - eye).normalize();
    let round = round * round.dot(along).signum();
    let over = (afar - eye).cross(corner - eye).normalize();
    let over = over * over.y.signum();
    let mut rest = town;
    [
        front.extend(FRONT_M - front.dot(afar)),
        round.extend(-round.dot(eye)),
        over.extend(-over.dot(eye)),
    ]
    .map(|plane| {
        let mut seen = rest.clone();
        seen.cut(plane);
        rest.cut(-plane);
        seen
    })
}

/// The room of the Hungry Ox and the passage to it, and what one sees by its doors.
fn from_the_ox(eye: Vec3, prospect: Prospect, view: &ViewFrustum) -> Vec<Solid> {
    let mut seen = prospect.blocks.map(Solid::of).to_vec();
    for door in prospect.doors {
        let town = through(eye, door.corners, door.out);
        match door.over_the_way {
            Some(eaves) => seen.extend(past(eye, town, eaves)),
            None => seen.push(town),
        }
    }
    as_far_as_the_view(seen, view)
}

fn as_far_as_the_view(mut seen: Vec<Solid>, view: &ViewFrustum) -> Vec<Solid> {
    for solid in &mut seen {
        for side in &view.half_spaces[..=ViewFrustum::NEAR_PLANE_IDX] {
            solid.cut(side.normal_d());
        }
    }
    seen.retain(|solid| !solid.0.is_empty());
    seen
}

/// The room as far as the view reaches, and last the town through the door.
fn in_sight(eye: Vec3, lift: Vec3, view: &ViewFrustum) -> Vec<Solid> {
    let mut seen: Vec<Solid> = ROOM
        .iter()
        .map(|block| Solid::block(block.map(|corner| corner + lift)))
        .collect();
    let [low, high] = VEIL.map(|corner| corner + lift);
    let door = [low, low.with_x(high.x), high, high.with_x(low.x)];
    seen.push(through(eye, door, Vec3::Z));
    as_far_as_the_view(seen, view)
}

/// Behind the opening picture everything is drawn once, for the card to have all of it ready:
/// who loads a game within one of them walks out of it later.
fn look_around(
    camera: Single<(&GlobalTransform, &Frustum, Has<NoCpuCulling>), With<PlayerCamera>>,
    church: Query<&GlobalTransform, With<Room>>,
    ox: Query<(&Taproom, &GlobalTransform)>,
    mut sight: ResMut<InSight>,
) {
    let (pose, view, opening) = camera.into_inner();
    let eye = pose.translation();
    let church = church.iter().next().map(GlobalTransform::translation);
    let church = church.filter(|&lift| within(eye - lift));
    let ox = ox.iter().next().filter(|_| !drawn_whole("ox"));
    let ox = ox.and_then(|(room, house)| room.prospect(house.translation(), eye));
    sight.0 = match (opening, church, ox) {
        (true, ..) => None,
        (_, Some(lift), _) => Some(in_sight(eye, lift, view)),
        (.., Some(prospect)) => Some(from_the_ox(eye, prospect, view)),
        _ => None,
    };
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
    // Far from the cathedral its lamps cast no shadows.
    for (light, sides, mut drawn) in &mut points {
        if !light.shadow_maps_enabled {
            continue;
        }
        for (side, drawn) in sides.iter().zip(drawn.iter_mut()) {
            spare(side, light.range, drawn);
        }
    }
    for (light, side, mut drawn) in &mut spots {
        if light.shadow_maps_enabled {
            spare(side, light.range, &mut drawn);
        }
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

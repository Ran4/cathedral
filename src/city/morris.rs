//! The game on the first flag behind the east Tallage bollard
//! (`features/implemented/kvarnspelet.md`): the scratches, the men as the engine says they
//! lie ([`cathedral_sim::merels`]), and the player's [`hand`] over them.

mod hand;
mod model;
#[cfg(test)]
mod tests;

pub use hand::MerelsHand;

use super::{CUT_MARGIN_Y, CUT_STEP_M, CutBank};
use crate::smart_actors::WorldClockState;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};
use cathedral_sim::{
    WALK_Y,
    merels::{MerelsView, Place, Point},
};

const BOLLARD_Z: f32 = 22.4;
/// How fast a man goes to where it is put, as the share of the way in a second.
const PUT_DOWN: f32 = 14.0;

fn centre() -> Vec3 {
    // At the 6 m floor repeat this is pixel (328, 829) of ombreval_paving.
    // Keep the entire outer rank between the kerb and the joint at x ≈ 374.
    Vec3::new(
        CutBank::East.kerb_x() + 0.42,
        CUT_MARGIN_Y + CUT_STEP_M,
        BOLLARD_Z + 0.46,
    )
}

/// What lies on the stone: a projection of
/// [`cathedral_sim::EngineMessage::Merels`]. Nothing before the clock has run.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct MerelsBoard(pub Option<MerelsView>);

/// The middle of the board in the street as it is drawn.
#[derive(Resource)]
struct Flag(Vec3);

/// One of the eighteen. Even ones are pebbles and odd ones chips of tile, as
/// in [`MerelsView::men`].
#[derive(Component)]
struct Man(usize);

#[derive(Component)]
struct Ring;

pub(crate) fn install(app: &mut App) {
    app.init_resource::<MerelsBoard>()
        .init_resource::<MerelsHand>()
        .insert_resource(Flag(centre()))
        .add_systems(Startup, spawn)
        .add_systems(Update, (hand::reach, lay, ring).chain());
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut board: ResMut<MerelsBoard>,
    mut flag: ResMut<Flag>,
    clock: Option<Res<WorldClockState>>,
    trial: Option<Res<super::terrain_trial::View>>,
) {
    // The engine-free city has a fixed afternoon sun, and nobody to say what
    // lies here.
    if clock.is_none() {
        board.0 = Some(MerelsView::without_a_clock());
    }
    let middle = centre();
    flag.0 = middle + Vec3::Y * trial.map_or(0., |view| view.flags(middle.xz()));
    let matte = materials.add(StandardMaterial {
        perceptual_roughness: 0.91,
        reflectance: 0.18,
        ..default()
    });
    let range = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 16.0..22.0,
        use_aabb: false,
    };
    commands.spawn((
        Name::new("The Cut · nine men's morris"),
        Mesh3d(meshes.add(model::scratches())),
        MeshMaterial3d(matte.clone()),
        Transform::from_translation(flag.0),
        NotShadowCaster,
        range.clone(),
    ));
    let shapes = [meshes.add(model::pebble()), meshes.add(model::tile())];
    for i in 0..18 {
        let angle = i as f32 * 2.4;
        let size = 0.96 + 0.09 * angle.cos();
        commands.spawn((
            Name::new(["White pebble", "Red tile chip"][i % 2]),
            Man(i),
            Mesh3d(shapes[i % 2].clone()),
            MeshMaterial3d(matte.clone()),
            Transform::from_rotation(Quat::from_rotation_y(angle)).with_scale(Vec3::new(
                size,
                1.0 + 0.13 * angle.sin(),
                1.0,
            )),
            Visibility::Hidden,
            range.clone(),
        ));
    }
    commands.spawn((
        Name::new("The point under the hand"),
        Ring,
        Mesh3d(meshes.add(model::ring())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.93, 0.91, 0.84, 0.42),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })),
        Transform::from_translation(flag.0),
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

/// Whether a place in the street is on the stone with its heaps, so that
/// whatever is set down there would stand on the men.
pub(crate) fn is_on_the_stone(at: Vec3) -> bool {
    const HALF_M: Vec2 = Vec2::new(0.34, 0.5);
    let off = (at.xz() - centre().xz()).abs();
    off.x < HALF_M.x && off.y < HALF_M.y
}

fn on_the_stone(point: Point) -> Vec3 {
    let [x, z] = point.offset_m();
    Vec3::new(x as f32, 0.0, z as f32)
}

/// Where to hang over the stone with the crosshair on a point of the board or
/// on its middle, as the drive action `tp` takes it: a place over the street,
/// a yaw and a pitch. It is so steep that the crosshair finds the point in
/// both cities, where the same height is not as far above the stone.
pub fn over_the_stone(what: &str) -> Option<(Vec3, f32, f32)> {
    const PITCH: f32 = -86.0;
    /// From the eye down to the stone, about.
    const DOWN_M: f32 = 1.4;
    let what = what.trim();
    let over = if what.eq_ignore_ascii_case("middle") {
        Vec3::ZERO
    } else {
        on_the_stone(
            Point::ALL
                .into_iter()
                .find(|point| format!("{point:?}").eq_ignore_ascii_case(what))?,
        )
    };
    let back = DOWN_M / PITCH.to_radians().tan().abs();
    let over = centre() + over + Vec3::X * back;
    // With the Cut ahead, as from where whoever answers stands.
    Some((over.with_y(WALK_Y as f32), 90.0, PITCH))
}

/// Where a man lies, from the middle of the stone. Those still to be laid are
/// in a heap on the side away from the bollard, and those taken lie on the
/// side towards it, the pebbles nearest the Cut.
fn place(man: usize, at: Place) -> Vec3 {
    let side = match at {
        Place::On(point) => return on_the_stone(point),
        Place::Hand => 1.0,
        Place::Taken => -1.0,
    };
    let (row, column) = ((man / 2 / 3) as f32, (man / 2 % 3) as f32);
    // Nobody lays them out with a rule.
    let astray = Vec2::from_angle(man as f32 * 2.1) * 0.003;
    let hand = if man.is_multiple_of(2) { -1.0 } else { 1.0 };
    Vec3::new(
        hand * (0.055 + 0.05 * column) + astray.x,
        0.0,
        side * (0.275 + 0.046 * row) + astray.y,
    )
}

/// Put the men where the engine says that they lie, and the one in the hand
/// under the hand.
fn lay(
    time: Res<Time>,
    board: Res<MerelsBoard>,
    hand: Res<MerelsHand>,
    flag: Res<Flag>,
    mut still: Local<bool>,
    mut men: Query<(&Man, &mut Transform, &mut Visibility)>,
) {
    if *still && !board.is_changed() && !hand.is_changed() {
        return;
    }
    *still = true;
    let share = 1.0 - (-PUT_DOWN * time.delta_secs()).exp();
    for (man, mut transform, mut visibility) in &mut men {
        let Some(view) = &board.0 else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let lies = view.men[man.0];
        let to = match lies {
            Place::On(point) if hand.has_lifted() == Some(point) => flag.0 + hand.over(),
            _ => flag.0 + place(man.0, lies),
        };
        if *visibility == Visibility::Hidden {
            *visibility = Visibility::Inherited;
            transform.translation = to;
            continue;
        }
        let left = to - transform.translation;
        if left.length_squared() < 1e-7 {
            if transform.translation != to {
                transform.translation = to;
            }
            continue;
        }
        *still = false;
        // Over the others, and not through them.
        let over = Vec3::Y * (0.5 * left.xz().length()).min(0.05);
        transform.translation += (left + over) * share;
    }
}

fn ring(
    hand: Res<MerelsHand>,
    flag: Res<Flag>,
    mut rings: Query<(&mut Transform, &mut Visibility), With<Ring>>,
) {
    if !hand.is_changed() {
        return;
    }
    for (mut transform, mut visibility) in &mut rings {
        let Some(point) = hand.ringed() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let to = flag.0 + on_the_stone(point);
        if transform.translation != to {
            transform.translation = to;
        }
        visibility.set_if_neq(Visibility::Inherited);
    }
}

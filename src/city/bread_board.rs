//! Averil's stock at the point where the bread line trades. The wood stays
//! when she sells out. Only the simulation can put another loaf on it.

#[cfg(test)]
mod tests;
mod wood_and_bread;

use bevy::{camera::visibility::VisibilityRange, prelude::*};
use cathedral_sim::{Office, Round, Vec3 as SimVec3, WALK_Y, round::FoodStall};

use crate::smart_actors::{
    WorldClockState,
    local_engine::LocalEngine,
    model::{ActorId, ItemSnapshot, WorldMirror, vec3_from_sim},
};

const AVERIL: &str = "davqn";
const STALL: &str = "The Wickmarket bread stall";
const CAPACITY: usize = 20;
/// Where the bread line trades. The simulation says so too, but only once somebody
/// sells there, and the ground under the board is asked for before that.
const PITCH: SimVec3 = SimVec3::new(-13.875, WALK_Y, 249.875);

#[derive(Component)]
struct Trestle {
    /// The ground where it stands, which the pitch doesn't tell.
    lift: f32,
}

#[derive(Component)]
struct Loaf(usize);

/// One small projection shared by the board and the ordinary carry pose.
/// A stack can disappear entirely and come back with a different item id.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct BreadBoard {
    pitch: Option<Vec3>,
    held: u32,
    shown: usize,
}

fn bread_stall(round: &Round) -> Option<&FoodStall> {
    round.stalls().iter().find(|stall| stall.name == STALL)
}

// The listing matches the whole metadata map. A wet loaf, for instance,
// isn't one of the loaves that a customer at this counter can buy.
fn plain_loaf(item: &ItemSnapshot) -> bool {
    item.kind == "loaf" && item.metadata.is_empty()
}

impl BreadBoard {
    pub(crate) fn displays(&self, actor: &ActorId, item: &ItemSnapshot) -> bool {
        self.shown != 0 && actor.0 == AVERIL && plain_loaf(item)
    }

    fn read(
        stall: &FoodStall,
        mirror: &WorldMirror,
        clock: &WorldClockState,
        baker: &ActorId,
    ) -> Self {
        let held = mirror
            .actor(baker)
            .into_iter()
            .flat_map(|actor| &actor.holds)
            .filter_map(|id| mirror.item(id))
            .filter(|item| plain_loaf(item))
            .fold(0u32, |n, item| n.saturating_add(item.quantity));
        let trading = clock.present
            && matches!(
                clock.office,
                Office::Dayspring | Office::HighWick | Office::Waning
            )
            && stall
                .vendor
                .as_ref()
                .is_some_and(|id| id.as_str() == AVERIL);
        Self {
            pitch: Some(vec3_from_sim(stall.pitch).with_y(0.0)),
            held,
            shown: if trading {
                CAPACITY.min(held as usize)
            } else {
                0
            },
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<BreadBoard>()
        .add_systems(Update, (read_board, lay_out).chain());
}

/// Read the last completed poll, like the clock. Comparing the projection
/// also catches a load with the same revision.
fn read_board(
    engine: Option<NonSend<LocalEngine>>,
    mirror: Option<Res<WorldMirror>>,
    clock: Option<Res<WorldClockState>>,
    mut baker: Local<Option<ActorId>>,
    mut board: ResMut<BreadBoard>,
    time: Res<Time>,
) {
    let stall = engine
        .as_ref()
        .and_then(|e| e.round())
        .and_then(bread_stall);
    let (Some(stall), Some(mirror), Some(clock)) = (stall, mirror, clock) else {
        board.set_if_neq(BreadBoard::default());
        return;
    };
    let baker = baker.get_or_insert_with(|| ActorId(AVERIL.into()));
    if board.set_if_neq(BreadBoard::read(stall, &mirror, &clock, baker))
        && let Some(seller) = stall.vendor.as_ref()
        && let Some(world) = engine.as_ref().and_then(|e| e.world())
    {
        debug!(
            target: "bread_board",
            seconds = time.elapsed_secs_f64(),
            stock = world.held_quantity(seller, &cathedral_sim::ItemMatcher::new("loaf")),
            shown = board.shown,
            sparks = world.wallet_sparks(seller),
            flour = world.held_quantity(seller, &cathedral_sim::ItemMatcher::new("flour")),
            queue = stall.queue.len(),
            "Wickmarket bread"
        );
    }
}

fn trestle_pose(pitch: Vec3) -> Transform {
    // Buyers double back across the handover point after leaving the line.
    // Angle the board beside Averil, between the return walk and the through traffic.
    Transform::from_translation(pitch + Vec3::new(-0.6, 0.0, 1.7))
        .with_rotation(Quat::from_rotation_y(50_f32.to_radians()))
}

fn lay_out(
    board: Res<BreadBoard>,
    mut trestles: Query<(&mut Transform, &mut Visibility), With<Trestle>>,
    mut loaves: Query<(&Loaf, &mut Visibility), Without<Trestle>>,
    seats: Query<&Trestle>,
) {
    if !board.is_changed() {
        return;
    }
    let Ok((mut pose, mut visible)) = trestles.single_mut() else {
        return;
    };
    if let Some(at) = board.pitch {
        let at = at + Vec3::Y * seats.single().unwrap().lift;
        pose.set_if_neq(trestle_pose(at));
        visible.set_if_neq(Visibility::Inherited);
    } else {
        visible.set_if_neq(Visibility::Hidden);
    }
    for (loaf, mut visibility) in &mut loaves {
        visibility.set_if_neq(if loaf.0 < board.shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The same scored crust travels from the board to a customer's palm.
pub(crate) fn loaf_mesh() -> Mesh {
    wood_and_bread::loaf().into_mesh()
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    timber: Handle<StandardMaterial>,
    goods: Handle<StandardMaterial>,
    trial: Option<&super::terrain_trial::View>,
) {
    let lift = trial.map_or(0., |view| {
        let pitch = vec3_from_sim(PITCH).with_y(0.0);
        view.ground(trestle_pose(pitch).translation.xz())
    });
    let loaf = meshes.add(loaf_mesh());
    commands
        .spawn((
            Trestle { lift },
            Name::new("Averil Quern's bread board"),
            Mesh3d(meshes.add(wood_and_bread::trestle().into_mesh())),
            MeshMaterial3d(timber),
            Visibility::Hidden,
        ))
        .with_children(|table| {
            table.spawn((
                Name::new("Flour on the planks"),
                Mesh3d(meshes.add(wood_and_bread::flour().into_mesh())),
                MeshMaterial3d(goods.clone()),
            ));
            for i in 0..CAPACITY {
                table.spawn((
                    Loaf(i),
                    Mesh3d(loaf.clone()),
                    MeshMaterial3d(goods.clone()),
                    wood_and_bread::place(i),
                    Visibility::Hidden,
                    VisibilityRange {
                        start_margin: 0.0..0.0,
                        end_margin: 60.0..85.0,
                        use_aabb: true,
                    },
                ));
            }
        });
}

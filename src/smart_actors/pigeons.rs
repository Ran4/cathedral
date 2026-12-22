//! Two small flocks on the flags. Only one bird in town has the bad
//! foot. It follows the prop under a hand, never an actor's itinerary.
mod model;
mod motion;
#[cfg(test)]
mod tests;

use bevy::{
    camera::{
        primitives::{Frustum, Sphere as ViewSphere},
        visibility::{NoFrustumCulling, VisibilitySystems},
    },
    ecs::system::SystemParam,
    math::{vec2, vec3},
    prelude::*,
};
use cathedral_sim::Office;

use super::{
    WorldClockState,
    hands::{HandoverFeedback, HandoverFlight, HeldProp},
    interaction::InteractionState,
    model::{ItemId, WorldMirror},
    saving::WorldLoaded,
};
use crate::{
    city::CobbleRoadNetwork,
    controller::{PhysicalPosition, PlayerCamera, PlayerController},
    ground::Land,
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
    soundscape::{SoundscapeCue, SoundscapeSet},
};
use motion::{Bird, Feet, Flock};

// The Harne Road side of the crier's platform, and the clear
// approach between the Gradine stalls. Both have 5 m of open stone.
// The birds know their height over it, and only what is drawn or heard
// has the height of the street as well.
const BELLSTAND: Vec2 = vec2(24.5, -177.);
const GRADINE: Vec2 = vec2(0., 129.);
const DRAW_M: f32 = 55.;

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundscapeCue>()
        .add_systems(Startup, spawn)
        .add_systems(Update, advance.in_set(SoundscapeSet::EmitCues))
        .add_systems(PostUpdate, draw.after(VisibilitySystems::UpdateFrusta));
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let plumage = materials.add(StandardMaterial {
        perceptual_roughness: 0.72,
        reflectance: 0.21,
        ..default()
    });
    for centre in [BELLSTAND, GRADINE] {
        let flock = Flock::new(centre);
        commands.spawn((
            Name::new(format!("Pigeons of the {}", flock.site())),
            flock,
            Mesh3d(meshes.add(idle_batch_mesh())),
            MeshMaterial3d(plumage.clone()),
            NoFrustumCulling,
        ));
    }
}

/// Read on Update, with the reconciled hands and propagated transforms
/// from the frame just shown. A stall loaf and the hand-over arc have no
/// HeldProp. InheritedVisibility, unlike view culling, works behind us too.
#[derive(SystemParam)]
struct Hands<'w, 's> {
    props: Query<
        'w,
        's,
        (
            &'static HeldProp,
            &'static GlobalTransform,
            &'static InheritedVisibility,
        ),
    >,
    mirror: Res<'w, WorldMirror>,
    selection: Res<'w, InteractionState>,
    transfers: MessageReader<'w, 's, HandoverFeedback>,
    flights: Query<'w, 's, Entity, With<HandoverFlight>>,
    incoming: Local<'s, Vec<(ItemId, Entity)>>,
    land: Land<'w>,
}

impl Hands<'_, '_> {
    // The first-person player has no BodyRig. The quickbar selects their
    // item and the oldest standing offer occupies the other hand. A sale
    // enters holds *before* the catch. Wait for the flight to retire.
    fn player_shows_loaf(&mut self) -> bool {
        let Some(player) = self.mirror.player_id().and_then(|id| self.mirror.actor(id)) else {
            return false;
        };
        // All arcs use the same duration. Only flights already airborne
        // at receipt can delay this catch, never a later sale elsewhere.
        let flights = &self.flights;
        self.incoming.retain(|(_, e)| flights.contains(*e));
        for handover in self.transfers.read() {
            if let HandoverFeedback::StallSale { buyer, item, .. }
            | HandoverFeedback::Accepted {
                recipient: buyer,
                item,
                ..
            } = handover
                && buyer == &player.id
            {
                self.incoming
                    .extend(flights.iter().map(|e| (item.clone(), e)));
            }
        }
        let offered = self
            .mirror
            .offers()
            .filter(|o| o.giver_id == player.id)
            .min_by(|a, b| (a.created_seq, &a.item_id).cmp(&(b.created_seq, &b.item_id)))
            .map(|o| &o.item_id);
        [self.selection.selected_item.as_ref(), offered]
            .into_iter()
            .flatten()
            .any(|id| {
                player.holds.contains(id)
                    && !self.incoming.iter().any(|(item, _)| item == id)
                    && self.mirror.item(id).is_some_and(|item| {
                        item.kind == "loaf"
                            && item.visual_key == "loaf"
                            && player.pockets.iter().filter(|(_, key)| key == id).count()
                                < item.quantity as usize
                    })
            })
    }

    /// `player` is a height over the street, like that of the bird.
    fn nearest(&mut self, bird: Vec2, player: Option<Vec3>) -> Option<Vec2> {
        // Keep tracking catches during jumps even though an airborne
        // player's hand is out of the walking bird's reach.
        let shows_loaf = self.player_shows_loaf();
        let own = player
            .filter(|_| shows_loaf)
            .map(|body| body + Vec3::Y * 0.35);
        let head = vec3(bird.x, 0.24, bird.y);
        self.props
            .iter()
            .filter(|(prop, _, visible)| visible.get() && prop.visual_key == "loaf")
            .map(|(_, grip, _)| self.land.level(grip.translation()))
            .chain(own)
            .filter(|at| {
                (0.05..=2.2).contains(&at.y) && at.xz().distance_squared(BELLSTAND) <= 5.2 * 5.2
            })
            .min_by(|a, b| {
                a.distance_squared(head)
                    .total_cmp(&b.distance_squared(head))
            })
            .map(|at| at.xz())
    }
}

fn advance(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    mut loads: MessageReader<WorldLoaded>,
    player: Single<(&PlayerController, &PhysicalPosition)>,
    mut previous: Local<Option<Vec2>>,
    mut hands: Hands,
    mut flocks: Query<&mut Flock>,
    mut cues: MessageWriter<SoundscapeCue>,
) {
    let (controller, position) = *player;
    let loaded = loads.read().count() > 0;
    if loaded {
        hands.incoming.clear();
        hands.transfers.clear();
    }
    let daytime = clock.present
        && matches!(
            clock.office,
            Office::Dayspring | Office::HighWick | Office::Waning
        );
    let at = hands.land.level(position.current);
    let on_ground = !controller.flying && controller.is_grounded() && (0.8..1.1).contains(&at.y);
    let feet = on_ground.then(|| Feet::new(*previous, at.xz(), controller.velocity().xz()));
    *previous = on_ground.then_some(at.xz());

    for mut flock in &mut flocks {
        if loaded || flock.day != daytime.then_some(clock.day) {
            *flock = Flock::new(flock.centre);
            flock.day = daytime.then_some(clock.day);
        }
        if !daytime || loaded || time.delta_secs() == 0. {
            continue;
        }
        if !flock.airborne() && at.xz().distance_squared(flock.centre) > (DRAW_M + 6.).powi(2) {
            continue;
        }
        let loaf = if flock.centre == BELLSTAND {
            hands.nearest(flock.birds[0].at, on_ground.then_some(at))
        } else {
            None
        };
        let aloft = flock.airborne();
        let parting = flock.parting();
        let now = time.elapsed_secs();
        if let Some(position) = flock.step(feet, loaf, time.delta_secs()) {
            let position = hands.land.over(position);
            cues.write(SoundscapeCue::PigeonFlush { position });
            info!(
                "[pigeons] {} flush {now:.3}s at {:.2} m/s from {position:?}",
                flock.site(),
                controller.horizontal_speed()
            );
        } else if aloft && !flock.airborne() {
            info!("[pigeons] {} landed {now:.3}s", flock.site());
        } else if !aloft && !parting && flock.parting() && controller.horizontal_speed() > 0. {
            info!(
                "[pigeons] {} part {now:.3}s at {:.2} m/s",
                flock.site(),
                controller.horizontal_speed()
            );
        }
    }
}

fn draw(
    camera: Single<(&GlobalTransform, &Frustum), With<PlayerCamera>>,
    roads: Option<Res<CobbleRoadNetwork>>,
    land: Land,
    flocks: Query<(&Flock, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scratch: Local<BatchScratch>,
) {
    let (camera, view) = *camera;
    let eye = camera.translation();
    for (flock, mesh) in &flocks {
        if flock.day.is_some() && eye.xz().distance_squared(flock.centre) < (DRAW_M + 6.).powi(2) {
            for bird in &flock.birds {
                let mut feet = land.over(vec3(bird.at.x, bird.height, bird.at.y));
                let distance = eye.distance_squared(feet);
                let bounds = ViewSphere {
                    center: feet.into(),
                    radius: 0.6,
                };
                if distance < DRAW_M * DRAW_M && view.intersects_sphere(&bounds, true) {
                    feet.y += if roads.as_deref().is_some_and(|r| r.contains(bird.at)) {
                        0.024
                    } else {
                        0.012
                    };
                    model::draw(&mut scratch, bird, feet, distance < 18. * 18.);
                }
            }
        }
        write_batch_mesh_reusing(&mut meshes, &mesh.0, &mut scratch);
    }
}

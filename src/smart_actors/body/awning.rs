//! One invitation shared by the Wickmarket and Bellfoot. The round already
//! brings people under these roofs. Only their arms and eyes belong here.

use super::*;
use crate::{
    city::bread_awning,
    controller::{CollisionWorld, EYE_OFFSET, PlayerController},
    ground::{Ground, Land},
    smart_actors::{
        SmartActorSet, WorldClockState, local_engine::LocalEngine, saving::WorldLoaded,
    },
    weather::{PrecipitationOcclusionMap, WorldWeatherState},
};
use cathedral_sim as sim;
use sim::{Office, round::residents::ResidentPhase};

#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        notice
            .after_ignore_deferred(track_reflex_signals)
            .before_ignore_deferred(animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
    #[cfg(debug_assertions)]
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_AWNING",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
    {
        app.add_systems(
            PostUpdate,
            capture
                .after(TransformSystems::Propagate)
                .before_ignore_deferred(SmartActorSet::DrainBridge),
        );
    }
}

const RANGE_M: f32 = 12.;
const UNFOLD: f64 = 0.28;
const LOOK: f64 = 1.95;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Roof {
    Bread,
    Bellfoot,
}

impl Roof {
    fn nearby(eyes: Vec3) -> Option<Self> {
        // Both places are on the walk plane. Exclude the stair above the
        // passage, even though its XZ also falls in the shelter polygon.
        if (eyes.y - (sim::WALK_Y as f32 + EYE_OFFSET)).abs() > 0.65 {
            return None;
        }
        let p = eyes.xz();
        if p.distance_squared(bread_awning::CENTRE) <= (RANGE_M + 4.).powi(2) {
            Some(Self::Bread)
        } else if p.distance_squared(vec2(37.5, -170.)) <= (RANGE_M + 7.).powi(2) {
            Some(Self::Bellfoot)
        } else {
            None
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Bread => "wickmarket_bread_awning",
            Self::Bellfoot => "bellfoot_passage",
        }
    }

    fn under(self, p: Vec3, cover: &PrecipitationOcclusionMap, ground: &Ground) -> bool {
        // Bellfoot's social polygon includes paving outside both walls
        // and beyond the lintel. Use the actual boarded bay and stair.
        let inside = match self {
            Self::Bread => bread_awning::height(p.x, p.z).is_some(),
            Self::Bellfoot => {
                (35.15..39.95).contains(&p.x)
                    && (-176.0..-163.5).contains(&p.z)
                    && ground.level(p).y < 3.15
            }
        };
        inside && cover.is_sheltered(p)
    }

    // The survey polygon also includes open approaches. Trust the physical
    // cover map for this one roof, retaining every other shelter and room.
    fn other_cover(self, eyes: Vec3, world: &sim::World) -> bool {
        let body = (eyes - Vec3::Y * EYE_OFFSET).as_dvec3();
        if self != Self::Bellfoot {
            return world.is_sheltered(body);
        }
        world
            .shelters
            .shelters()
            .iter()
            .any(|s| s.id != self.id() && s.contains(body))
            || world
                .nav
                .as_ref()
                .is_some_and(|nav| nav.rooms().space_of(body).is_some())
    }

    fn exposure(
        self,
        eyes: Vec3,
        map: &PrecipitationOcclusionMap,
        ground: &Ground,
        covered: bool,
    ) -> Exposure {
        if self.under(eyes, map, ground) {
            Exposure::Inside
        } else if covered || map.is_sheltered(eyes) {
            Exposure::OtherCover
        } else {
            Exposure::Open
        }
    }

    fn waiting(self, world: &sim::World, round: &sim::Round, who: &str) -> bool {
        let Some(actor) = world.characters.get(who) else {
            return false;
        };
        let id = actor.id();
        // A stopped customer, the baker and a shopper crossing the edge
        // aren't a party. Residents have their own local reservations.
        (round.weather_shelter(world, id) == Some(self.id())
            || actor
                .state
                .resident
                .as_ref()
                .is_some_and(|r| r.phase == ResidentPhase::Sheltering && r.sheltered))
            && world.is_present(id)
            && world
                .shelter_at(actor.position_m())
                .is_some_and(|s| s.id == self.id())
            && actor.is_settled()
            && !actor.is_walking()
            && actor.state.intent.is_none()
            && actor.active_gesture().is_none()
            && !actor.state.leaving_city
            && !world.custody.holds(id)
            && !world.custody.is_escorting(id)
            && world.active_transform_job(id).is_none()
            && round
                .errand_debug(id)
                .is_none_or(|e| e.phase == sim::RoundPhase::Idle)
            && !matches!(
                round.motion_cause(world, id),
                sim::round::motion::MotionCause::Water
                    | sim::round::motion::MotionCause::Food
                    | sim::round::motion::MotionCause::Market
            )
    }
}

struct Guest<'a> {
    entity: Entity,
    name: &'a str,
    forward: Vec2,
    eye: Vec3,
    attentive: bool,
    hands_free: bool,
}

impl<'a> Guest<'a> {
    fn from_pose(
        entity: Entity,
        id: &'a ActorId,
        root: &Transform,
        state: &BodyPoseState,
        now: f64,
    ) -> Self {
        Self {
            entity,
            name: &id.0,
            eye: eye_position(root.translation, state.rest.pelvis.scale.y),
            forward: root.forward().xz(),
            attentive: state.free_to_look(now) && !state.itch.active() && !state.needle.raised(),
            hands_free: state.idle_arms.hands_free
                && !state.carry_target
                && state.carry_blend < 0.01
                && !state.uses_stick(),
        }
    }

    fn distance_sq(&self, player: Vec3) -> f32 {
        self.eye.xz().distance_squared(player.xz())
    }

    fn can_invite(&self, player: Vec3, solids: &CollisionWorld) -> bool {
        let d = player - self.eye;
        self.attentive && self.hands_free
            && self.distance_sq(player) <= RANGE_M * RANGE_M
            // Within sixty degrees of the chest, inside the ordinary neck limit.
            && self.forward.dot(d.xz().normalize_or_zero()) >= 0.5
            && solids.nearest_ray_hit(self.eye, d, d.length()).is_none()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Exposure {
    Open,
    OtherCover,
    Inside,
}

// One latch for the player across actors, roofs, offices and semantic
// weather revisions. An interrupted invitation is still spent.
#[derive(Debug, Default)]
pub(super) struct Welcome {
    invited: Option<Roof>,
    hand: Option<(Entity, f64)>,
    outside: bool,
    joined: Option<f64>,
    heads: Vec<Entity>,
}

impl Welcome {
    fn suspend(&mut self) {
        self.hand = None;
        self.outside = false;
        self.heads.clear();
    }

    fn weather(&mut self, clock: &WorldClockState, sky: &WorldWeatherState) -> bool {
        let sky = sky.present.then_some(sky.current);
        if sky.is_some_and(|s| s.precipitation <= 0.) {
            if self.invited.is_some() {
                *self = Self::default();
            }
            return false;
        }
        clock.present
            && matches!(clock.office, Office::Dayspring | Office::HighWick | Office::Waning)
            // The interpolated amount can cross the threshold before
            // the name of the front changes.
            && sky.is_some_and(|s| s.precipitation >= 0.22)
    }

    fn visit<'a>(
        &mut self,
        now: f64,
        roof: Roof,
        player: Vec3,
        exposure: Exposure,
        solids: &CollisionWorld,
        company: impl Iterator<Item = Guest<'a>>,
    ) {
        if let Some(invited) = self.invited {
            let inside = exposure == Exposure::Inside;
            if roof != invited
                || self
                    .joined
                    .is_some_and(|at| !inside || now - at >= LOOK + 0.4)
            {
                self.suspend();
                return;
            }
            let entered = self.outside && inside && self.joined.is_none();
            self.outside = !inside;
            if !entered && self.hand.is_none() && self.heads.is_empty() {
                return;
            }
            let party: Vec<_> = company.filter(|g| g.attentive).collect();
            if entered {
                self.joined = Some(now);
                self.heads.extend(party.iter().map(|g| g.entity));
                debug!(target: "awning", seconds = now, roof = roof.id(), heads = self.heads.len(),
                    x = player.x, z = player.z, "Joined shelter");
            } else {
                self.heads.retain(|e| party.iter().any(|g| g.entity == *e));
            }
            // Finish an arm already in the air with a short release as
            // the guest arrives. New work always takes the arm at once.
            self.hand = self.hand.filter(|&(host, began)| {
                let t = now - began - UNFOLD;
                t < f64::from(OneShotGesture::Beckon.duration_seconds())
                    && self
                        .joined
                        .is_none_or(|at| t >= 0. && now - at < f64::from(GESTURE_RAMP_OUT_S))
                    && party.iter().any(|g| g.entity == host && g.hands_free)
            });
            return;
        }

        if exposure != Exposure::Open {
            return;
        }
        let mut count = 0;
        let nearest = company
            .inspect(|_| count += 1)
            .filter(|g| g.can_invite(player, solids))
            .min_by(|a, b| {
                a.distance_sq(player)
                    .total_cmp(&b.distance_sq(player))
                    .then(a.name.cmp(b.name))
            });
        if count >= 2
            && let Some(host) = nearest
        {
            self.invited = Some(roof);
            self.outside = true;
            self.hand = Some((host.entity, now));
            debug!(target: "awning", seconds = now, roof = roof.id(), actor = host.name,
                distance = host.distance_sq(player).sqrt(), company = count,
                x = player.x, z = player.z, "Invitation");
        }
    }

    pub(super) fn cue(&self, e: Entity, seed: u32, now: f64) -> Option<Cue> {
        if let Some((host, began)) = self.hand
            && host == e
        {
            let release = self.joined.map_or(1., |at| {
                1. - smoothstep(0., GESTURE_RAMP_OUT_S, (now - at) as f32)
            });
            return Some(Cue::Beckon {
                t: (now - began - UNFOLD) as f32,
                release,
            });
        }
        if !self.heads.contains(&e) {
            return None;
        }
        let elapsed = now - self.joined? - (0.06 + 0.32 * f64::from(hash01(seed, 100)));
        (0.0..LOOK).contains(&elapsed).then_some(Cue::Glance)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Cue {
    Beckon { t: f32, release: f32 },
    Glance,
}

impl Cue {
    pub(super) fn beckoning(self) -> bool {
        matches!(self, Self::Beckon { .. })
    }

    pub(super) fn look(
        self,
        state: &BodyPoseState,
        now: f64,
        speed: f32,
        busy: bool,
        root: &Transform,
        eyes: Vec3,
    ) -> Option<Vec3> {
        match self {
            Self::Beckon { .. }
                if !busy && state.free_to_look(now) && speed < SETTLED_SPEED_MPS as f32 =>
            {
                Some(eyes)
            }
            Self::Glance => state.player_glance(now, speed, busy, root, eyes),
            _ => None,
        }
    }

    pub(super) fn beckon(self, pose: &mut PoseDeltas, root: &Transform, eyes: Vec3) {
        let Self::Beckon { t, release } = self else {
            return;
        };
        let duration = OneShotGesture::Beckon.duration_seconds();
        if !(0.0..duration).contains(&t) {
            return;
        }
        // The usual Beckon beat, elbow out and curling up towards the
        // shoulder so it reads above the loaves. Never take the verb slot.
        let yaw = offer_aim(root, eyes)
            .0
            .clamp(-GESTURE_FACE_YAW_CLAMP_RAD, GESTURE_FACE_YAW_CLAMP_RAD);
        let weight = release * one_shot_weight(t, duration);
        pose.right_upper_arm.blend_over(
            JointDelta::from_rotation(
                Quat::from_rotation_y(yaw - 0.60) * Quat::from_rotation_x(1.09),
            ),
            weight,
        );
        pose.right_forearm.blend_over(
            JointDelta::from_rotation(Quat::from_rotation_x(beckon_curl(t / duration))),
            weight,
        );
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn notice(
    time: Res<Time>,
    clock: Res<WorldClockState>,
    weather: Option<Res<WorldWeatherState>>,
    cover: Option<Res<PrecipitationOcclusionMap>>,
    solids: Option<Res<CollisionWorld>>,
    engine: NonSend<LocalEngine>,
    player: Query<&PlayerController>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    land: Land,
    actors: Query<
        (
            Entity,
            &ActorId,
            &Transform,
            &BodyPoseState,
            Option<&seated::Seat>,
            Option<&wall_rest::Idler>,
        ),
        (With<ActorView>, Without<Wheelman>, Without<pillory::Kit>),
    >,
    inbox: Res<MovementInbox>,
    mut loads: MessageReader<WorldLoaded>,
    mut reflex: ResMut<ReflexState>,
) {
    let now = time.elapsed_secs_f64();
    let ReflexState {
        welcome, talkers, ..
    } = &mut *reflex;
    if loads.read().count() > 0 {
        *welcome = default();
        return;
    }
    if !weather.is_some_and(|sky| welcome.weather(&clock, &sky))
        || !player.single().is_ok_and(|c| !c.flying)
    {
        welcome.suspend();
        return;
    }
    let Ok(camera) = camera.single() else {
        welcome.suspend();
        return;
    };
    let eyes = camera.translation();
    let level = land.level(eyes);
    let Some(roof) = Roof::nearby(level) else {
        welcome.suspend();
        return;
    };
    let (Some(cover), Some(solids), Some(world), Some(round)) =
        (cover, solids, engine.world(), engine.round())
    else {
        welcome.suspend();
        return;
    };
    let exposure = roof.exposure(eyes, &cover, &land, roof.other_cover(level, world));
    // Scan only when an invitation or a look is possible. Keep the
    // authoritative claims and the visible bodies in agreement.
    let company = actors
        .iter()
        .filter_map(|(entity, id, root, state, seat, wall)| {
            if !roof.under(root.translation, &cover, &land) || !roof.waiting(world, round, &id.0) {
                return None;
            }
            let mut guest = Guest::from_pose(entity, id, root, state, now);
            guest.attentive &= !seat.is_some_and(seated::Seat::active)
                && wall.and_then(wall_rest::Idler::pose).is_none()
                && !inbox.0.get(id).is_some_and(|m| m.swaddle_lift.is_some())
                && !(clock.office == Office::Waning
                    && sim::round::one_shadow::CHILDREN.contains(&id.0.as_str()))
                && !talkers.iter().any(|(who, line)| {
                    line.until > now && (who == id || line.partner.as_ref() == Some(id))
                });
            Some(guest)
        });
    welcome.visit(now, roof, eyes, exposure, &solids, company);
}

// Measure the propagated joints the private camera actually sees. Read
// before the next drain so the cue and the arm belong to the same frame.
#[cfg(debug_assertions)]
#[allow(clippy::too_many_arguments)]
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    engine: NonSend<LocalEngine>,
    reflex: Res<ReflexState>,
    cover: Res<PrecipitationOcclusionMap>,
    land: Land,
    actors: Query<(Entity, &ActorId, &BodyRig, &BodyPoseState)>,
    parts: Query<&GlobalTransform>,
    camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    player: Single<&PlayerController>,
) {
    if shots.is_empty() {
        return;
    }
    let eyes = camera.1.translation();
    let (Some(roof), Some(world), Some(round)) = (
        Roof::nearby(land.level(eyes)),
        engine.world(),
        engine.round(),
    ) else {
        return;
    };
    for (entity, id, rig, state) in &actors {
        if state.tier != PoseTier::A || !roof.waiting(world, round, &id.0) {
            continue;
        }
        let head = parts.get(rig.head).unwrap();
        let palm = parts.get(rig.right_palm).unwrap().translation();
        let pixel = |p| {
            camera
                .0
                .world_to_viewport(camera.1, p)
                .unwrap_or(Vec2::NEG_ONE)
        };
        let at = pixel(head.translation());
        let hand = pixel(palm);
        let cue = reflex.welcome.cue(entity, state.seed, state.last_eval);
        let to_player = (eyes - head.translation()).xz().normalize_or_zero();
        let facing = head.forward().xz().normalize_or_zero();
        debug!(target:"awning", seconds = time.elapsed_secs_f64(), roof = roof.id(), actor = id.0.as_str(),
            walk = !player.flying, grounded = player.is_grounded(), px = eyes.x, pz = eyes.z,
            covered = cover.is_sheltered(eyes), inside = roof.under(eyes, &cover, &land),
            x = at.x, y = at.y, hx = hand.x, hy = hand.y, wrist = palm.y - head.translation().y,
            beckon = matches!(cue, Some(Cue::Beckon { t, .. }) if t >= 0.),
            glance = matches!(cue, Some(Cue::Glance)), blend = state.gaze_blend,
            dx = facing.x, dz = facing.y, aim = facing.dot(to_player), "Shelter pose");
    }
}

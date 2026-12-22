//! The street play on the west lip of the Wickmarket. Its clock, the
//! actors' feet and the puppeteer's two hands are three different things.
mod model;
#[cfg(test)]
mod tests;

use crate::{
    controller::DynamicBarrier,
    ground::Land,
    smart_actors::{WorldClockState, actors::ActorView, model::ActorId, saving::WorldLoaded},
};
use bevy::{camera::visibility::VisibilityRange, math::vec3, prelude::*};
use cathedral_sim::{Office, Weekday};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2, TAU};

// Local +Z faces the street (+X). The playing board is the model's zero.
// The nearest edge of the seven-metre West Approach is X = -21.
const SILL: Vec3 = vec3(-22.45, 1.26, 271.25);
const HALF: Vec3 = vec3(0.45, 1.26, 1.0);
pub(crate) const VOICE: Vec3 = vec3(SILL.x + 0.12, SILL.y + 0.52, SILL.z);
const CLERKS: [&str; 3] = ["ar5tl", "az2sm", "a7pcr"];
const DUCK_AT: f32 = 7.0;
const CLEAR_AT: f32 = 8.0;
const THROW: f32 = 0.44;
const TOOL: f32 = THROW * SQRT_2;
const SHOULDER: f32 = 0.335;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hand {
    Boatman,
    Butcher,
}

impl Hand {
    fn inward(self) -> f32 {
        match self {
            Self::Boatman => 1.,
            Self::Butcher => -1.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cue {
    Squeak,
    Clack(Hand),
    Laugh,
}

// Challenge, answer, two quick blows and a long enough rest to hear
// the last laugh. Both the stroke curves and the sounds read this score.
const PERIOD: f32 = 8.4;
const SCORE: [(f32, Cue); 6] = [
    (0.55, Cue::Squeak),
    (1.40, Cue::Clack(Hand::Boatman)),
    (3.20, Cue::Clack(Hand::Butcher)),
    (4.60, Cue::Clack(Hand::Butcher)),
    (5.55, Cue::Clack(Hand::Boatman)),
    (6.15, Cue::Laugh),
];

#[derive(Default, Resource)]
pub(crate) struct Show {
    day: Option<i64>,
    hide_until: f64,
    lift: f32,
    phase: f32,
    beat: Option<(f32, Cue)>,
}

fn market(clock: Option<&WorldClockState>) -> Option<i64> {
    clock
        .filter(|c| {
            c.present
                && c.weekday == Weekday::Highmarket
                && matches!(c.office, Office::HighWick | Office::Waning)
        })
        .map(|c| c.day)
}

impl Show {
    pub(crate) fn cue(&self) -> Option<Cue> {
        self.beat.map(|(_, cue)| cue)
    }

    pub(crate) fn playing(&self) -> bool {
        self.day.is_some() && self.lift == 1.
    }

    fn advance(&mut self, now: f64, dt: f32, day: Option<i64>, loaded: bool, nearest: f32) {
        let fresh = loaded || day != self.day;
        if fresh {
            *self = Self {
                day,
                lift: if day.is_some() && nearest > DUCK_AT {
                    1.
                } else {
                    0.
                },
                ..default()
            };
        }
        self.beat = None;
        if day.is_none() {
            return;
        }

        // Latch the retreat through the last coat, with an extra metre
        // on the way out. Finish the drop even if a passer turns back.
        let limit = if self.lift < 1. { CLEAR_AT } else { DUCK_AT };
        if nearest <= limit {
            self.hide_until = now + 0.65;
        }
        if now < self.hide_until {
            self.lift = (self.lift - dt / 0.24).max(0.);
            if self.lift == 0. {
                self.phase = 0.;
            }
        } else if self.lift < 1. {
            self.lift = (self.lift + dt / 0.53).min(1.);
        } else if !fresh {
            let previous = self.phase;
            self.phase = (previous + dt) % PERIOD;
            // No replay after a stall or a whole missed performance.
            // There is at most one contact per ordinary (<= 250 ms) frame.
            if dt <= 0.5 {
                self.beat = SCORE
                    .into_iter()
                    .find(|&(at, _)| previous < at && at <= self.phase);
            }
        }
    }

    fn pose(&self) -> Pose {
        // Hold the exact meeting point for the sounding frame, even when
        // a slow frame has already crossed into the recoil.
        Pose::at(self.beat.map_or(self.phase, |(at, _)| at), self.lift)
    }
}

fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

struct Pose {
    t: f32,
    drop: f32,
    attacker: Hand,
    wind: f32,
    strike: f32,
    flinch: f32,
}

impl Pose {
    fn at(t: f32, lift: f32) -> Self {
        let (dt, attacker) = SCORE
            .into_iter()
            .find_map(|(at, cue)| match cue {
                Cue::Clack(who) if (-0.62..0.32).contains(&(t - at)) => Some((t - at, who)),
                _ => None,
            })
            .unwrap_or((1., Hand::Boatman));
        Self {
            t,
            drop: (1. - ease(lift)) * 1.12,
            attacker,
            wind: ease((dt + 0.62) / 0.32) * ease(-dt / 0.30),
            strike: ease((dt + 0.26) / 0.26) * ease((0.26 - dt) / 0.26),
            flinch: ease(dt / 0.09) * ease((0.32 - dt) / 0.23),
        }
    }

    fn player(&self, hand: Hand, tool: bool) -> Transform {
        let k = hand.inward();
        let leads = hand == self.attacker;
        let draw = self.wind * if leads { 1. } else { 0.32 };
        let recoil = self.flinch * if leads { 0.34 } else { 1. };
        let beat = self.t * TAU / PERIOD;
        let idle = (beat * 6. + k).sin();
        let laugh = ease((self.t - 6.15) / 0.12) * ease((7.3 - self.t) / 0.38);
        // Both shoulders arrive one THROW from the point of contact.
        // Shift that point towards the defender as the attacker leans in.
        let contact = self.attacker.inward() * 0.073;
        let x = -k * (0.50 + draw * 0.058 + recoil * 0.065);
        let y = SHOULDER + 0.023 * idle + 0.036 * draw - 0.056 * recoil
            + 0.025 * laugh * (beat * 29.).sin();
        let pivot = vec3(
            x + (contact - k * THROW - x) * self.strike,
            y + (SHOULDER - y) * self.strike - self.drop,
            0.,
        );
        let angle = if tool {
            let raised = 0.96 + 0.052 * idle + 0.29 * draw + 0.18 * recoil;
            raised + (FRAC_PI_4 - raised) * self.strike
        } else {
            0.036 * (beat * 4.).cos()
                + 0.12 * draw
                + 0.19 * recoil
                + self.strike * if leads { -0.21 } else { 0.10 }
        };
        Transform::from_translation(pivot).with_rotation(Quat::from_rotation_z(k * angle))
    }

    fn ox(&self) -> Transform {
        let tug = self.attacker.inward() * (self.strike * 0.055 + self.flinch * 0.035);
        let tilt = -2.5 * tug;
        // Tip about the outer hoof before jumping clear of the board.
        let foot = if tilt > 0. { -0.222 } else { 0.151 };
        Transform::from_xyz(tug, self.flinch * 0.082 - foot * tilt.sin(), 0.191)
            .with_rotation(Quat::from_rotation_z(tilt))
    }
}

#[derive(Component)]
enum Part {
    Man(Hand),
    Tool(Hand),
    Ox,
}

#[derive(Component)]
struct Booth;

pub(super) fn install(app: &mut App) {
    app.add_message::<WorldLoaded>()
        .init_resource::<Show>()
        .add_systems(Startup, spawn)
        .add_systems(Update, (conduct, animate).chain_ignore_deferred());
    crate::soundscape::puppet_booth::install(app);
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    trial: Option<Res<super::terrain_trial::View>>,
) {
    let sill = SILL;
    let sill = sill + Vec3::Y * trial.map_or(0., |view| view.ground(sill.xz()));
    let paint = materials.add(StandardMaterial {
        perceptual_roughness: 0.86,
        reflectance: 0.22,
        ..default()
    });
    let mut batch = |name: &'static str, data: super::MeshData| {
        (
            Name::new(name),
            Mesh3d(meshes.add(data.into_mesh())),
            MeshMaterial3d(paint.clone()),
            Visibility::Hidden,
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 60.0..72.0,
                use_aabb: false,
            },
        )
    };
    use Hand::*;
    commands.spawn((
        Booth,
        batch("The thin ox · Wickmarket", model::stage()),
        Transform::from_translation(sill).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        DynamicBarrier {
            half_size: HALF,
            active: false,
        },
        children![
            (Part::Man(Boatman), batch("Boatman", model::man(Boatman))),
            (Part::Tool(Boatman), batch("Oar", model::tool(Boatman))),
            (Part::Man(Butcher), batch("Butcher", model::man(Butcher))),
            (Part::Tool(Butcher), batch("Cleaver", model::tool(Butcher))),
            (Part::Ox, batch("Thin ox", model::ox())),
        ],
    ));
}

// Update sees the reconciled and interpolated roots that will be propagated
// for this frame. A snapshot alone misses movement between world revisions.
pub(crate) fn conduct(
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    actors: Query<(&ActorId, &Transform), With<ActorView>>,
    mut loads: MessageReader<WorldLoaded>,
    mut show: ResMut<Show>,
    land: Land,
    #[cfg(debug_assertions)] shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
) {
    let loaded = loads.read().count() > 0;
    let day = market(clock.as_deref());
    if day.is_none() && show.day.is_none() {
        return;
    }
    let nearest = actors
        .iter()
        .filter(|(id, at)| {
            CLERKS.contains(&id.0.as_str()) && (land.level(at.translation).y - SILL.y).abs() < 1.5
        })
        .map(|(id, at)| (at.translation.xz().distance(SILL.xz()), id, at))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let now = time.elapsed_secs_f64();
    show.advance(
        now,
        time.delta_secs(),
        day,
        loaded,
        nearest.map_or(f32::INFINITY, |c| c.0),
    );
    #[cfg(debug_assertions)]
    if !shots.is_empty()
        && let Some((distance, id, coat)) = nearest
    {
        debug!(target: "puppet_booth", seconds = now, actor = id.0.as_str(),
            x = coat.translation.x, z = coat.translation.z, distance,
            lift = show.lift, phase = show.pose().t, cue = ?show.cue(), "The thin ox");
    }
}

fn animate(
    show: Res<Show>,
    mut booth: Single<(&mut Visibility, &mut DynamicBarrier), With<Booth>>,
    mut pieces: Query<(&Part, &mut Transform, &mut Visibility), Without<Booth>>,
) {
    if !show.is_changed() {
        return;
    }
    let open = show.day.is_some();
    booth.0.set_if_neq(if open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if booth.1.active != open {
        booth.1.active = open;
    }
    if !open {
        return;
    }
    let pose = show.pose();
    for (part, mut transform, mut visible) in &mut pieces {
        let down = show.lift == 0. && !matches!(part, Part::Ox);
        visible.set_if_neq(if down {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        transform.set_if_neq(match *part {
            Part::Man(hand) => pose.player(hand, false),
            Part::Tool(hand) => pose.player(hand, true),
            Part::Ox => pose.ox(),
        });
    }
}

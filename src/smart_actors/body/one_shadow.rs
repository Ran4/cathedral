//! Two children, one short step. The round owns both roots, their headings
//! and the impact time. Nothing here changes the gaze or carries a prop.
use super::*;
use crate::{
    fonts::CathedralFonts,
    ground::Land,
    smart_actors::{
        AudioActivity, SmartActorSet, local_engine::LocalEngine, saving::WorldLoaded, speech,
    },
};
use bevy::audio::{AudioPlayer, AudioPlugin, AudioSource, PlaybackSettings, SpatialScale, Volume};
use cathedral_sim::round::one_shadow::{CHILDREN, Game, IMPACT, STAMP_SECONDS, Stage};

mod caster;
#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    caster::install(app);
    app.init_resource::<Beat>()
        .add_systems(PostUpdate, follow.in_set(SmartActorSet::ReconcileMirror))
        .add_systems(
            PostUpdate,
            (
                stamp.after_ignore_deferred(animate_body_pose),
                caption
                    .after_ignore_deferred(speech::receive_speech_events)
                    .before_ignore_deferred(speech::receive_tts_clips),
            )
                .in_set(SmartActorSet::Present),
        );
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_systems(PostUpdate, play.in_set(SmartActorSet::Present));
    }
}

#[derive(Resource, Default)]
struct Beat {
    game: Option<Game>,
    strike: Option<Vec3>,
    sounds: bool,
}

impl Beat {
    fn update(&mut self, game: Option<Game>, loaded: bool) {
        // Cross the contact once. Loading a photograph of the landing
        // or arriving after the count should not play it again.
        self.strike = self.game.zip(game).and_then(|(old, new)| {
            (!loaded
                && old.day == new.day
                && old.stage == Stage::Stamp
                && old.elapsed < IMPACT
                && new.counted())
            .then(|| new.head.as_vec3())
        });
        self.game = game;
    }
}

fn follow(
    engine: NonSend<LocalEngine>,
    mut loads: MessageReader<WorldLoaded>,
    mut beat: ResMut<Beat>,
) {
    let game = engine.round().and_then(|r| r.shadow_game());
    let loaded = loads.read().count() > 0;
    if game.is_none() && beat.game.is_none() {
        return;
    }
    beat.update(game, loaded);
    beat.sounds = engine.world().is_some_and(|w| w.sounds_enabled);
}

/// At contact the stamping shin is vertical and the shoe is flat. The
/// other leg bends onto the toe of its turnshoe to take up the same drop.
/// All distances are in the unscaled rig, including the 168 mm toe.
/// The arms go up from where they hung.
fn step_pose(t: f32, idle: &PoseDeltas) -> PoseDeltas {
    let release = 1.0 - smoothstep(1.05, STAMP_SECONDS as f32, t);
    let plant = smoothstep(0.18, IMPACT as f32, t) * release;
    let knee = smoothstep(0.04, 0.41, t) * (1.0 - smoothstep(0.51, IMPACT as f32, t));
    let forward = 0.52 * plant;
    let drop = THIGH_LENGTH * (1.0 - forward.cos());
    let toe = 0.44 * plant;
    let bend = (1.0
        - (drop + 0.168 * toe.sin() - (SHIN_LENGTH + FOOT_HEIGHT) * (1.0 - toe.cos()))
            / THIGH_LENGTH)
        .acos();
    let lifted = forward + (1.24 - forward) * knee;
    let cheer = smoothstep(0.08, 0.56, t) * release;
    let pitch = |angle| JointDelta::from_rotation(Quat::from_rotation_x(angle));
    let raise = |hung: JointDelta, to: Quat| {
        JointDelta::from_rotation(hung.rotation.slerp(to, cheer))
    };
    let spread = |side: f32| Quat::from_rotation_z(side * 2.12) * Quat::from_rotation_x(0.22);
    let bent = Quat::from_rotation_x(0.32);
    PoseDeltas {
        pelvis: JointDelta {
            translation: Vec3::NEG_Y * drop,
            ..default()
        },
        left_thigh: pitch(bend),
        left_shin: pitch(-bend - toe),
        right_thigh: pitch(lifted),
        right_shin: pitch(-lifted - 0.48 * knee),
        left_upper_arm: raise(idle.left_upper_arm, spread(-1.0)),
        right_upper_arm: raise(idle.right_upper_arm, spread(1.0)),
        left_forearm: raise(idle.left_forearm, bent),
        right_forearm: raise(idle.right_forearm, bent),
        ..default()
    }
}

fn stamp(
    time: Res<Time>,
    beat: Res<Beat>,
    mut actors: Query<(&ActorId, &BodyRig, &mut BodyPoseState), With<ActorView>>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
) {
    let Some(game) = beat.game.filter(|g| g.stage == Stage::Stamp) else {
        return;
    };
    for (id, rig, mut state) in &mut actors {
        if !CHILDREN.contains(&id.0.as_str()) {
            continue;
        }
        let rest = &state.rest;
        let pose = step_pose(
            game.elapsed as f32,
            &PoseDeltas::at_ease(rest, state.seed),
        );
        let mut turn = |part, rest: &Transform, delta: JointDelta| {
            if let Ok(mut target) = parts.get_mut(part) {
                target.rotation = rest.rotation * delta.rotation;
                target.translation =
                    rest.translation + delta.translation * state.rest.pelvis.scale.y;
            }
        };
        turn(rig.pelvis, &rest.pelvis, pose.pelvis);
        turn(rig.left_thigh, &rest.left_thigh, pose.left_thigh);
        turn(rig.right_thigh, &rest.right_thigh, pose.right_thigh);
        turn(rig.left_shin, &rest.left_shin, pose.left_shin);
        turn(rig.right_shin, &rest.right_shin, pose.right_shin);
        if !state.carry_target && state.right_arm_target(time.elapsed_secs_f64()).is_none() {
            turn(
                rig.left_upper_arm,
                &rest.left_upper_arm,
                pose.left_upper_arm,
            );
            turn(
                rig.right_upper_arm,
                &rest.right_upper_arm,
                pose.right_upper_arm,
            );
            turn(rig.left_forearm, &rest.left_forearm, pose.left_forearm);
            turn(rig.right_forearm, &rest.right_forearm, pose.right_forearm);
        }
        state.at_rest = false;
    }
}

fn caption(
    mut commands: Commands,
    beat: Res<Beat>,
    time: Res<Time>,
    mut state: ResMut<speech::SpeechPresentationState>,
    fonts: Option<Res<CathedralFonts>>,
) {
    if let Some(at) = beat.strike {
        // One stack follows Corin's actual, stature-adjusted speech anchor.
        state.local_caption(
            &mut commands,
            &ActorId(CHILDREN[1].into()),
            at,
            "One!",
            time.elapsed_secs_f64() + 1.8,
            fonts.as_deref(),
        );
    }
}

// One offline take. Two soles on stone and the same word in unison,
// synthesized locally with CMU Flite. No speech request or NPC event.
const ONE: &[u8] = include_bytes!("../../../assets/sounds/one_shadow.wav");

fn play(
    mut commands: Commands,
    beat: Res<Beat>,
    land: Land,
    activity: Res<AudioActivity>,
    mut clips: ResMut<Assets<AudioSource>>,
    mut cached: Local<Option<Handle<AudioSource>>>,
) {
    let Some(at) = beat.strike.filter(|_| beat.sounds) else {
        return;
    };
    let handle = cached.get_or_insert_with(|| clips.add(AudioSource { bytes: ONE.into() }));
    commands.spawn((
        Name::new("One shadow"),
        AudioPlayer::new(handle.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(if activity.busy { 0.24 } else { 0.86 }))
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(0.25)),
        Transform::from_translation(land.over(at)),
    ));
}

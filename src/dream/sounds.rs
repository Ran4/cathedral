//! What is heard in the dream: the wind, the wings, and stone and wood that give way. Everything
//! else is silent, for the town that it comes from stands still.

use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, SpatialScale, Volume},
    ecs::system::SystemParam,
    prelude::*,
};

use super::{Dream, Dreamt, Stage, flight::Raven, flock, nest, tower};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sound {
    /// Claws on wood, as it sits down.
    Claws,
    Leaves,
    Wing,
    Bump,
    Tug,
    Loose,
    Slips,
    Groans,
    Snaps,
    Falls,
    Lands,
    Glass,
    /// A dead bird on the ground.
    Ground,
    Caw,
    Bell,
    /// Something small and bright against wood, or in a bill.
    Clink,
    /// The cracked wall, when nobody touches it.
    Creaks,
}

impl Sound {
    /// The file, how loud it is, and how far off it is half as loud, in metres.
    fn file(self) -> (&'static str, f32, f32) {
        match self {
            Self::Claws => ("claws", 0.55, 6.0),
            Self::Leaves => ("leaves", 0.7, 10.0),
            Self::Wing => ("wing", 0.5, 6.0),
            Self::Bump => ("bump", 0.8, 8.0),
            Self::Tug => ("tug", 0.7, 8.0),
            Self::Loose => ("loose", 0.8, 10.0),
            Self::Slips => ("slips", 0.9, 40.0),
            Self::Groans => ("groans", 0.9, 60.0),
            Self::Snaps => ("snaps", 1.0, 80.0),
            Self::Falls => ("falls", 1.0, 160.0),
            Self::Lands => ("lands", 0.9, 70.0),
            Self::Glass => ("glass", 0.8, 60.0),
            Self::Ground => ("ground", 0.9, 25.0),
            Self::Caw => ("caw", 0.5, 30.0),
            Self::Bell => ("bell", 1.0, 200.0),
            Self::Clink => ("clink", 0.6, 6.0),
            Self::Creaks => ("creaks", 0.55, 30.0),
        }
    }
}

/// The wind, which is always there and grows with the speed.
#[derive(Component)]
pub(super) struct Wind;

/// Silent for as long as the dream lasts.
#[derive(Component)]
pub(super) struct Hushed;

#[derive(SystemParam)]
pub(super) struct Sounds<'w, 's> {
    commands: Commands<'w, 's>,
    assets: Option<Res<'w, AssetServer>>,
    wind: Query<'w, 's, &'static mut AudioSink, With<Wind>>,
    /// So that many stones that land at once are not as many sounds.
    thuds: Local<'s, f32>,
    time: Res<'w, Time>,
}

/// How loud the wind is.
pub(super) fn blows(raven: &Raven, stage: Stage) -> f32 {
    let blows = match stage {
        Stage::Ends(..) => 0.0,
        Stage::Falls(way, _) => 0.10 + way.length() * 0.024,
        _ => 0.07 + (raven.speed * 0.027).powf(1.5),
    };
    blows.min(0.9)
}

fn path(name: &str) -> String {
    format!("sounds/dream/{name}.wav")
}

impl Sounds<'_, '_> {
    pub fn play(&mut self, sound: Sound, at: Vec3) {
        let (name, loud, far) = sound.file();
        self.play_as(name, loud, far, 1.0, at);
    }

    fn play_as(&mut self, name: &str, loud: f32, far: f32, pace: f32, at: Vec3) {
        let Some(assets) = self.assets.as_deref() else {
            return;
        };
        let settings = PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(1.0 / far))
            .with_volume(Volume::Linear(loud))
            .with_speed(pace);
        self.commands.spawn((
            Name::new(format!("Dreamt sound: {name}")),
            Dreamt,
            AudioPlayer::new(assets.load(path(name))),
            settings,
            Transform::from_translation(at),
        ));
    }

    /// The first that is heard, in the dark.
    pub fn begin(&mut self, at: Vec3) {
        self.play(Sound::Claws, at - Vec3::Y * 0.3);
        let Some(assets) = self.assets.as_deref() else {
            return;
        };
        self.commands.spawn((
            Name::new("Dreamt wind"),
            Dreamt,
            Wind,
            AudioPlayer::new(assets.load(path("wind"))),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }

    pub fn wind(&mut self, raven: &Raven, stage: Stage) {
        let blows = blows(raven, stage);
        let share = (self.time.delta_secs() / 0.25).min(1.0);
        for mut sink in &mut self.wind {
            let now = sink.volume().to_linear();
            sink.set_volume(Volume::Linear(now + (blows - now) * share));
        }
    }

    pub fn of_the_flock(&mut self, heard: flock::Heard) {
        match heard {
            flock::Heard::Leaves(at) => {
                self.play(Sound::Leaves, at);
                self.play(Sound::Caw, at);
            }
            flock::Heard::Glass(at) => self.play(Sound::Glass, at),
            flock::Heard::Ground(at) => self.play(Sound::Ground, at),
        }
    }

    pub fn of_the_nest(&mut self, heard: nest::Heard) {
        match heard {
            nest::Heard::Takes(at) => self.play(Sound::Clink, at),
            nest::Heard::Lays(at) => {
                self.play(Sound::Clink, at);
                self.play(Sound::Caw, at + Vec3::X * 2.0);
            }
        }
    }

    /// `up` is where the floor of the cathedral is.
    pub fn of_the_tower(&mut self, heard: tower::Heard, up: Vec3) {
        match heard {
            tower::Heard::Loose(at) => self.play(Sound::Loose, at + up),
            tower::Heard::Slips(at) => self.play(Sound::Slips, at + up),
            tower::Heard::Groans(at) => self.play(Sound::Groans, at + up),
            tower::Heard::Creaks(at) => self.play(Sound::Creaks, at + up),
            tower::Heard::Snaps(at) => self.play(Sound::Snaps, at + up),
            tower::Heard::Falls(at) => self.play(Sound::Falls, at + up),
            tower::Heard::Lands(at, hard) => {
                let now = self.time.elapsed_secs();
                if now < *self.thuds {
                    return;
                }
                *self.thuds = now + 0.09;
                let (name, loud, far) = Sound::Lands.file();
                let loud = loud * (hard / 26.0).clamp(0.15, 1.0);
                let pace = 1.25 - (hard / 90.0).min(0.45);
                self.play_as(name, loud, far, pace, at + up);
            }
        }
    }
}

type Sinks<'a> = (
    Entity,
    Option<&'a mut AudioSink>,
    Option<&'a mut SpatialAudioSink>,
);

/// The town falls silent, and is heard again when the dream is over.
pub(super) fn hush(
    mut commands: Commands,
    dream: Res<Dream>,
    mut awake: Query<
        Sinks,
        (
            Or<(With<AudioSink>, With<SpatialAudioSink>)>,
            Without<Dreamt>,
            Without<Hushed>,
        ),
    >,
    mut hushed: Query<Sinks, With<Hushed>>,
) {
    if dream.night.is_some() {
        for (entity, flat, spatial) in &mut awake {
            flat.into_iter().for_each(|mut sink| sink.mute());
            spatial.into_iter().for_each(|mut sink| sink.mute());
            commands.entity(entity).try_insert(Hushed);
        }
        return;
    }
    for (entity, flat, spatial) in &mut hushed {
        flat.into_iter().for_each(|mut sink| sink.unmute());
        spatial.into_iter().for_each(|mut sink| sink.unmute());
        commands.entity(entity).try_remove::<Hushed>();
    }
}

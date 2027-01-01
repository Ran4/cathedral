//! The players of the Hungry Ox and Colm Sedge's hurdy-gurdy, each heard from where they stand
//! (`features/spelman.md`).
//!
//! The simulation says what they play since when (`crate::smart_actors::music`). `cathedral_music`
//! makes one track for each of them, on other threads and while they rest, and all tracks of a tune
//! go by its one clock. Whoever stops to talk is silent, and the others play on. In the lane and up
//! the stair one hears them through the walls.

use super::*;
use crate::{
    city::hungry_ox,
    controller::PlayerCamera,
    smart_actors::music::{Guests, NowPlaying, Piece, notes_of, scored},
};
use bevy::{
    audio::{AddAudioSource, ChannelCount, Decodable, SampleRate, Source},
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use cathedral_music::{Performance, Player};
use cathedral_sim::{
    music::{Company, Tune},
    round::players,
};

/// So near somebody must be for the sound of a tune to be made.
const NEAR_M: f32 = 90.0;
/// So far away one is when nobody makes any for them any more.
const AWAY_M: f32 = 110.0;
/// How far the players are heard in the open.
const OUTDOORS_M: f32 = 52.0;
/// An eighth of this is more than the room of the Ox is wide, so that in there [`near`] alone says
/// how strong each of them is.
const INDOORS_M: f32 = 112.0;
/// So much of a sound in the room comes from its walls, as strong everywhere, and so much straight
/// from whoever makes it, a metre away.
const FROM_THE_WALLS: f32 = 0.4;
const STRAIGHT: f32 = 1.2;
/// Nobody is heard from nearer than this.
const BEFORE_THEM_M: f32 = 0.9;
/// How far what comes through the walls of the Ox carries.
const THROUGH_WALLS_M: f32 = 40.0;
/// At an open door this much of it comes past the walls, and none so far from there.
const PAST_THE_DOOR: f32 = 0.42;
const DOOR_M: f32 = 7.0;
const GAIN: f32 = 0.62;
/// What is left of it while somebody has something to say.
const UNDER_WORDS: f32 = 0.22;
/// More than this is not heard as one tune any more.
const APART_S: f64 = 0.12;
/// So near somebody in the grey coat of the Tally makes them sing of the water louder.
const COAT_M: f32 = 14.0;
const COATS: [&str; 3] = ["a7pcr", "ar5tl", "az2sm"];
const LOUDER: f32 = 1.45;
/// So many must have listened for it to be clapped for, and so near.
const AUDIENCE: usize = 3;
const LISTENS_M: f32 = 9.0;
/// The head of whoever plays, over their middle.
const HEAD: Vec3 = Vec3::new(0.0, 0.45, 0.0);

/// The track of one player, from some moment on. Those of a whole tune share their sound.
#[derive(Asset, TypePath, Clone)]
pub(crate) struct Track {
    sound: Arc<[i16]>,
    from: usize,
}

pub(crate) struct TrackPlayer {
    sound: Arc<[i16]>,
    next: usize,
}

impl Iterator for TrackPlayer {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = *self.sound.get(self.next)?;
        self.next += 1;
        Some(f32::from(sample) / f32::from(i16::MAX))
    }
}

impl Source for TrackPlayer {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(cathedral_music::RATE).expect("a rate")
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

impl Decodable for Track {
    type Decoder = TrackPlayer;

    fn decoder(&self) -> TrackPlayer {
        TrackPlayer {
            sound: self.sound.clone(),
            next: self.from,
        }
    }
}

/// Who or what a track is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Part {
    One(Player),
    /// All of them, from behind a wall.
    Walls,
}

type Tracks = Vec<(Part, Arc<[i16]>)>;

enum Sheet {
    Made(Arc<Tracks>),
    Making(Task<Tracks>),
}

/// The sound of the tunes that are played now and next.
#[derive(Resource, Default)]
struct Shelf {
    sheets: Vec<((Tune, Company), Sheet)>,
    /// Of the room at the Ox, and of the few on a square.
    applause: [Option<Handle<AudioSource>>; 2],
}

/// One track of a tune, while it is heard.
#[derive(Component)]
struct Voice {
    company: Company,
    began: f64,
    part: Part,
    /// How far into the tune it was when the track began.
    from: f64,
    gain: f32,
}

pub(super) fn install(app: &mut App) {
    app.add_audio_source::<Track>()
        .init_resource::<Shelf>()
        .add_systems(Update, (make, play, applaud).chain_ignore_deferred());
}

fn sixteen_bits(samples: &[f32]) -> Arc<[i16]> {
    let whole = |x: &f32| (x.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
    samples.iter().map(whole).collect()
}

/// Who that is in the city. Each of the guests sings from where they sit.
fn who_plays(player: Player, guests: &Guests) -> Option<&str> {
    Some(match player {
        Player::Fiddle => players::FIDDLER,
        Player::PipeAndTabor => players::PIPER,
        Player::Gittern => players::GITTERN,
        Player::Singer => players::SINGER,
        Player::HurdyGurdy => players::WHEEL,
        Player::Guest(nth) => return guests[usize::from(nth)].as_ref().map(|id| &*id.0),
    })
}

async fn record(tune: Tune, company: Company) -> Tracks {
    let notes = Arc::new(Performance::new(notes_of(tune), scored(company)));
    let all = notes.company.players().iter();
    let making: Vec<_> = all
        .filter(|&&player| !notes.part(player).is_empty())
        .map(|&player| {
            let notes = notes.clone();
            let track = async move { (player, cathedral_music::render(&notes, player)) };
            AsyncComputeTaskPool::get().spawn(track)
        })
        .collect();
    let mut tracks = Vec::new();
    for track in making {
        tracks.push(track.await);
    }
    let mut made = Tracks::new();
    if company == Company::Ox {
        let all: Vec<(f32, &[f32])> = tracks.iter().map(|(_, t)| (1.0, t.as_slice())).collect();
        let dull = cathedral_music::through_a_wall(&cathedral_music::mix(&all));
        made.push((Part::Walls, sixteen_bits(&dull)));
    }
    let bright = tracks.iter();
    made.extend(bright.map(|(player, track)| (Part::One(*player), sixteen_bits(track))));
    made
}

impl Shelf {
    fn get(&self, tune: Tune, company: Company) -> Option<Arc<Tracks>> {
        let sheet = self.sheets.iter().find(|(of, _)| *of == (tune, company));
        match sheet {
            Some((_, Sheet::Made(tracks))) => Some(tracks.clone()),
            _ => None,
        }
    }
}

/// Where a company plays now, which is where the first of them is to stand.
fn place_of(company: Company, office: Office) -> Option<Vec3> {
    let mut places = players::PLACES.iter();
    let who = company.members();
    let place = places.find(|p| who.contains(&p.who) && p.hours().contains(&office));
    place.map(|place| place.at.as_vec3())
}

/// Has the sound of what is played and of what comes next made in time, for whoever is near.
fn make(
    now: Option<Res<NowPlaying>>,
    clock: Option<Res<WorldClockState>>,
    listener: Query<&GlobalTransform, With<PlayerCamera>>,
    mut shelf: ResMut<Shelf>,
    land: Land,
) {
    let (Some(now), Some(clock), Ok(ear)) = (now, clock, listener.single()) else {
        return;
    };
    let ear = land.level(ear.translation());
    let mut wanted: Vec<(Tune, Company)> = Vec::new();
    for (k, company) in Company::ALL.into_iter().enumerate() {
        let far = place_of(company, clock.office).map_or(f32::MAX, |at| at.distance(ear));
        let tunes = [now.pieces[k].as_ref().map(|piece| piece.tune), now.coming[k]];
        for tune in tunes.into_iter().flatten() {
            let had = shelf.sheets.iter().any(|(of, _)| *of == (tune, company));
            if far < if had { AWAY_M } else { NEAR_M } {
                wanted.push((tune, company));
            }
        }
    }
    shelf.bypass_change_detection();
    let sheets = &mut shelf.sheets;
    sheets.retain(|(of, _)| wanted.contains(of));
    for of in wanted {
        if !sheets.iter().any(|(had, _)| *had == of) {
            let making = AsyncComputeTaskPool::get().spawn(record(of.0, of.1));
            sheets.push((of, Sheet::Making(making)));
        }
    }
    for (_, sheet) in sheets {
        if let Sheet::Making(task) = sheet
            && let Some(made) = block_on(poll_once(task))
        {
            *sheet = Sheet::Made(Arc::new(made));
        }
    }
}

/// How far a track carries when it is as strong as it can be.
fn carries(part: Part, company: Company) -> f32 {
    match (company, part) {
        (Company::Wheel, _) => OUTDOORS_M,
        (Company::Ox, Part::Walls) => THROUGH_WALLS_M,
        (Company::Ox, Part::One(_)) => INDOORS_M,
    }
}

/// How strong somebody is who plays or sings so far away in the same room. It falls off faster than
/// in a real one, for the four stand no more than a metre from each other, and whoever one stands
/// before is to be heard over those beside them.
fn near(away: f32) -> f32 {
    FROM_THE_WALLS + STRAIGHT * away.max(BEFORE_THEM_M).powf(-1.5)
}

/// How strong a track is, and where it comes from, for whoever listens at `ear`. Both count over the
/// street, and `at` is where whoever plays stands.
fn heard(part: Part, company: Company, ear: Vec3, at: Option<Vec3>) -> (f32, Vec3) {
    let here = at.unwrap_or(ear) + HEAD;
    if company == Company::Wheel {
        return (near(here.distance(ear)).max(1.0), here);
    }
    let from = hungry_ox::heard_from(ear);
    if hungry_ox::within(ear) {
        let near = || near(here.distance(ear));
        return if part == Part::Walls { (0.0, from) } else { (near(), here) };
    }
    let past = PAST_THE_DOOR * (1.0 - from.distance(ear) / DOOR_M).clamp(0.0, 1.0);
    // Nothing comes by the door to whoever is over their heads.
    let past = if ear.y < 4.8 { past } else { 0.0 };
    let gain = if part == Part::Walls { 1.0 } else { past };
    (gain, from)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn play(
    mut commands: Commands,
    time: Res<Time>,
    now: Option<Res<NowPlaying>>,
    activity: Option<Res<AudioActivity>>,
    shelf: Res<Shelf>,
    mut tracks: ResMut<Assets<Track>>,
    listener: Query<&GlobalTransform, With<PlayerCamera>>,
    actors: Query<(&ActorId, &GlobalTransform), With<ActorView>>,
    mut voices: Query<(
        Entity,
        &mut Voice,
        &mut Transform,
        Option<&mut SpatialAudioSink>,
    )>,
    land: Land,
) {
    let (Some(now), Ok(ear)) = (now, listener.single()) else {
        return;
    };
    let (clock, dt) = (time.elapsed_secs_f64(), time.delta_secs());
    let ear = land.level(ear.translation());
    let busy = activity.is_some_and(|activity| activity.busy);
    let place = |who: &str| {
        let mut actors = actors.iter();
        let found = actors.find(|(id, _)| id.0 == who);
        found.map(|(_, at)| land.level(at.translation()))
    };
    let strength = |part: Part, company: Company, piece: &Piece| {
        let who = match part {
            Part::One(player) => who_plays(player, &now.guests),
            Part::Walls => None,
        };
        let (gain, from) = heard(part, company, ear, who.and_then(place));
        let plays = who.is_some_and(|who| now.ready.contains(&ActorId(who.into())));
        let silent = part != Part::Walls && !plays;
        let over = piece.cut.is_some_and(|cut| clock >= cut);
        let coat = piece.tune == Tune::TheWaterKnowsOne
            && COATS.iter().filter_map(|coat| place(coat)).any(|coat| {
                let stage = company.members()[0];
                place(stage).is_some_and(|at| at.distance(coat) < COAT_M)
            });
        // Nobody is louder than they are to whoever stands right before them.
        let louder = gain * if coat { LOUDER } else { 1.0 };
        let gain = GAIN
            * louder.min(near(0.0))
            * if silent || over { 0.0 } else { 1.0 }
            * if busy { UNDER_WORDS } else { 1.0 };
        (gain, land.over(from))
    };

    let mut sounding: HashSet<Company> = HashSet::new();
    for (entity, mut voice, mut at, sink) in &mut voices {
        let piece = now.piece(voice.company);
        let Some(piece) = piece.filter(|piece| piece.began == voice.began) else {
            // Another tune, another city or none.
            commands.entity(entity).despawn();
            continue;
        };
        sounding.insert(voice.company);
        let (gain, from) = strength(voice.part, voice.company, piece);
        // A string that is let go rings a moment, and whoever comes in is there at once.
        let pace = if gain < voice.gain { 0.12 } else { 0.06 };
        let pace = if busy || voice.gain > gain && gain > 0.0 { 0.25 } else { pace };
        voice.gain += (gain - voice.gain) * (1.0 - (-dt / pace).exp());
        at.set_if_neq(Transform::from_translation(from));
        let Some(mut sink) = sink else {
            continue;
        };
        sink.set_volume(Volume::Linear(voice.gain));
        // The sound has a clock of its own, which goes on while the game stands still.
        if dt == 0.0 {
            sink.pause();
        } else if sink.is_paused() {
            sink.play();
        }
        let into = voice.from + sink.position().as_secs_f64();
        if (clock - piece.began - into).abs() > APART_S && !sink.empty() {
            debug!(target: "players", into, clock = clock - piece.began, "Out of step");
            commands.entity(entity).despawn();
            sounding.remove(&voice.company);
        }
    }

    for company in Company::ALL {
        let Some(piece) = now.piece(company) else {
            continue;
        };
        let into = clock - piece.began;
        let goes_on = piece.cut.is_none() && into < piece.tune.seconds() - 0.5;
        // It begins in the frame that is nearest to the first note.
        if sounding.contains(&company) || !goes_on || into < -0.5 * f64::from(dt) {
            continue;
        }
        let Some(made) = shelf.get(piece.tune, company) else {
            continue;
        };
        let from = into.max(0.0);
        for (part, sound) in made.iter() {
            let (gain, at) = strength(*part, company, piece);
            // Whoever comes in the middle of it does not hear it begin with a bang.
            let gain = if from > 0.2 { 0.0 } else { gain };
            let track = tracks.add(Track {
                sound: sound.clone(),
                from: (from * f64::from(cathedral_music::RATE)) as usize,
            });
            commands.spawn((
                Name::new(format!("Soundscape: {part:?} in {:?}", piece.tune)),
                Voice {
                    company,
                    began: piece.began,
                    part: *part,
                    from,
                    gain,
                },
                AudioPlayer(track),
                PlaybackSettings::DESPAWN
                    .with_spatial(true)
                    .with_spatial_scale(spatial_scale(carries(*part, company)))
                    .with_volume(Volume::Linear(gain)),
                Transform::from_translation(at),
            ));
        }
        debug!(target: "players", tune = ?piece.tune, from, "A tune is heard");
    }
}

/// Those who have listened clap when it is over.
#[allow(clippy::too_many_arguments)]
fn applaud(
    mut commands: Commands,
    time: Res<Time>,
    now: Option<Res<NowPlaying>>,
    activity: Option<Res<AudioActivity>>,
    mut clapped: Local<[f64; 2]>,
    mut shelf: ResMut<Shelf>,
    mut sources: ResMut<Assets<AudioSource>>,
    actors: Query<(&ActorId, &GlobalTransform), With<ActorView>>,
    land: Land,
) {
    let Some(now) = now else {
        return;
    };
    let clock = time.elapsed_secs_f64();
    for (k, company) in Company::ALL.into_iter().enumerate() {
        let Some(piece) = now.piece(company) else {
            continue;
        };
        let over = clock - piece.began - piece.tune.seconds();
        if piece.cut.is_some() || over < -0.7 || clapped[k] == piece.began {
            continue;
        }
        clapped[k] = piece.began;
        let level = |at: &GlobalTransform| land.level(at.translation());
        let plays = |id: &ActorId| company.members().contains(&&*id.0);
        let Some(stage) = actors.iter().find(|(id, _)| plays(id)).map(|(_, at)| level(at)) else {
            continue;
        };
        let indoors = hungry_ox::within(stage);
        let listens = actors.iter().filter(|(id, _)| !plays(id)).map(|(_, at)| level(at));
        let listens: Vec<Vec3> = listens
            .filter(|at| at.distance(stage) < LISTENS_M && hungry_ox::within(*at) == indoors)
            .collect();
        if listens.len() < AUDIENCE || shelf.get(piece.tune, company).is_none() {
            continue;
        }
        let clip = shelf.applause[k].get_or_insert_with(|| {
            let claps = cathedral_music::applause(scored(company));
            sources.add(AudioSource {
                bytes: Arc::from(pcm16_wav(&claps, cathedral_music::RATE)),
            })
        });
        let middle = listens.iter().sum::<Vec3>() / listens.len() as f32;
        // A few on a square clap less than a full room.
        let base_gain = 0.5 * (listens.len() as f32 / 12.0).sqrt().clamp(0.45, 1.0);
        let busy_gain = 0.25;
        let busy = activity.as_ref().is_some_and(|activity| activity.busy);
        let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
        commands.spawn((
            Name::new("Soundscape: applause for the players"),
            PlayingSoundscapeOneShot {
                spawned_at: clock,
                base_gain,
                busy_gain,
                current_gain,
            },
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::DESPAWN
                .with_spatial(true)
                .with_spatial_scale(spatial_scale(if indoors { 24.0 } else { 30.0 }))
                .with_volume(Volume::Linear(current_gain)),
            Transform::from_translation(land.over(middle + HEAD)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim::round::ox_room::SEATS;

    /// In the room the one before whom one stands is heard over all others, be it one of the four
    /// or a guest at a table, and each sound comes from whoever makes it.
    #[test]
    fn whoever_is_nearest_is_heard_most() {
        let four = players::PLACES.iter();
        let four = four.filter(|place| Company::Ox.members().contains(&place.who));
        let places: Vec<Vec3> = four.map(|place| place.at.as_vec3()).collect();
        assert_eq!(places.len(), 4);
        let seats = SEATS.iter().map(|spot| spot.at.as_vec3());
        let all: Vec<Vec3> = places.iter().copied().chain(seats).collect();
        let room = all.iter().sum::<Vec3>() / all.len() as f32 + HEAD;
        let one = Part::One(Player::Singer);
        for (k, at) in all.iter().enumerate() {
            let mouth = *at + HEAD;
            let ear = mouth + (room - mouth).normalize_or_zero() * 0.7;
            assert!(hungry_ox::within(ear), "{ear}");
            let (own, from) = heard(one, Company::Ox, ear, Some(*at));
            assert_eq!(from, mouth);
            assert!(mouth.distance(ear) < INDOORS_M * SPATIAL_FULL_VOLUME_FRACTION);
            for (other, place) in all.iter().enumerate().filter(|(other, _)| *other != k) {
                let (gain, _) = heard(one, Company::Ox, ear, Some(*place));
                let away = (*place + HEAD).distance(ear);
                assert!(gain <= own, "{other} before {k}: {gain} {own}");
                assert!(away < 2.0 || gain < 0.5 * own, "{other} before {k}: {gain} {own}");
                assert!(away < INDOORS_M * SPATIAL_FULL_VOLUME_FRACTION, "{away}");
            }
            assert_eq!(heard(Part::Walls, Company::Ox, ear, None).0, 0.0);
        }
    }

    /// On the square he is louder close by, and carries as far as before.
    #[test]
    fn the_hurdy_gurdy_is_louder_close_by() {
        let at = Vec3::new(-5.375, 0.9, 239.875);
        let gain = |away: f32| {
            let ear = at + HEAD + Vec3::X * away;
            heard(Part::One(Player::HurdyGurdy), Company::Wheel, ear, Some(at)).0
        };
        assert!(gain(1.0) > 1.5 * gain(4.0));
        assert_eq!([gain(5.0), gain(30.0)], [1.0, 1.0]);
    }
}

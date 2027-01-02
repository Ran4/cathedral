//! Engine-authoritative smart actors and their non-blocking Bevy projection.
//!
//! The authority is [`local_engine`], an in-process `cathedral_sim::Engine`.
//! The game writes [`bridge::BridgeCommand`]s into its queue and reads typed
//! `cathedral_sim::EngineMessage`s back out of its inbox; [`model::WorldMirror`]
//! projects the snapshots, and everything else here turns the engine's messages
//! into HUD toasts, speech bubbles and sound effects.

pub mod actors;
mod animals;
pub mod body;
pub mod bridge;
pub mod dogs;
mod forms;
pub mod local_engine;
pub mod model;
pub(crate) mod pigs;
pub mod road_carts;
pub mod saving;

mod actor_sheet;
mod area_debug;
mod case_ui;
mod chat;
mod clock;
mod config_menu;
pub mod custody;
pub(crate) mod first_scene;
mod hands;
pub(crate) mod home_doors;
mod hud;
mod interaction;
mod inventory_ui;
mod journal_ui;
pub(crate) mod keepsakes;
mod lamps;
pub(crate) mod evening;
pub(crate) mod lodging;
mod microphone;
pub(crate) mod music;
mod name_sight;
mod oxen;
mod pigeons;
mod sound;
mod speech;
pub(crate) mod targeting;

pub(crate) use body::lanterns::Pool as CarriedLight;
#[cfg(test)]
pub(crate) use body::lanterns::hang_for_pictures;

use bevy::audio::AddAudioSource;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use cathedral_sim::{
    Capabilities, CuriosityConfig, DEFAULT_STAGE_MAX_ACTORS, DEFAULT_STAGE_RADIUS_M, EngineMessage,
    IdleCognitionMode, NightOfficeConfig, StageConfig, StatusEvent, TtsBackendKind,
};
use serde::{Deserialize, Serialize};

use crate::{
    city::water::drips,
    config::WeatherSettings,
    ground::{City, Ground},
    opening,
    weather::{WeatherLightning, WorldWeatherState},
};

pub use area_debug::AreaDebugState;
pub use chat::{ChatInputSet, ChatInputState};
pub use clock::WorldClockState;
pub(crate) use clock::{DreamHour, SkyClock};
pub use config_menu::ConfigMenuState;
pub(crate) use hud::{ConnectionUiState, SmartActorHudState};
pub(crate) use interaction::ROOMS;
pub use inventory_ui::InventoryUiState;
pub use journal_ui::JournalUiState;
pub use targeting::ActorFocus;

/// The one actor the game itself controls.
const PLAYER_ID: &str = "player";

pub const HEARING_RADIUS_M: f32 = 20.0;
pub const ITEM_INTERACTION_RADIUS_M: f32 = 4.0;
pub const PLAYER_SPEECH_MAX_SECONDS: u32 = 15;
pub const PLAYER_SPEECH_MAX_CHARS: usize = 500;
pub const POSITION_UPDATE_HZ: f32 = 10.0;

/// Non-secret client-side actor settings loaded from `config.ron`.
#[derive(Resource, Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct SmartActorsConfig {
    pub enabled: bool,
    pub fake_backend: bool,
    /// Still needed: the local speech models (Canary-Qwen, Pocket TTS) run as
    /// `uv` worker subprocesses. Nothing else is spawned any more.
    pub uv_binary: String,
    /// NPC voices at startup: "cloud" (ElevenLabs), "local" (Pocket TTS) or
    /// "off".
    pub tts_backend: String,
    /// Whether the cloud voices may whisper, be tired or shout when the language
    /// model asks for it (`cathedral_sim::delivery`).
    /// `CATHEDRAL_NO_VOICE_DIRECTIONS=1` turns it off for one run.
    pub voice_directions: bool,
    /// Player transcription at startup: "cloud" (OpenAI) or "local"
    /// (Canary-Qwen FP16).
    pub stt_backend: String,
    pub pause_microphone_during_npc_voice: bool,
    /// Stream cloud transcription audio while the player is still speaking.
    pub stt_streaming: bool,
    /// Silence that ends an utterance. Clamped to a window where speech still
    /// ends promptly but deliberate mid-sentence pauses rarely split it.
    pub stt_trailing_silence_ms: u32,
    /// Non-speech sound percepts (features/sounds.md).
    pub sounds: SoundsConfig,
    /// Who gets to think when nothing has happened
    /// (features/gate_idle_cognition_on_proximity.md).
    pub idle_cognition: IdleCognitionSettings,
    /// What the cast does with the night (features/implemented/movement/05_the_llm_seam.md
    /// §4) — the second cognition lane.
    pub night_office: NightOfficeSettings,
    /// The world clock: the day/night cycle, the offices, the bell
    /// (features/implemented/movement/01_the_clock.md).
    pub clock: ClockSettings,
    /// The chalk on the walls (features/implemented/chalking_the_walls.md). Costs no
    /// tokens: marks are written by code, read by code, and reach an LLM only
    /// as one line on a turn that was going to happen anyway.
    pub marks: MarksSettings,
    /// What the city knows and is saying (features/knowledge_and_rumor/).
    /// Costs no tokens: facts are seeded and read by code, and reach an LLM
    /// only as up to three lines on a turn that was going to happen anyway.
    pub knowledge: KnowledgeSettings,
    /// How many *generated* ambient citizens to spread over the walkable city
    /// on top of the ~500 authored ones (`crates/cathedral-sim/src/crowd.rs`).
    /// `0` — the default — is the shipped city, unchanged down to the roster
    /// order. Clamped to [`cathedral_sim::MAX_EXTRA_AMBIENT_NPCS`];
    /// `CATHEDRAL_EXTRA_NPCS=n` sets it for one run without editing the file.
    ///
    /// These are not cast members: six-character ids, no authored sheet, no
    /// bed in `homes.json`, strangers to the player, and barred from the one
    /// civic post the round hands to whoever is nearest (see
    /// [`cathedral_sim::LoreProfile::generated`]). They cost no tokens by
    /// existing — the stage cap and the single in-flight cognition slot bound
    /// the spend however many people are standing about — but they do change
    /// *who* is nearest, and past a few thousand they are a frame-rate
    /// experiment rather than a setting.
    pub extra_ambient_npcs: u32,
}

/// Chalk marks: the ablation switch, the per-kind switches, and the decay dial
/// (`features/implemented/chalking_the_walls.md` §2.9).
#[derive(Resource, Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct MarksSettings {
    /// The whole layer. `CATHEDRAL_NO_MARKS=1` forces this off for one run.
    /// Turning it off stops new chalk and stops the readers; it does not
    /// scrub what is already on the walls.
    pub enabled: bool,
    /// The debtor's cross on a household door, and the stall refusal that
    /// reads it.
    pub cross: bool,
    /// The stroke-per-draw tally at a water source, and the well choice that
    /// reads it.
    pub tally: bool,
    /// The Night Office's ward-sign, and the ambient evening roll that reads
    /// it.
    pub ward_sign: bool,
    /// Multiplies elapsed time in the decay. `1.0` is the authored nine-day
    /// dry half-life; raise it to weather a wall inside a drive run.
    pub decay_scale: f64,
}

impl Default for MarksSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            cross: true,
            tally: true,
            ward_sign: true,
            decay_scale: 1.0,
        }
    }
}

/// What the city knows: the one ablation switch
/// (`features/knowledge_and_rumor/`, D49), and the case packs laid over it.
#[derive(Resource, Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct KnowledgeSettings {
    /// The whole layer. `CATHEDRAL_NO_KNOWLEDGE=1` forces this off for one run.
    /// It gates **readers and writers both**, so a run with it off is a city
    /// with no knowledge layer rather than one accumulating state nobody reads.
    pub enabled: bool,
    /// Case packs a fresh world starts with (`cathedral_sim::inquiry`), as
    /// paths under `assets/`; the shipped case by default. A pack the loader
    /// refuses leaves the cast offline with the loader's reason on the HUD.
    /// `CATHEDRAL_CASE_PACKS=a.json,b.json` replaces the list for one run, and
    /// an empty `CATHEDRAL_CASE_PACKS=` opens a city with none.
    pub case_packs: Vec<String>,
}

impl Default for KnowledgeSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            case_packs: vec!["world/alibi_in_stone.json".to_string()],
        }
    }
}

/// The gates on *idle* NPC turns: proximity, then novelty.
///
/// The three lanes that schedule an NPC turn are not equal: two of them fire
/// because of a real event (you spoke; a sound reached them), and the third
/// fired because time passed. Only the third is gated here, and only when
/// `mode` is `"stage"`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct IdleCognitionSettings {
    /// `"stage"` gates idle turns on the player's neighborhood; `"all"` restores
    /// the unconditional city-wide rotation. A rebuild-free A/B.
    pub mode: String,
    /// Deliberately wider than the 20 m hearing radius: an NPC should already
    /// have been thinking by the time you can hear them, rather than animating
    /// the instant you arrive.
    pub radius_m: f64,
    /// How many neighbours share the rotation. The scheduler still allows only
    /// one request in flight, so this caps how *thinly* the turns are spread,
    /// not how many run at once.
    pub max_actors: usize,
    /// Whether a neighbour also needs something to *react to*
    /// (features/gate_idle_cognition_on_novelty.md). Ignored under `mode: "all"`.
    ///
    /// Proximity alone did not reduce the turn rate — it only aimed it at the
    /// player's head. Standing still in a market still asked the six people
    /// around you, every three seconds, whether anything had changed, and paid a
    /// full prompt each time to hear that it had not. With this on, that costs
    /// nothing: they think when somebody speaks, when a sound reaches them, or
    /// when the crowd around them changes — and otherwise they are simply quiet.
    pub require_news: bool,
    /// Whether *speaking first* is a fact about the character rather than about
    /// the scheduler (features/gate_idle_cognition_on_novelty.md §2). Ignored
    /// unless `require_news`.
    ///
    /// News alone still let every one of the ~500 people you walk past think
    /// about you the moment you appeared. With this on, roughly a fifth of them
    /// do — beggars, hawkers and children rather more, the magistrate and the
    /// anchoress rather less. Nothing here touches how anyone *answers*: speak to
    /// the haughtiest man in the city and he replies at the same latency he
    /// always did.
    pub curiosity: bool,
    /// Multiplies every character's curiosity. `1.0` is the calibrated city (see
    /// the feature doc's measured table); raise it if the streets feel dead,
    /// drop it if they feel like a market of touts. `0.0` silences all unprompted
    /// initiative without touching a single reply.
    pub curiosity_scale: f64,
}

impl Default for IdleCognitionSettings {
    fn default() -> Self {
        Self {
            mode: IdleCognitionMode::Stage.as_str().into(),
            radius_m: DEFAULT_STAGE_RADIUS_M,
            max_actors: DEFAULT_STAGE_MAX_ACTORS,
            require_news: true,
            curiosity: true,
            curiosity_scale: 1.0,
        }
    }
}

impl IdleCognitionSettings {
    pub fn mode(&self) -> IdleCognitionMode {
        IdleCognitionMode::from_config(&self.mode)
    }

    pub fn stage(&self) -> StageConfig {
        StageConfig {
            radius_m: self.radius_m,
            // A rotation nobody is in would never idle at all; `mode: "all"` is
            // the way to say that on purpose.
            max_actors: self.max_actors.max(1),
        }
    }

    pub fn curiosity(&self) -> CuriosityConfig {
        CuriosityConfig {
            enabled: self.curiosity,
            scale: self.curiosity_scale,
        }
    }
}

/// The Night Office (movement M6): once a game day, at their own bedtime, a
/// character may rewrite their own agenda.
///
/// It runs on a **second** cognition lane that yields absolutely to the player:
/// one request in flight, never submitted while anyone is on stage, the floor
/// is busy, the microphone is open or a reply is owed — and dropped silently if
/// the night runs out. Turning it off costs you nothing but a city whose people
/// never change their minds; turning it on costs roughly 39 provider calls a
/// game day.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct NightOfficeSettings {
    pub enabled: bool,
    /// Individual reflection for the ~31 Majors, staggered across the night by
    /// their own bedtimes — 31 calls a game day. This is the tier that pays for
    /// itself: it is what makes an NPC's goal change overnight because of
    /// something that happened to them yesterday.
    pub majors: bool,
    /// Ward-batched reflection for the ~120 Minors, one prompt per ward at the
    /// curfew — 8 calls a game day. Returns a few sentences of mood that every
    /// Minor of that ward then carries.
    pub wards: bool,
    /// The ~350 ambients' code-rolled evening: no provider call at all, so
    /// there is no cost reason to turn this off — only a taste one, if you would
    /// rather the streets were the same every night.
    pub ambients: bool,
}

impl Default for NightOfficeSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            majors: true,
            wards: true,
            ambients: true,
        }
    }
}

impl NightOfficeSettings {
    pub fn config(&self) -> NightOfficeConfig {
        NightOfficeConfig {
            enabled: self.enabled,
            majors: self.majors,
            wards: self.wards,
            ambients: self.ambients,
        }
    }
}

/// The world clock (movement M0). A day/night cycle, the seven offices, and the
/// bell — all a pure projection of the engine's `now`, configured here and
/// resolved in the sim (`features/implemented/movement/01_the_clock.md`).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ClockSettings {
    /// Real seconds per game day. 3600 is one game day per real hour (24×).
    pub seconds_per_day: f64,
    /// Which office the run opens on: `dayspring` puts you in a working morning.
    pub start_office: String,
    /// Which day the run opens on; day 0 is a Bellday, 2 a Highmarket.
    pub start_day: i64,
    /// Night's brightness floor. 0.05 is genuinely dark; raise it if the city
    /// becomes unnavigable rather than atmospheric.
    pub night_brightness: f64,
    /// Whether crossing an office rings the town bell for the player.
    pub ring_the_offices: bool,
}

impl Default for ClockSettings {
    fn default() -> Self {
        Self {
            seconds_per_day: 3600.0,
            start_office: "dayspring".into(),
            start_day: 0,
            night_brightness: 0.05,
            ring_the_offices: true,
        }
    }
}

/// Settings for non-speech sound percepts. Perception runs in the engine;
/// these values configure it at construction.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct SoundsConfig {
    pub enabled: bool,
    /// Total horizontal FOV for the "saw who did it" test. 135° is a guess —
    /// the one number in this feature only play-testing can settle.
    pub view_cone_degrees: f32,
    /// Engine-side rate limit: sounds inside the cooldown are dropped
    /// silently, so holding F cannot flood NPC inboxes (and the LLM bill).
    pub min_seconds_between_player_sounds: f32,
}

impl Default for SoundsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            view_cone_degrees: 135.0,
            min_seconds_between_player_sounds: 2.0,
        }
    }
}

impl Default for SmartActorsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            fake_backend: false,
            uv_binary: "uv".into(),
            tts_backend: "local".into(),
            voice_directions: true,
            stt_backend: "cloud".into(),
            pause_microphone_during_npc_voice: true,
            stt_streaming: true,
            stt_trailing_silence_ms: 400,
            sounds: SoundsConfig::default(),
            idle_cognition: IdleCognitionSettings::default(),
            night_office: NightOfficeSettings::default(),
            clock: ClockSettings::default(),
            marks: MarksSettings::default(),
            knowledge: KnowledgeSettings::default(),
            extra_ambient_npcs: 0,
        }
    }
}

impl SmartActorsConfig {
    /// The crowd size actually built, with a garbage `config.ron` reported
    /// rather than obeyed. Returns the clamped count and, when it had to
    /// clamp, the line to log — the caller owns the logger.
    pub(crate) fn extra_ambient_npcs(&self) -> (u32, Option<String>) {
        if self.extra_ambient_npcs <= cathedral_sim::MAX_EXTRA_AMBIENT_NPCS {
            return (self.extra_ambient_npcs, None);
        }
        (
            cathedral_sim::MAX_EXTRA_AMBIENT_NPCS,
            Some(format!(
                "extra_ambient_npcs is {}, above the {} ceiling; building {} instead",
                self.extra_ambient_npcs,
                cathedral_sim::MAX_EXTRA_AMBIENT_NPCS,
                cathedral_sim::MAX_EXTRA_AMBIENT_NPCS
            )),
        )
    }

    fn initial_stt_backend(&self) -> bridge::TranscriptionBackend {
        if self.stt_backend.eq_ignore_ascii_case("local") {
            bridge::TranscriptionBackend::Local
        } else {
            bridge::TranscriptionBackend::Cloud
        }
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SmartActorSet {
    DrainBridge,
    ReconcileMirror,
    UpdateFocus,
    CollectInput,
    Present,
}

pub struct SmartActorsPlugin {
    config: SmartActorsConfig,
    weather: WeatherSettings,
    saves: local_engine::SaveSettings,
    /// Who stands somewhere else than on their sheet when a new city opens.
    scene: &'static [first_scene::Standing],
}

/// Read-only signal for audio systems that should yield while dialogue is active.
///
/// This deliberately reflects live presentation/input state rather than the
/// player's microphone preference: an armed but idle microphone must not keep
/// ambience permanently ducked.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub(crate) struct AudioActivity {
    pub busy: bool,
}

/// Connection/capability state shared by input and presentation systems.
#[derive(Resource, Debug, Clone)]
pub struct SmartActorRuntime {
    pub connected: bool,
    pub ready: bool,
    pub stt_available: bool,
    pub stt_cloud_available: bool,
    pub stt_local_available: bool,
    pub tts_available: bool,
    pub tts_cloud_available: bool,
    pub tts_local_available: bool,
    pub tts_selected: bridge::TtsBackend,
    tts_selection_pending: Option<(String, bridge::TtsBackend)>,
    /// A user-requested backend change was confirmed and awaits persistence
    /// to `config.ron`.
    tts_selection_dirty: bool,
    next_tts_request: u64,
    pub fake_backend: bool,
    pub mirror_revision: Option<u64>,
    thinking_actor_id: Option<model::ActorId>,
}

impl SmartActorRuntime {
    pub(crate) fn starting(fake_backend: bool) -> Self {
        Self {
            connected: false,
            ready: false,
            stt_available: false,
            stt_cloud_available: false,
            stt_local_available: false,
            tts_available: false,
            tts_cloud_available: false,
            tts_local_available: false,
            tts_selected: bridge::TtsBackend::Off,
            tts_selection_pending: None,
            tts_selection_dirty: false,
            next_tts_request: 0,
            fake_backend,
            mirror_revision: None,
            thinking_actor_id: None,
        }
    }

    pub fn interactions_enabled(&self) -> bool {
        self.connected && self.ready
    }

    /// An engine that is there and hears what it is told.
    #[cfg(test)]
    pub(crate) fn ready_for_tests() -> Self {
        Self {
            connected: true,
            ready: true,
            ..Self::starting(true)
        }
    }

    fn thinking_actor(&self) -> Option<&model::ActorId> {
        self.thinking_actor_id.as_ref()
    }

    /// The scheduler has one global request slot. Actor-specific terminal rows
    /// only clear the actor they name, so a stale row cannot hide a newer turn.
    fn observe_llm_status(&mut self, state: &str, actor_id: Option<&model::ActorId>) {
        if state == "thinking" {
            self.thinking_actor_id = actor_id.cloned();
        } else if actor_id.is_some_and(|actor_id| self.thinking_actor() == Some(actor_id))
            || (actor_id.is_none() && state == "unavailable")
        {
            self.thinking_actor_id = None;
        }
    }
}

impl SmartActorsPlugin {
    #[allow(
        dead_code,
        reason = "kept for isolated host tests and embedders using clear weather"
    )]
    pub fn new(config: SmartActorsConfig) -> Self {
        Self {
            config,
            weather: WeatherSettings::default(),
            saves: local_engine::SaveSettings::default(),
            scene: &[],
        }
    }

    pub fn with_weather(config: SmartActorsConfig, weather: WeatherSettings) -> Self {
        Self {
            config,
            weather,
            saves: local_engine::SaveSettings::default(),
            scene: &[],
        }
    }

    /// Open a new city on this scene. Only the real game does, whose player begins before it.
    pub fn opening_on(mut self, scene: &'static [first_scene::Standing]) -> Self {
        self.scene = scene;
        self
    }

    /// Start from this save slot instead of a fresh world (`CATHEDRAL_LOAD`,
    /// read by the real game's startup only).
    pub fn booting_from(mut self, slot: Option<String>) -> Self {
        self.saves.boot_slot = slot;
        self
    }

    /// Keep save slots somewhere other than the repository's `saves/`.
    #[cfg(test)]
    fn with_saves_dir(mut self, dir: std::path::PathBuf) -> Self {
        self.saves.dir = dir;
        self
    }
}

impl Plugin for SmartActorsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config.clone());
        app.insert_resource(self.weather.clone())
            .init_resource::<WorldWeatherState>()
            .add_message::<WeatherLightning>();
        if app.is_plugin_added::<bevy::audio::AudioPlugin>() {
            app.add_audio_source::<speech::StreamingPcmSource>();
        } else {
            // Headless tests have no audio output, but still need the asset
            // storage used by the presentation systems.
            app.init_asset::<speech::StreamingPcmSource>();
        }
        // A bare test has no renderer, and then nobody asks how the clothes look.
        if app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
            app.add_plugins(MaterialPlugin::<body::figures::ClothesMaterial>::default());
        }
        app.init_resource::<hud::SmartActorHudState>()
            // Soundscape systems can always read this seam, including when
            // smart actors are disabled in config.ron.
            .init_resource::<AudioActivity>()
            .add_systems(Startup, hud::spawn_smart_actor_hud);

        // The law's hands on the player (`law_and_order.md` M4c/M4d). The
        // resource exists unconditionally because `controller.rs` reads its
        // tether every fixed step; with no engine it is simply always empty.
        app.add_plugins(custody::PlayerCustodyPlugin);

        // The oxen are a part of the square, whether or not anybody is about.
        oxen::install(app);

        // The Esc settings menu exists even when smart actors are disabled;
        // its rows then report the disabled state instead of toggling.
        app.init_resource::<config_menu::ConfigMenuState>()
            // Its slot rows write these even when the engine is off, though
            // there is then nothing to read them.
            .add_message::<saving::LoadRequest>()
            .add_systems(Startup, config_menu::spawn_config_menu)
            .add_systems(
                Update,
                (
                    config_menu::toggle_config_menu,
                    config_menu::refresh_save_slots,
                    config_menu::scroll_save_slots,
                    config_menu::handle_config_menu_buttons,
                    config_menu::persist_backend_selections,
                    config_menu::switch_the_sway,
                    config_menu::update_config_menu,
                )
                    .chain(),
            );

        // The `I` screen likewise exists whether or not smart actors run: with
        // no mirror it simply shows an empty pack. Only the systems that write
        // a `PlayerIntent` need the engine, and they are registered below.
        app.init_resource::<inventory_ui::InventoryUiState>()
            .init_resource::<inventory_ui::PlayerThings>()
            .init_resource::<lodging::PlayerLodging>()
            .init_resource::<crate::evening::PlayerEvening>()
            .add_message::<crate::evening::Press>()
            .init_resource::<keepsakes::Keepsakes>()
            .init_resource::<crate::sleep::Sleep>()
            .add_message::<crate::sleep::SleepRequest>()
            .init_resource::<inventory_ui::ReadPlaces>()
            // The read view forgets its places on a load; idempotent beside
            // the engine's own registration below.
            .add_message::<saving::WorldLoaded>()
            .add_systems(Startup, inventory_ui::spawn_inventory_ui)
            .add_systems(
                Update,
                (
                    // After the settings menu's own toggle, so an Escape that
                    // opens the menu closes the inventory in the same frame.
                    inventory_ui::toggle_inventory,
                    inventory_ui::handle_inventory_tile_clicks,
                    inventory_ui::follow_the_furniture,
                    inventory_ui::refresh_inventory_ui,
                    inventory_ui::read_papers,
                    inventory_ui::update_inventory_ui,
                )
                    .chain()
                    .after(config_menu::update_config_menu),
            );

        // Receipts remain readable when the actor engine is disabled.
        app.init_resource::<journal_ui::JournalUiState>()
            .init_resource::<journal_ui::PlayerJournal>()
            .init_resource::<case_ui::PlayerCase>()
            // The Case page reads a load to open at its top; idempotent beside
            // the engine's own registration below.
            .add_message::<saving::WorldLoaded>()
            .init_resource::<crate::map::WardHeatState>()
            .init_resource::<crate::map::CityMapState>()
            .init_resource::<crate::lantern::LanternNews>()
            .add_systems(Startup, journal_ui::spawn_journal_ui)
            .add_systems(
                Update,
                (
                    journal_ui::toggle_journal,
                    journal_ui::switch_journal_tab,
                    journal_ui::refresh_journal_ui,
                    case_ui::refresh_case_tab,
                    case_ui::tint_case_buttons,
                    journal_ui::scroll_journal,
                    journal_ui::update_journal_ui,
                )
                    .chain()
                    .after(config_menu::update_config_menu)
                    .after(inventory_ui::toggle_inventory)
                    .after(crate::map::toggle_map),
            );

        if !self.config.enabled {
            let mut hud = hud::SmartActorHudState::default();
            hud.connection = hud::ConnectionUiState::Disabled;
            hud.connection_detail = "Disabled in config.ron".into();
            hud.set_transcription_capabilities(false, false);
            hud.set_npc_voice_backend(bridge::TtsBackend::Off);
            app.insert_resource(hud)
                .add_systems(Update, hud::update_smart_actor_hud);
            return;
        }

        let city = app.world().get_resource::<City>().copied();
        let city = city.unwrap_or(City::Level);
        let saves = self.saves.clone().in_city(city);
        let (handle, inbox, worker, mut engine) =
            local_engine::spawn_in(city, &self.config, &self.weather, &saves);
        if let Some(ground) = app.world().get_resource::<Ground>() {
            engine.stand_on(ground.clone());
        }
        engine.open_on(self.scene);
        app.insert_non_send(engine);
        home_doors::install(app);
        app.insert_resource(saving::SaveSlots { dir: saves.dir });

        app.insert_resource(handle)
            .insert_resource(inbox)
            .insert_resource(worker)
            .init_resource::<model::WorldMirror>()
            .init_resource::<clock::WorldClockState>()
            .init_resource::<model::MovementInbox>()
            .init_resource::<lamps::CityLamps>()
            .init_resource::<dogs::DogInbox>()
            // Owned by `CityPlugin`, which draws from it, but the drain writes
            // it — and a headless test app that runs the drain without the city
            // must not panic for the want of a resource it never reads.
            .init_resource::<crate::city::ChalkStanding>()
            .init_resource::<crate::city::MerelsBoard>()
            .init_resource::<crate::city::MerelsHand>()
            .insert_resource(SmartActorRuntime::starting(self.config.fake_backend))
            .init_resource::<area_debug::AreaDebugState>()
            .init_resource::<actor_sheet::InspectedActor>()
            .init_resource::<ActorFocus>()
            .init_resource::<interaction::InteractionState>()
            .init_resource::<interaction::PlayerSpatialState>()
            .init_resource::<body::ReflexState>()
            .init_resource::<chat::ChatInputState>()
            .insert_resource(interaction::MicrophoneInputState::with_backend(
                self.config.initial_stt_backend(),
            ))
            .init_resource::<speech::SpeechPresentationState>()
            .add_message::<interaction::PlayerIntent>()
            .add_message::<InjectPlayerTranscript>()
            // Idempotent when InputPlugin already registered them; needed for
            // the chat box in headless harnesses that skip Bevy's input plugin.
            // The box eats the layout-resolved button map as well as the
            // physical one, so both have to exist.
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .init_resource::<ButtonInput<bevy::input::keyboard::Key>>()
            .add_message::<speech::PresentSpeech>()
            .add_message::<speech::TtsClipReady>()
            .add_message::<speech::TtsClipFailed>()
            .add_message::<speech::TtsPcmChunkReady>()
            .add_message::<speech::TtsStreamFinished>()
            .add_message::<speech::StopNpcSpeech>()
            .add_message::<speech::ClearSpeechPresentation>()
            .add_message::<sound::PlaySoundEffect>()
            .add_message::<crate::soundscape::SoundscapeCue>()
            .add_message::<hands::HandoverFeedback>()
            .init_resource::<hands::GripHolds>()
            .add_message::<body::PresentGesture>()
            // A restored save places the player (local_engine.rs); idempotent
            // beside the controller's own registration.
            .add_message::<crate::controller::TeleportPlayer>()
            .add_message::<saving::SaveRequest>()
            .add_message::<saving::WorldLoaded>()
            .add_systems(Update, (saving::request_saves, saving::request_loads))
            // The inventory's menu entries are the only part of the screen that
            // needs the engine (they write intents), so they live here rather
            // than in the always-on block above.
            .add_systems(
                Update,
                inventory_ui::handle_inventory_actions
                    .after(inventory_ui::handle_inventory_tile_clicks)
                    .before(inventory_ui::refresh_inventory_ui),
            )
            // Likewise the Case tab's buttons, which put asks and lodgings to
            // the engine; the page itself is drawn by the always-on block.
            .add_systems(
                Update,
                case_ui::case_buttons
                    .after(journal_ui::switch_journal_tab)
                    .before(case_ui::refresh_case_tab),
            )
            .add_systems(
                PostUpdate,
                journal_ui::journal_standing_hud
                    .after(SmartActorSet::DrainBridge)
                    .before(SmartActorSet::Present),
            )
            .configure_sets(
                PostUpdate,
                (
                    SmartActorSet::DrainBridge,
                    SmartActorSet::ReconcileMirror,
                    SmartActorSet::UpdateFocus,
                    SmartActorSet::CollectInput,
                    SmartActorSet::Present,
                )
                    // The *order* is the contract; the stop-the-world join
                    // between the sets is not. A plain `.chain()` makes Bevy
                    // mint an `ApplyDeferred` on every edge whose upstream owns
                    // a `Commands` — and `ApplyDeferred` is exclusive, so it
                    // also halts the heavy Bevy work that shares PostUpdate
                    // (visibility, light frusta, UI layout) for as long as the
                    // slowest of our systems takes. `chain_ignore_deferred`
                    // keeps every ordering edge and drops the barrier.
                    //
                    // Almost nothing across a set boundary reads an entity a
                    // previous set queued through `Commands`. The drain's only
                    // deferred write is inserting/removing the microphone
                    // service resource, which every reader takes as an `Option`
                    // and which is read for the first time a frame later either
                    // way (the worker takes far longer than a frame to open a
                    // device); every other hand-off between the sets is a
                    // resource or a component written in place, which is never
                    // deferred. The one exception is the pack: `sync_dogs`
                    // spawns a dog's rig and `drive_dog_bodies` gives it its
                    // `DogMotion`, both of which `dogs::animate_dog_gait` in
                    // `Present` now first sees a frame later — which costs a
                    // freshly spawned dog one frame in its rest pose, at the
                    // one moment of its life it is standing still anyway. The
                    // syncs that DO carry data are named and kept inside
                    // `ReconcileMirror` and `Present` below.
                    .chain_ignore_deferred()
                    .after(TransformSystems::Propagate),
            )
            .add_systems(
                Startup,
                (
                    (hands::setup_item_prop_assets, keepsakes::measure).chain(),
                    (
                        body::setup_body_assets,
                        (body::spawn_body_lineup, body::faces::bury_a_face),
                    )
                        .chain(),
                    road_carts::setup_road_cart_assets,
                    area_debug::spawn_area_debug_ui,
                    actor_sheet::spawn_actor_sheet,
                    clock::spawn_clock_hud,
                    chat::spawn_chat_input,
                )
                    .after(hud::spawn_smart_actor_hud),
            )
            .add_systems(
                PreUpdate,
                // After input collection (and after drive-mode injection, which
                // orders itself before this set) so the box reads this frame's
                // keys and its `ButtonInput` reset hides them from everyone
                // running later.
                chat::collect_chat_input
                    .in_set(chat::ChatInputSet)
                    .after(bevy::input::InputSystems),
            )
            // The city marks its wells and cisterns during Startup; their loops
            // start once, after every fixture exists.
            .add_systems(PostStartup, sound::start_water_ambience)
            .add_systems(
                PostUpdate,
                // The engine polls first: a command written in this frame's
                // CollectInput is answered no later than the next frame's drain,
                // the same latency the sidecar had.
                (local_engine::pump_local_engine, drain_bridge_messages)
                    .chain()
                    .in_set(SmartActorSet::DrainBridge),
            )
            .add_systems(
                PostUpdate,
                (
                    // The only two edges in this set that carry queued
                    // `Commands` rather than mere order, and therefore the only
                    // `ApplyDeferred`s left in it. Reconcile spawns the bodies —
                    // hand anchors, pose state — that both hand
                    // systems then look up by entity; and
                    // `apply_handover_feedback` spawns the hand-over flight that
                    // `reconcile_hand_props` *must* see in the same frame, since
                    // a flight it cannot see is a prop it re-mints into the
                    // receiving hand, doubling the item for the flight's 0.3 s.
                    (
                        home_doors::restore,
                        actors::reconcile_actor_views,
                        // Feedback first (the giver's in-hand prop must still exist
                        // to launch a hand-over flight from), then the hand-prop
                        // reconcile that would retire it (npc_bodies M2).
                        hands::apply_handover_feedback,
                        hands::reconcile_hand_props,
                    )
                        .chain(),
                    // From here down the ordering is about which write to a
                    // *transform* or a resource wins the frame, not about seeing
                    // a predecessor's commands: everything below queries bodies
                    // the reconcile above already published through the sync
                    // point, and the one place a system here does read an entity
                    // a predecessor in this same run spawned — the pack, below —
                    // is spelled out where it happens. `chain_ignore_deferred`
                    // keeps the order exactly and drops four more global
                    // barriers.
                    (
                        // The deliberate body (npc_bodies M4): start one-shot poses
                        // from gesture triggers and keep the looping-dance flag in
                        // step with the snapshot, on the roots reconcile just placed.
                        body::drive_gesture_pose,
                        // After reconcile, so it overrides the stale snapshot position
                        // reconcile writes for a mover between revisions with the live
                        // interpolated pose off the hot channel.
                        actors::drive_npc_bodies,
                        // The puppets write after transform propagation. Let
                        // their visibility and nameplates reach the renderer
                        // on the same frame as the new pose and the hinge.
                        home_doors::animate.after_ignore_deferred(
                            bevy::camera::visibility::VisibilitySystems::VisibilityPropagate,
                        ),
                        // …and after that in turn: a custody grip aims at where the
                        // prisoner is *this* frame, which for anyone being walked to
                        // a station is the hot channel's position, not the mirror's
                        // (`law_and_order.md` M4c).
                        hands::hold_the_seized,
                        road_carts::reconcile_road_carts,
                        // The dog pack (features/implemented/dogs.md): bodies stood up off the
                        // hot channel, then swept between its 20 Hz ticks like the
                        // human movers above. A dog is spawned already standing at
                        // its own sample, so the sweep picking it up a frame later
                        // moves nothing.
                        dogs::sync_dogs,
                        dogs::drive_dog_bodies,
                    )
                        .chain_ignore_deferred(),
                )
                    .chain_ignore_deferred()
                    .in_set(SmartActorSet::ReconcileMirror),
            )
            .init_resource::<targeting::WatchSight>()
            .add_systems(
                PostUpdate,
                (
                    targeting::update_actor_focus,
                    keepsakes::look_about,
                    // Offers and the hint must see this frame's focus and
                    // the same closed door as the hand and the watch.
                    interaction::reconcile_interaction_state,
                    // What the camera makes of whoever is watched, aimed as
                    // the focus is. Neither owns a `Commands`, and a plain
                    // `.chain()` would cash in the drain's and the
                    // reconcile's (see `CollectInput` below).
                    targeting::report_watch_sight,
                )
                    .chain_ignore_deferred()
                    .run_if(not(crate::dream::is_on))
                    .in_set(SmartActorSet::UpdateFocus),
            )
            .add_systems(
                PostUpdate,
                (
                    targeting::forward_conversation_attention,
                    // While a thing is held out, the wheel turns it.
                    keepsakes::use_the_hand,
                    interaction::select_inventory_item,
                    interaction::sync_player_position,
                    interaction::poll_microphone,
                    interaction::collect_item_interaction_input,
                    interaction::collect_sound_input,
                    interaction::collect_door_input,
                    interaction::collect_furniture_input,
                    (
                        lodging::collect_lodging_input,
                        lodging::ask_for_sleep,
                        evening::send_the_presses,
                    )
                        .chain_ignore_deferred(),
                    interaction::collect_merels_input,
                    update_tts_backend_toggle,
                    collect_injected_transcripts,
                    forward_player_intents,
                )
                    // Order matters (the readers of `PlayerIntent` run last),
                    // but not one of these nine owns a `Commands`: they trade in
                    // resources, messages and the bridge channel only. A plain
                    // `.chain()` here would still mint a barrier, because it
                    // would be the first non-ignored edge downstream of the
                    // drain and the reconcile and would cash in *their* postponed
                    // commands mid-set. Anything added here that does defer must
                    // re-examine this line.
                    .chain_ignore_deferred()
                    // Behind the opening picture nobody takes a command off the
                    // bridge, and the glances alone would fill it.
                    // Nor while the player dreams, and is nobody that they know.
                    .run_if(not(opening::is_up))
                    .run_if(not(crate::dream::is_on))
                    .in_set(SmartActorSet::CollectInput),
            )
            .add_systems(
                PostUpdate,
                // In a dream too, for then it shuts the microphone.
                interaction::update_microphone_toggle
                    .after_ignore_deferred(interaction::collect_merels_input)
                    .before_ignore_deferred(update_tts_backend_toggle)
                    .run_if(not(opening::is_up))
                    .in_set(SmartActorSet::CollectInput),
            )
            .add_systems(
                PostUpdate,
                (
                    // Everything that *writes* the presentation: labels, props,
                    // poses, the speech intake and the two teardowns. The order
                    // between them is the contract, but not one of them reads an
                    // entity another spawns or despawns in the same run, so the
                    // whole block keeps its sequence without an `ApplyDeferred`
                    // per `Commands` user in it. (The dots look for the name
                    // of who thinks behind a wall. One that is made in the
                    // same run they see a frame later.)
                    (
                        actors::position_actor_name_labels,
                        actors::update_thinking_indicators,
                        // Hand-over props mid-flight between two hands (M2).
                        // Its spawns and despawns are read next frame, by
                        // `hands::reconcile_hand_props`.
                        hands::animate_handover_flights,
                        (keepsakes::lay_out, keepsakes::leave_the_linen),
                        keepsakes::hold_out,
                        // The reflex bookkeeping (npc_bodies M3) feeds the pose
                        // pipeline (M1) that runs right after it: who is talking
                        // until when and what recently made a sound, fed from the
                        // same presentation messages the bubbles and speakers
                        // consume — then the cosmetic part-level animation over
                        // the roots the ReconcileMirror set just placed; it never
                        // touches a root transform. (Nested tuple: the flat chain
                        // would exceed Bevy's 20-system tuple limit.)
                        (
                            body::track_reflex_signals,
                            body::animate_body_pose,
                            // A finer body, head and hands for whoever comes close.
                            body::figures::pick_detail,
                            body::faces::move_faces,
                            // The dogs' trot/wag — same cosmetics-only contract.
                            dogs::animate_dog_gait,
                        )
                            .chain_ignore_deferred(),
                        // Before the intake: a load's first lines arrive in
                        // the same drain as the load itself.
                        speech::forget_replaced_speech,
                        speech::receive_speech_events,
                        speech::receive_tts_clips,
                        speech::receive_tts_pcm_chunks,
                        speech::receive_tts_stream_ends,
                        speech::receive_tts_failures,
                        // Teardown order only — both take the voice apart through
                        // the same resource, and both despawn with `try_despawn`,
                        // so neither needs the other's commands applied. They
                        // stay on *this* side of the sync below because
                        // `update_speech_bubbles` despawns bubbles outright: with
                        // the teardown's sweep applied first, an expiring bubble
                        // it has already taken is simply gone from the query
                        // rather than despawned twice. The price is that a line
                        // spoken in the same drain as the engine's death is not
                        // in `clear_speech_presentation`'s sweep — its bubble
                        // hangs until it expires and the reaper takes the stack.
                        (
                            speech::clear_speech_presentation,
                            speech::stop_npc_speech_for_capture,
                        )
                            .chain_ignore_deferred(),
                    )
                        .chain_ignore_deferred(),
                    // The one real sync point left in `Present`, and it earns it
                    // twice over. `update_audio_activity` counts the `NpcVoice`
                    // entities the two teardowns above have just despawned, and
                    // would otherwise leave the soundscape ducked for a frame
                    // after a voice was cut. And `update_speech_bubbles` reaps
                    // every stack with no live bubble left in it — so a stack
                    // whose old line expires on the same frame a new one is
                    // spoken must see the new bubble, or it despawns the stack
                    // with the fresh line queued inside it and that line is never
                    // drawn at all. (`start_ready_audio` runs in Update, while
                    // the teardown pair above owns voice teardown; keeping this
                    // boundary here makes both edges visible before the later
                    // presentation and audio consumers.)
                    (
                        update_audio_activity,
                        speech::update_speech_bubbles,
                        speech::update_subtitle_hud,
                        sound::play_sound_effects,
                        sound::expire_stalled_sound_effects,
                        area_debug::update_area_debug_ui,
                        area_debug::update_actor_status_visibility,
                        actor_sheet::update_actor_sheet,
                        chat::update_chat_input_ui,
                        // A word to the player keeps until it can be read.
                        hud::update_smart_actor_hud.run_if(not(opening::is_dark)),
                    )
                        // The readers, in order, and again with no barrier
                        // between them: a sound effect is spawned already at its
                        // final volume and a stalled one is only ever reaped a
                        // frame after it stalled, so nothing here needs a
                        // predecessor's commands. `Present` is the last set of
                        // the frame; what it queues is applied by the schedule's
                        // own apply at the end of PostUpdate, before anything
                        // renders or ticks again.
                        .chain_ignore_deferred(),
                )
                    .chain()
                    .in_set(SmartActorSet::Present),
            )
            .add_systems(
                Update,
                // Creating the player before PostUpdate guarantees Bevy's
                // audio playback systems see it in that same frame. When this
                // lived alongside those systems, a completed source handoff
                // could occasionally miss sink attachment.
                speech::start_ready_audio,
            )
            .add_systems(
                Update,
                // The world clock's consumers: rotate the sun, keep the readout
                // current, and cycle the debug time scale on the `T` key. They
                // read `WorldClockState`, refreshed each frame in the drain.
                (
                    clock::update_clock_hud,
                    clock::handle_time_scale_key,
                    // The lamp mirror (M7): stand the posts up and flip their
                    // glass and glow as the sim's set changes.
                    lamps::sync_lamp_props,
                ),
            );
        body::hammer_weather::install(app);
        body::awning::install(app);
        #[cfg(debug_assertions)]
        body::itch::capture::install(app);
        body::firelight::install(app);
        body::lanterns::install(app);
        body::one_shadow::install(app);
        body::pillory::install(app);
        body::seated::install(app);
        body::wall_rest::install(app);
        body::abed::install(app);
        body::idle_arms::install(app);
        music::install(app);
        body::at_work::install(app);
        body::fists::install(app);
        body::loads::install(app);
        body::spare_shadow::install(app);
        hands::pie_basket::install(app);
        hands::procession::install(app);
        app.init_resource::<hands::OxDrinkers>();
        app.init_resource::<hands::HangmanAle>().add_systems(
            PostUpdate,
            (
                hands::follow_hangman,
                hands::follow_ox,
                hands::follow_nave,
                drips::follow.run_if(resource_exists::<drips::Drips>),
            )
                .before_ignore_deferred(hands::reconcile_hand_props)
                .in_set(SmartActorSet::ReconcileMirror),
        );
        pigeons::install(app);
        pigs::install(app);
        if app.is_plugin_added::<bevy::gizmos::GizmoPlugin>() {
            app.add_systems(
                PostUpdate,
                area_debug::draw_area_boxes
                    .in_set(SmartActorSet::Present)
                    // It draws the boxes the debug UI has just decided on — an
                    // order, not a command hand-off. A plain `.after` would be
                    // the one non-ignored edge left at the tail of `Present` and
                    // would cash in the whole set's postponed commands right
                    // there, putting a global barrier back on the last system of
                    // the frame.
                    .after_ignore_deferred(area_debug::update_area_debug_ui),
            );
        }
    }
}

fn update_audio_activity(
    npc_voices: Query<(), With<speech::NpcVoice>>,
    microphone: Res<interaction::MicrophoneInputState>,
    chat: Res<chat::ChatInputState>,
    mut activity: ResMut<AudioActivity>,
) {
    activity.busy =
        npc_voices.iter().next().is_some() || microphone.recording_active() || chat.open;
}

/// Developer/test-only transcript injection. The engine accepts it exclusively
/// in deterministic fake mode and still applies the normal `say` validator;
/// production has no typed-chat path.
#[derive(Message, Debug, Clone)]
pub struct InjectPlayerTranscript {
    pub text: String,
    pub target_id: Option<model::ActorId>,
}

/// The engine's two render-only "hot" channels, bundled so `drain_bridge_messages`
/// stays under Bevy's 16-parameter system limit.
///
/// **Every `ResMut` in here is wrapper-only.** Hand one to
/// [`process_engine_message`] as `&mut ResMut<_>`, never as `&mut _`: the
/// coercion Rust would perform for the bare form goes through `DerefMut` and
/// stamps the changed tick for *every* message, in *every* arm, and `Clock` and
/// `Weather` arrive on every poll. Bare, these resources are flagged changed
/// forever and every `is_changed()` gate that reads them is dead code. Deref
/// inside the arm that genuinely writes.
#[derive(SystemParam)]
struct HotChannels<'w, 's> {
    movement: ResMut<'w, model::MovementInbox>,
    lamps: ResMut<'w, lamps::CityLamps>,
    dogs: ResMut<'w, dogs::DogInbox>,
    weather: ResMut<'w, WorldWeatherState>,
    lightning: MessageWriter<'w, WeatherLightning>,
    /// The player's standing with the law (`law_and_order.md` M4). Hot for the
    /// same reason movement is: the tether it drives is clamped every frame.
    law: ResMut<'w, custody::PlayerCustodyState>,
    /// What the player's hand could chalk (`chalking_the_walls.md` M3). Hot
    /// because it changes with every step taken near a door.
    chalk: ResMut<'w, crate::city::ChalkStanding>,
    /// What lies on the stone by the Cut (`features/implemented/kvarnspelet.md`).
    merels: ResMut<'w, crate::city::MerelsBoard>,
    journal: ResMut<'w, journal_ui::PlayerJournal>,
    case: ResMut<'w, case_ui::PlayerCase>,
    ward_heat: ResMut<'w, crate::map::WardHeatState>,
    city_map: ResMut<'w, crate::map::CityMapState>,
    lantern: ResMut<'w, crate::lantern::LanternNews>,
    things: ResMut<'w, inventory_ui::PlayerThings>,
    lodging: ResMut<'w, lodging::PlayerLodging>,
    evening: ResMut<'w, crate::evening::PlayerEvening>,
    keepsakes: ResMut<'w, keepsakes::Keepsakes>,
    sleep: ResMut<'w, crate::sleep::Sleep>,
    time: Res<'w, Time>,
    drain_timer: Local<'s, DrainTimer>,
}

#[derive(SystemParam)]
struct BridgePresentationWriters<'w> {
    speech: MessageWriter<'w, speech::PresentSpeech>,
    wav: MessageWriter<'w, speech::TtsClipReady>,
    pcm: MessageWriter<'w, speech::TtsPcmChunkReady>,
    failure: MessageWriter<'w, speech::TtsClipFailed>,
    stream_end: MessageWriter<'w, speech::TtsStreamFinished>,
    clear: MessageWriter<'w, speech::ClearSpeechPresentation>,
    sound_effects: MessageWriter<'w, sound::PlaySoundEffect>,
    soundscape: MessageWriter<'w, crate::soundscape::SoundscapeCue>,
    hands: MessageWriter<'w, hands::HandoverFeedback>,
    gestures: MessageWriter<'w, body::PresentGesture>,
    teleports: MessageWriter<'w, crate::controller::TeleportPlayer>,
    loaded: MessageWriter<'w, saving::WorldLoaded>,
    /// Who has hold of whom. Not a writer, but reset with the rest of the
    /// presentation when a load replaces the world.
    grips: ResMut<'w, hands::GripHolds>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct SoundscapeRoute {
    cue: Option<crate::soundscape::SoundscapeCue>,
    replace_standard: bool,
}

fn soundscape_route(sound_id: &str, position: Vec3) -> SoundscapeRoute {
    use crate::soundscape::SoundscapeCue;

    match sound_id {
        "market_cry" => SoundscapeRoute {
            cue: Some(SoundscapeCue::MarketCry { position }),
            replace_standard: true,
        },
        "draw_water" | "chain_windlass" => {
            match crate::soundscape::classify_special_well(position) {
                Some(source) => SoundscapeRoute {
                    cue: Some(SoundscapeCue::WellDraw { source }),
                    replace_standard: true,
                },
                None => SoundscapeRoute {
                    cue: None,
                    replace_standard: false,
                },
            }
        }
        "coin_clink" => SoundscapeRoute {
            cue: crate::soundscape::tallage_measurement_anchor(position)
                .map(|position| SoundscapeCue::MarketMeasurement { position }),
            // The balance pans supplement the coins; they do not replace them.
            replace_standard: false,
        },
        _ => SoundscapeRoute {
            cue: None,
            replace_standard: false,
        },
    }
}

/// The first messages of a loaded city come within this time, and the meetings in them are no news.
const MEETINGS_OF_A_SAVE_SECONDS: f64 = 2.0;

#[allow(clippy::too_many_arguments)]
fn drain_bridge_messages(
    mut commands: Commands,
    config: Res<SmartActorsConfig>,
    inbox: Res<bridge::BridgeInbox>,
    handle: Res<bridge::BridgeHandle>,
    players: Query<&GlobalTransform, With<crate::controller::PlayerController>>,
    microphone: Option<Res<microphone::MicrophoneService>>,
    mut mirror: ResMut<model::WorldMirror>,
    mut runtime: ResMut<SmartActorRuntime>,
    mut hud: ResMut<hud::SmartActorHudState>,
    mut interaction: ResMut<interaction::InteractionState>,
    mut microphone_input: ResMut<interaction::MicrophoneInputState>,
    mut spatial: ResMut<interaction::PlayerSpatialState>,
    mut presentation: BridgePresentationWriters,
    mut world_clock: ResMut<clock::WorldClockState>,
    mut hot: HotChannels,
    // Speech presentation dedupes and orders by this (speech.rs), and the
    // engine's messages no longer carry a sequence of their own. Counting them
    // here gives the same monotonic, gap-free stream the envelope did.
    mut message_seq: Local<u64>,
) {
    let _span = crate::perf::span(crate::perf::Probe::BridgeDrain);
    let drain_started = std::time::Instant::now();
    // Resource insertions/removals are deferred. Track what this drain pass
    // has queued so several buffered engine messages cannot spawn several
    // microphone workers before commands are applied.
    let mut microphone_present = microphone.is_some();
    // Drain everything first: after a long frame the channel can hold several
    // polls' worth of messages, and a full Snapshot is a whole-world
    // replacement — validating each one costs an O(cast) rebuild. Only
    // *strictly consecutive* snapshots coalesce (keep the last of the run): a
    // message between two snapshots — a speech line, a gesture — may
    // reference actors the earlier snapshot introduced, so it must be
    // processed against that snapshot's mirror, not a newer one.
    let mut events = Vec::new();
    while let Some(event) = inbox.try_recv() {
        events.push(event);
    }
    // A load in this drain replaced the world: whatever the old one said
    // before the swap is moot, and must not reach the new one's screen.
    let replaced_at = events
        .iter()
        .rposition(|event| matches!(event, bridge::BridgeEvent::Loaded(Ok(_))));
    let is_snapshot: Vec<bool> = events
        .iter()
        .map(|event| {
            matches!(event, bridge::BridgeEvent::Message(message)
                if matches!(**message, EngineMessage::Snapshot(_)))
        })
        .collect();
    for (event_index, event) in events.into_iter().enumerate() {
        match event {
            bridge::BridgeEvent::ProcessStarted => {
                runtime.connected = true;
                runtime.ready = false;
                runtime.thinking_actor_id = None;
                hud.connection = hud::ConnectionUiState::Starting;
                hud.connection_detail = "Actor engine starting; handshaking…".into();
                let Ok(player) = players.single() else {
                    hud.clear_transients_on_disconnect("Player transform is unavailable");
                    continue;
                };
                let position = player.translation();
                let Ok(position_m) = model::Position::try_from(position) else {
                    hud.clear_transients_on_disconnect("Player position is invalid");
                    continue;
                };
                let spatial_seq = spatial.mark_hello_position(position);
                if let Err(error) = handle.try_send(bridge::BridgeCommand::Hello {
                    position_m,
                    spatial_seq,
                }) {
                    hud.clear_transients_on_disconnect(error);
                }
            }
            bridge::BridgeEvent::Message(message) => {
                // Once the engine is known dead, never let a buffered late
                // message revive interactions against stale state; this slice
                // has no in-place restart.
                if !runtime.connected || replaced_at.is_some_and(|at| event_index < at) {
                    continue;
                }
                *message_seq += 1;
                if is_snapshot[event_index] && is_snapshot.get(event_index + 1) == Some(&true) {
                    continue;
                }
                let elapsed = hot.time.elapsed_secs_f64();
                match &*message {
                    // The sky of the night is nobody's to see, and the morning brings its own.
                    EngineMessage::Clock {
                        day,
                        day_fraction,
                        office,
                        ..
                    } if hot.sleep.is_night() => {
                        let hour = crate::sleep::Hour {
                            day: *day,
                            fraction: *day_fraction,
                            office: *office,
                        };
                        hot.sleep.keeps(hour, elapsed);
                        continue;
                    }
                    EngineMessage::Asleep(_) => {
                        hot.sleep.fell_asleep();
                        continue;
                    }
                    EngineMessage::Woke { by, slept } => {
                        // The same city at another hour, and it says all that it has to say anew.
                        let mut lodging = std::mem::take(&mut *hot.lodging);
                        forget_the_world(
                            &mut runtime,
                            &mut interaction,
                            &mut microphone_input,
                            &mut hud,
                            &mut world_clock,
                            &mut hot,
                            &mut presentation,
                        );
                        lodging.forget();
                        *hot.lodging = lodging;
                        hot.sleep.woke(by.clone(), *slept);
                        continue;
                    }
                    EngineMessage::Evening(view) => {
                        if let Some(news) = hot.evening.take((**view).clone()) {
                            hud.toast(news);
                        }
                        continue;
                    }
                    EngineMessage::CommandResult {
                        request_id,
                        success: false,
                        ..
                    } if interaction.pending_kind(request_id)
                        == Some(&interaction::PendingKind::Sleep) =>
                    {
                        hot.sleep.refused();
                    }
                    _ => {}
                }
                process_engine_message(
                    *message,
                    *message_seq,
                    &mut mirror,
                    &mut runtime,
                    &mut hud,
                    &mut interaction,
                    &mut presentation,
                    &mut world_clock,
                    &mut hot.movement,
                    &mut hot.lamps,
                    &mut hot.dogs,
                    &mut hot.weather,
                    &mut hot.lightning,
                    &mut hot.law,
                    &mut hot.chalk,
                    &mut hot.merels,
                    &mut hot.journal,
                    &mut hot.case,
                    &mut hot.ward_heat,
                    &mut hot.city_map,
                    &mut hot.lantern,
                    &mut hot.things,
                    &mut hot.lodging,
                    &mut hot.keepsakes,
                    hot.time.elapsed_secs_f64(),
                );
                // Do not open the default input device before the engine
                // handshake confirms that transcription is configured.
                if runtime.ready && runtime.stt_available && !microphone_present {
                    commands.insert_resource(microphone::MicrophoneService::spawn(
                        handle.runtime_dir().to_path_buf(),
                        handle.command_sender(),
                        microphone::clamped_trailing_silence(config.stt_trailing_silence_ms),
                    ));
                    microphone_present = true;
                }
            }
            bridge::BridgeEvent::Restored {
                position_m,
                facing_yaw,
                pitch,
                flying,
                dreams,
            } => {
                commands.insert_resource(crate::dream::Brought(dreams));
                let position = Vec3::from(position_m);
                presentation.teleports.write(crate::controller::TeleportPlayer {
                    position,
                    yaw_degrees: facing_yaw.to_degrees(),
                    pitch_degrees: pitch.to_degrees(),
                    fly: flying,
                });
                spatial.await_restored_position(position, hot.time.elapsed_secs_f64());
            }
            bridge::BridgeEvent::Saved(Ok(message) | Err(message)) => hud.toast(message),
            // It may tell how to start the city that has the save.
            bridge::BridgeEvent::Loaded(Err(reason)) => {
                hud.notice(truncate_owned(reason, 300), 10);
            }
            bridge::BridgeEvent::Loaded(Ok(message)) => {
                // A load replaced the engine (D06). The new world's first
                // messages follow in this same drain and rebuild the mirror,
                // the clock and every hot channel; until then nothing the
                // old world left on screen may survive into it.
                let was_recording = microphone_input.recording_active();
                forget_the_world(
                    &mut runtime,
                    &mut interaction,
                    &mut microphone_input,
                    &mut hud,
                    &mut world_clock,
                    &mut hot,
                    &mut presentation,
                );
                // Whoever lay in bed stands where the save has them.
                *hot.sleep = default();
                hud.toast(if was_recording {
                    format!("{message}. What you were saying was not heard.")
                } else {
                    message
                });
            }
            bridge::BridgeEvent::Disconnected(message) => {
                runtime.connected = false;
                runtime.ready = false;
                runtime.stt_available = false;
                runtime.stt_cloud_available = false;
                runtime.stt_local_available = false;
                runtime.tts_available = false;
                runtime.tts_cloud_available = false;
                runtime.tts_local_available = false;
                runtime.tts_selected = bridge::TtsBackend::Off;
                runtime.tts_selection_pending = None;
                // The hot channels freeze wherever the engine's last message
                // left them, which for three of them is merely stale scenery — a
                // walker stopped mid-street, a lamp left lit, a sky that stops
                // changing. The law's is not: it holds the player's feet, and
                // nothing above can ever release them again, so it is let go of
                // here (see [`custody::PlayerCustodyState::clear_on_disconnect`]).
                forget_world_transients(
                    &mut runtime,
                    &mut interaction,
                    &mut microphone_input,
                    &mut hot.law,
                );
                hud.clear_transients_on_disconnect(truncate_owned(message, 300));
                hot.sleep.refused();
                presentation.clear.write(speech::ClearSpeechPresentation);
                if microphone_present {
                    commands.remove_resource::<microphone::MicrophoneService>();
                    microphone_present = false;
                }
            }
        }
    }

    // Rolling attribution (the pose system's pattern): the mirror rebuild on
    // snapshot arrival is the O(cast) cost this drain can hide.
    let elapsed_us = drain_started.elapsed().as_secs_f64() * 1e6;
    let now = hot.time.elapsed_secs_f64();
    let drain_timer = &mut *hot.drain_timer;
    drain_timer.accum_us += elapsed_us;
    drain_timer.max_us = drain_timer.max_us.max(elapsed_us);
    drain_timer.frames += 1;
    if now - drain_timer.window_start >= 5.0 {
        if drain_timer.window_start > 0.0 {
            info!(
                "[bridge drain] avg {:.0} us, max {:.0} us over {} frames",
                drain_timer.accum_us / f64::from(drain_timer.frames.max(1)),
                drain_timer.max_us,
                drain_timer.frames,
            );
        }
        *drain_timer = DrainTimer {
            window_start: now,
            ..Default::default()
        };
    }
}

/// What a dead engine and a replaced one both leave stale: the actor shown
/// thinking, the player's pending requests, an utterance being recorded for
/// the old world (its audio is dropped when it ends) and the law's hold on
/// the player.
fn forget_world_transients(
    runtime: &mut SmartActorRuntime,
    interaction: &mut interaction::InteractionState,
    microphone_input: &mut interaction::MicrophoneInputState,
    law: &mut custody::PlayerCustodyState,
) {
    runtime.thinking_actor_id = None;
    interaction.clear_pending();
    microphone_input.clear_on_disconnect();
    law.clear_on_disconnect();
}

/// Another world is about to speak, or this one after a night: nothing that the
/// old one left on screen may survive into it.
fn forget_the_world(
    runtime: &mut SmartActorRuntime,
    interaction: &mut interaction::InteractionState,
    microphone_input: &mut interaction::MicrophoneInputState,
    hud: &mut hud::SmartActorHudState,
    world_clock: &mut clock::WorldClockState,
    hot: &mut HotChannels,
    presentation: &mut BridgePresentationWriters,
) {
    forget_world_transients(runtime, interaction, microphone_input, &mut hot.law);
    hud.clear_world_transients();
    // Each is republished by the engine's next poll, except an empty journal,
    // a city with no inquiries and a player with nothing to read and no
    // furniture in reach, which are simply never sent.
    hot.movement.0.clear();
    hot.dogs.0.clear();
    *hot.weather = WorldWeatherState::default();
    *hot.chalk = default();
    *hot.merels = default();
    *hot.journal = default();
    *hot.case = default();
    *hot.ward_heat = default();
    *hot.city_map = crate::map::CityMapState {
        quiet_until: hot.time.elapsed_secs_f64() + MEETINGS_OF_A_SAVE_SECONDS,
        ..default()
    };
    *hot.lantern = default();
    *hot.things = default();
    *hot.lodging = default();
    hot.evening.forget();
    hot.keepsakes.forget();
    *world_clock = default();
    *presentation.grips = default();
    // The speech presentation, the bodies' sweeps, the sky, the soundscape's
    // edges and the Case page's place each forget the old world on this, the
    // speech before it takes in the new world's first lines.
    presentation.loaded.write(saving::WorldLoaded);
}

#[derive(Default)]
struct DrainTimer {
    window_start: f64,
    accum_us: f64,
    max_us: f64,
    frames: u32,
}

/// One authoritative message, typed.
///
/// Every arm used to begin by deserializing a `serde_json::Value` and toasting
/// on failure. The message is now the engine's own value, so what remains is
/// the *sanitation* the projection still owes the UI: an NPC's line and a
/// backend's error string are the two texts nobody in this process wrote.
#[allow(clippy::too_many_arguments)]
fn process_engine_message(
    message: EngineMessage,
    message_seq: u64,
    // The `ResMut` wrapper, not `&mut WorldMirror`: coercing at the call site
    // would DerefMut-flag the mirror on EVERY message (Clock and Weather
    // arrive every frame), making every downstream `mirror.is_changed()` gate
    // permanently hot. Only an accepted snapshot below may flag it.
    mirror: &mut ResMut<model::WorldMirror>,
    runtime: &mut SmartActorRuntime,
    hud: &mut hud::SmartActorHudState,
    interaction: &mut interaction::InteractionState,
    presentation: &mut BridgePresentationWriters,
    world_clock: &mut clock::WorldClockState,
    // Every one of the five hot channels below takes the `ResMut` wrapper for
    // the mirror's reason, and the whole of [`HotChannels`] is wrapper-only by
    // rule: `&mut hot.movement` deref-coerces through `DerefMut`, which stamps
    // the changed tick for *every* message in *every* arm, and `Clock` and
    // `Weather` arrive on every poll. Taken bare, these five are permanently
    // flagged and the two live gates that read them — `law_standing_hud`
    // (custody.rs) and `sync_dogs` (dogs.rs) — never skip a frame. Deref
    // explicitly, inside the arm that actually writes.
    movement_inbox: &mut ResMut<model::MovementInbox>,
    city_lamps: &mut ResMut<lamps::CityLamps>,
    dog_inbox: &mut ResMut<dogs::DogInbox>,
    weather: &mut ResMut<WorldWeatherState>,
    lightning: &mut MessageWriter<WeatherLightning>,
    law: &mut ResMut<custody::PlayerCustodyState>,
    // The `ResMut` wrapper for the same reason the mirror keeps one: the sign
    // picker resets on this resource's change flag, so it must be flagged when
    // what is within reach moves and not merely when a message arrives.
    chalk: &mut ResMut<crate::city::ChalkStanding>,
    merels: &mut ResMut<crate::city::MerelsBoard>,
    journal: &mut ResMut<journal_ui::PlayerJournal>,
    case: &mut ResMut<case_ui::PlayerCase>,
    ward_heat: &mut ResMut<crate::map::WardHeatState>,
    city_map: &mut ResMut<crate::map::CityMapState>,
    lantern: &mut ResMut<crate::lantern::LanternNews>,
    things: &mut ResMut<inventory_ui::PlayerThings>,
    lodging: &mut ResMut<lodging::PlayerLodging>,
    keepsakes: &mut ResMut<keepsakes::Keepsakes>,
    received_at_seconds: f64,
) {
    match message {
        EngineMessage::Ready {
            capabilities,
            snapshot,
        } => {
            runtime.thinking_actor_id = None;
            city_map.quiet_until = received_at_seconds + MEETINGS_OF_A_SAVE_SECONDS;
            // A rejected first snapshot means the seeded world itself is
            // unrenderable — a sim bug, not a lost message, and there is no
            // resync left to ask for. The handshake simply never completes and
            // the HUD keeps saying so.
            if accept_snapshot(
                &mut **mirror,
                runtime,
                hud,
                &mut **movement_inbox,
                &snapshot,
            ) {
                apply_ready_capabilities(runtime, hud, capabilities);
            }
        }
        EngineMessage::Snapshot(snapshot) => {
            accept_snapshot(
                &mut **mirror,
                runtime,
                hud,
                &mut **movement_inbox,
                &snapshot,
            );
        }
        EngineMessage::Clock {
            day,
            day_fraction,
            office,
            weekday,
            brightness,
            scale,
            seconds_per_day,
        } => {
            // Mirror the office and the debug time scale into `logs.jsonl` on
            // change, so a `CATHEDRAL_DRIVE` script can assert on the clock in
            // text instead of reading a screenshot (01_the_clock.md §6). One line
            // per change, never per poll.
            let office_changed = world_clock.office != office || !world_clock.present;
            let scale_changed = (world_clock.scale - scale).abs() > 0.5;
            if office_changed || scale_changed {
                let minutes = (day_fraction * 24.0 * 60.0).round() as i64;
                let (hour, minute) = (
                    minutes.div_euclid(60).rem_euclid(24),
                    minutes.rem_euclid(60),
                );
                crate::session_log::log_line(
                    "clock",
                    "INFO",
                    &format!(
                        "[clock] {} {hour:02}:{minute:02} · day {day} {} · {}×",
                        office.label(),
                        weekday.label(),
                        scale.round() as i64,
                    ),
                );
            }
            // The sim owns the clock; this is the game's read-only projection,
            // consumed by the sun and the HUD. No snapshot, no revision — the
            // clock changes every frame and must never touch the mirror.
            *world_clock = clock::WorldClockState {
                present: true,
                day,
                fraction: day_fraction,
                office,
                weekday,
                brightness,
                scale,
                seconds_per_day,
            };
        }
        EngineMessage::Weather(sample) => {
            (**weather).receive(sample, received_at_seconds);
        }
        EngineMessage::Lightning(strike) => {
            lightning.write(WeatherLightning(strike));
        }
        EngineMessage::Movement { moved } => {
            // The hot channel, like `Clock`: mover poses arrive every 20 Hz tick
            // and must never touch the mirror or bump a revision — routing them
            // through the cold snapshot would republish the whole world 20 times
            // a second (06_engineering.md, the hot/cold split). Each mover's
            // latest pose lands in a plain resource, `seq` bumped so
            // `actors::drive_npc_bodies` (which runs after the reconcile pass and
            // wins over the stale snapshot position it wrote) can interpolate
            // between successive ticks.
            for motion in moved {
                let actor_id = model::actor_id_from_sim(&motion.actor_id);
                let sample = (**movement_inbox).0.entry(actor_id).or_default();
                sample.position = model::vec3_from_sim(motion.position_m);
                sample.facing_yaw = motion.facing_yaw as f32;
                sample.speed = motion.speed;
                sample.gait_phase = motion.gait_phase;
                sample.swaddle_lift = motion.swaddle_lift;
                sample.seq = sample.seq.wrapping_add(1);
            }
        }
        EngineMessage::ResidentStates { residents } => {
            for (id, status) in residents {
                mirror.update_resident(&model::actor_id_from_sim(&id), status);
            }
        }
        EngineMessage::Lamps { lamps: set } => {
            // The lamp channel (M7), like `Clock`: a render-only mirror, no
            // snapshot, no revision. The sync system stands the posts up and
            // flips their glow from this resource. One `logs.jsonl` line per
            // change (the clock's pattern), so a drive script can assert on
            // the lighting in text instead of reading a screenshot.
            let city_lamps = &mut **city_lamps;
            city_lamps.lamps = set
                .into_iter()
                .map(|lamp| lamps::LampState {
                    position: model::vec3_from_sim(lamp.position_m),
                    lit: lamp.lit,
                    belwyn: lamp.belwyn,
                    square: lamp.square,
                })
                .collect();
            city_lamps.revision += 1;
            let lamps = &city_lamps.lamps;
            let lit = lamps.iter().filter(|lamp| lamp.lit).count();
            let dark = lamps.iter().filter(|lamp| lamp.belwyn).count();
            crate::session_log::log_line(
                "lamps",
                "INFO",
                &format!(
                    "[lamps] {lit}/{} lit, {dark} left dark for Belwyn",
                    lamps.len()
                ),
            );
        }
        EngineMessage::Dogs { dogs: pack } => {
            // The dog channel, like `Movement`: whole-pack poses at 20 Hz, no
            // mirror, no revision. `seq` bumps per received sample so the
            // interpolation sweeps between successive ticks.
            let dog_inbox = &mut **dog_inbox;
            for view in pack {
                let sample = dog_inbox
                    .0
                    .entry(view.id.as_str().to_string())
                    .or_insert_with(|| dogs::DogSample {
                        name: view.name.clone(),
                        coat: view.coat,
                        build: view.build,
                        position: model::vec3_from_sim(view.position_m),
                        facing_yaw: view.facing_yaw as f32,
                        speed: view.speed,
                        gait_phase: view.gait_phase,
                        food: view.food,
                        seq: 0,
                    });
                sample.position = model::vec3_from_sim(view.position_m);
                sample.facing_yaw = view.facing_yaw as f32;
                sample.speed = view.speed;
                sample.gait_phase = view.gait_phase;
                sample.food = view.food;
                sample.seq = sample.seq.wrapping_add(1);
            }
        }
        EngineMessage::Speech {
            event_id,
            speaker_id,
            target_id,
            text,
            speaker_position_m,
            recipient_ids,
            witness_ids,
            speaker_name_for_player,
        } => {
            let speaker_id = model::actor_id_from_sim(&speaker_id);
            if !valid_ui_text(&speaker_name_for_player, 256)
                || !valid_ui_text(&text, PLAYER_SPEECH_MAX_CHARS)
                || mirror.actor(&speaker_id).is_none()
            {
                hud.toast("Discarded invalid speech data from the actor engine");
                return;
            }
            let player_heard = speaker_id.0 == PLAYER_ID
                || recipient_ids.iter().any(|id| id.as_str() == PLAYER_ID);
            if !player_heard {
                return;
            }
            // Somebody's "I will…" is listed as words, apart from anything
            // asked of the city or done in it.
            if speaker_id.0 != PLAYER_ID && case_ui::sounds_like_a_promise(&text) {
                case.note_speech(&speaker_name_for_player, &text);
            }
            // Only the listeners who could see the speaker: a speaker cannot
            // tell who else, behind a back or round a corner, caught the words.
            let recipient_count = witness_ids
                .iter()
                .map(model::actor_id_from_sim)
                .filter(|witness| *witness != speaker_id && mirror.actor(witness).is_some())
                .count();
            let expect_audio = tts_selection_is_usable(runtime)
                && speaker_id.0 != PLAYER_ID
                && cathedral_sim::is_speakable(&text);
            presentation.speech.write(speech::PresentSpeech {
                event_seq: message_seq,
                event_id: event_id.0,
                speaker_id: speaker_id.clone(),
                speaker_label: speaker_name_for_player,
                target_id: target_id.as_ref().map(model::actor_id_from_sim),
                text,
                speaker_position: model::vec3_from_sim(speaker_position_m),
                recipient_count,
                expect_audio,
            });
        }
        EngineMessage::Sound {
            event_id: _,
            sound_id,
            sound_class: _,
            actor_id,
            position_m,
            audible_distance,
            recipient_ids,
            witness_ids: _,
            text_for_player,
        } => {
            let audible_distance = audible_distance as f32;
            if !sound::valid_sound_id(&sound_id)
                || !audible_distance.is_finite()
                || audible_distance <= 0.0
                || audible_distance > 10_000.0
                || text_for_player
                    .as_deref()
                    .is_some_and(|text| !valid_ui_text(text, 300))
            {
                hud.toast("Discarded invalid sound data from the actor engine");
                return;
            }
            // The engine rendered the player's percept (or None when the player
            // is out of range); Bevy never decides what is known.
            if let Some(text) = text_for_player {
                hud.toast(text);
            }
            let player_made_it = actor_id
                .as_ref()
                .is_some_and(|actor_id| actor_id.as_str() == PLAYER_ID);
            let player_heard = player_made_it
                || recipient_ids
                    .iter()
                    .any(|recipient| recipient.as_str() == PLAYER_ID);
            if player_heard {
                let position = model::vec3_from_sim(position_m);
                // These genuine world events drive the richer environmental
                // recordings, but remain outside `PlaySoundEffect`: that
                // message also drives NPC gaze reflexes, and routine market /
                // well machinery must not make every nearby body stare at it.
                let route = soundscape_route(&sound_id, position);
                if let Some(cue) = route.cue {
                    presentation.soundscape.write(cue);
                }
                if !route.replace_standard {
                    presentation.sound_effects.write(sound::PlaySoundEffect {
                        sound_id,
                        position,
                        audible_distance,
                    });
                }
            }
        }
        EngineMessage::WorldEvent {
            event_id: _,
            kind,
            actor_id,
            target_id,
            item_id,
            quantity,
            recipient_ids,
            text,
        } => {
            // Presentation feedback only. Offers and ownership still reconcile
            // exclusively from authoritative snapshots.
            let actor = model::actor_id_from_sim(&actor_id);
            let target = target_id.as_ref().map(model::actor_id_from_sim);
            let item = item_id.as_ref().map(model::item_id_from_sim);
            // An offer of the player's that ended with nothing changing hands
            // gets the notice slot and its reason, not the 4 s toast the next
            // event would overwrite. Everything else — including two other
            // people refusing each other — toasts exactly as it always did.
            if let Some((headline, reason)) = describe_offer_rejection(
                &kind,
                &actor,
                target.as_ref(),
                item.as_ref(),
                quantity,
                mirror,
            ) {
                hud.show_offer_outcome(&headline, &reason);
            } else if let Some(text) = describe_world_event(
                &kind,
                &actor,
                target.as_ref(),
                item.as_ref(),
                quantity,
                &recipient_ids
                    .iter()
                    .map(model::actor_id_from_sim)
                    .collect::<Vec<_>>(),
                text.as_deref(),
                &**mirror,
            ) {
                hud.toast(text);
            }
            // The hand-over choreography (npc_bodies M2): the same events, as
            // body language. `sale` never reaches the toast above
            // (`describe_world_event` is player-scoped and the silent market
            // is NPC-only); here it plays the vendor→buyer hand-over.
            // The Scold's summons peal, which until now existed only as a
            // drive-mode stand-in, gets its real trigger (`law_and_order.md`
            // M4a): an officer out of patience calls the accused to answer by
            // the next bell, and the Bellstand says so over the whole city.
            if kind == "summon" {
                presentation
                    .soundscape
                    .write(crate::soundscape::SoundscapeCue::CivicBell(
                        crate::soundscape::BellPattern::ScoldSummons,
                    ));
            }
            // Being taken in charge has a sound of its own (M4c): the keys the
            // gate and watch keepers carry. Hung on the person *taken*, not on
            // the officer whose belt they are on: `seize` is a four-metre verb,
            // so the two are at arm's reach and either would place the rattle
            // inside its own falloff — but the officer is the one a seizure
            // moves. She closes on foot in the verb path, and the drive
            // stand-in teleports her beside the target inside this very poll,
            // so at this instant hers is the one position neither channel here
            // has heard about yet. The target's, nobody has touched.
            // Both channels are read through the immutable deref: flagging
            // either here would claim a mover moved when only a message
            // arrived.
            if kind == "seize"
                && let Some(position) = live_position(
                    target.as_ref().unwrap_or(&actor),
                    &**mirror,
                    &**movement_inbox,
                )
            {
                presentation
                    .soundscape
                    .write(crate::soundscape::SoundscapeCue::CustodyKeys { position });
            }
            // …and being shut in has the other (M5c). The sim emits `commit`
            // only for the Stone House — a gate arch has no leaf — so this needs
            // no station test of its own, and the door is a fixed fitting of the
            // city rather than something to read off a person: everyone this
            // event names has just been *put* in the room. The escort's arrival
            // is what commits, and the drive stand-in sets keeper and prisoner
            // to the gaol point in the same poll, so every pose the host tracks
            // still has them out in the street they walked in from.
            if kind == "commit" {
                presentation
                    .soundscape
                    .write(crate::soundscape::SoundscapeCue::GaolDoor {
                        position: crate::soundscape::STONE_HOUSE_DOOR,
                    });
            }
            match (kind.as_str(), target, item) {
                ("accept_offered_item", Some(giver), Some(item)) => {
                    presentation.hands.write(hands::HandoverFeedback::Accepted {
                        giver,
                        recipient: actor,
                        item,
                    });
                }
                ("decline_offer", Some(giver), _) => {
                    presentation.hands.write(hands::HandoverFeedback::Declined {
                        decliner: actor,
                        giver,
                    });
                }
                ("sale", Some(buyer), Some(item)) => {
                    presentation
                        .hands
                        .write(hands::HandoverFeedback::StallSale {
                            vendor: actor,
                            buyer,
                            item,
                        });
                }
                // Custody's hand (`law_and_order.md` M4c). `grab`, `let_go` and
                // `release` are the officer's acts, so the actor is the holder;
                // a prisoner who tears free is the actor of their own escape.
                ("grab", Some(prisoner), _) => {
                    presentation.hands.write(hands::HandoverFeedback::TookHold {
                        holder: actor,
                        prisoner,
                    });
                }
                // A hand coming off an arm without the custody ending, which is
                // every clock-driven one: the dead-man timer, the station cap,
                // and arriving at the station. `release` is the verb and
                // `broke_free` the struggle — neither of them is what the sim
                // sends when an escort simply reaches the door, so without this
                // arm the officer's hand stayed drawn on the prisoner for the
                // rest of the run.
                ("let_go", _, _) => {
                    presentation
                        .hands
                        .write(hands::HandoverFeedback::HandOff { holder: actor });
                }
                ("release", Some(prisoner), _) => {
                    presentation
                        .hands
                        .write(hands::HandoverFeedback::HandsOff { prisoner });
                }
                ("broke_free", _, _) => {
                    presentation
                        .hands
                        .write(hands::HandoverFeedback::HandsOff { prisoner: actor });
                }
                _ => {}
            }
        }
        EngineMessage::LawStanding { notices, custody } => {
            // Purely a projection: the sim decides, and every host-side answer
            // (the tether, the reflex, the strain meter) goes back to it as a
            // command rather than being applied locally. This is the one arm
            // that writes the standing, so it is the one arm that may flag it —
            // `law_standing_hud` redraws the line on exactly that flag.
            custody::apply_law_standing(
                &mut **law,
                &notices,
                custody.map(|custody| custody::CustodyView {
                    holder_ids: custody
                        .holder_ids
                        .iter()
                        .map(model::actor_id_from_sim)
                        .collect(),
                    officer_id: custody.officer_id.as_ref().map(model::actor_id_from_sim),
                    officer_name: custody.officer_name,
                    station_name: custody.station_name,
                    anchor_m: model::vec3_from_sim(custody.anchor_m),
                    closing: custody.closing,
                    strain_seconds: custody.strain_seconds as f32,
                    held: custody.held,
                    committed: custody.committed,
                    fee_sparks: custody.fee_sparks,
                    release_office: custody.release_office,
                    booked_as: custody.booked_as,
                    held_on_a_finding: custody.held_on_a_finding,
                }),
            );
        }
        EngineMessage::ChalkStanding { pen, anchors } => {
            // Pure projection, like `LawStanding`: the hold this feeds sends a
            // command back rather than deciding anything locally. Assigned only
            // when it differs so the resource's change flag — which resets the
            // sign picker — means "what is within reach moved", not "a message
            // arrived".
            let next = crate::city::ChalkStanding {
                pen,
                anchors: anchors
                    .into_iter()
                    .map(|anchor| crate::city::ChalkableAnchor {
                        handle: anchor.handle,
                        label: anchor.label,
                        kinds: anchor.kinds,
                    })
                    .collect(),
            };
            if **chalk != next {
                **chalk = next;
            }
        }
        EngineMessage::Merels(view) => {
            merels.0 = Some(view);
        }
        EngineMessage::Journal { entries, standing } => {
            // Keep the wrapper intact until this arm: a Clock or Weather
            // message must never mark the player's receipts changed.
            let next = journal_ui::PlayerJournal {
                entries: entries
                    .into_iter()
                    .map(journal_ui::row_from_entry)
                    .collect(),
                standing,
            };
            if **journal != next {
                **journal = next;
            }
        }
        EngineMessage::Case {
            inquiries,
            examinations,
            orders,
            agreements,
            watch,
        } => {
            // Prose the sim has already resolved through the player, and
            // handles the host only ever hands back: there is nothing to check.
            if case.inquiries != inquiries
                || case.examinations != examinations
                || case.orders != orders
                || case.agreements != agreements
                || case.watch != watch
            {
                // The toast holds one line, so the last of them stands; the
                // overlay's notice line repeats it over whichever page is open.
                // What an order or an agreement did comes after the review
                // that gave the order.
                if case.synced {
                    let news = case_ui::notices(
                        &case.inquiries,
                        &inquiries,
                        &case.examinations,
                        &examinations,
                    )
                    .into_iter()
                    .chain(case_ui::watch_notice(case.watch.as_ref(), watch.as_ref()))
                    .chain(case_ui::order_notices(
                        &case.orders,
                        &orders,
                        &case.agreements,
                        &agreements,
                    ));
                    for notice in news {
                        hud.toast(notice);
                    }
                }
                case.inquiries = inquiries;
                case.examinations = examinations;
                case.orders = orders;
                case.agreements = agreements;
                case.watch = watch;
            }
            if !case.synced {
                case.synced = true;
            }
        }
        EngineMessage::WardHeat { wards } => {
            if ward_heat.wards != wards {
                ward_heat.wards = wards;
            }
        }
        EngineMessage::CityMap(view) => {
            if let Some(promise) = city_map.take(view, received_at_seconds) {
                hud.toast(promise);
            }
        }
        EngineMessage::PlayerLantern(view) => lantern.0 = view,
        EngineMessage::Things {
            papers,
            here,
            watch,
            door_leave,
        } => {
            // Assigned only when it differs, so the change flag means that
            // what the player reads, reaches or watches moved.
            let next = inventory_ui::PlayerThings {
                papers,
                here,
                watch: watch.as_ref().map(model::actor_id_from_sim),
                door_leave,
            };
            if **things != next {
                **things = next;
            }
        }
        // The drain has dealt with the first two, which put the whole world away, and with the
        // evening at the Ox.
        EngineMessage::Asleep(_) | EngineMessage::Woke { .. } | EngineMessage::Evening(_) => {}
        EngineMessage::Room(next) => keepsakes.take(*next),
        EngineMessage::Lodging(next) => {
            if let Some(news) = lodging.take(next) {
                hud.toast(news);
            }
        }
        EngineMessage::Gesture {
            event_id: _,
            actor_id,
            kind,
            target_id,
            recipient_ids: _,
        } => {
            // The deliberate body (npc_bodies M4): a transient trigger the pose
            // pipeline plays — and nothing else (no toast). The looping dance
            // also rides the snapshot, so a late-arriving player still sees it;
            // this fires the immediate one-shots and the dance's first frame.
            let actor_id = model::actor_id_from_sim(&actor_id);
            if mirror.actor(&actor_id).is_some() {
                presentation.gestures.write(body::PresentGesture {
                    actor_id,
                    kind,
                    target_id: target_id.as_ref().map(model::actor_id_from_sim),
                });
            }
        }
        EngineMessage::TranscriptionResult {
            request_id: _,
            text,
            error,
        } => {
            if let Some(text) = text.filter(|text| valid_ui_text(text, 500)) {
                // This is the earliest exact confirmation of what STT
                // understood. It has a dedicated bottom caption so later
                // status/world-event toasts cannot overwrite it.
                hud.show_player_transcript(&text);
            } else if let Some(error) = error {
                hud.toast(truncate_owned(error, 300));
            }
        }
        EngineMessage::CommandResult {
            request_id,
            success,
            error_code,
            message,
        } => {
            if runtime
                .tts_selection_pending
                .as_ref()
                .is_some_and(|(pending, _)| pending == &request_id)
            {
                let (_, requested) = runtime
                    .tts_selection_pending
                    .take()
                    .expect("pending selection was checked");
                if success {
                    runtime.tts_selected = requested;
                    runtime.tts_selection_dirty = true;
                    hud.set_npc_voice_backend(requested);
                    hud.toast(format!("NPC voices: {}", requested.name().to_uppercase()));
                } else {
                    // As with every other refusal: the reason is the toast,
                    // the engine's code is for the log.
                    info!(
                        "[smart actors] NPC voice selection {request_id} refused ({}): {message}",
                        error_code.as_deref().unwrap_or("error")
                    );
                    hud.toast(truncate_owned(message, 260));
                }
                return;
            }
            let leave = matches!(
                interaction.pending_kind(&request_id),
                Some(interaction::PendingKind::Leave | interaction::PendingKind::Lodging)
            );
            let known = interaction.resolve_command(&request_id, success, runtime.mirror_revision);
            if known && !success {
                // The player reads the city's reason in its own words; the
                // engine's code is for the log.
                info!(
                    "[smart actors] command {request_id} refused ({}): {message}",
                    error_code.as_deref().unwrap_or("error")
                );
                hud.toast(truncate_owned(message, 260));
            } else if leave {
                // Leave given changes nothing anybody can see, so the owner's
                // word is the toast, as what came of a dealing over a room is.
                hud.toast(message);
            } else if case.awaits(&request_id) {
                // An ask, a lodging, a telling or a comparison asked for from
                // the Case tab. A refusal is the city's own reason in its own
                // words, so it is shown as it came; what was granted shows on
                // the tab itself.
                if !success {
                    hud.toast(message.clone());
                }
                case.settle(&request_id, success, message);
            }
        }
        EngineMessage::Status(status) => apply_status(status, mirror, runtime, hud),
        EngineMessage::TtsReady {
            event_id,
            wav_bytes,
        } => {
            presentation.wav.write(speech::TtsClipReady {
                event_id: event_id.0,
                wav_bytes,
            });
        }
        EngineMessage::TtsChunk {
            event_id,
            chunk_seq,
            sample_rate,
            samples,
            backend,
        } => {
            presentation.pcm.write(speech::TtsPcmChunkReady {
                event_id: event_id.0,
                chunk_seq,
                sample_rate,
                samples,
                backend,
            });
        }
        EngineMessage::TtsStreamEnd {
            event_id,
            chunk_count,
            first_chunk_ms,
        } => {
            if chunk_count > 0 && first_chunk_ms <= 600_000 {
                presentation.stream_end.write(speech::TtsStreamFinished {
                    event_id: event_id.0,
                    chunk_count,
                    first_chunk_ms,
                });
            } else {
                hud.toast("Discarded invalid NPC stream completion data");
            }
        }
        EngineMessage::TtsFailed { event_id, reason } => {
            if valid_ui_text(&reason, 160) {
                presentation.failure.write(speech::TtsClipFailed {
                    event_id: event_id.0,
                    reason,
                });
            } else {
                hud.toast("Discarded invalid NPC voice failure data");
            }
        }
        // Both are the host's business and never reach the ECS: `local_engine`
        // writes the prompt archive and the session log itself.
        EngineMessage::PromptExchange { .. } | EngineMessage::Diagnostic(_) => {}
    }
}

fn tts_selection_is_usable(runtime: &SmartActorRuntime) -> bool {
    match runtime.tts_selected {
        bridge::TtsBackend::Cloud => runtime.tts_cloud_available,
        bridge::TtsBackend::Local => runtime.tts_local_available,
        bridge::TtsBackend::Off => false,
    }
}

fn connection_detail_for_capabilities(llm: bool, stt: bool, tts: bool) -> String {
    let mut unavailable = Vec::new();
    if !llm {
        unavailable.push("NPC cognition");
    }
    if !stt {
        unavailable.push("microphone transcription");
    }
    if !tts {
        unavailable.push("NPC voice audio");
    }
    if unavailable.is_empty() {
        "Local actor engine connected".into()
    } else {
        format!("Connected; unavailable: {}", unavailable.join(", "))
    }
}

/// The engine's capability set is consistent by construction
/// (`Capabilities::new` derives the `stt`/`tts` ORs from the four probes), so
/// there is nothing left to validate here — only to apply.
fn apply_ready_capabilities(
    runtime: &mut SmartActorRuntime,
    hud: &mut hud::SmartActorHudState,
    capabilities: Capabilities,
) {
    runtime.ready = true;
    runtime.connected = true;
    runtime.stt_available = capabilities.stt;
    runtime.stt_cloud_available = capabilities.stt_cloud;
    runtime.stt_local_available = capabilities.stt_local;
    runtime.tts_available = capabilities.tts;
    runtime.tts_cloud_available = capabilities.tts_cloud;
    runtime.tts_local_available = capabilities.tts_local;
    runtime.tts_selected = tts_backend_of(capabilities.tts_selected);
    runtime.tts_selection_pending = None;
    hud.connection = hud::ConnectionUiState::Online;
    if capabilities.stt {
        // Preserve an explicit pre-handshake MIC OFF choice; otherwise the
        // worker's Available event reveals the default-on state. A load does not
        // bring a microphone that was not there before it.
        hud.microphone_unavailable = !hud.microphone_problem.is_empty();
    } else {
        hud.microphone_available = false;
        hud.microphone_unavailable = true;
    }
    hud.listening = false;
    hud.set_transcription_capabilities(capabilities.stt_cloud, capabilities.stt_local);
    hud.set_npc_voice_backend(runtime.tts_selected);
    hud.connection_detail =
        connection_detail_for_capabilities(capabilities.llm, capabilities.stt, capabilities.tts);
}

fn tts_backend_of(kind: TtsBackendKind) -> bridge::TtsBackend {
    match kind {
        TtsBackendKind::Cloud => bridge::TtsBackend::Cloud,
        TtsBackendKind::Local => bridge::TtsBackend::Local,
        TtsBackendKind::Off => bridge::TtsBackend::Off,
    }
}

/// Project one authoritative snapshot. It is replaced whole or not at all; a
/// snapshot the projection rejects is a sim bug, and the next revision — the
/// engine publishes one per change — is the only recovery there is.
fn accept_snapshot(
    mirror: &mut model::WorldMirror,
    runtime: &mut SmartActorRuntime,
    hud: &mut hud::SmartActorHudState,
    movement_inbox: &mut model::MovementInbox,
    snapshot: &cathedral_sim::PublicSnapshot,
) -> bool {
    match mirror.replace_snapshot(snapshot.into()) {
        Ok(revision) => {
            runtime.mirror_revision = Some(revision);
            retire_superseded_movement(mirror, movement_inbox);
            true
        }
        Err(error) => {
            hud.toast(format!("malformed snapshot: {error}"));
            false
        }
    }
}

/// Drops the hot-channel samples the snapshot just accepted has overruled.
///
/// The two channels are allowed to disagree in exactly one direction: between
/// revisions the mirror's position for a walker is stale, and
/// `actors::drive_npc_bodies` winning over it is the whole point of the split.
/// But the sim also moves people by paths that emit no 20 Hz `Movement` tick at
/// all — a `commit` teleport into the Stone House, a road party re-entering at
/// its gate — and then the snapshot is the *newer* of the two. Nothing else ever
/// removes an entry here, so without this the sample from before the reposition
/// would drag the body back out into the street it was last walking down and
/// keep it there: reconcile only runs on a revision bump, and the interpolation
/// clamps at the pose it already reached.
///
/// The rule is that a walker's two channels agree exactly. A poll steps the
/// movers before it takes the snapshot, and both readings come from the same
/// `position_m()` through the same `as f32`, so anyone whose sample does *not*
/// match was put where they now stand by something other than a walk. Somebody
/// who has left the mirror altogether — a departed road party, whose actor view
/// reconcile has just despawned — has no authoritative position to agree with,
/// and goes too: that is what stops a stale pre-departure sample sliding them
/// off the gate they re-enter at.
fn retire_superseded_movement(
    mirror: &model::WorldMirror,
    movement_inbox: &mut model::MovementInbox,
) {
    movement_inbox.0.retain(|actor_id, sample| {
        mirror
            .actor(actor_id)
            .is_some_and(|actor| Vec3::from(actor.position_m) == sample.position)
    });
}

/// Where somebody stands *now*, for the message arms that have to put a real
/// sound in a real place.
///
/// `ActorSnapshot::position_m` alone will not do it. It is the cold channel:
/// `World::step_movement` writes a walker's position without ever calling
/// `touch_public_state`, so between revisions the mirror simply does not know
/// they have moved — and `Engine::flush` pushes a poll's world events *before*
/// the snapshot that poll owes, so an event arm reads a mirror that is a
/// revision behind the very thing it is reacting to. The hot channel is the
/// 20 Hz `Movement` tick, written a few arms above in this same drain, and
/// [`retire_superseded_movement`] means a sample that is still here is one the
/// last snapshot agreed with. So: the sample when there is one, the snapshot
/// otherwise, and `None` for somebody the projection has never heard of.
///
/// Neither channel can answer for a *teleport* — the sim moving someone by a
/// path that ships no tick, whose snapshot is still behind us in the queue. A
/// caller whose event implies one (`commit`) must not ask this question at all.
fn live_position(
    actor_id: &model::ActorId,
    mirror: &model::WorldMirror,
    movement_inbox: &model::MovementInbox,
) -> Option<Vec3> {
    movement_inbox
        .0
        .get(actor_id)
        .map(|sample| sample.position)
        .or_else(|| mirror.actor(actor_id).map(|actor| actor.position_m.into()))
}

fn next_tts_backend(runtime: &SmartActorRuntime) -> bridge::TtsBackend {
    use bridge::TtsBackend::{Cloud, Local, Off};
    let modes = [Cloud, Local, Off];
    let current = modes
        .iter()
        .position(|mode| *mode == runtime.tts_selected)
        .unwrap_or(2);
    for offset in 1..=modes.len() {
        let candidate = modes[(current + offset) % modes.len()];
        let available = match candidate {
            Cloud => runtime.tts_cloud_available,
            Local => runtime.tts_local_available,
            Off => true,
        };
        if available {
            return candidate;
        }
    }
    Off
}

fn update_tts_backend_toggle(
    keyboard: Res<ButtonInput<KeyCode>>,
    handle: Res<bridge::BridgeHandle>,
    mut runtime: ResMut<SmartActorRuntime>,
    mut hud: ResMut<hud::SmartActorHudState>,
) {
    if !keyboard.just_pressed(KeyCode::KeyX) {
        return;
    }
    let backend = next_tts_backend(&runtime);
    request_tts_backend(&mut runtime, &handle, &mut hud, backend);
}

/// Validated NPC-voice switch shared by the X key and the settings menu. The
/// selection only commits (and persists) once the engine confirms it.
fn request_tts_backend(
    runtime: &mut SmartActorRuntime,
    handle: &bridge::BridgeHandle,
    hud: &mut hud::SmartActorHudState,
    backend: bridge::TtsBackend,
) {
    if !runtime.interactions_enabled() {
        hud.toast("NPC voice selection is unavailable while actors are offline");
        return;
    }
    if runtime.tts_selection_pending.is_some() {
        hud.toast("NPC voice selection is still changing");
        return;
    }
    let available = match backend {
        bridge::TtsBackend::Cloud => runtime.tts_cloud_available,
        bridge::TtsBackend::Local => runtime.tts_local_available,
        bridge::TtsBackend::Off => true,
    };
    if !available {
        hud.toast(match backend {
            bridge::TtsBackend::Cloud => {
                "Cloud NPC voices need ELEVENLABS_API_KEY in .env".to_string()
            }
            _ => format!(
                "{} NPC voices are not available",
                backend.name().to_uppercase()
            ),
        });
        return;
    }
    if runtime.tts_selected == backend {
        return;
    }
    runtime.next_tts_request = runtime.next_tts_request.wrapping_add(1).max(1);
    let request_id = format!("tts-mode-{}", runtime.next_tts_request);
    match handle.try_send(bridge::BridgeCommand::SetTtsBackend {
        request_id: request_id.clone(),
        backend,
    }) {
        Ok(()) => {
            runtime.tts_selection_pending = Some((request_id, backend));
            hud.toast(format!(
                "Switching NPC voices to {}…",
                backend.name().to_uppercase()
            ));
        }
        Err(error) => hud.toast(error),
    }
}

/// The engine's status rows drive the connection line and the STT pills.
///
/// `state` stays a free-form string: the speech backends add rows of their own
/// (`synthesizing`, `loading`, `selected`, …) and the HUD matches on them.
fn apply_status(
    status: StatusEvent,
    mirror: &model::WorldMirror,
    runtime: &mut SmartActorRuntime,
    hud: &mut hud::SmartActorHudState,
) {
    let subsystem = status.subsystem.as_str();
    let state = truncate_owned(status.state, 64);
    let message = status.message.map(|message| truncate_owned(message, 300));
    let backend = status.backend.map(|backend| truncate_owned(backend, 16));
    let actor_id = status.actor_id.as_ref().map(model::actor_id_from_sim);
    if subsystem == "llm" {
        runtime.observe_llm_status(&state, actor_id.as_ref());
    }
    let actor = actor_id.as_ref().and_then(|id| mirror.actor(id));
    let actor_name = actor.map(|actor| actor.name_for_player.clone());
    let nearby_thinking_actor = actor
        .filter(|actor| actor_is_near_player(actor, mirror))
        .map(|actor| actor.name_for_player.clone());
    hud.connection_detail = match (subsystem, state.as_str(), actor_name.as_deref()) {
        ("llm", "thinking", _) => nearby_thinking_actor
            .map(|actor| format!("{actor} is thinking…"))
            .unwrap_or_else(|| "Background actors are thinking…".into()),
        ("stt", "transcribing", _) => "Transcribing your speech…".into(),
        ("tts", "synthesizing", Some(actor)) => format!("Preparing {actor}'s voice…"),
        (_, state, _) => message
            .clone()
            .unwrap_or_else(|| format!("{subsystem}: {state}")),
    };
    hud.connection_detail = truncate_owned(std::mem::take(&mut hud.connection_detail), 300);
    if subsystem == "stt"
        && let Some(backend) = backend.as_deref()
    {
        hud.apply_transcription_status(backend, &state, message.as_deref());
    }
    // A line keeps the voice it was queued with, so the kind the player has
    // just turned away from can still have something to say about itself. That
    // is no news of the kind they turned to.
    let about_the_voices = subsystem == "tts"
        && backend
            .as_deref()
            .is_none_or(|backend| backend == runtime.tts_selected.name());
    // Every line fails for the same reason while the credits are out. The panel
    // goes on saying so; the one toast is for news.
    let told = about_the_voices
        && message
            .as_deref()
            .is_some_and(|message| hud.tells_npc_voice_problem(message));
    if about_the_voices {
        hud.apply_npc_voice_status(&state, message.as_deref());
    }
    if matches!(state.as_str(), "degraded" | "unavailable")
        && !told
        && let Some(message) = message
    {
        hud.toast(truncate_owned(message, 300));
    }
}

fn actor_is_near_player(actor: &model::ActorSnapshot, mirror: &model::WorldMirror) -> bool {
    let Some(player) = mirror
        .player_id()
        .and_then(|player_id| mirror.actor(player_id))
    else {
        return false;
    };
    let actor_position: Vec3 = actor.position_m.into();
    let player_position: Vec3 = player.position_m.into();
    actor_position.distance_squared(player_position) <= HEARING_RADIUS_M * HEARING_RADIUS_M
}

/// An offer the player was part of that ended with nothing changing hands, as
/// a headline and the **reason** for it — the two ways it can happen read
/// identically in the world (the item simply stays put), so the reason is the
/// whole point of saying anything.
///
/// `None` for everything else, including a refusal between two other people:
/// that is news, not feedback, and the toast already carries it.
fn describe_offer_rejection(
    kind: &str,
    actor_id: &model::ActorId,
    target_id: Option<&model::ActorId>,
    item_id: Option<&model::ItemId>,
    quantity: u32,
    mirror: &model::WorldMirror,
) -> Option<(String, String)> {
    if !matches!(kind, "decline_offer" | "lapse_offer") {
        return None;
    }
    let player_id = mirror.player_id()?;
    let target_id = target_id?;
    // Both events pair (actor, target): a decline runs decliner → giver, a
    // lapse giver → the one it was held out to. So the other party is whichever
    // of the two the player is not, and if he is neither, this is not his.
    let player_acted = actor_id == player_id;
    let other_id = if player_acted {
        target_id
    } else if target_id == player_id {
        actor_id
    } else {
        return None;
    };
    let other = mirror.actor(other_id)?.name_for_player.clone();
    let snapshot = mirror.item(item_id?)?;
    let count = quantity.max(1);
    let item = if count > 1 {
        format!("{count} {}", snapshot.display_plural)
    } else {
        snapshot.name.clone()
    };
    let apart = cathedral_sim::OFFER_LAPSE_RADIUS_M;
    match kind {
        "decline_offer" if player_acted => Some((
            "OFFER DECLINED".into(),
            format!("You refused the {item} {other} held out"),
        )),
        "decline_offer" => Some((
            "OFFER DECLINED".into(),
            format!("{other} refused the {item} you held out"),
        )),
        // Nobody refused anything here, so both sides get the same cause and
        // differ only in where the item ended up.
        "lapse_offer" if player_acted => Some((
            "OFFER LAPSED".into(),
            format!("You and {other} drifted more than {apart:.0} m apart — you keep the {item}"),
        )),
        "lapse_offer" => Some((
            "OFFER LAPSED".into(),
            format!(
                "You and {other} drifted more than {apart:.0} m apart — the {item} stays with them"
            ),
        )),
        _ => None,
    }
}

/// The player-facing sentence one world event deserves, or `None` when it is
/// none of his business.
fn describe_world_event(
    kind: &str,
    actor_id: &model::ActorId,
    target_id: Option<&model::ActorId>,
    item_id: Option<&model::ItemId>,
    quantity: u32,
    recipient_ids: &[model::ActorId],
    text: Option<&str>,
    mirror: &model::WorldMirror,
) -> Option<String> {
    let player_id = mirror.player_id()?;
    if actor_id != player_id && !recipient_ids.contains(player_id) {
        return None;
    }
    let player_acted = actor_id == player_id;
    let actor = if player_acted {
        "You"
    } else {
        mirror.actor(actor_id)?.name_for_player.as_str()
    };
    // These kinds are answered before the item lookup, because their toast
    // names no item from the mirror: `expel` empties whatever is down there
    // and `digest` is the gut announcing itself (`features/extra_pockets.md`),
    // the key a keyholder turns in a locked door of the rooms layer (M5) is
    // theirs to know about, and a hand at furniture comes with its own words.
    match kind {
        // Only a walker passes a locked door this way, and the player never
        // walks a route.
        "unlock_door" => return Some(format!("{actor} unlocks a door and goes through")),
        "expel" => {
            return Some(if player_acted {
                "You relieve yourself".into()
            } else {
                format!("{actor} relieves themself")
            });
        }
        // Only ever your own gut's business — the sim sends it with no
        // recipients, so a bystander never reaches this function for it.
        "digest" if player_acted => {
            return Some("Something has made its way through you".into());
        }
        "digest" => return None,
        // A hand at a piece of furniture (M6). The sim's text names the thing
        // and the piece ("the deed from the chest"), and a thing lying in
        // furniture is in no hand the mirror shows.
        "take_thing" | "put_thing" => {
            let text = text?;
            let verb = kind.trim_end_matches("_thing");
            return Some(if player_acted {
                format!("You {verb} {text}")
            } else {
                format!("{actor} {verb}s {text}")
            });
        }
        _ => {}
    }
    let snapshot = item_id.and_then(|item_id| mirror.item(item_id))?;
    // Counted for a transient toast: "3 sparks", "3 loaves" — the plural is
    // catalog-derived host-side, so irregulars read correctly.
    let count = quantity.max(1);
    let item = if count > 1 {
        format!("{count} {}", snapshot.display_plural)
    } else {
        snapshot.name.clone()
    };
    let offer_verb = if player_acted { "offer" } else { "offers" };
    match kind {
        "offer_item" if target_id == Some(player_id) => {
            Some(format!("{actor} {offer_verb} you the {item}"))
        }
        "offer_item" if target_id.is_none() => {
            Some(format!("{actor} {offer_verb} the {item} openly"))
        }
        // A targeted offer between other actors is not feedback for the
        // player. In particular, do not let it overwrite the preceding
        // retract event when an offer is redirected away from the player.
        "offer_item" => None,
        "accept_offered_item" => Some(if player_acted {
            format!("You accept the {item}")
        } else {
            format!("{actor} accepts the {item}")
        }),
        "decline_offer" => Some(if player_acted {
            format!("You decline the {item}")
        } else {
            format!("{actor} declines the {item}")
        }),
        "retract_offer" => Some(if player_acted {
            format!("You withdraw the {item} offer")
        } else {
            format!("{actor} withdraws the {item} offer")
        }),
        "eat" => Some(if player_acted {
            format!("You eat the {item}")
        } else {
            format!("{actor} eats the {item}")
        }),
        // The body pockets (`features/extra_pockets.md`). Others see only the
        // transition, never the contents — "something", the same discretion the
        // sim's percepts keep.
        "pocket_item" => Some(if player_acted {
            format!("You tuck the {item} away")
        } else {
            format!("{actor} tucks something away")
        }),
        "retrieve_item" => Some(if player_acted {
            format!("You take the {item} back out")
        } else {
            format!("{actor} takes something out")
        }),
        "swallow" => Some(if player_acted {
            format!("You swallow the {item}")
        } else {
            format!("{actor} swallows the {item}")
        }),
        "spit" if target_id == Some(player_id) => Some(format!("{actor} spits the {item} at you!")),
        "spit" if player_acted => {
            let target = target_id
                .and_then(|target_id| mirror.actor(target_id))
                .map_or_else(
                    || "someone".to_string(),
                    |target| target.name_for_player.clone(),
                );
            Some(format!("You spit the {item} at {target}"))
        }
        "spit" => Some(format!("{actor} spits at someone")),
        "gargle" => Some(if player_acted {
            format!("You gargle the {item}")
        } else {
            format!("{actor} gargles")
        }),
        _ => None,
    }
}

/// LLM-authored text is the only untrusted input left. Bound it before it
/// reaches a UI node.
fn valid_ui_text(value: &str, max_chars: usize) -> bool {
    !value.is_empty()
        && value.chars().count() <= max_chars
        && value
            .chars()
            .all(|character| !character.is_control() || matches!(character, '\n' | '\t'))
}

fn truncate_owned(mut value: String, maximum_chars: usize) -> String {
    if let Some((byte, _)) = value.char_indices().nth(maximum_chars) {
        value.truncate(byte);
    }
    value
}

fn forward_player_intents(
    handle: Res<bridge::BridgeHandle>,
    microphone: Option<Res<microphone::MicrophoneService>>,
    runtime: Res<SmartActorRuntime>,
    mut intents: MessageReader<interaction::PlayerIntent>,
    mut interaction: ResMut<interaction::InteractionState>,
    mut spatial: ResMut<interaction::PlayerSpatialState>,
    mut hud: ResMut<hud::SmartActorHudState>,
    mut sleep: Option<ResMut<crate::sleep::Sleep>>,
) {
    for intent in intents.read() {
        let request_id = intent_request_id(intent).map(str::to_owned);
        let is_spatial = matches!(intent, interaction::PlayerIntent::SpatialUpdate { .. });
        let failed_recording = match intent {
            interaction::PlayerIntent::Recording { wav_basename, .. } => Some(wav_basename.clone()),
            _ => None,
        };
        // Whoever cannot be put to sleep opens their eyes again.
        let mut stay_awake = || {
            if let (interaction::PlayerIntent::Sleep { .. }, Some(sleep)) = (intent, &mut sleep) {
                sleep.refused();
            }
        };
        if !runtime.interactions_enabled() {
            stay_awake();
            if is_spatial {
                spatial.retry_latest_position();
            }
            if let Some(request_id) = request_id {
                interaction.resolve_command(&request_id, false, None);
            }
            if let (Some(wav_basename), Some(microphone)) = (failed_recording, &microphone) {
                // Best-effort: release any streamed copy the engine holds.
                let _ = handle.try_send(bridge::BridgeCommand::PlayerAudioAbort {
                    wav_basename: wav_basename.clone(),
                });
                if let Err(error) = microphone.discard_recording(wav_basename) {
                    hud.toast(error);
                }
            }
            continue;
        }
        let delivery = intent_to_command(intent).and_then(|command| handle.try_send(command));
        if let Err(error) = delivery {
            stay_awake();
            if is_spatial {
                spatial.retry_latest_position();
            }
            if let Some(request_id) = request_id {
                interaction.resolve_command(&request_id, false, None);
            }
            if let (Some(wav_basename), Some(microphone)) = (failed_recording, &microphone) {
                let _ = handle.try_send(bridge::BridgeCommand::PlayerAudioAbort {
                    wav_basename: wav_basename.clone(),
                });
                if let Err(cleanup_error) = microphone.discard_recording(wav_basename) {
                    hud.toast(cleanup_error);
                }
            }
            if !error.contains("spatial update coalesced") {
                hud.toast(error);
            }
        }
    }
}

fn intent_to_command(intent: &interaction::PlayerIntent) -> Result<bridge::BridgeCommand, String> {
    let position = |value| {
        model::Position::try_from(value).map_err(|_| "player position is invalid".to_string())
    };
    Ok(match intent {
        interaction::PlayerIntent::SpatialUpdate {
            spatial_seq,
            position: value,
            facing_yaw,
        } => bridge::BridgeCommand::SpatialUpdate {
            spatial_seq: *spatial_seq,
            position_m: position(*value)?,
            facing_yaw: if facing_yaw.is_finite() {
                *facing_yaw
            } else {
                return Err("player facing is invalid".into());
            },
        },
        interaction::PlayerIntent::Recording {
            request_id,
            wav_basename,
            stt_backend,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerRecording {
            request_id: request_id.clone(),
            wav_basename: wav_basename.clone(),
            stt_backend: *stt_backend,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Offer {
            request_id,
            target_id,
            item_id,
            quantity,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerOffer {
            request_id: request_id.clone(),
            target_id: target_id.clone(),
            item_id: item_id.clone(),
            quantity: *quantity,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Accept {
            request_id,
            item_id,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerAccept {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Decline {
            request_id,
            item_id,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerDecline {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Retract {
            request_id,
            item_id,
        } => bridge::BridgeCommand::PlayerRetract {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
        },
        interaction::PlayerIntent::Pocket {
            request_id,
            item_id,
            slot,
        } => bridge::BridgeCommand::PlayerPocket {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
            slot: *slot,
        },
        interaction::PlayerIntent::Retrieve {
            request_id,
            item_id,
        } => bridge::BridgeCommand::PlayerRetrieve {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
        },
        interaction::PlayerIntent::Swallow {
            request_id,
            item_id,
        } => bridge::BridgeCommand::PlayerSwallow {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
        },
        interaction::PlayerIntent::Spit {
            request_id,
            item_id,
            target_id,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerSpit {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
            target_id: target_id.clone(),
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Gargle {
            request_id,
            item_id,
        } => bridge::BridgeCommand::PlayerGargle {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
        },
        interaction::PlayerIntent::Expel { request_id } => bridge::BridgeCommand::PlayerExpel {
            request_id: request_id.clone(),
        },
        interaction::PlayerIntent::Eat {
            request_id,
            item_id,
        } => bridge::BridgeCommand::PlayerEat {
            request_id: request_id.clone(),
            item_id: item_id.clone(),
        },
        interaction::PlayerIntent::Sound { sound_id } => bridge::BridgeCommand::PlayerSound {
            sound_id: sound_id.clone(),
        },
        interaction::PlayerIntent::DebugSay {
            request_id,
            text,
            target_id,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::DebugPlayerSay {
            request_id: request_id.clone(),
            text: text.clone(),
            target_id: target_id.clone(),
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Say {
            request_id,
            text,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerSay {
            request_id: request_id.clone(),
            text: text.clone(),
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Door {
            request_id,
            door,
            op,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerDoor {
            request_id: request_id.clone(),
            door: door.clone(),
            op: *op,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Merels {
            request_id,
            hand,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerMerels {
            request_id: request_id.clone(),
            hand: *hand,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Furniture {
            request_id,
            furniture,
            op,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerFurniture {
            request_id: request_id.clone(),
            furniture: furniture.clone(),
            op: op.clone(),
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Sleep {
            request_id,
            until,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerSleep {
            request_id: request_id.clone(),
            until: *until,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Wake => bridge::BridgeCommand::PlayerWake,
        interaction::PlayerIntent::Evening {
            request_id,
            act,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerEvening {
            request_id: request_id.clone(),
            act: *act,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
        interaction::PlayerIntent::Lodging {
            request_id,
            act,
            spatial_seq,
            position: value,
        } => bridge::BridgeCommand::PlayerLodging {
            request_id: request_id.clone(),
            act: *act,
            position_m: position(*value)?,
            spatial_seq: *spatial_seq,
        },
    })
}

fn intent_request_id(intent: &interaction::PlayerIntent) -> Option<&str> {
    match intent {
        interaction::PlayerIntent::SpatialUpdate { .. }
        | interaction::PlayerIntent::Sound { .. }
        | interaction::PlayerIntent::Wake => None,
        interaction::PlayerIntent::Recording { request_id, .. }
        | interaction::PlayerIntent::Offer { request_id, .. }
        | interaction::PlayerIntent::Accept { request_id, .. }
        | interaction::PlayerIntent::Decline { request_id, .. }
        | interaction::PlayerIntent::Retract { request_id, .. }
        | interaction::PlayerIntent::Pocket { request_id, .. }
        | interaction::PlayerIntent::Retrieve { request_id, .. }
        | interaction::PlayerIntent::Swallow { request_id, .. }
        | interaction::PlayerIntent::Spit { request_id, .. }
        | interaction::PlayerIntent::Gargle { request_id, .. }
        | interaction::PlayerIntent::Expel { request_id }
        | interaction::PlayerIntent::Eat { request_id, .. }
        | interaction::PlayerIntent::DebugSay { request_id, .. }
        | interaction::PlayerIntent::Say { request_id, .. }
        | interaction::PlayerIntent::Door { request_id, .. }
        | interaction::PlayerIntent::Merels { request_id, .. }
        | interaction::PlayerIntent::Furniture { request_id, .. }
        | interaction::PlayerIntent::Lodging { request_id, .. }
        | interaction::PlayerIntent::Evening { request_id, .. }
        | interaction::PlayerIntent::Sleep { request_id, .. } => Some(request_id),
    }
}

fn collect_injected_transcripts(
    mut injected: MessageReader<InjectPlayerTranscript>,
    runtime: Res<SmartActorRuntime>,
    players: Query<&GlobalTransform, With<crate::controller::PlayerController>>,
    mut spatial: ResMut<interaction::PlayerSpatialState>,
    mut interaction: ResMut<interaction::InteractionState>,
    mut intents: MessageWriter<interaction::PlayerIntent>,
) {
    let Ok(player) = players.single() else { return };
    for injection in injected.read() {
        if let Some(intent) = interaction::inject_debug_say(
            injection.text.clone(),
            injection.target_id.clone(),
            player.translation(),
            &runtime,
            &mut spatial,
            &mut interaction,
        ) {
            intents.write(intent);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{thread, time::Duration};

    use bevy::{
        asset::{AssetApp, AssetPlugin},
        audio::AudioSource,
        input::mouse::AccumulatedMouseScroll,
        transform::TransformPlugin,
        window::{CursorGrabMode, CursorOptions, PrimaryWindow},
    };

    use super::*;

    /// The actual host systems order focus before local microphone capture and
    /// typed speech. This app has no renderer, window or microphone worker.
    #[test]
    fn conversation_attention_precedes_voice_capture_and_typed_speech() {
        use interaction::{
            InteractionState, MicrophoneInputState, PlayerIntent, PlayerSpatialState,
        };
        use microphone::MicrophoneEvent;
        let (sender, commands) = crossbeam_channel::bounded(32);
        let (microphone, events) = microphone::MicrophoneService::event_harness_for_tests();
        let mut app = App::new();
        let entity = app.world_mut().spawn_empty().id();
        let focus = targeting::ActorFocus {
            actor: Some(targeting::FocusedActor {
                actor_id: model::ActorId("sv3n1".into()),
                entity,
                ray_distance_m: 3.0,
                body_distance_m: 3.0,
            }),
            item: None,
        };
        app.insert_resource(bridge::BridgeHandle::new(sender, "/tmp".into()))
            .insert_resource(microphone)
            .insert_resource(focus)
            .insert_resource(SmartActorRuntime {
                connected: true,
                ready: true,
                mirror_revision: Some(1),
                ..SmartActorRuntime::starting(false)
            })
            .init_resource::<InteractionState>()
            .init_resource::<PlayerSpatialState>()
            .init_resource::<MicrophoneInputState>()
            .init_resource::<hud::SmartActorHudState>()
            .add_message::<PlayerIntent>()
            .add_message::<speech::StopNpcSpeech>()
            .add_systems(
                Update,
                (
                    targeting::forward_conversation_attention,
                    interaction::poll_microphone,
                    forward_player_intents,
                )
                    .chain(),
            );
        events
            .send(MicrophoneEvent::RecordingStarted {
                wav_basename: "onset.wav".into(),
            })
            .unwrap();
        app.update();
        assert!(
            matches!(commands.try_recv(), Ok(bridge::BridgeCommand::PlayerAttention { actor_id: Some(id) }) if id.0 == "sv3n1")
        );
        assert!(
            matches!(commands.try_recv(), Ok(bridge::BridgeCommand::PlayerUtteranceStarted { wav_basename }) if wav_basename == "onset.wav")
        );
        assert!(commands.try_recv().is_err());

        // A local cancellation has no streamed abort of its own; the host must
        // release the engine capture, or it would suppress ordinary turns.
        events
            .send(MicrophoneEvent::RecordingCancelled {
                wav_basename: "onset.wav".into(),
            })
            .unwrap();
        app.update();
        assert!(matches!(
            commands.try_recv(),
            Ok(bridge::BridgeCommand::PlayerAttention { .. })
        ));
        assert!(
            matches!(commands.try_recv(), Ok(bridge::BridgeCommand::PlayerAudioAbort { wav_basename }) if wav_basename == "onset.wav")
        );

        app.world_mut()
            .resource_mut::<targeting::ActorFocus>()
            .actor = None;
        app.world_mut().write_message(PlayerIntent::Say {
            request_id: "typed".into(),
            text: "How will you trade?".into(),
            spatial_seq: 1,
            position: Vec3::ZERO,
        });
        app.update();
        assert!(matches!(
            commands.try_recv(),
            Ok(bridge::BridgeCommand::PlayerAttention { actor_id: None })
        ));
        assert!(
            matches!(commands.try_recv(), Ok(bridge::BridgeCommand::PlayerSay { text, .. }) if text == "How will you trade?")
        );
    }

    /// The engine is so far behind that nothing more can be asked of it. The sleeper opens their eyes
    /// again, and does not lie in the dark for ever.
    #[test]
    fn whoever_cannot_be_put_to_sleep_opens_their_eyes() {
        use crate::sleep::Sleep;
        let (sender, commands) = crossbeam_channel::bounded(1);
        let mut app = App::new();
        app.insert_resource(bridge::BridgeHandle::new(sender, "/tmp".into()))
            .insert_resource(SmartActorRuntime::ready_for_tests())
            .insert_resource(Sleep::in_the_dark())
            .init_resource::<interaction::InteractionState>()
            .init_resource::<interaction::PlayerSpatialState>()
            .init_resource::<hud::SmartActorHudState>()
            .add_message::<interaction::PlayerIntent>()
            .add_systems(Update, forward_player_intents);
        let mut asks = |is_dark: bool| {
            app.world_mut()
                .write_message(interaction::PlayerIntent::Sleep {
                    request_id: "night".into(),
                    until: cathedral_sim::Office::Dayspring,
                    spatial_seq: 1,
                    position: Vec3::ZERO,
                });
            app.update();
            assert_eq!(app.world().resource::<Sleep>().is_dark(), is_dark);
        };
        asks(true);
        asks(false);
        assert_eq!(commands.len(), 1);
    }

    /// What is said in the dark, in the night or in a dream goes nowhere. The microphone is shut with
    /// the eyes, and open again in the morning.
    #[test]
    fn nobody_listens_to_a_sleeper() {
        use crate::{
            dream::{DreamPlugin, FallAsleep, is_on},
            sleep::Sleep,
        };
        use bevy::{
            core_pipeline::tonemapping::Tonemapping,
            ecs::system::RunSystemOnce,
            input::{ButtonState, InputPlugin, keyboard::Key, keyboard::KeyboardInput},
        };
        use microphone::MicrophoneCommand;
        let mut app = fake_plugin_app(test_saves_dir(), &[]);
        app.add_plugins((InputPlugin, DreamPlugin));
        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<crate::controller::PlayerCamera>>()
            .single(world)
            .unwrap();
        world.entity_mut(camera).insert((
            Projection::Perspective(default()),
            crate::art_style::ArtStyle::Limewash,
            Tonemapping::Reinhard,
        ));
        let mut app = ready(app);
        let (microphone, commands, _events) = microphone::MicrophoneService::harness_for_tests();
        app.insert_resource(microphone);
        app.world_mut()
            .resource_mut::<interaction::MicrophoneInputState>()
            .enabled = true;
        let mut is_open = false;
        let mut listens = |app: &mut App| {
            for _ in 0..4 {
                app.update();
                for command in commands.try_iter() {
                    match command {
                        MicrophoneCommand::Enable => is_open = true,
                        MicrophoneCommand::Disable => is_open = false,
                        _ => {}
                    }
                }
            }
            is_open
        };
        let dreams = |app: &mut App| app.world_mut().run_system_once(is_on).unwrap();
        let up = listens(&mut app);
        app.insert_resource(Sleep::in_the_dark());
        let in_the_dark = listens(&mut app);
        app.world_mut().resource_mut::<Sleep>().fell_asleep();
        let in_the_night = listens(&mut app);
        app.insert_resource(Sleep::in_bed());
        let on_the_pillow = listens(&mut app);

        // A script dreams without a bed, so that nothing but the dream shuts it.
        app.world_mut().write_message(FallAsleep);
        let in_the_dream = listens(&mut app);
        assert!(dreams(&mut app));
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        update_until(&mut app, "the morning", |app| !dreams(app));
        assert_eq!([up, on_the_pillow, listens(&mut app)], [true; 3]);
        assert_eq!([in_the_dark, in_the_night, in_the_dream], [false; 3]);
    }

    /// What is wrong with the microphone lay across whoever stands before the player when the
    /// game begins. The voice panel has it now, for as long as it is so. Whoever presses V to
    /// try again is answered in the middle too, where "Microphone on" stands.
    #[test]
    fn a_missing_microphone_is_told_in_the_voice_panel_and_to_whoever_asks_for_it() {
        use microphone::MicrophoneEvent;
        const NONE: &str = "no default microphone was found";
        let (sender, _commands) = crossbeam_channel::bounded(32);
        let (microphone, events) = microphone::MicrophoneService::event_harness_for_tests();
        let mut app = App::new();
        app.insert_resource(bridge::BridgeHandle::new(sender, "/tmp".into()))
            .insert_resource(microphone)
            .insert_resource(SmartActorRuntime::starting(false))
            .insert_resource(SmartActorsConfig::default())
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<interaction::InteractionState>()
            .init_resource::<interaction::PlayerSpatialState>()
            .init_resource::<interaction::MicrophoneInputState>()
            .init_resource::<hud::SmartActorHudState>()
            .add_message::<interaction::PlayerIntent>()
            .add_message::<speech::StopNpcSpeech>()
            .add_systems(
                Update,
                (
                    interaction::update_microphone_toggle,
                    interaction::poll_microphone,
                )
                    .chain(),
            );
        // Whether there is none, why, and what is said in the middle.
        let mut told = |event: MicrophoneEvent, press_v: bool| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            if press_v {
                keys.press(KeyCode::KeyV);
            }
            events.send(event).unwrap();
            app.update();
            let hud = app.world().resource::<hud::SmartActorHudState>();
            let problem = hud.microphone_problem.clone();
            (hud.microphone_unavailable, problem, hud.transient_text())
        };
        let missing = || MicrophoneEvent::Unavailable(NONE.into());
        assert_eq!(told(missing(), false), (true, NONE.into(), None));
        let answer = Some(NONE.into());
        assert_eq!(told(missing(), true), (true, NONE.into(), answer));
        let on = Some("Microphone on".into());
        let there = told(MicrophoneEvent::Available, true);
        assert_eq!(there, (false, String::new(), on));
    }

    /// The shipped case is on by default, in the Rust defaults and the
    /// committed reference copy alike, and a `config.ron` whose knowledge
    /// block names only `enabled` (the developer's own, written before case
    /// packs existed) opens with it too.
    #[test]
    fn a_fresh_world_opens_with_the_shipped_case() {
        use crate::config::{AppConfig, DEFAULT_CONFIG_PATH};

        let shipped = vec!["world/alibi_in_stone.json".to_string()];
        assert_eq!(KnowledgeSettings::default().case_packs, shipped);

        let defaults: AppConfig = ron::from_str(
            &std::fs::read_to_string(DEFAULT_CONFIG_PATH).expect("the defaults file is committed"),
        )
        .expect("default_config.ron parses");
        assert!(defaults.smart_actors.knowledge.enabled);
        assert_eq!(defaults.smart_actors.knowledge.case_packs, shipped);

        let enabled_only: AppConfig =
            ron::from_str("(smart_actors: (knowledge: (enabled: true)))")
                .expect("a knowledge block naming only enabled parses");
        assert_eq!(enabled_only.smart_actors.knowledge.case_packs, shipped);
    }

    /// A player-editable `config.ron` reaches the crowd generator directly, so
    /// a fat-fingered zero must be reported and cut rather than obeyed —
    /// 200,000 sheets is a loading screen that never ends.
    #[test]
    fn a_crowd_above_the_ceiling_is_reported_and_cut() {
        let with = |count: u32| SmartActorsConfig {
            extra_ambient_npcs: count,
            ..SmartActorsConfig::default()
        };
        assert_eq!(with(0).extra_ambient_npcs(), (0, None));
        assert_eq!(with(2_000).extra_ambient_npcs(), (2_000, None));
        // The ceiling itself is allowed through, silently.
        let ceiling = cathedral_sim::MAX_EXTRA_AMBIENT_NPCS;
        assert_eq!(with(ceiling).extra_ambient_npcs(), (ceiling, None));

        let (count, complaint) = with(200_000).extra_ambient_npcs();
        assert_eq!(count, ceiling);
        let complaint = complaint.expect("a cut crowd is worth a line");
        assert!(complaint.contains("200000"), "{complaint}");
        assert!(complaint.contains(&ceiling.to_string()), "{complaint}");
    }

    /// The projection's sanity ceilings are what a snapshot of a *full* crowd
    /// has to pass. They were sized for the authored cast, and a fixed 1,024
    /// rejected every snapshot at `extra_ambient_npcs: 2000` with "snapshot
    /// contains too many actors" — a city that rendered its buildings and none
    /// of its people. Tied to the sim's own ceiling here so they cannot drift
    /// apart again.
    #[test]
    fn the_projection_admits_a_full_crowd() {
        let crowd = cathedral_sim::MAX_EXTRA_AMBIENT_NPCS as usize;
        assert!(
            model::max_actors() > crowd,
            "a full crowd plus the authored cast must fit"
        );
        // One purse a head is seeded by the round, so the item ceiling has to
        // clear the crowd too, not merely the cast.
        assert!(model::max_items() > crowd);
    }

    #[test]
    fn audio_activity_tracks_live_voice_and_open_chat() {
        let mut app = App::new();
        app.init_resource::<AudioActivity>()
            .init_resource::<interaction::MicrophoneInputState>()
            .init_resource::<chat::ChatInputState>()
            .add_systems(Update, update_audio_activity);

        app.update();
        assert!(!app.world().resource::<AudioActivity>().busy);

        let voice = app.world_mut().spawn(speech::NpcVoice).id();
        app.update();
        assert!(app.world().resource::<AudioActivity>().busy);

        app.world_mut().despawn(voice);
        app.update();
        assert!(!app.world().resource::<AudioActivity>().busy);

        app.world_mut().resource_mut::<chat::ChatInputState>().open = true;
        app.update();
        assert!(app.world().resource::<AudioActivity>().busy);
    }

    #[test]
    fn routine_world_sounds_route_without_creating_npc_reflex_stimuli() {
        use crate::soundscape::{SoundscapeCue, SpecialWell};

        let market = Vec3::new(-14.9625, 0.91, 249.6375);
        assert_eq!(
            soundscape_route("market_cry", market),
            SoundscapeRoute {
                cue: Some(SoundscapeCue::MarketCry { position: market }),
                replace_standard: true,
            }
        );

        let ford = Vec3::new(89.375, 0.91, 36.125);
        assert_eq!(
            soundscape_route("draw_water", ford),
            SoundscapeRoute {
                cue: Some(SoundscapeCue::WellDraw {
                    source: SpecialWell::Ford,
                }),
                replace_standard: true,
            }
        );

        // The Tallage balance supplements the authoritative coin sound at its
        // exact authored beam; an ordinary market sale keeps coins alone.
        let tallage = soundscape_route("coin_clink", Vec3::new(-213.4125, 0.91, 63.0875));
        assert_eq!(
            tallage.cue,
            Some(SoundscapeCue::MarketMeasurement {
                position: Vec3::new(-214.2, 1.5, 45.5),
            })
        );
        assert!(!tallage.replace_standard);
        assert_eq!(soundscape_route("coin_clink", market).cue, None);

        assert_eq!(
            soundscape_route("fart", Vec3::ZERO),
            SoundscapeRoute {
                cue: None,
                replace_standard: false,
            }
        );
    }

    #[test]
    fn settled_spatial_constants_match_the_protocol_contract() {
        assert_eq!(HEARING_RADIUS_M, 20.0);
        assert_eq!(targeting::ACTOR_FOCUS_RADIUS_M, 20.0);
        assert_eq!(ITEM_INTERACTION_RADIUS_M, targeting::ITEM_FOCUS_RADIUS_M);
        assert_eq!(PLAYER_SPEECH_MAX_SECONDS, 15);
        assert_eq!(PLAYER_SPEECH_MAX_CHARS, 500);
        assert_eq!(POSITION_UPDATE_HZ, 10.0);
    }

    #[test]
    fn ready_hud_names_each_independently_missing_capability() {
        assert_eq!(
            connection_detail_for_capabilities(true, true, true),
            "Local actor engine connected"
        );
        assert_eq!(
            connection_detail_for_capabilities(true, false, false),
            "Connected; unavailable: microphone transcription, NPC voice audio"
        );
        assert!(connection_detail_for_capabilities(false, true, true).contains("NPC cognition"));
    }

    #[test]
    fn llm_status_tracks_the_actor_for_the_overhead_thinking_indicator() {
        let mirror = model::WorldMirror::default();
        let mut runtime = SmartActorRuntime::starting(false);
        let mut hud = hud::SmartActorHudState::default();
        let ilse = cathedral_sim::ActorId::from_raw("ilse");
        let sven = cathedral_sim::ActorId::from_raw("sven");

        apply_status(
            StatusEvent::llm("thinking", Some(ilse.clone()), None),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        assert_eq!(
            runtime.thinking_actor().map(|id| id.0.as_str()),
            Some("ilse")
        );

        // A late terminal row for a different actor cannot hide Ilse's newer
        // turn, but Ilse's own terminal row does.
        apply_status(
            StatusEvent::llm("idle", Some(sven), None),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        assert_eq!(
            runtime.thinking_actor().map(|id| id.0.as_str()),
            Some("ilse")
        );
        apply_status(
            StatusEvent::llm("idle", Some(ilse.clone()), None),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        assert!(runtime.thinking_actor().is_none());

        apply_status(
            StatusEvent::llm("thinking", Some(ilse), None),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        apply_status(
            StatusEvent::llm("unavailable", None, Some("offline".into())),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        assert!(runtime.thinking_actor().is_none());
    }

    #[test]
    fn thinking_hud_names_only_actors_within_conversation_range() {
        let mut mirror = model::WorldMirror::default();
        mirror
            .replace_snapshot(model::WorldSnapshot {
                world_revision: 1,
                player_id: model::ActorId("player".into()),
                actors: vec![
                    model::ActorSnapshot {
                        resident: None,
                        id: model::ActorId("player".into()),
                        name_for_player: "You".into(),
                        control: model::ActorControl::Player,
                        position_m: model::Position::new(0.0, 0.0, 0.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                    model::ActorSnapshot {
                        resident: None,
                        id: model::ActorId("near".into()),
                        name_for_player: "Near".into(),
                        control: model::ActorControl::Llm,
                        position_m: model::Position::new(HEARING_RADIUS_M, 0.0, 0.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                    model::ActorSnapshot {
                        resident: None,
                        id: model::ActorId("far".into()),
                        name_for_player: "Far".into(),
                        control: model::ActorControl::Llm,
                        position_m: model::Position::new(HEARING_RADIUS_M + 0.01, 0.0, 0.0)
                            .unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                ],
                items: vec![],
                offers: vec![],
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            })
            .unwrap();
        let mut runtime = SmartActorRuntime::starting(false);
        let mut hud = hud::SmartActorHudState::default();

        apply_status(
            StatusEvent::llm(
                "thinking",
                Some(cathedral_sim::ActorId::from_raw("far")),
                None,
            ),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        assert_eq!(hud.connection_detail, "Background actors are thinking…");

        apply_status(
            StatusEvent::llm(
                "thinking",
                Some(cathedral_sim::ActorId::from_raw("near")),
                None,
            ),
            &mirror,
            &mut runtime,
            &mut hud,
        );
        assert_eq!(hud.connection_detail, "Near is thinking…");
    }

    /// The cloud and local ears are independent: the streaming gate keys off
    /// the cloud flag alone, and the pill row off both.
    #[test]
    fn ready_capabilities_split_stt_availability_for_the_streaming_gate() {
        let mut runtime = SmartActorRuntime::starting(false);
        let mut hud = hud::SmartActorHudState::default();
        apply_ready_capabilities(
            &mut runtime,
            &mut hud,
            Capabilities::new(true, true, false, false, false, TtsBackendKind::Off),
        );

        assert!(runtime.ready && runtime.connected);
        assert!(runtime.stt_available && runtime.stt_cloud_available);
        assert!(!runtime.stt_local_available);
        assert!(!runtime.tts_available);
        assert_eq!(runtime.tts_selected, bridge::TtsBackend::Off);
        assert_eq!(hud.connection, hud::ConnectionUiState::Online);
        assert!(runtime.interactions_enabled());
        assert!(!hud.microphone_unavailable);

        // The engine of a loaded city says the same, and the machine has no more microphones.
        hud.microphone_unavailable = true;
        hud.microphone_problem = "no default microphone was found".into();
        apply_ready_capabilities(
            &mut runtime,
            &mut hud,
            Capabilities::new(true, true, false, false, false, TtsBackendKind::Off),
        );
        assert!(hud.microphone_unavailable);
    }

    /// A line on its way when the player presses X still fails in its own name.
    #[test]
    fn a_failing_voice_is_told_under_its_own_kind_alone_and_toasted_once() {
        let mirror = model::WorldMirror::default();
        let mut runtime = SmartActorRuntime::starting(false);
        let mut hud = hud::SmartActorHudState::default();
        let mut fails = |selected: bridge::TtsBackend, backend: Option<&str>| {
            runtime.tts_selected = selected;
            hud.clear_world_transients();
            let row = StatusEvent {
                subsystem: cathedral_sim::Subsystem::Tts,
                state: "degraded".into(),
                actor_id: None,
                message: Some("ElevenLabs is out of credits".into()),
                backend: backend.map(str::to_string),
            };
            apply_status(row, &mirror, &mut runtime, &mut hud);
            let toasted = hud.transient_text().is_some();
            (hud.npc_voice_problem().is_some(), toasted)
        };
        use bridge::TtsBackend::{Cloud, Local, Off};
        // (on the panel, in a toast)
        assert_eq!(fails(Local, Some("cloud")), (false, true));
        assert_eq!(fails(Off, Some("cloud")), (false, true));
        assert_eq!(fails(Cloud, Some("cloud")), (true, true));
        assert_eq!(fails(Cloud, Some("cloud")), (true, false), "it is known by now");
        // A row without a kind is about whatever is chosen.
        assert_eq!(fails(Cloud, None), (true, false));
    }

    #[test]
    fn npc_voice_cycle_skips_unavailable_backends_and_includes_off() {
        let mut runtime = SmartActorRuntime::starting(false);
        runtime.tts_selected = bridge::TtsBackend::Cloud;
        runtime.tts_cloud_available = true;
        runtime.tts_local_available = false;
        assert_eq!(next_tts_backend(&runtime), bridge::TtsBackend::Off);

        runtime.tts_selected = bridge::TtsBackend::Off;
        assert_eq!(next_tts_backend(&runtime), bridge::TtsBackend::Cloud);

        runtime.tts_local_available = true;
        runtime.tts_selected = bridge::TtsBackend::Cloud;
        assert_eq!(next_tts_backend(&runtime), bridge::TtsBackend::Local);
    }

    #[test]
    fn npc_speech_only_expects_audio_from_the_acknowledged_usable_mode() {
        let mut runtime = SmartActorRuntime::starting(false);
        runtime.tts_cloud_available = true;
        runtime.tts_local_available = false;
        runtime.tts_selected = bridge::TtsBackend::Off;
        assert!(!tts_selection_is_usable(&runtime));
        runtime.tts_selected = bridge::TtsBackend::Local;
        assert!(!tts_selection_is_usable(&runtime));
        runtime.tts_selected = bridge::TtsBackend::Cloud;
        assert!(tts_selection_is_usable(&runtime));
    }

    /// A refused voice selection toasts the engine's reason alone, as every
    /// other refusal does, and keeps the voice it had. The fake voices take
    /// every backend, so the engine's refusal that answers the pending
    /// selection's id is the one for an agreement nobody offered: the host
    /// knows the answer by its id alone.
    #[test]
    fn a_refused_voice_selection_toasts_only_the_reason() {
        let mut app = ready_fake_plugin_app();
        let before = app.world().resource::<SmartActorRuntime>().tts_selected;
        app.world_mut()
            .resource_mut::<SmartActorRuntime>()
            .tts_selection_pending = Some(("tts-mode-9".into(), bridge::TtsBackend::Cloud));
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::PlayerAgree {
                request_id: "tts-mode-9".into(),
                agreement: "no_such_agreement".into(),
            })
            .expect("the command queue has room");
        update_until(&mut app, "the refusal", |app| {
            app.world()
                .resource::<SmartActorRuntime>()
                .tts_selection_pending
                .is_none()
        });
        assert_eq!(toast(&app).as_deref(), Some("there is no such agreement"));
        assert_eq!(
            app.world().resource::<SmartActorRuntime>().tts_selected,
            before
        );
    }

    /// The player, Ilse (holding a copper coin) and Frans, close together.
    fn offer_feedback_mirror() -> (
        model::WorldMirror,
        model::ActorId,
        model::ActorId,
        model::ActorId,
        model::ItemId,
    ) {
        let player = model::ActorId("player".into());
        let giver = model::ActorId("giver".into());
        let other = model::ActorId("other".into());
        let coin = model::ItemId("coin".into());
        let mut mirror = model::WorldMirror::default();
        mirror
            .replace_snapshot(model::WorldSnapshot {
                world_revision: 1,
                player_id: player.clone(),
                actors: vec![
                    model::ActorSnapshot {
                        resident: None,
                        id: player.clone(),
                        name_for_player: "You".into(),
                        control: model::ActorControl::Player,
                        position_m: model::Position::new(0.0, 0.0, 0.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                    model::ActorSnapshot {
                        resident: None,
                        id: giver.clone(),
                        name_for_player: "Ilse".into(),
                        control: model::ActorControl::Llm,
                        position_m: model::Position::new(1.0, 0.0, 0.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![coin.clone()],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                    model::ActorSnapshot {
                        resident: None,
                        id: other.clone(),
                        name_for_player: "Frans".into(),
                        control: model::ActorControl::Llm,
                        position_m: model::Position::new(2.0, 0.0, 0.0).unwrap(),
                        facing_yaw: 0.0,
                        appearance: Default::default(),
                        holds: vec![],
                        active_gesture: None,
                        statuses: Vec::new(),
                        pockets: Vec::new(),
                    },
                ],
                items: vec![model::ItemSnapshot {
                    id: coin.clone(),
                    kind: "spark".into(),
                    name: "copper coin".into(),
                    display_plural: "copper coins".into(),
                    visual_key: "coin".into(),
                    quantity: 1,
                    metadata: Default::default(),
                }],
                offers: vec![],
                road_carts: vec![],
                marks: Vec::new(),
                doors: Vec::new(),
            })
            .unwrap();
        (mirror, player, giver, other, coin)
    }

    #[test]
    fn redirected_offer_keeps_player_withdrawal_feedback_visible() {
        let (mirror, player, giver, other, coin) = offer_feedback_mirror();

        assert_eq!(
            describe_world_event(
                "retract_offer",
                &giver,
                Some(&player),
                Some(&coin),
                1,
                std::slice::from_ref(&player),
                None,
                &mirror,
            )
            .as_deref(),
            Some("Ilse withdraws the copper coin offer")
        );

        // The engine broadcasts observational world events to nearby actors,
        // including the player, even when the offer targets someone else — and
        // that must not overwrite the withdrawal toast above.
        assert_eq!(
            describe_world_event(
                "offer_item",
                &giver,
                Some(&other),
                Some(&coin),
                1,
                &[player, other.clone()],
                None,
                &mirror,
            ),
            None
        );
    }

    #[test]
    fn a_refused_offer_names_who_refused_and_which_way_it_went() {
        let (mirror, player, giver, other, coin) = offer_feedback_mirror();

        let refusal = |actor, target, quantity| {
            describe_offer_rejection(
                "decline_offer",
                actor,
                Some(target),
                Some(&coin),
                quantity,
                &mirror,
            )
        };

        // Ilse turning down what the player held out…
        assert_eq!(
            refusal(&giver, &player, 1),
            Some((
                "OFFER DECLINED".into(),
                "Ilse refused the copper coin you held out".into()
            ))
        );
        // …and the player turning down hers. Quantities are counted like the
        // toast's, so a partial purse reads honestly.
        assert_eq!(
            refusal(&player, &giver, 3),
            Some((
                "OFFER DECLINED".into(),
                "You refused the 3 copper coins Ilse held out".into()
            ))
        );

        // Two other people refusing each other is news, not feedback: it stays
        // the plain toast it has always been.
        assert_eq!(refusal(&giver, &other, 1), None);
        assert_eq!(
            describe_world_event(
                "decline_offer",
                &giver,
                Some(&other),
                Some(&coin),
                1,
                std::slice::from_ref(&player),
                None,
                &mirror,
            )
            .as_deref(),
            Some("Ilse declines the copper coin")
        );
    }

    #[test]
    fn a_lapsed_offer_blames_the_distance_and_says_where_the_item_went() {
        let (mirror, player, giver, _, coin) = offer_feedback_mirror();

        let lapse = |giver, target| {
            describe_offer_rejection("lapse_offer", giver, Some(target), Some(&coin), 1, &mirror)
        };

        // The player walked away from his own offer: he keeps the coin.
        assert_eq!(
            lapse(&player, &giver),
            Some((
                "OFFER LAPSED".into(),
                "You and Ilse drifted more than 20 m apart — you keep the copper coin".into()
            ))
        );
        // The same drift seen from the other end of it.
        assert_eq!(
            lapse(&giver, &player),
            Some((
                "OFFER LAPSED".into(),
                "You and Ilse drifted more than 20 m apart — the copper coin stays with them"
                    .into()
            ))
        );
        // A lapse is nobody's action, so it must never read as a refusal.
        assert_eq!(
            describe_world_event(
                "lapse_offer",
                &giver,
                Some(&player),
                Some(&coin),
                1,
                std::slice::from_ref(&player),
                None,
                &mirror,
            ),
            None
        );
    }

    /// A save directory of the test's own, so no test ever writes or reads the
    /// developer's `saves/`.
    fn test_saves_dir() -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "cathedral-test-saves-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ))
    }

    /// The whole plugin on the in-process engine and the fake backends — no
    /// subprocess, no network, no `uv` — pumped until the cast is online.
    fn ready_fake_plugin_app() -> App {
        ready_fake_plugin_app_saving_to(test_saves_dir())
    }

    fn ready_fake_plugin_app_saving_to(saves: std::path::PathBuf) -> App {
        ready(fake_plugin_app(saves, &[]))
    }

    /// The same city with case packs laid over it, not yet pumped: a pack the
    /// loader refuses never comes online.
    fn fake_plugin_app(saves: std::path::PathBuf, case_packs: &[&str]) -> App {
        fake_plugin_app_at("dayspring", saves, case_packs)
    }

    fn fake_plugin_app_at(
        office: &str,
        saves: std::path::PathBuf,
        case_packs: &[&str],
    ) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .init_asset::<AudioSource>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<crate::controller::CollisionWorld>();
        app.world_mut().spawn((
            crate::controller::PlayerController::default(),
            Transform::from_xyz(0.0, 0.91, 111.0),
            GlobalTransform::from_translation(Vec3::new(0.0, 0.91, 111.0)),
        ));
        let camera_transform = Transform::from_xyz(0.0, 1.56, 111.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI));
        app.world_mut().spawn((
            crate::controller::PlayerCamera,
            camera_transform,
            GlobalTransform::from(camera_transform),
        ));
        app.world_mut().spawn((
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Locked,
                ..default()
            },
        ));
        app.add_plugins(
            SmartActorsPlugin::new(SmartActorsConfig {
                enabled: true,
                fake_backend: true,
                uv_binary: "uv".into(),
                tts_backend: "local".into(),
                pause_microphone_during_npc_voice: true,
                knowledge: KnowledgeSettings {
                    case_packs: case_packs.iter().map(|path| path.to_string()).collect(),
                    ..default()
                },
                clock: ClockSettings {
                    start_office: office.into(),
                    ..default()
                },
                ..SmartActorsConfig::default()
            })
            .with_saves_dir(saves),
        );
        // Fake mode reports transcription available, so the plugin spawns the
        // capture worker — but a test may not open the developer's microphone
        // and put the room's noise into the scripted conversation. The worker
        // probes no device until it is enabled, so an explicit OFF (the V state)
        // keeps it inert while everything downstream of it stays wired.
        app.world_mut()
            .resource_mut::<interaction::MicrophoneInputState>()
            .enabled = false;
        app
    }

    fn ready(mut app: App) -> App {
        let deadline = std::time::Instant::now() + Duration::from_secs(8);
        while std::time::Instant::now() < deadline
            && !app.world().resource::<SmartActorRuntime>().ready
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert!(app.world().resource::<SmartActorRuntime>().ready);
        app.update();
        app
    }

    /// Run frames until `done`, or fail naming `what`.
    fn update_until(app: &mut App, what: &str, mut done: impl FnMut(&mut App) -> bool) {
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        while std::time::Instant::now() < deadline {
            app.update();
            if done(app) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("timed out waiting for {what}");
    }

    fn toast(app: &App) -> Option<String> {
        app.world()
            .resource::<hud::SmartActorHudState>()
            .transient_text()
    }

    fn sim_player(app: &App) -> cathedral_sim::Vec3 {
        app.world()
            .non_send::<local_engine::LocalEngine>()
            .world()
            .expect("the engine is running")
            .characters[&cathedral_sim::ActorId::from_raw(PLAYER_ID)]
            .position_m()
    }

    fn bubbles(app: &mut App) -> usize {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<speech::SpeechBubble>>()
            .iter(world)
            .count()
    }

    fn has_puppet(app: &mut App, id: &str) -> bool {
        let world = app.world_mut();
        world
            .query_filtered::<&model::ActorId, With<actors::ActorView>>()
            .iter(world)
            .any(|actor| actor.0 == id)
    }

    /// Neither the clock nor a word to the player passes behind the opening picture.
    #[test]
    fn nothing_begins_behind_the_opening_picture() {
        let mut app = ready_fake_plugin_app();
        let clock = |app: &App| {
            let clock = app.world().resource::<clock::WorldClockState>();
            (clock.day, clock.fraction)
        };
        app.insert_resource(opening::Opening::default());
        app.update();
        app.world_mut()
            .resource_mut::<hud::SmartActorHudState>()
            .notice("read me", 1);
        let before = clock(&app);
        for _ in 0..30 {
            thread::sleep(Duration::from_millis(50));
            app.update();
        }
        assert_eq!(clock(&app), before);
        assert_eq!(toast(&app).as_deref(), Some("read me"));
        for _ in 0..bridge::COMMAND_QUEUE_CAPACITY {
            app.update();
        }
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::PlayerAttention { actor_id: None })
            .expect("the bridge has room for what happens next");

        app.insert_resource(opening::Opening::Gone);
        update_until(&mut app, "the clock", |app| clock(app) > before);
        update_until(&mut app, "the word to go", |app| {
            toast(app).as_deref() != Some("read me")
        });
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
    }
    fn stand(app: &mut App, at: cathedral_sim::Vec3) {
        let at = at.as_vec3().with_y(at.y as f32);
        let world = app.world_mut();
        let mut players = world.query_filtered::<(&mut Transform, &mut GlobalTransform), With<
            crate::controller::PlayerController,
        >>();
        let (mut local, mut global) = players.single_mut(world).expect("one player");
        local.translation = at;
        *global = GlobalTransform::from_translation(at);
    }

    /// "Have you a room?" and "I take it, on the slate", to the keeper of the Ox himself.
    fn rent_the_room(app: &mut App) {
        let lodging = |app: &App| app.world().resource::<lodging::PlayerLodging>().clone();
        let host = cathedral_sim::ActorId::from_raw(cathedral_sim::tenancy::HOST);
        let of_the_host = |app: &App| {
            let engine = app.world().non_send::<local_engine::LocalEngine>();
            engine.world().expect("a city").characters[&host].position_m()
        };
        for act in [
            cathedral_sim::tenancy::LodgingAct::Ask,
            cathedral_sim::tenancy::LodgingAct::TakeOnSlate,
        ] {
            update_until(app, "the host", |app| {
                let host = of_the_host(app);
                stand(app, host + cathedral_sim::Vec3::new(0.9, 0.0, 0.0));
                let chance = lodging(app).chance;
                chance.is_some_and(|chance| chance.act == Some(act))
            });
            press(app, KeyCode::KeyP);
        }
        update_until(app, "the key", |app| lodging(app).is_let);
    }

    /// In the evening E sits the player down in the taproom of the Ox and the eyes come down to the
    /// seat. The keys that one walks with get up again.
    #[test]
    fn the_keys_seat_the_player_at_the_ox() {
        use crate::{controller, evening::PlayerEvening};
        use cathedral_sim::evening::seats;
        fn be_moved(
            mut moves: MessageReader<controller::TeleportPlayer>,
            mut body: Single<&mut Transform, With<controller::PlayerController>>,
        ) {
            for to in moves.read() {
                body.translation = to.position;
            }
        }
        let mut app = fake_plugin_app_at("lamplight", test_saves_dir(), &[]);
        app.add_message::<controller::TeleportPlayer>()
            .add_plugins(crate::evening::EveningPlugin)
            .add_systems(First, be_moved);
        let mut app = ready(app);
        let evening = |app: &App| app.world().resource::<PlayerEvening>().clone();
        let eyes = |app: &mut App| {
            let world = app.world_mut();
            let mut body = world.query_filtered::<&Transform, With<controller::PlayerController>>();
            let body = *body.single(world).unwrap();
            let mut camera = world.query_filtered::<&Transform, With<controller::PlayerCamera>>();
            body.transform_point(camera.single(world).unwrap().translation)
        };
        // Whoever is in the house of an evening has some of the seats.
        let free = |app: &App| {
            let engine = app.world().non_send::<local_engine::LocalEngine>();
            let world = engine.world().expect("a city");
            (0..9).find(|&k| seats::taken_by(world, k).is_none())
        };
        let number = free(&app).expect("a free seat at the long table");
        let spot = seats::seat(number);
        update_until(&mut app, "the key", |app| {
            stand(app, spot.at);
            let hud = app.world().resource::<hud::SmartActorHudState>();
            hud.focus_hint.contains("E: sit down at the long table")
        });
        press(&mut app, KeyCode::KeyE);
        update_until(&mut app, "the seat", |app| evening(app).is_down());
        let (taken, at) = evening(&app).view.seats.player.unwrap();
        assert_eq!(at, seats::seat(taken));
        let seat = at.seat.unwrap();
        let down = eyes(&mut app);
        assert!((down.y - seat.high as f32 - 0.74).abs() < 0.05, "{down}");
        assert!(sim_player(&app).distance(at.at) < 0.1);
        let hint = app.world().resource::<hud::SmartActorHudState>().focus_hint.clone();
        assert!(hint.contains("P: get up"), "{hint}");

        press(&mut app, KeyCode::KeyW);
        update_until(&mut app, "the feet", |app| !evening(app).sits());
        assert!(eyes(&mut app).y > down.y + 0.2);
    }

    /// A place in the house of the Ox, as `rooms.json` counts.
    fn in_the_ox(u: f64, y: f64, v: f64) -> cathedral_sim::Vec3 {
        let bed = ROOMS.surface("ox_bed").expect("a bed");
        let own = cathedral_sim::Vec3::new(u, y, v);
        bed.frame.expect("askew").place(own)
    }

    /// A loaf goes on the table with the right mouse button, is turned with the wheel and taken up
    /// again with U. A candle that is set down burns when P is pressed, and the room has its light.
    #[test]
    fn the_lodger_sets_their_things_down_and_lights_a_candle() {
        use crate::city::hungry_ox::loft::{Candles, chamber::Chamber};
        let mut app = ready_fake_plugin_app();
        app.init_resource::<Candles>()
            .insert_resource(Chamber::new(0.0));
        rent_the_room(&mut app);
        let [loaf, candle] = ["l0afx", "cand1"].map(|id| model::ItemId(id.into()));
        {
            let mut engine = app
                .world_mut()
                .non_send_mut::<local_engine::LocalEngine>();
            let world = engine.world_mut().expect("the engine is running");
            for (id, kind) in [(&loaf, "loaf"), (&candle, "candle")] {
                let id = cathedral_sim::ItemId::from_raw(id.0.clone());
                world.add_item(cathedral_sim::item::Item::new(id.clone(), kind));
                let you = cathedral_sim::ActorId::from_raw(PLAYER_ID);
                let you = world.characters.get_mut(&you).unwrap();
                you.state.holds.push(id);
            }
            world.touch_public_state();
        }
        // Before the table, with the eyes on a place on it.
        let look = |app: &mut App, to: cathedral_sim::Vec3| {
            stand(app, in_the_ox(17.9, 4.81, 24.2));
            let eye = in_the_ox(17.9, 5.46, 24.2).as_vec3();
            let eye = Transform::from_translation(eye).looking_at(to.as_vec3(), Vec3::Y);
            let world = app.world_mut();
            let mut cameras = world.query_filtered::<(&mut Transform, &mut GlobalTransform), With<
                crate::controller::PlayerCamera,
            >>();
            let (mut local, mut global) = cameras.single_mut(world).expect("one camera");
            (*local, *global) = (eye, eye.into());
        };
        let holds = |app: &App, item: &model::ItemId| {
            let mirror = app.world().resource::<model::WorldMirror>();
            let you = mirror.actor(&model::ActorId(PLAYER_ID.into()));
            you.expect("the player").holds.contains(item)
        };
        let laid = |app: &mut App| {
            let world = app.world_mut();
            let mut laid = world.query_filtered::<&Transform, With<keepsakes::Keepsake>>();
            laid.iter(world).copied().collect::<Vec<_>>()
        };
        let set_down = |app: &mut App, item: &model::ItemId, to: cathedral_sim::Vec3| {
            look(app, to);
            update_until(app, "the thing in the hand", |app| holds(app, item));
            app.world_mut()
                .resource_mut::<interaction::InteractionState>()
                .selected_item = Some(item.clone());
            app.update();
            let hint = app
                .world()
                .resource::<hud::SmartActorHudState>()
                .focus_hint
                .clone();
            // Over another thing it is that one's line.
            let may = hint.contains("Right click: set down");
            assert!(may || hint.contains("U: take it up"), "{hint}");
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(MouseButton::Right);
            app.update();
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.clear();
            let ghosts = app
                .world_mut()
                .query::<&keepsakes::Ghost>()
                .iter(app.world())
                .count();
            assert_eq!(ghosts, 1, "one sees where it goes");
        };
        let let_go = |app: &mut App| {
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.release(MouseButton::Right);
            app.update();
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.reset_all();
        };

        let place = in_the_ox(19.1, 4.64, 23.85);
        // With the map in both hands nobody sets a thing down.
        let map = |open| crate::map::MapState { open, ..default() };
        app.insert_resource(map(true));
        look(&mut app, place);
        app.world_mut()
            .resource_mut::<interaction::InteractionState>()
            .selected_item = Some(loaf.clone());
        app.update();
        app.update();
        let hint = &app.world().resource::<hud::SmartActorHudState>().focus_hint;
        assert!(!hint.contains("Right click"), "{hint}");
        app.insert_resource(map(false));
        // Nan's linen comes and goes with what the engine says of it. Here it says nothing of it, so
        // the word is given again in every frame, for any other news of the room takes it back.
        for is_washed in [true, false] {
            update_until(&mut app, "the linen", |app| {
                let mut linen = app.world_mut().query::<(&keepsakes::Linen, &Transform)>();
                let linen: Vec<_> = linen.iter(app.world()).map(|(_, at)| *at).collect();
                if let [at] = linen[..] {
                    let stool = in_the_ox(18.42, 4.36, 24.15).as_vec3();
                    assert!(at.translation.distance(stool) < 0.05, "{at:?}");
                }
                app.world_mut()
                    .resource_mut::<lodging::PlayerLodging>()
                    .is_washed = is_washed;
                linen.len() == usize::from(is_washed)
            });
        }
        set_down(&mut app, &loaf, place);
        let selected = app
            .world()
            .resource::<interaction::InteractionState>()
            .selected_item
            .clone();
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = 1.0;
        app.update();
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = 0.0;
        let still = app.world().resource::<interaction::InteractionState>();
        assert_eq!(still.selected_item, selected, "the wheel turns the loaf");
        let_go(&mut app);
        update_until(&mut app, "the loaf on the table", |app| {
            laid(app).len() == 1 && !holds(app, &loaf)
        });
        let at = laid(&mut app)[0];
        assert!(at.translation.distance(place.as_vec3()) < 0.05, "{at:?}");

        // The candle goes beside it, and not where it lies.
        set_down(&mut app, &candle, place);
        let_go(&mut app);
        assert_eq!(toast(&app).as_deref(), Some("the loaf is in the way"));
        let beside = in_the_ox(19.1, 4.64, 24.5);
        set_down(&mut app, &candle, beside);
        let_go(&mut app);
        update_until(&mut app, "two things", |app| laid(app).len() == 2);
        look(&mut app, beside + cathedral_sim::Vec3::Y * 0.08);
        app.update();
        press(&mut app, KeyCode::KeyP);
        update_until(&mut app, "the light", |app| {
            !app.world().resource::<Candles>().set_down.is_empty()
        });
        let (flame, strong) = app.world().resource::<Candles>().set_down[0];
        assert!(flame.distance(beside.as_vec3() + Vec3::Y * 0.2) < 0.08);
        assert!(strong > 0.5);
        assert_eq!(laid(&mut app).len(), 2);

        // U takes the loaf up again, and the candle goes on burning.
        look(&mut app, place + cathedral_sim::Vec3::Y * 0.05);
        app.update();
        press(&mut app, KeyCode::KeyU);
        update_until(&mut app, "the loaf in the hand", |app| {
            laid(app).len() == 1 && holds(app, &loaf)
        });
        assert_eq!(app.world().resource::<Candles>().set_down.len(), 1);
    }

    /// The player rents the room above the Ox, sleeps in it till noon and then wakes at a key
    /// (`features/implemented/eget_rum.md`, R3), with nothing but the keys of the game.
    #[test]
    fn a_sleep_goes_by_behind_the_lids_and_the_city_is_another_hours() {
        let saves = test_saves_dir();
        let mut app = fake_plugin_app(saves.clone(), &[]);
        app.init_asset::<Font>().add_plugins((
            crate::fonts::CathedralFontsPlugin,
            crate::sleep::SleepPlugin,
        ));
        let mut app = ready(app);
        let asleep = |app: &App| app.world().resource::<crate::sleep::Sleep>().clone();
        let adrift = |app: &App| app.world().resource::<music::NowPlaying>().adrift;
        let clock = |app: &App| {
            let clock = app.world().resource::<clock::WorldClockState>();
            (clock.present, clock.day, clock.office, clock.fraction)
        };
        let lodging = |app: &App| app.world().resource::<lodging::PlayerLodging>().clone();
        rent_the_room(&mut app);
        let bed = {
            let engine = app.world().non_send::<local_engine::LocalEngine>();
            let nav = engine.world().unwrap().nav.clone().expect("streets");
            let bed = nav.rooms().surface("ox_bed").expect("a bed");
            let own = cathedral_sim::Vec3::new(bed.max.x + 0.35, 4.81, 25.7);
            bed.frame.expect("askew").place(own)
        };
        stand(&mut app, bed);
        update_until(&mut app, "the bed", |app| {
            let lodging = lodging(app);
            lodging.bed && lodging.chance.is_none()
        });

        let evening = clock(&app);
        press(&mut app, KeyCode::KeyP);
        assert!(!asleep(&app).is_up());
        // It is for the second press when the head is on the pillow.
        let mut seen = Vec::new();
        let fall_asleep = |app: &mut App| {
            update_until(app, "the pillow", |app| asleep(app).may_shut());
            press(app, KeyCode::KeyP);
        };
        fall_asleep(&mut app);
        update_until(&mut app, "the night", |app| asleep(app).is_night());
        let before = clock(&app);
        assert!(before.3 - evening.3 < 0.02);
        update_until(&mut app, "the bell", |app| {
            let sleep = asleep(app);
            if sleep.is_night() {
                // Only the sleeper's own clock goes, and no sound keeps step with the city.
                assert_eq!(clock(app), before);
                assert!(adrift(app));
                seen.extend(sleep.hour());
            }
            !sleep.is_night()
        });
        println!("SLEEP: {} frames of the night", seen.len());
        assert!(seen.len() > 4);
        assert!(seen.is_sorted_by(|a, b| a.fraction <= b.fraction));
        // In the frame that wakes the player the whole city is told, and at noon.
        let noon = clock(&app);
        let bell = cathedral_sim::Office::HighWick;
        assert_eq!((noon.0, noon.1, noon.2), (true, 0, bell));
        assert!(noon.3 < 12.1 / 24.0, "{}", noon.3);
        assert!(lodging(&app).is_let);
        let mirror = app.world().resource::<model::WorldMirror>();
        let engine = app.world().non_send::<local_engine::LocalEngine>();
        let world = engine.world().unwrap();
        for id in ["k0fb1", "bn9et", "g5brt"] {
            let drawn = mirror.actor(&model::ActorId(id.into())).expect("drawn");
            let stands = world.characters[&cathedral_sim::ActorId::from_raw(id)].position_m();
            let drawn = Vec3::from(drawn.position_m);
            assert!(drawn.distance(stands.as_vec3()) < 0.5, "{id}");
        }
        update_until(&mut app, "the slot", |_| saves.join("room.save").exists());
        assert!(!asleep(&app).is_up(), "still on the pillow");

        // And again, to the last of the bells, till a key is pressed in the dark.
        update_until(&mut app, "the pillow", |app| asleep(app).may_shut());
        for _ in 0..7 {
            press(&mut app, KeyCode::BracketRight);
        }
        fall_asleep(&mut app);
        update_until(&mut app, "sleep", |app| asleep(app).is_night());
        press(&mut app, KeyCode::KeyX);
        update_until(&mut app, "waking", |app| !asleep(app).is_night());
        assert_eq!(clock(&app).2, bell);
        update_until(&mut app, "the feet", |app| {
            press(app, KeyCode::KeyW);
            asleep(app).is_up()
        });
        assert!(!adrift(&app));
        let _ = std::fs::remove_dir_all(saves);
    }

    /// R3 (D06, D08 Q5): save, keep playing, load — inside the running game.
    ///
    /// What a player would notice: a slot that cannot be read changes nothing;
    /// the good one puts the clock back at the saved time and the player where
    /// they stood; somebody who arrived since is gone from the street, and the
    /// conversation, the coin held out and everything the HUD said about them
    /// are gone with the world they happened in. The replaced world's
    /// cognition, still answering after the swap, is heard by nobody.
    #[test]
    fn a_load_during_play_brings_back_the_saved_city_and_nothing_of_the_one_it_replaced() {
        #[derive(Resource, Default)]
        struct Teleports(Vec<crate::controller::TeleportPlayer>);
        fn record(
            mut reader: MessageReader<crate::controller::TeleportPlayer>,
            mut seen: ResMut<Teleports>,
        ) {
            seen.0.extend(reader.read().copied());
        }

        let saves = test_saves_dir();
        let mut app = ready_fake_plugin_app_saving_to(saves.clone());
        app.init_resource::<Teleports>()
            .add_systems(PostUpdate, record.after(SmartActorSet::DrainBridge));
        let ilse = model::ActorId("k0fb1".into());
        let coin = model::ItemId("c0prs".into());

        // F6's slot, here and now.
        let saved_at = sim_player(&app);
        let saved_clock = *app.world().resource::<clock::WorldClockState>();
        app.world_mut().write_message(saving::SaveRequest {
            slot: "here".into(),
        });
        update_until(&mut app, "the save", |app| {
            toast(app).as_deref() == Some("Saved to slot here")
        });

        // Keep playing: the clock at 60×, a visitor walks in, the player walks
        // 30 m off, talks to Ilse and is held out her coin.
        for _ in 0..2 {
            app.world()
                .resource::<bridge::BridgeHandle>()
                .try_send(bridge::BridgeCommand::CycleTimeScale)
                .expect("room in the queue");
        }
        {
            let mut engine = app
                .world_mut()
                .non_send_mut::<local_engine::LocalEngine>();
            let world = engine.world_mut().expect("the engine is running");
            let mut visitor =
                world.characters[&cathedral_sim::ActorId::from_raw("k0fb1")].sheet.clone();
            visitor.id = cathedral_sim::ActorId::from_raw("zz9vt");
            visitor.name = "A Visitor".into();
            visitor.holds.clear();
            visitor.pockets.clear();
            visitor.lore = None;
            world.add_character(cathedral_sim::Character::from_sheet(visitor));
        }
        update_until(&mut app, "the visitor's puppet", |app| {
            has_puppet(app, "zz9vt")
        });
        app.world_mut().write_message(InjectPlayerTranscript {
            text: "What's your name?".into(),
            target_id: Some(ilse.clone()),
        });
        update_until(&mut app, "Ilse's reply", |app| bubbles(app) > 0);
        app.world_mut().write_message(InjectPlayerTranscript {
            text: "Please offer me your coin".into(),
            target_id: Some(ilse.clone()),
        });
        update_until(&mut app, "the coin held out", |app| {
            app.world()
                .resource::<model::WorldMirror>()
                .offer(&coin)
                .is_some()
        });
        let walked_to = Vec3::new(0.0, 0.91, 141.0);
        {
            let world = app.world_mut();
            let mut player = world
                .query_filtered::<&mut Transform, With<crate::controller::PlayerController>>()
                .single_mut(world)
                .expect("one player");
            player.translation = walked_to;
        }
        update_until(&mut app, "the walk", |app| {
            (sim_player(app).z - 141.0).abs() < 0.5
        });
        // Long enough at 60× for the clock to have visibly moved on.
        update_until(&mut app, "the clock to run on", |app| {
            app.world().resource::<clock::WorldClockState>().fraction - saved_clock.fraction
                > 0.01
        });
        app.world_mut()
            .resource_mut::<hud::SmartActorHudState>()
            .show_offer_outcome("OFFER DECLINED", "from the world being replaced");
        let request_id = app
            .world_mut()
            .resource_mut::<interaction::InteractionState>()
            .request_id();
        app.world_mut()
            .resource_mut::<interaction::InteractionState>()
            .insert_pending(request_id, interaction::PendingKind::Recording, 1);
        let replaced_cognition = app
            .world()
            .non_send::<local_engine::LocalEngine>()
            .fake_cognition()
            .expect("fake mode");

        // A slot that is not there, and one that is not a save, are refused
        // with a reason, and this city carries on.
        std::fs::write(saves.join("torn.save"), b"not a save at all\n").expect("writable");
        for slot in ["nowhere", "torn"] {
            app.world_mut().write_message(saving::LoadRequest { slot: slot.into() });
            update_until(&mut app, "the refusal", |app| {
                toast(app).is_some_and(|text| text.starts_with(&format!("Could not load slot {slot}")))
            });
            assert!((sim_player(&app).z - 141.0).abs() < 0.5, "{slot}: still where we walked");
            assert!(has_puppet(&mut app, "zz9vt"), "{slot}: the visitor is still here");
        }

        // F9's slot — while the player keeps reporting where they walked to,
        // so the frame the swap lands has a position for the old world queued.
        app.world_mut().write_message(saving::LoadRequest {
            slot: "here".into(),
        });
        let mut spatial_seq = 1_000_000;
        update_until(&mut app, "the load", |app| {
            if toast(app).is_some_and(|text| text.starts_with("Loaded slot here")) {
                return true;
            }
            spatial_seq += 1;
            app.world()
                .resource::<bridge::BridgeHandle>()
                .try_send(bridge::BridgeCommand::SpatialUpdate {
                    position_m: model::Position::try_from(walked_to).expect("finite"),
                    spatial_seq,
                    facing_yaw: 0.0,
                })
                .expect("room in the queue");
            false
        });
        // The teleport, the clock and the cast all land in the frame of the swap,
        // and nothing the player did in the old world follows them in.
        let back_where_saved = |app: &App| {
            let player = sim_player(app);
            assert!(
                (player.x - saved_at.x).abs() < 0.01 && (player.z - saved_at.z).abs() < 0.01,
                "the player is back where they saved: {player:?}, saved {saved_at:?}"
            );
        };
        back_where_saved(&app);
        let teleport = app
            .world()
            .resource::<Teleports>()
            .0
            .last()
            .copied()
            .expect("the controller is told where the save left the player");
        assert!((teleport.position.z - saved_at.z as f32).abs() < 0.01);
        let clock = *app.world().resource::<clock::WorldClockState>();
        assert_eq!(clock.day, saved_clock.day);
        assert!(
            (clock.fraction - saved_clock.fraction).abs() < 0.002,
            "the clock reads the saved time: {} against {}",
            clock.fraction,
            saved_clock.fraction
        );
        assert!((clock.scale - saved_clock.scale).abs() < 0.5, "and runs at its pace");
        // …and stays there while the controller is on its way (it never gets
        // there in this app, which has no controller to move).
        for _ in 0..5 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        back_where_saved(&app);
        assert!(!has_puppet(&mut app, "zz9vt"), "the visitor came after the save");
        assert!(has_puppet(&mut app, "k0fb1"));
        assert_eq!(bubbles(&mut app), 0, "the conversation happened in the other world");
        assert!(app.world().resource::<model::WorldMirror>().offer(&coin).is_none());
        let hud = app.world().resource::<hud::SmartActorHudState>();
        assert!(hud.subtitle.is_empty());
        assert_eq!(hud.offer_outcome_text(), None);
        assert_eq!(hud.player_transcript_text(), None);
        assert_eq!(
            app.world()
                .resource::<interaction::InteractionState>()
                .pending_count(),
            0
        );

        // The replaced world's cognition answers after all: nobody hears it.
        // (Whatever it had staged in the old engine's last poll was left
        // behind the same way; count only the reply asked for now.)
        let _left_behind = replaced_cognition.undelivered();
        replaced_cognition.reply_to("What's your name?");
        for _ in 0..30 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(bubbles(&mut app), 0, "no answer to a question this world never asked");
        assert_eq!(
            replaced_cognition.undelivered(),
            1,
            "the old engine's reply is still where it was staged: nobody reads it"
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// The hot channels reach [`process_engine_message`] as their `ResMut`
    /// wrapper and never bare, so an ordinary poll — a `Clock` and a `Weather`,
    /// which arrive on every single one — leaves the change ticks of the
    /// channels it says nothing about alone.
    ///
    /// Two gates hang off those ticks: `custody::law_standing_hud` skips the
    /// frame unless the standing moved, and `dogs::sync_dogs` unless the pack
    /// did. Handed bare `&mut`s, Rust coerces through `DerefMut` and stamps
    /// every channel on every message, so both gates were dead code that never
    /// skipped a frame in the game's life. Unflagged frames existing at all is
    /// the pin; how many is the engine's business, not this test's.
    #[test]
    fn an_ordinary_poll_leaves_the_ward_heat_unflagged() {
        #[derive(Resource, Default)]
        struct FlaggedFrames {
            frames: u32,
            law: u32,
            dogs: u32,
            ward_heat: u32,
        }

        fn count_flags(
            law: Res<custody::PlayerCustodyState>,
            dogs: Res<dogs::DogInbox>,
            ward_heat: Res<crate::map::WardHeatState>,
            mut counts: ResMut<FlaggedFrames>,
        ) {
            counts.frames += 1;
            counts.law += u32::from(law.is_changed());
            counts.dogs += u32::from(dogs.is_changed());
            counts.ward_heat += u32::from(ward_heat.is_changed());
        }

        let mut app = ready_fake_plugin_app();
        app.init_resource::<FlaggedFrames>()
            .add_systems(Last, count_flags);
        // Enough real time for several engine polls — every one of them carries
        // a `Clock` and a `Weather`, which is exactly the traffic that used to
        // flag everything.
        for _ in 0..30 {
            app.update();
            thread::sleep(Duration::from_millis(2));
        }

        let counts = app.world().resource::<FlaggedFrames>();
        assert!(counts.frames >= 30, "the probe ran on every frame");
        assert!(
            counts.ward_heat < counts.frames,
            "ordinary polls must not flag ward heat"
        );
        assert!(
            counts.law < counts.frames,
            "the player's standing was flagged on all {} frames — some message \
             that does not write it is stamping it",
            counts.frames,
        );
        assert!(
            counts.dogs < counts.frames,
            "the pack was flagged on all {} frames — some message that does not \
             write it is stamping it",
            counts.frames,
        );
    }

    fn journal_key() -> KeyCode {
        KeyCode::from_reflect(&bevy::reflect::enums::DynamicEnum::new(
            "KeyJ",
            bevy::reflect::enums::DynamicVariant::Unit,
        ))
        .expect("the journal key is a unit variant")
    }

    fn tap_overlay_key(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
    }

    #[test]
    fn a_players_receipt_reaches_the_journal_overlay() {
        let mut app = ready_fake_plugin_app();
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let fact_id = cathedral_sim::FactId::from_raw("ashe.salt.short");
            let key = sim
                .fact_catalog
                .clone()
                .seed_one(sim, &fact_id)
                .expect("authored row");
            let player = sim.player_id().expect("one player").clone();
            sim.characters
                .get_mut(&player)
                .unwrap()
                .state
                .knows
                .insert(cathedral_sim::ActorId::from_raw("k0fb1"));
            let now = sim.current_time.map(|time| time.game_days());
            cathedral_sim::knowledge::learn(
                sim,
                &player,
                key,
                cathedral_sim::knowledge::Telling {
                    from: Some(cathedral_sim::ActorId::from_raw("k0fb1")),
                    hops: 1,
                    heat: 1.0,
                    view: Default::default(),
                },
                now,
            );
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline
            && app
                .world()
                .resource::<journal_ui::PlayerJournal>()
                .entries
                .is_empty()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        let row = app
            .world()
            .resource::<journal_ui::PlayerJournal>()
            .entries
            .first()
            .expect("the player's receipt crossed the bridge")
            .clone();
        assert!(row.attribution.contains("at one remove"), "{row:?}");
        assert!(row.attribution.contains("Ilse"), "{row:?}");
        assert!(
            row.attribution.contains(" at ") || row.attribution.contains(", at "),
            "{row:?}"
        );
        assert!(row.word.contains("salt"), "{row:?}");
        tap_overlay_key(&mut app, journal_key());
        let world = app.world_mut();
        let mut roots = world.query_filtered::<&Node, With<journal_ui::JournalUiRoot>>();
        assert_eq!(roots.single(world).unwrap().display, Display::Flex);
        let mut texts = world.query::<&Text>();
        assert!(texts.iter(world).any(|text| text.0 == row.attribution));
        assert!(texts.iter(world).any(|text| text.0 == row.word));
    }

    /// The city with the development case pack laid over it: two matters, both
    /// reviewed by the bencher bn9et.
    fn ready_dev_case_app_saving_to(saves: std::path::PathBuf) -> App {
        ready(fake_plugin_app(saves, &["world/dev_cases.json"]))
    }

    fn matters(app: &App) -> Vec<cathedral_sim::CaseInquiry> {
        app.world()
            .resource::<case_ui::PlayerCase>()
            .inquiries
            .clone()
    }

    fn texts(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let mut texts = world.query::<&Text>();
        texts.iter(world).map(|text| text.0.clone()).collect()
    }

    /// Press a button by its `Name`, as the drive's `click` does.
    fn click(app: &mut App, name: &str) {
        let world = app.world_mut();
        let mut buttons = world.query::<(&Name, &mut Interaction)>();
        let (_, mut interaction) = buttons
            .iter_mut(world)
            .find(|(button, _)| button.as_str() == name)
            .unwrap_or_else(|| panic!("no button is named {name}"));
        *interaction = Interaction::Pressed;
        app.update();
    }

    /// Put the player `metres` from `actor`, as somebody who knows them, where
    /// the sim measures earshot from. This app's player never moves, so no
    /// position report of the host's comes to say otherwise. Returns the
    /// actor's name.
    fn stand_from(app: &mut App, actor: &str, metres: f64) -> String {
        let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
        let sim = engine.world_mut().expect("the engine is live");
        let actor = cathedral_sim::ActorId::from_raw(actor);
        let player = sim.player_id().expect("one player").clone();
        let at = sim.characters[&actor].position_m() + cathedral_sim::Vec3::new(metres, 0.0, 0.0);
        let me = &mut sim.characters.get_mut(&player).unwrap().state;
        me.position_m = at;
        me.knows.insert(actor.clone());
        sim.characters[&actor].sheet.name.clone()
    }

    /// Stand the player at `witness`'s shoulder as somebody who knows them, and
    /// have the witness recount `fact`. Returns the witness's name and the
    /// stamp of the telling.
    fn stage_account(app: &mut App, witness: &str, fact: &str) -> (String, String) {
        let name = stand_from(app, witness, 1.2);
        let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
        let sim = engine.world_mut().expect("the engine is live");
        let key = sim
            .knowledge
            .key_of(&cathedral_sim::FactId::from_raw(fact))
            .expect("the pack's fact");
        cathedral_sim::knowledge::recount(sim, &cathedral_sim::ActorId::from_raw(witness), key)
            .expect("a witness in earshot");
        let now = sim.current_time.expect("the clock runs");
        (name, format!("{}, day {}", now.office.label(), now.day))
    }

    /// Rest the crosshair on `actor`, or on nobody. The focus pass runs after
    /// the page's buttons and aims from this app's fixed camera, so this holds
    /// for the next frame only.
    fn face(app: &mut App, actor: Option<&str>) {
        app.world_mut().resource_mut::<ActorFocus>().actor =
            actor.map(|id| targeting::FocusedActor {
                actor_id: model::ActorId(id.into()),
                entity: Entity::PLACEHOLDER,
                ray_distance_m: 1.2,
                body_distance_m: 1.2,
            });
    }

    fn picks(app: &App) -> usize {
        app.world().resource::<case_ui::PlayerCase>().picked.len()
    }

    fn requests(app: &App) -> Vec<case_ui::RequestRow> {
        app.world()
            .resource::<case_ui::PlayerCase>()
            .requests
            .clone()
    }

    /// How many lines on screen end with `mark`.
    fn marked(app: &mut App, mark: &str) -> usize {
        texts(app)
            .iter()
            .filter(|text| text.ends_with(mark))
            .count()
    }

    /// The overlay's own notice line, while it is on show.
    fn overlay_notice(app: &mut App) -> Option<String> {
        let world = app.world_mut();
        let mut notices =
            world.query_filtered::<(&Text, &Node), With<journal_ui::JournalNoticeText>>();
        let (text, node) = notices.single(world).expect("the overlay's notice line");
        (node.display == Display::Flex).then(|| text.0.clone())
    }

    /// Put a partial finding on the first matter, as a review held now would.
    /// Returns the stamp it was held at.
    fn stage_finding(app: &mut App) -> String {
        let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
        let sim = engine.world_mut().expect("the engine is live");
        let held = sim.current_time.expect("the clock runs");
        sim.inquiries[0].finding = Some(cathedral_sim::inquiry::Finding {
            held,
            accounts: 1,
            sources: 1,
            missing: vec![cathedral_sim::inquiry::Support::IndependentSource],
        });
        format!("{}, day {}", held.office.label(), held.day)
    }

    /// M4 acceptance 6, at the screen: what the player was told stays on the
    /// Case tab. The tab opens from its pill and lists every matter; an account
    /// appears under its matter with who gave it, when, and what it rests on;
    /// and a review's finding is reported there.
    #[test]
    fn the_case_tab_lists_each_matter_with_its_accounts_and_its_finding() {
        let mut app = ready_dev_case_app_saving_to(test_saves_dir());
        update_until(&mut app, "the matters", |app| matters(app).len() == 2);
        tap_overlay_key(&mut app, journal_key());
        assert_eq!(
            app.world().resource::<JournalUiState>().tab,
            journal_ui::JournalTab::Words
        );
        click(&mut app, "Journal tab: Case");
        assert_eq!(
            app.world().resource::<JournalUiState>().tab,
            journal_ui::JournalTab::Case
        );
        {
            let world = app.world_mut();
            let mut case = world.query_filtered::<&Node, With<journal_ui::CaseEntriesRoot>>();
            assert_eq!(case.single(world).unwrap().display, Display::Flex);
            let mut words = world.query_filtered::<&Node, With<journal_ui::JournalEntriesRoot>>();
            assert_eq!(words.single(world).unwrap().display, Display::None);
        }
        let reviewer = matters(&app)[0].reviewer.clone();
        let nothing_lodged = format!("Reviewer: {reviewer} — nothing lodged yet");
        let shown = texts(&mut app);
        for line in [
            "The scaffold pole that fell behind the lodge",
            "The lime barrow gone from the kiln gate",
        ] {
            assert!(shown.iter().any(|text| text == line), "{line}: {shown:?}");
        }
        assert_eq!(
            shown.iter().filter(|text| **text == nothing_lodged).count(),
            2,
            "{shown:?}"
        );

        let (name, told) = stage_account(&mut app, "b6clm", "dev.scaffold");
        let row = format!("{name} — {told}");
        update_until(&mut app, "the account on the Case tab", |app| {
            texts(app).iter().any(|text| text.starts_with(&row))
        });
        let shown = texts(&mut app);
        let line = shown.iter().find(|text| text.starts_with(&row)).unwrap();
        assert!(line.ends_with(" — saw it themselves"), "{line}");
        let word = format!("“{}”", matters(&app)[0].accounts[0].word);
        assert!(word.contains("scaffold pole"), "{word}");
        assert!(shown.contains(&word), "{shown:?}");

        let held = stage_finding(&mut app);
        let finding = format!(
            "Reviewed at {held}: Not established. 1 account read, from 1 source. Still \
             wanting: a further account that does not trace back to the same person."
        );
        update_until(&mut app, "the finding on the Case tab", |app| {
            texts(app).contains(&finding)
        });
        let shown = texts(&mut app);
        assert!(
            shown.contains(&format!("Reviewer: {reviewer}")),
            "{shown:?}"
        );
        assert!(shown.iter().any(|text| text.starts_with(&row)), "{shown:?}");
    }

    /// M4 acceptance 1, by the control: with a witness under the crosshair and
    /// in earshot, the Case tab's ask button puts their account under the
    /// matter and their answer in the request list, and nobody has to speak.
    /// The one notice it raises is for the new account. With nobody faced it
    /// says what it needs and asks nothing.
    #[test]
    fn the_ask_control_records_the_account_of_whoever_the_player_faces() {
        let mut app = ready_dev_case_app_saving_to(test_saves_dir());
        update_until(&mut app, "the matters", |app| matters(app).len() == 2);
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");

        let name = stand_from(&mut app, "b6clm", 1.2);
        // The control names her as the projection does when it is pressed.
        let as_faced = app
            .world()
            .resource::<model::WorldMirror>()
            .actor(&model::ActorId("b6clm".into()))
            .expect("she is in the city")
            .name_for_player
            .clone();
        face(&mut app, Some("b6clm"));
        click(&mut app, "Case ask: dev_scaffold");
        let shown = texts(&mut app);
        for line in [
            format!("Ask {as_faced} about this"),
            format!(
                "PENDING — Asking {as_faced} about “The scaffold pole that fell behind the lodge”"
            ),
        ] {
            assert!(shown.contains(&line), "{line}: {shown:?}");
        }

        update_until(&mut app, "her account", |app| {
            !matters(app)[0].accounts.is_empty()
        });
        let account = matters(&app)[0].accounts[0].clone();
        assert_eq!(account.speaker_name, name);
        assert!(account.word.contains("scaffold pole"), "{account:?}");
        let answer = format!("DONE — {name} tells you: \"{}\"", account.word);
        update_until(&mut app, "her answer in the request list", |app| {
            texts(app).contains(&answer)
        });
        let shown = texts(&mut app);
        let row = format!("{name} — ");
        assert!(
            shown
                .iter()
                .any(|text| text.starts_with(&row) && text.ends_with(" — saw it themselves")),
            "{shown:?}"
        );
        assert!(shown.contains(&format!("“{}”", account.word)), "{shown:?}");
        assert!(
            !shown.iter().any(|text| text.starts_with("PENDING")),
            "{shown:?}"
        );
        assert_eq!(
            toast(&app),
            Some(format!(
                "New account: {name} on The scaffold pole that fell behind the lodge"
            )),
            "the account is announced; the answer is on the tab, not in a toast"
        );

        face(&mut app, None);
        click(&mut app, "Case ask: dev_barrow");
        assert_eq!(toast(&app).as_deref(), Some("Face someone to ask them"));
        assert_eq!(
            app.world().resource::<case_ui::PlayerCase>().requests.len(),
            1
        );
    }

    /// M4 acceptance 2, at the lodge control, and the draft it keeps. Picked
    /// accounts are marked and counted; a lodging the reviewer is not there to
    /// take is refused in the city's own words, on the HUD and in the overlay,
    /// and the picks outlive it, the overlay closing and a turn of the page.
    /// Beside the reviewer the same picks are taken, a review is dated and the
    /// draft is spent.
    #[test]
    fn a_refused_lodging_keeps_the_picks_and_the_reviewer_takes_them_when_there() {
        let mut app = ready_dev_case_app_saving_to(test_saves_dir());
        stage_account(&mut app, "b6clm", "dev.scaffold");
        stage_account(&mut app, "b5ewk", "dev.scaffold");
        update_until(&mut app, "both accounts", |app| {
            matters(app)
                .first()
                .is_some_and(|matter| matter.accounts.len() == 2)
        });
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");

        click(&mut app, "Case lodge: dev_scaffold");
        assert_eq!(
            toast(&app).as_deref(),
            Some("Pick the accounts to lodge first")
        );
        click(&mut app, "Case account: dev.scaffold b6clm");
        click(&mut app, "Case account: dev.scaffold b5ewk");
        assert_eq!(picks(&app), 2);
        assert_eq!(marked(&mut app, " — PICKED"), 2);

        // Sixty metres from the reviewer.
        let reviewer = stand_from(&mut app, "bn9et", 60.0);
        update_until(&mut app, "the reviewer by name", |app| {
            matters(app)[0].reviewer == reviewer
        });
        let lodge = format!("Lodge 2 with {reviewer}");
        update_until(&mut app, "the count on the lodge control", |app| {
            texts(app).contains(&lodge)
        });
        stand_from(&mut app, "bn9et", 60.0);
        click(&mut app, "Case lodge: dev_scaffold");
        let pending = format!(
            "PENDING — Lodging 2 with {reviewer} about “The scaffold pole that fell behind the \
             lodge”"
        );
        let shown = texts(&mut app);
        assert!(shown.contains(&pending), "{shown:?}");
        let refusal = format!("{reviewer} is not here to take it");
        update_until(&mut app, "the refusal in the overlay", |app| {
            overlay_notice(app).as_deref() == Some(refusal.as_str())
        });
        assert_eq!(toast(&app).as_deref(), Some(refusal.as_str()));
        let broken_off = format!("BROKEN OFF — {refusal}");
        let shown = texts(&mut app);
        assert!(shown.contains(&broken_off), "{shown:?}");
        assert_eq!(picks(&app), 2, "a refusal keeps the draft");
        assert!(matters(&app)[0].review_at.is_none());

        // Close the journal, open it again, turn to the other page and back.
        tap_overlay_key(&mut app, journal_key());
        assert!(!app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Words");
        click(&mut app, "Case account: dev.scaffold b6clm");
        assert_eq!(
            picks(&app),
            2,
            "the page that is not on show takes no presses"
        );
        click(&mut app, "Journal tab: Case");
        assert_eq!(picks(&app), 2);
        assert_eq!(marked(&mut app, " — PICKED"), 2);

        // At the reviewer's shoulder.
        stand_from(&mut app, "bn9et", 1.2);
        click(&mut app, "Case lodge: dev_scaffold");
        let review = format!("Reviewer: {reviewer} — review at High Wick, day ");
        update_until(&mut app, "the dated review", |app| {
            texts(app).iter().any(|text| text.starts_with(&review))
        });
        update_until(&mut app, "the draft spent", |app| picks(app) == 0);
        app.update();
        let shown = texts(&mut app);
        assert_eq!(marked(&mut app, " — LODGED"), 2, "{shown:?}");
        assert_eq!(marked(&mut app, " — PICKED"), 0, "{shown:?}");
        assert!(
            shown.contains(&format!("Lodge 0 with {reviewer}")),
            "{shown:?}"
        );
        assert!(shown.contains(&broken_off), "{shown:?}");
        assert!(
            !shown.iter().any(|text| text.starts_with("PENDING")),
            "{shown:?}"
        );
    }

    /// M4 acceptance 3 and 4, at the screen. Two people repeating one witness
    /// are lodged from the Case tab, and the bundle is listed as accepted. The
    /// review comes round while the player has the journal open on the other
    /// page: the sim does not wait, the overlay says over that page that it
    /// was held, and the Case tab then reports a partial finding that counts
    /// the two accounts as one source, with the review listed as done.
    #[test]
    fn a_review_held_while_the_words_page_is_open_is_on_the_case_tab_afterwards() {
        let title = "The lime barrow gone from the kiln gate";
        let mut app = ready_dev_case_app_saving_to(test_saves_dir());
        stage_account(&mut app, "b6clm", "dev.barrow");
        stage_account(&mut app, "b5ewk", "dev.barrow");
        update_until(&mut app, "both retellings", |app| {
            matters(app)
                .get(1)
                .is_some_and(|matter| matter.accounts.len() == 2)
        });
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        click(&mut app, "Case account: dev.barrow b6clm");
        click(&mut app, "Case account: dev.barrow b5ewk");
        let reviewer = stand_from(&mut app, "bn9et", 1.2);
        click(&mut app, "Case lodge: dev_barrow");
        update_until(&mut app, "the dated review", |app| {
            matters(app)[1].review_at.is_some()
        });
        let accepted = format!(
            "ACCEPTED — {title}: lodged with {reviewer}, review at {}",
            matters(&app)[1].review_at.as_deref().unwrap()
        );
        update_until(&mut app, "the bundle listed as accepted", |app| {
            texts(app).contains(&accepted)
        });
        let shown = texts(&mut app);
        assert!(
            !shown
                .iter()
                .any(|text| text.starts_with("PENDING") || text.starts_with("DONE")),
            "{shown:?}"
        );

        click(&mut app, "Journal tab: Words");
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let now = sim.current_time.expect("the clock runs").game_days();
            sim.inquiries[1].review_due = Some(now + 1e-6);
        }
        update_until(&mut app, "the review", |app| {
            matters(app)[1].finding.is_some()
        });
        let notice = format!("The review of {title} was held");
        update_until(&mut app, "the notice over the Words page", |app| {
            overlay_notice(app).as_deref() == Some(notice.as_str())
        });
        let journal = app.world().resource::<JournalUiState>();
        assert!(journal.open && journal.tab == journal_ui::JournalTab::Words);

        click(&mut app, "Journal tab: Case");
        let finding = matters(&app)[1]
            .finding
            .clone()
            .expect("the review was held");
        assert!(!finding.full);
        assert_eq!(
            finding.text,
            "Not established. 2 accounts read, from 1 source. Still wanting: a further account \
             that does not trace back to the same person; the word of someone who was there, to \
             settle accounts that disagree."
        );
        let shown = texts(&mut app);
        for line in [
            format!("Reviewed at {}: {}", finding.held, finding.text),
            format!("Reviewer: {reviewer}"),
            format!("DONE — {title}: review held at {}", finding.held),
        ] {
            assert!(shown.contains(&line), "{line}: {shown:?}");
        }
        assert!(
            !shown.iter().any(|text| text.starts_with("ACCEPTED")),
            "{shown:?}"
        );
        assert_eq!(marked(&mut app, " — LODGED"), 2, "{shown:?}");
        let world = app.world_mut();
        let mut page = world.query_filtered::<&Node, With<journal_ui::CaseEntriesRoot>>();
        assert_eq!(page.single(world).unwrap().display, Display::Flex);
    }

    /// M4 acceptance 5, at the screen: somebody who says they will do a thing
    /// has done nothing yet, and the request list says so. Asked to fetch the
    /// reeve, Ilse promises; her words are listed once, as said, and nothing
    /// in the list reads as asked of the city or done.
    #[test]
    fn a_promise_is_listed_as_words_and_not_as_something_done() {
        let mut app = ready_fake_plugin_app();
        let ilse = model::ActorId("k0fb1".into());
        let promise = format!(
            "{}: “I will fetch the reeve.”",
            app.world()
                .resource::<model::WorldMirror>()
                .actor(&ilse)
                .expect("she is in the city")
                .name_for_player
        );
        app.world_mut().write_message(InjectPlayerTranscript {
            text: "Will you fetch the reeve?".into(),
            target_id: Some(ilse),
        });
        update_until(&mut app, "her promise", |app| {
            requests(app).iter().any(|row| row.text == promise)
        });
        // Anybody else who overheard the question and promised too has a row
        // of their own.
        for _ in 0..30 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        let rows = requests(&app);
        assert_eq!(
            rows.iter().filter(|row| row.text == promise).count(),
            1,
            "{rows:?}"
        );
        assert!(
            rows.iter()
                .all(|row| row.state == case_ui::RequestState::Said),
            "{rows:?}"
        );

        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        let shown = texts(&mut app);
        assert!(
            shown.contains(&format!("SAID — words only — {promise}")),
            "{shown:?}"
        );
        assert!(
            !shown
                .iter()
                .any(|text| text.starts_with("DONE") || text.starts_with("PENDING")),
            "{shown:?}"
        );
    }

    /// F6 into `slot`, and wait for the toast that says it is written.
    fn save(app: &mut App, slot: &str) {
        app.world_mut()
            .write_message(saving::SaveRequest { slot: slot.into() });
        update_until(app, "the save", |app| {
            toast(app).is_some_and(|text| text == format!("Saved to slot {slot}"))
        });
    }

    /// F9 from `slot`, and wait for the toast that says the city is swapped.
    fn load(app: &mut App, slot: &str) {
        app.world_mut()
            .write_message(saving::LoadRequest { slot: slot.into() });
        update_until(app, "the load", |app| {
            toast(app).is_some_and(|text| text.starts_with(&format!("Loaded slot {slot}")))
        });
    }

    /// A load puts the saved city's record on the Case tab (D06): what the
    /// replaced city went on to find is gone and the account given before the
    /// save is back, unannounced, since none of it is news. The picks and the
    /// requests made in the replaced city go with it. A slot from a city with
    /// no matters before the player sends no record at all, and the old one
    /// does not stay on show.
    #[test]
    fn a_load_replaces_the_case_record_with_the_saved_citys() {
        let saves = test_saves_dir();
        let mut app = ready_dev_case_app_saving_to(saves.clone());
        let (name, _) = stage_account(&mut app, "b6clm", "dev.scaffold");
        update_until(&mut app, "the account", |app| {
            matters(app)
                .first()
                .is_some_and(|matter| !matter.accounts.is_empty())
        });
        save(&mut app, "asked");
        // What the player goes on to do in the city about to be replaced: a
        // pick, an ask, and a review sat through.
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        click(&mut app, "Case account: dev.scaffold b6clm");
        stand_from(&mut app, "b6clm", 1.2);
        face(&mut app, Some("b6clm"));
        click(&mut app, "Case ask: dev_scaffold");
        update_until(&mut app, "her answer", |app| {
            requests(app)
                .iter()
                .any(|row| row.state == case_ui::RequestState::Done)
        });
        stage_finding(&mut app);
        update_until(&mut app, "the finding", |app| {
            matters(app)[0].finding.is_some()
        });
        assert_eq!(picks(&app), 1);

        load(&mut app, "asked");
        update_until(&mut app, "the saved record", |app| matters(app).len() == 2);
        let record = matters(&app);
        assert!(
            record[0].finding.is_none(),
            "found in the city that was replaced"
        );
        assert_eq!(record[0].accounts.len(), 1);
        assert_eq!(record[0].accounts[0].speaker_name, name);
        assert!(record[1].accounts.is_empty());
        assert_eq!(picks(&app), 0);
        assert!(requests(&app).is_empty());
        app.update();
        let shown = texts(&mut app);
        assert!(!shown.contains(&"REQUESTS".to_string()), "{shown:?}");
        assert!(
            !toast(&app).is_some_and(|text| {
                text.starts_with("New account") || text.starts_with("The review")
            }),
            "the saved account is no news: {:?}",
            toast(&app)
        );

        // A slot saved before any case pack was configured holds no inquiries.
        app.world_mut()
            .non_send_mut::<local_engine::LocalEngine>()
            .world_mut()
            .expect("the engine is live")
            .inquiries
            .clear();
        save(&mut app, "quiet");
        assert_eq!(
            matters(&app).len(),
            2,
            "nothing is published for no matters"
        );
        load(&mut app, "quiet");
        assert!(matters(&app).is_empty());
        for _ in 0..5 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert!(matters(&app).is_empty());
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// The city with the rooms layer's development pack laid over it: three
    /// people posted at the dev building, and the hall key in the player's
    /// hand.
    fn ready_dev_rooms_app_saving_to(saves: std::path::PathBuf) -> App {
        ready(fake_plugin_app(saves, &["world/dev_rooms.json"]))
    }

    const DEV_DOORS: [&str; 3] = ["dev_door_a", "dev_door_b", "dev_door_c"];

    fn mirrored_doors(app: &App) -> [cathedral_sim::rooms::DoorState; 3] {
        let mirror = app.world().resource::<model::WorldMirror>();
        DEV_DOORS.map(|id| mirror.door(id))
    }

    /// Hang the dev building's doors in the sim, and wait for the mirror to
    /// show them.
    fn hang_doors(app: &mut App, states: [cathedral_sim::rooms::DoorState; 3]) {
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            for (id, state) in DEV_DOORS.into_iter().zip(states) {
                sim.door_states.insert(id.into(), state);
            }
            sim.touch_public_state();
        }
        update_until(app, "the doors in the mirror", |app| {
            mirrored_doors(app) == states
        });
    }

    /// Stand the player at `at` with the camera at their eyes, facing `yaw`,
    /// and run the frames that carry it to every transform the keys and the
    /// focus line read. This app has no controller to move them after.
    fn stand_player_at(app: &mut App, at: Vec3, yaw: f32) {
        let world = app.world_mut();
        let mut players =
            world.query_filtered::<&mut Transform, With<crate::controller::PlayerController>>();
        players.single_mut(world).expect("one player").translation = at;
        let mut cameras =
            world.query_filtered::<&mut Transform, With<crate::controller::PlayerCamera>>();
        let mut camera = cameras.single_mut(world).expect("one camera");
        *camera = Transform::from_translation(at + Vec3::Y * 0.65)
            .with_rotation(Quat::from_rotation_y(yaw));
        app.update();
        app.update();
    }

    /// Each door the fixed steps met in a doorway that let them through it
    /// while the mirror had it locked, or stopped them while it had it open.
    #[derive(Resource, Default)]
    struct DoorsTheStepsMet(Vec<String>);

    fn meet_the_doors_as_the_steps_do(
        mirror: Res<model::WorldMirror>,
        doorways: Query<(
            &crate::city::dev_house::DoorBarrier,
            &crate::controller::DynamicBarrier,
        )>,
        mut wrong: ResMut<DoorsTheStepsMet>,
    ) {
        use cathedral_sim::rooms::DoorState::{Locked, Open};
        for (doorway, barrier) in &doorways {
            let state = mirror.door(&doorway.0);
            if matches!((state, barrier.active), (Locked, false) | (Open, true)) {
                wrong.0.push(doorway.0.clone());
            }
        }
    }

    /// M5 acceptance 6, in the running game: doors saved open, shut and locked
    /// are open, shut and locked again after a load, in the mirror the keys
    /// and the focus line read and in the barriers that stop the player. The
    /// barriers follow the mirror before the fixed steps, so the first step
    /// after a load already meets the loaded doors, not the replaced world's.
    #[test]
    fn a_load_puts_back_the_doors_it_saved() {
        use cathedral_sim::rooms::DoorState::{Closed, Locked, Open};
        let saves = test_saves_dir();
        let mut app = ready_dev_rooms_app_saving_to(saves.clone());
        for (leaf, doorway) in crate::city::dev_house::door_leaves() {
            app.world_mut().spawn(leaf);
            app.world_mut().spawn(doorway);
        }
        crate::city::dev_house::add_door_sync(&mut app);
        app.init_resource::<DoorsTheStepsMet>().add_systems(
            RunFixedMainLoop,
            meet_the_doors_as_the_steps_do.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
        );

        let saved = [Locked, Open, Closed];
        hang_doors(&mut app, saved);
        save(&mut app, "doors");
        hang_doors(&mut app, [Open, Closed, Locked]);
        load(&mut app, "doors");
        update_until(&mut app, "the saved doors in the mirror", |app| {
            mirrored_doors(app) == saved
        });
        app.update();

        let world = app.world_mut();
        let mut doorways = world.query::<(
            &crate::city::dev_house::DoorBarrier,
            &crate::controller::DynamicBarrier,
        )>();
        let mut barriers: Vec<(String, bool)> = doorways
            .iter(world)
            .filter(|(doorway, _)| DEV_DOORS.contains(&doorway.0.as_str()))
            .map(|(doorway, barrier)| (doorway.0.clone(), barrier.active))
            .collect();
        barriers.sort();
        assert_eq!(
            barriers,
            [
                ("dev_door_a".to_string(), true),
                ("dev_door_b".to_string(), false),
                ("dev_door_c".to_string(), true),
            ],
            "the locked and the shut door stop the player, and the open one does not"
        );
        assert_eq!(
            app.world().resource::<DoorsTheStepsMet>().0,
            Vec::<String>::new(),
            "no fixed step met a door the mirror no longer had"
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// M5's keys at the screen: O opens the door in reach and the focus line
    /// says what O and L would do, and O again shuts it; L with the dev pack's
    /// hall key locks the gallery door; L at a door no key in hand fits toasts
    /// the reason, and the door stays locked. The hall key is not the inner
    /// door's.
    #[test]
    fn the_o_key_opens_and_l_without_a_fitting_key_toasts_the_reason() {
        use cathedral_sim::rooms::DoorState::{Closed, Locked, Open};
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        let rooms = cathedral_sim::rooms::Rooms::parse(cathedral_sim::rooms::ROOMS_JSON)
            .expect("rooms.json parses");
        let node = |id: &str| {
            let node = rooms.nodes.iter().find(|node| node.id == id);
            node.expect("a rooms.json node").at.as_vec3()
        };
        let hint = |app: &App| {
            app.world()
                .resource::<hud::SmartActorHudState>()
                .focus_hint
                .clone()
        };

        // On the gallery, before the north door, facing it.
        stand_player_at(&mut app, node("gallery_b"), 0.0);
        assert_eq!(hint(&app), "O: open the north gallery door");
        tap_overlay_key(&mut app, KeyCode::KeyO);
        update_until(&mut app, "the north gallery door to open", |app| {
            mirrored_doors(app)[1] == Open
        });
        app.update();
        assert_eq!(hint(&app), "O: close the north gallery door");
        tap_overlay_key(&mut app, KeyCode::KeyO);
        update_until(&mut app, "the north gallery door to shut", |app| {
            mirrored_doors(app)[1] == Closed
        });

        // Before the gallery door, which the hall key in hand fits.
        stand_player_at(&mut app, node("gallery_a"), 0.0);
        assert_eq!(mirrored_doors(&app)[0], Closed);
        tap_overlay_key(&mut app, KeyCode::KeyL);
        update_until(&mut app, "the gallery door to lock", |app| {
            mirrored_doors(app)[0] == Locked
        });

        // In the hall, a metre short of the inner door.
        stand_player_at(&mut app, node("door_c") + Vec3::Z, 0.0);
        assert_eq!(hint(&app), "O: open the inner door · L: unlock");
        tap_overlay_key(&mut app, KeyCode::KeyL);
        update_until(&mut app, "the refusal", |app| {
            toast(app).as_deref() == Some("no key you hold fits the inner door")
        });
        assert_eq!(mirrored_doors(&app)[2], Locked);
    }

    /// The E key over the scratched board (`features/implemented/kvarnspelet.md`), from the
    /// eye to the engine and back: a tile that is not for taking stays where it
    /// is and the toast says no rule, the stone is swept, a pebble is laid from
    /// the heap, and a load puts back the game that was saved.
    #[test]
    fn the_e_key_plays_on_the_scratched_board() {
        use crate::city::MerelsBoard;
        use cathedral_sim::merels::{MerelsView, Now, Place, Point};
        let saves = test_saves_dir();
        let mut app = ready_fake_plugin_app_saving_to(saves.clone());
        crate::city::lay_the_scratched_board(&mut app);
        let view = |app: &App| app.world().resource::<MerelsBoard>().0.clone();
        let hint = |app: &App| {
            app.world()
                .resource::<hud::SmartActorHudState>()
                .focus_hint
                .clone()
        };
        let look = |app: &mut App, what: &str| {
            let flag = *app.world().resource::<crate::city::Flag>();
            let (body, yaw, pitch) = flag.from_over(what).unwrap();
            stand_player_at(app, body, 0.0);
            let world = app.world_mut();
            let mut cameras =
                world.query_filtered::<&mut Transform, With<crate::controller::PlayerCamera>>();
            cameras.single_mut(world).unwrap().rotation = Quat::from_euler(
                EulerRot::YXZ,
                yaw.to_radians(),
                pitch.to_radians(),
                0.0,
            );
            app.update();
            app.update();
        };
        let on = |view: &MerelsView, side: usize| -> Vec<Point> {
            let men = view.men.iter().skip(side).step_by(2);
            men.filter_map(|man| match man {
                Place::On(point) => Some(*point),
                _ => None,
            })
            .collect()
        };

        update_until(&mut app, "the game of the street", |app| {
            view(app).is_some()
        });
        let street = view(&app).unwrap();
        assert_eq!(street.now, Now::Pebbles);
        let tile = on(&street, 1)[0];
        look(&mut app, &format!("{tile:?}"));
        assert_eq!(hint(&app), "E: take the tile");
        tap_overlay_key(&mut app, KeyCode::KeyE);
        update_until(&mut app, "the refusal", |app| {
            toast(app).as_deref()
                == Some(
                    "That is no move in this game. Somebody hereabouts can tell you how it goes.",
                )
        });
        assert_eq!(view(&app), Some(street));

        look(&mut app, "middle");
        assert!(hint(&app).ends_with("Hold E to sweep the stone"));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        update_until(&mut app, "a bare stone", |app| {
            view(app).unwrap().men == [Place::Hand; 18]
        });
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();

        look(&mut app, "D6");
        assert_eq!(hint(&app), "E: lay a pebble");
        tap_overlay_key(&mut app, KeyCode::KeyE);
        update_until(&mut app, "the pebble on its point", |app| {
            on(&view(app).unwrap(), 0) == [Point::D6]
        });
        app.update();
        assert_eq!(view(&app).unwrap().now, Now::Tiles);
        assert_eq!(
            hint(&app),
            "It is the tiles' turn, and nobody answers while you stand here."
        );

        save(&mut app, "pebble");
        look(&mut app, "middle");
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        update_until(&mut app, "a bare stone again", |app| {
            view(app).unwrap().men == [Place::Hand; 18]
        });
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        load(&mut app, "pebble");
        update_until(&mut app, "the saved game", |app| {
            view(app).is_some_and(|view| on(&view, 0) == [Point::D6])
        });
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// A shut leaf hides who stands behind it, as a wall does. From the hall a
    /// metre short of the locked inner door, a body just inside the inner room
    /// is not in focus, for a name or for an item, and the focus line keeps
    /// the door's own keys. With the door open, the same body is in focus.
    #[test]
    fn a_shut_door_hides_who_stands_behind_it() {
        use cathedral_sim::rooms::DoorState::{Closed, Locked, Open};
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        for (leaf, doorway) in crate::city::dev_house::door_leaves() {
            app.world_mut().spawn(leaf);
            app.world_mut().spawn(doorway);
        }
        crate::city::dev_house::add_door_sync(&mut app);
        let rooms = cathedral_sim::rooms::Rooms::parse(cathedral_sim::rooms::ROOMS_JSON)
            .expect("rooms.json parses");
        let node = |id: &str| {
            let node = rooms.nodes.iter().find(|node| node.id == id);
            node.expect("a rooms.json node").at.as_vec3()
        };
        // Somebody the crosshair would land on, at the inner post.
        let behind = node("inner_post");
        app.world_mut().spawn((
            model::ActorId("k0fb1".into()),
            targeting::ActorTarget::default(),
            Transform::from_translation(behind),
            GlobalTransform::from_translation(behind),
        ));
        let focused = |app: &App| {
            let focus = app.world().resource::<ActorFocus>();
            let id = |actor: &Option<targeting::FocusedActor>| {
                actor.as_ref().map(|actor| actor.actor_id.0.clone())
            };
            (id(&focus.actor), id(&focus.item))
        };

        stand_player_at(&mut app, node("door_c") + Vec3::Z, 0.0);
        assert_eq!(mirrored_doors(&app)[2], Locked);
        assert_eq!(focused(&app), (None, None));
        assert_eq!(
            app.world().resource::<hud::SmartActorHudState>().focus_hint,
            "O: open the inner door · L: unlock"
        );

        hang_doors(&mut app, [Closed, Closed, Open]);
        let seen = Some("k0fb1".to_string());
        update_until(&mut app, "the body behind the open door in focus", |app| {
            focused(app) == (seen.clone(), seen.clone())
        });
    }

    /// A keyholder going through a locked door is named; the key is not.
    #[test]
    fn a_keyholder_through_a_locked_door_is_named_and_not_the_key() {
        let (mirror, player, giver, _, coin) = offer_feedback_mirror();
        assert_eq!(
            describe_world_event(
                "unlock_door",
                &giver,
                None,
                Some(&coin),
                1,
                std::slice::from_ref(&player),
                None,
                &mirror,
            ),
            Some("Ilse unlocks a door and goes through".into())
        );
    }

    /// A pace before each piece of the dev hall's furniture, out of every
    /// door's reach and nearer to it than to any other piece.
    const BEFORE_THE_SHELF: Vec3 = Vec3::new(182.85, 4.06, -456.3);
    const BEFORE_THE_CHEST: Vec3 = Vec3::new(176.6, 4.06, -456.3);
    const BEFORE_THE_DESK: Vec3 = Vec3::new(176.3, 4.06, -455.6);

    /// The piece the engine last said is in the player's reach, and the names
    /// of what lies in it, in order, or why they may not look.
    fn reached(app: &App) -> Option<(String, Result<Vec<String>, String>)> {
        let things = app.world().resource::<inventory_ui::PlayerThings>();
        things.here.as_ref().map(|here| {
            let names = here.contents.as_ref().map(|items| {
                let mut names: Vec<String> = items
                    .iter()
                    .map(|item| item.display_name.clone())
                    .collect();
                names.sort();
                names
            });
            (here.id.clone(), names.map_err(String::clone))
        })
    }

    /// Wait until the engine says the player reaches `piece` and finds `found`,
    /// named in order.
    fn reach(app: &mut App, piece: &str, found: Result<Vec<&str>, String>) {
        let wanted = Some((
            piece.to_string(),
            found.map(|names| names.into_iter().map(str::to_string).collect()),
        ));
        update_until(app, &format!("{wanted:?}"), |app| reached(app) == wanted);
        app.update();
    }

    /// The id of what lies in the piece in reach under `name`.
    fn lying(app: &App, name: &str) -> model::ItemId {
        let things = app.world().resource::<inventory_ui::PlayerThings>();
        let items = things.here.as_ref().and_then(|here| here.contents.as_ref().ok());
        let item = items
            .and_then(|items| items.iter().find(|item| item.display_name == name))
            .unwrap_or_else(|| panic!("no {name} in reach"));
        model::item_id_from_sim(&item.id)
    }

    fn focus_line(app: &App) -> String {
        app.world()
            .resource::<hud::SmartActorHudState>()
            .focus_hint
            .clone()
    }

    fn inventory_open(app: &App) -> bool {
        app.world().resource::<inventory_ui::InventoryUiState>().open
    }

    fn player_holds(app: &App, item: &model::ItemId) -> bool {
        let mirror = app.world().resource::<model::WorldMirror>();
        mirror
            .actor(&model::ActorId(PLAYER_ID.into()))
            .is_some_and(|player| player.holds.contains(item))
    }

    /// The dev pack's keeper, known to the player, standing still at her post
    /// in the hall. Returns her name.
    fn keeper_at_her_post(app: &mut App) -> String {
        let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
        let sim = engine.world_mut().expect("the engine is live");
        let keeper = cathedral_sim::ActorId::from_raw("p00ao");
        let player = sim.player_id().expect("one player").clone();
        sim.characters
            .get_mut(&player)
            .unwrap()
            .state
            .knows
            .insert(keeper.clone());
        let body = &mut sim.characters.get_mut(&keeper).expect("the keeper").state;
        body.position_m = cathedral_sim::Vec3::new(180.5, 4.06, -456.0);
        body.movement = None;
        sim.touch_public_state();
        sim.characters[&keeper].sheet.name.clone()
    }

    /// M6 acceptance 1 at the screen: before the shelf the focus line offers
    /// U, and U opens the I-screen on what lies there. Take brings the packet
    /// into the player's hand, told as their own act; Put in the shelf lays
    /// it back.
    #[test]
    fn the_shelf_opens_on_u_and_take_brings_the_packet_into_the_hand() {
        const PACKET: &str = "packet sealed with a red cross";
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        stand_player_at(&mut app, BEFORE_THE_SHELF, 0.0);
        reach(&mut app, "dev_shelf", Ok(vec!["letter to the hall", PACKET]));
        assert_eq!(focus_line(&app), "U: look in the shelf");

        // Nothing opens over the map, which has both hands and leaves the cursor where it is.
        let map = |app: &mut App, open| {
            app.insert_resource(crate::map::MapState { open, ..default() });
        };
        map(&mut app, true);
        tap_overlay_key(&mut app, KeyCode::KeyU);
        assert!(!inventory_open(&app));
        map(&mut app, false);
        tap_overlay_key(&mut app, KeyCode::KeyU);
        assert!(inventory_open(&app));
        let mut windows = app
            .world_mut()
            .query_filtered::<&CursorOptions, With<PrimaryWindow>>();
        let cursor = windows.single(app.world()).expect("one window").grab_mode;
        assert_eq!(cursor, CursorGrabMode::None, "the screen takes the cursor");
        app.update();
        assert!(texts(&mut app).contains(&"In the shelf".to_string()));

        let packet = lying(&app, PACKET);
        let tile = format!("Inv item: {PACKET} ({})", packet.0);
        click(&mut app, &tile);
        click(&mut app, "Inv action: Take");
        let took = "You take the packet sealed with a red cross from the shelf";
        update_until(&mut app, took, |app| toast(app).as_deref() == Some(took));
        update_until(&mut app, "the packet in hand", |app| player_holds(app, &packet));
        reach(&mut app, "dev_shelf", Ok(vec!["letter to the hall"]));

        click(&mut app, &tile);
        click(&mut app, "Inv action: Put in the shelf");
        let put = "You put the packet sealed with a red cross in the shelf";
        update_until(&mut app, put, |app| toast(app).as_deref() == Some(put));
        reach(&mut app, "dev_shelf", Ok(vec!["letter to the hall", PACKET]));
        assert!(!player_holds(&app, &packet));
    }

    /// M6 acceptance 3 at the screen. The keeper's chest is shut to the
    /// player, and U says why and H asks her leave. With it, U opens the chest
    /// and finds the deed, while the desk is refused as outside the leave. When
    /// the leave runs out while the player looks in the chest, the chest's
    /// section goes and the reason is the toast.
    #[test]
    fn leave_covers_the_chest_not_the_desk_and_runs_out() {
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        stand_player_at(&mut app, BEFORE_THE_DESK, 0.0);
        let keeper = keeper_at_her_post(&mut app);
        // The desk is never searched, so neither U's reason nor the focus
        // line sends the player to ask.
        reach(&mut app, "dev_desk", Err(format!("the desk is {keeper}'s")));
        assert_eq!(focus_line(&app), "U: look in the desk");

        stand_player_at(&mut app, BEFORE_THE_CHEST, 0.0);
        let ask_leave = format!("the chest is {keeper}'s; ask leave");
        reach(&mut app, "dev_chest", Err(ask_leave.clone()));
        assert_eq!(focus_line(&app), "U: look in the chest · H: ask leave");
        tap_overlay_key(&mut app, KeyCode::KeyU);
        assert!(!inventory_open(&app));
        assert_eq!(toast(&app), Some(ask_leave));

        tap_overlay_key(&mut app, KeyCode::KeyH);
        let given = format!("{keeper} gives you leave to search the chest until ");
        update_until(&mut app, "the leave", |app| {
            toast(app).is_some_and(|text| text.starts_with(&given))
        });
        reach(&mut app, "dev_chest", Ok(vec!["deed of the yard"]));
        assert_eq!(focus_line(&app), "U: look in the chest");
        tap_overlay_key(&mut app, KeyCode::KeyU);
        assert!(inventory_open(&app));
        app.update();
        assert!(texts(&mut app).contains(&"In the chest".to_string()));
        tap_overlay_key(&mut app, KeyCode::KeyI);
        assert!(!inventory_open(&app));

        let outside = "your leave covers the chest, not the desk".to_string();
        stand_player_at(&mut app, BEFORE_THE_DESK, 0.0);
        reach(&mut app, "dev_desk", Err(outside.clone()));
        tap_overlay_key(&mut app, KeyCode::KeyU);
        assert!(!inventory_open(&app));
        assert_eq!(toast(&app), Some(outside));

        stand_player_at(&mut app, BEFORE_THE_CHEST, 0.0);
        reach(&mut app, "dev_chest", Ok(vec!["deed of the yard"]));
        tap_overlay_key(&mut app, KeyCode::KeyU);
        app.update();
        assert!(texts(&mut app).contains(&"In the chest".to_string()));
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let now = sim.current_time.expect("the clock runs").game_days();
            for grant in &mut sim.things.grants {
                grant.until = now;
            }
        }
        let ran_out = "your leave to search the chest ran out at ";
        update_until(&mut app, "the run-out told", |app| {
            toast(app).is_some_and(|text| text.starts_with(ran_out))
        });
        app.update();
        assert!(inventory_open(&app), "the screen stays open on the carry");
        assert!(!texts(&mut app).contains(&"In the chest".to_string()));
        let (piece, found) = reached(&app).expect("the chest is still in reach");
        assert_eq!(piece, "dev_chest");
        assert!(found.is_err_and(|why| why.starts_with(ran_out)));
    }

    /// A load with the chest on show, from a slot saved before the leave was
    /// asked. The chest's section goes without a word of the leave, and the
    /// toast is the load's own confirmation.
    #[test]
    fn a_load_that_shuts_the_chest_on_show_tells_only_the_load() {
        let saves = test_saves_dir();
        let mut app = ready_dev_rooms_app_saving_to(saves.clone());
        stand_player_at(&mut app, BEFORE_THE_CHEST, 0.0);
        let keeper = keeper_at_her_post(&mut app);
        let ask_leave = format!("the chest is {keeper}'s; ask leave");
        reach(&mut app, "dev_chest", Err(ask_leave.clone()));
        save(&mut app, "no_leave");

        tap_overlay_key(&mut app, KeyCode::KeyH);
        let given = format!("{keeper} gives you leave to search the chest until ");
        update_until(&mut app, "the leave", |app| {
            toast(app).is_some_and(|text| text.starts_with(&given))
        });
        reach(&mut app, "dev_chest", Ok(vec!["deed of the yard"]));
        tap_overlay_key(&mut app, KeyCode::KeyU);
        app.update();
        assert!(texts(&mut app).contains(&"In the chest".to_string()));

        load(&mut app, "no_leave");
        for _ in 0..10 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        reach(&mut app, "dev_chest", Err(ask_leave));
        assert!(inventory_open(&app), "a load leaves the screen open");
        assert!(!texts(&mut app).contains(&"In the chest".to_string()));
        assert!(
            toast(&app).is_some_and(|text| text.starts_with("Loaded slot no_leave")),
            "{:?}",
            toast(&app)
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// M6 acceptance 4's visible half: the keeper's hand at the furniture is
    /// told to a player in earshot, as her act and where the thing went.
    #[test]
    fn a_keepers_put_is_toasted_with_its_place() {
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        stand_player_at(&mut app, BEFORE_THE_CHEST, 0.0);
        let keeper = keeper_at_her_post(&mut app);
        let keeper_id = model::ActorId("p00ao".into());
        update_until(&mut app, "the keeper known by name", |app| {
            app.world()
                .resource::<model::WorldMirror>()
                .actor(&keeper_id)
                .is_some_and(|actor| actor.name_for_player == keeper)
        });
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let her = cathedral_sim::ActorId::from_raw("p00ao");
            let packet = sim
                .things
                .placed
                .keys()
                .find(|id| sim.items[*id].kind.as_str() == "sealed_packet")
                .expect("the pack lays the packet on the shelf")
                .clone();
            let stand = |sim: &mut cathedral_sim::World, x: f64, z: f64| {
                sim.characters.get_mut(&her).unwrap().state.position_m =
                    cathedral_sim::Vec3::new(x, 4.06, z);
            };
            stand(sim, 182.85, -456.3);
            cathedral_sim::things::take(sim, &her, "dev_shelf", &packet).expect("within reach");
            stand(sim, 176.3, -455.6);
            cathedral_sim::things::put(sim, &her, &packet, "dev_desk").expect("her desk key fits");
        }
        let told = format!("{keeper} puts the packet sealed with a red cross in the desk");
        update_until(&mut app, &told, |app| toast(app).as_deref() == Some(told.as_str()));
    }

    /// U and H with no furniture in reach do nothing at all.
    #[test]
    fn u_with_nothing_in_reach_does_nothing() {
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        let pending = |app: &App| {
            app.world()
                .resource::<interaction::InteractionState>()
                .pending_count()
        };
        assert_eq!(reached(&app), None);
        let before = pending(&app);
        tap_overlay_key(&mut app, KeyCode::KeyU);
        tap_overlay_key(&mut app, KeyCode::KeyH);
        assert!(!inventory_open(&app));
        assert_eq!(pending(&app), before, "nothing was asked of the engine");
    }

    /// Lay the hall's things of `kinds` in the player's hands, as a search of
    /// the shelf and the chest would, and wait until the mirror shows them
    /// held. Returns their ids, in `kinds`' order.
    fn in_the_players_hands(app: &mut App, kinds: &[&str]) -> Vec<model::ItemId> {
        let ids = {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let player = sim.player_id().expect("one player").clone();
            let ids: Vec<model::ItemId> = kinds
                .iter()
                .map(|kind| {
                    let lying = sim
                        .things
                        .placed
                        .keys()
                        .find(|id| sim.items[*id].kind.as_str() == *kind)
                        .unwrap_or_else(|| panic!("the pack lays a {kind}"))
                        .clone();
                    let held = sim.take_out(&player, &lying).expect("into the hand");
                    model::item_id_from_sim(&held)
                })
                .collect();
            sim.touch_public_state();
            ids
        };
        update_until(app, "the things in hand", |app| {
            ids.iter().all(|id| player_holds(app, id))
        });
        ids
    }

    /// Whether the I-screen shows the read view, which stands in place of its
    /// sections.
    fn reading_shown(app: &mut App) -> bool {
        let world = app.world_mut();
        let mut reading =
            world.query_filtered::<&Node, With<inventory_ui::InventoryReadingRoot>>();
        let shown = reading.single(world).expect("the read view").display == Display::Flex;
        let mut sections =
            world.query_filtered::<&Node, With<inventory_ui::InventorySectionsRoot>>();
        let hidden = sections.single(world).expect("the sections").display == Display::None;
        assert_eq!(shown, hidden, "the read view stands in place of the sections");
        shown
    }

    fn reading_page(app: &mut App) -> Entity {
        let world = app.world_mut();
        let mut pages =
            world.query_filtered::<Entity, With<inventory_ui::InventoryReadingPage>>();
        pages.single(world).expect("the read view's page")
    }

    fn sim_game_days(app: &App) -> f64 {
        let engine = app.world().non_send::<local_engine::LocalEngine>();
        let sim = engine.world().expect("the engine is running");
        sim.current_time.expect("the clock runs").game_days()
    }

    /// Open the I-screen's menu on the carried `item` and press Read.
    fn read(app: &mut App, item: &model::ItemId) {
        let label = app
            .world()
            .resource::<model::WorldMirror>()
            .item(item)
            .expect("in hand")
            .name
            .clone();
        click(app, &format!("Inv item: {label} ({})", item.0));
        click(app, "Inv action: Read");
    }

    /// M6 acceptance 2 at the screen. The letter in the player's hand reads
    /// from its tile, its title and text in place of the sections, and the
    /// city's clock runs on while it is open (D05). Closed with I and opened
    /// again it is where it was left, and so it is after Back and Read, even
    /// when the page was moved in between. Put out of hand while on show, it
    /// gives way to the sections and the feedback line says so.
    #[test]
    fn a_letter_reads_while_the_clock_runs_and_reopens_at_its_place() {
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        let letter = in_the_players_hands(&mut app, &["letter"]).remove(0);
        update_until(&mut app, "the letter among the papers", |app| {
            app.world()
                .resource::<inventory_ui::PlayerThings>()
                .paper(&letter)
                .is_some()
        });
        let paper = app
            .world()
            .resource::<inventory_ui::PlayerThings>()
            .paper(&letter)
            .expect("the letter is a paper")
            .clone();
        assert!(paper.body.contains("\n\n"), "a letter of several paragraphs");
        tap_overlay_key(&mut app, KeyCode::KeyI);
        app.update();
        assert!(!reading_shown(&mut app));
        read(&mut app, &letter);
        assert!(reading_shown(&mut app));
        let shown = texts(&mut app);
        assert!(shown.contains(&paper.title), "{shown:?}");
        assert!(shown.contains(&paper.body));

        let opened_at = sim_game_days(&app);
        update_until(&mut app, "the clock to run on while the letter is read", |app| {
            sim_game_days(app) > opened_at
        });
        assert!(inventory_open(&app) && reading_shown(&mut app));

        let page = reading_page(&mut app);
        let place = |app: &App| app.world().get::<ScrollPosition>(page).unwrap().y;
        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 240.0;
        tap_overlay_key(&mut app, KeyCode::KeyI);
        assert!(!inventory_open(&app));
        assert_eq!(
            app.world()
                .resource::<inventory_ui::ReadPlaces>()
                .0
                .get(&letter),
            Some(&Vec2::new(0.0, 240.0))
        );
        tap_overlay_key(&mut app, KeyCode::KeyI);
        assert!(reading_shown(&mut app), "I opens the letter again");
        assert_eq!(place(&app), 240.0);

        click(&mut app, "Inv read: back");
        assert!(!reading_shown(&mut app));
        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 0.0;
        read(&mut app, &letter);
        assert!(reading_shown(&mut app));
        assert_eq!(place(&app), 240.0, "Read opens it where it was left");

        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let player = sim.player_id().expect("one player").clone();
            let item = cathedral_sim::ItemId::from_raw(letter.0.clone());
            sim.put_in(&player, &item, "dev_shelf")
                .expect("whole and free in hand");
            sim.touch_public_state();
        }
        let gone = format!("“{}” is no longer in your hands", paper.title);
        update_until(&mut app, &gone, |app| toast(app).as_deref() == Some(gone.as_str()));
        app.update();
        assert!(inventory_open(&app));
        assert!(!reading_shown(&mut app));
        let world = app.world_mut();
        let mut feedback =
            world.query_filtered::<&Text, With<inventory_ui::InventoryFeedbackText>>();
        assert_eq!(feedback.single(world).unwrap().0, gone);
    }

    /// U opens the I-screen on the piece it offers to look in, even with a
    /// paper left open when the screen was closed: the shelf's section shows,
    /// not the letter, and Read opens the letter again where it was left.
    #[test]
    fn u_shows_the_shelf_over_a_paper_left_open() {
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        let letter = in_the_players_hands(&mut app, &["letter"]).remove(0);
        update_until(&mut app, "the letter among the papers", |app| {
            app.world()
                .resource::<inventory_ui::PlayerThings>()
                .paper(&letter)
                .is_some()
        });
        tap_overlay_key(&mut app, KeyCode::KeyI);
        app.update();
        read(&mut app, &letter);
        assert!(reading_shown(&mut app));
        let page = reading_page(&mut app);
        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 240.0;
        tap_overlay_key(&mut app, KeyCode::KeyI);
        assert!(!inventory_open(&app));

        stand_player_at(&mut app, BEFORE_THE_SHELF, 0.0);
        reach(&mut app, "dev_shelf", Ok(vec!["packet sealed with a red cross"]));
        tap_overlay_key(&mut app, KeyCode::KeyU);
        assert!(inventory_open(&app));
        app.update();
        assert!(!reading_shown(&mut app), "U shows the shelf, not the letter");
        assert!(texts(&mut app).contains(&"In the shelf".to_string()));

        read(&mut app, &letter);
        assert!(reading_shown(&mut app));
        assert_eq!(app.world().get::<ScrollPosition>(page).unwrap().y, 240.0);
    }

    /// A load replaces the papers in the player's hands and forgets where any
    /// was read to (D06). The saved city's player held no paper and reached no
    /// furniture, so nothing of either is published again, and the letter
    /// that was open gives way to the sections without a word about it.
    #[test]
    fn a_load_forgets_the_papers_in_hand_and_where_they_were_read_to() {
        let saves = test_saves_dir();
        let mut app = ready_dev_rooms_app_saving_to(saves.clone());
        save(&mut app, "unread");
        let letter = in_the_players_hands(&mut app, &["letter"]).remove(0);
        update_until(&mut app, "the letter among the papers", |app| {
            app.world()
                .resource::<inventory_ui::PlayerThings>()
                .paper(&letter)
                .is_some()
        });
        tap_overlay_key(&mut app, KeyCode::KeyI);
        app.update();
        read(&mut app, &letter);
        let page = reading_page(&mut app);
        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 240.0;
        click(&mut app, "Inv read: back");
        read(&mut app, &letter);
        assert!(reading_shown(&mut app));
        assert!(
            !app.world()
                .resource::<inventory_ui::ReadPlaces>()
                .0
                .is_empty()
        );

        load(&mut app, "unread");
        app.update();
        for _ in 0..10 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            *app.world().resource::<inventory_ui::PlayerThings>(),
            inventory_ui::PlayerThings::default()
        );
        assert!(
            app.world()
                .resource::<inventory_ui::ReadPlaces>()
                .0
                .is_empty()
        );
        assert!(!reading_shown(&mut app));
        assert!(
            !toast(&app).is_some_and(|text| text.ends_with(" is no longer in your hands")),
            "{:?}",
            toast(&app)
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// The dev pack's examiner, who compares a letter with a deed.
    const EXAMINER: &str = "p009g";

    fn comparisons(app: &App) -> Vec<cathedral_sim::CaseExamination> {
        app.world()
            .resource::<case_ui::PlayerCase>()
            .examinations
            .clone()
    }

    /// Stand the examiner still at the player's elbow, under the crosshair,
    /// and press the Case tab's examine control until her comparison is under
    /// way. The round ticks before a poll's commands, so a walk it begins on
    /// that very poll refuses the ask as on the move: she is stood still and
    /// asked again. Returns her name.
    fn ask_the_examiner(app: &mut App) -> String {
        for _ in 0..5 {
            let name = stand_from(app, EXAMINER, 1.2);
            {
                let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
                let sim = engine.world_mut().expect("the engine is live");
                let her = cathedral_sim::ActorId::from_raw(EXAMINER);
                sim.characters.get_mut(&her).expect("in the city").state.movement = None;
            }
            face(app, Some(EXAMINER));
            click(app, "Case examine");
            update_until(app, "the answer to the ask", |app| {
                !requests(app)
                    .iter()
                    .any(|row| row.state == case_ui::RequestState::Pending)
            });
            let under_way = comparisons(app).iter().any(|comparison| {
                matches!(
                    comparison.state,
                    cathedral_sim::CaseExaminationState::UnderWay { .. }
                )
            });
            if under_way {
                return name;
            }
            let refusal = requests(app).last().map(|row| row.text.clone());
            assert!(
                refusal
                    .as_deref()
                    .is_some_and(|text| text.ends_with(" is on the move")),
                "{refusal:?}"
            );
        }
        panic!("the examiner never stood still to be asked");
    }

    /// M6 acceptance 5 at the screen. Asked from the Case tab with the letter
    /// and the deed in hand, the examiner's comparison is listed as taken up
    /// while it runs, and the granted request never reads as done. A step out
    /// of her reach breaks it off: the row and the toast say so and why, and
    /// no account comes of it. Asked again and let come to its end, cut short,
    /// it is listed as done and her account is under the hall's papers.
    #[test]
    fn the_case_tab_lists_a_finished_comparison_and_breaks_off_an_interrupted_one() {
        let compared = "the letter to the hall and the deed of the yard";
        let found = cathedral_sim::FactId::from_raw("dev.hall.hands_compared");
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        in_the_players_hands(&mut app, &["letter", "deed"]);
        update_until(&mut app, "the hall's papers", |app| matters(app).len() == 1);
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");

        let name = ask_the_examiner(&mut app);
        let under_way = format!("UNDER WAY — {name} is comparing {compared}; done at about ");
        update_until(&mut app, "the comparison under way", |app| {
            texts(app).iter().any(|text| text.starts_with(&under_way))
        });
        let shown = texts(&mut app);
        assert!(
            !shown
                .iter()
                .any(|text| text.starts_with("DONE") || text.starts_with("PENDING")),
            "{shown:?}"
        );

        stand_from(&mut app, EXAMINER, 30.0);
        let broken = format!("{name} stopped comparing {compared} at ");
        let why = ": you went out of each other's reach";
        let row = format!("BROKEN OFF — {broken}");
        update_until(&mut app, "the comparison broken off", |app| {
            texts(app)
                .iter()
                .any(|text| text.starts_with(&row) && text.ends_with(why))
        });
        assert!(
            toast(&app).is_some_and(|text| text.starts_with(&broken) && text.ends_with(why)),
            "{:?}",
            toast(&app)
        );
        assert!(
            matters(&app)[0].accounts.is_empty(),
            "a broken-off comparison finds nothing"
        );

        ask_the_examiner(&mut app);
        update_until(&mut app, "the comparison under way again", |app| {
            texts(app).iter().any(|text| text.starts_with(&under_way))
        });
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let now = sim.current_time.expect("the clock runs").game_days();
            for examination in &mut sim.things.examinations {
                if let cathedral_sim::things::Run::Compare { due, .. } = &mut examination.run {
                    *due = now;
                }
            }
        }
        update_until(&mut app, "her account", |app| {
            matters(app)[0]
                .accounts
                .iter()
                .any(|account| account.fact == found)
        });
        let account = matters(&app)[0].accounts[0].clone();
        assert_eq!(account.speaker_name, name);
        assert_eq!(account.register, "saw it themselves");
        let done = format!("DONE — {name} compared {compared} at ");
        update_until(&mut app, "the comparison done", |app| {
            texts(app).iter().any(|text| text.starts_with(&done))
        });
        let shown = texts(&mut app);
        assert!(shown.contains(&format!("“{}”", account.word)), "{shown:?}");
        assert_eq!(
            shown.iter().filter(|text| text.starts_with("DONE")).count(),
            1,
            "only the comparison reads done: {shown:?}"
        );
        assert!(!shown.iter().any(|text| text.starts_with(&row)), "{shown:?}");
        assert!(
            requests(&app)
                .iter()
                .all(|request| request.state != case_ui::RequestState::Done),
            "a granted request gives way and never reads done"
        );
    }

    /// M6 acceptance 4's warning, told from the Case tab. The examiner's
    /// account that the shelf is watched, picked, is told to the keeper under
    /// the crosshair: the row gives what was told, the keeper holds the
    /// warning from then on, and the pick stays picked. Told it again, she
    /// knows it already, and the row says so.
    #[test]
    fn case_tell_reaches_the_faced_keeper() {
        let warning = cathedral_sim::FactId::from_raw("dev.hall.shelf_watched");
        let keeper_id = cathedral_sim::ActorId::from_raw("p00ao");
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        stage_account(&mut app, EXAMINER, "dev.hall.shelf_watched");
        update_until(&mut app, "the warning in the player's notes", |app| {
            matters(app)
                .first()
                .is_some_and(|matter| !matter.accounts.is_empty())
        });
        let word = matters(&app)[0].accounts[0].word.clone();
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        click(&mut app, "Case tell: dev_hall_papers");
        assert_eq!(
            toast(&app).as_deref(),
            Some("Pick the accounts to tell first")
        );
        click(&mut app, "Case account: dev.hall.shelf_watched p009g");

        let keeper = keeper_at_her_post(&mut app);
        let she_holds = |app: &App| {
            let engine = app.world().non_send::<local_engine::LocalEngine>();
            let sim = engine.world().expect("the engine is running");
            cathedral_sim::knowledge::holds(sim, &keeper_id, &warning).is_some()
        };
        assert!(!she_holds(&app));
        stand_from(&mut app, "p00ao", 1.2);
        face(&mut app, Some("p00ao"));
        click(&mut app, "Case tell: dev_hall_papers");
        let told = format!("DONE — You tell {keeper}: \"{word}\"");
        update_until(&mut app, &told, |app| texts(app).contains(&told));
        assert!(she_holds(&app));
        assert_eq!(picks(&app), 1, "a telling keeps its picks");
        assert_eq!(marked(&mut app, " — PICKED"), 1);

        stand_from(&mut app, "p00ao", 1.2);
        face(&mut app, Some("p00ao"));
        click(&mut app, "Case tell: dev_hall_papers");
        let again = format!("BROKEN OFF — {keeper} knows that already");
        update_until(&mut app, &again, |app| texts(app).contains(&again));
        assert_eq!(picks(&app), 1);
    }

    /// The city with the rooms pack and the orders pack laid over it: the two
    /// handcart matters beside the hall's papers, and two agreements offered
    /// to the player.
    fn ready_dev_orders_app_saving_to(saves: std::path::PathBuf) -> App {
        ready(fake_plugin_app(
            saves,
            &["world/dev_rooms.json", "world/dev_orders.json"],
        ))
    }

    /// The matter whose full finding orders the singer taken.
    const HANDCART: &str = "The handcart gone from the weighbeam";
    const SINGER: &str = "p009h";
    /// The bench sergeant the orders pack posts at the Tallage.
    const SERGEANT: &str = "p009z";
    /// The payer of the orders pack's debt to the player.
    const MILLER: &str = "e7mil";

    fn case_orders(app: &App) -> Vec<cathedral_sim::CaseOrder> {
        app.world().resource::<case_ui::PlayerCase>().orders.clone()
    }

    fn case_agreements(app: &App) -> Vec<cathedral_sim::CaseAgreement> {
        app.world()
            .resource::<case_ui::PlayerCase>()
            .agreements
            .clone()
    }

    fn the_debt(app: &App) -> cathedral_sim::CaseAgreement {
        case_agreements(app)
            .into_iter()
            .find(|agreement| agreement.id == "dev_debt")
            .expect("the orders pack offers it")
    }

    /// Give the handcart matter's order as its full finding does, to a player
    /// who knows the singer it names, then take it out of every officer's
    /// hands: nothing the city does moves it on from there, so each later
    /// step is one the test logs or a custody record's. Returns its notice and
    /// the singer's name.
    fn stage_the_handcart_order(app: &mut App) -> (u64, String) {
        in_the_sim(app, |sim| {
            let singer = cathedral_sim::ActorId::from_raw(SINGER);
            let player = sim.player_id().expect("one player").clone();
            let me = &mut sim.characters.get_mut(&player).expect("the player").state;
            me.knows.insert(singer.clone());
            let index = sim
                .inquiries
                .iter()
                .position(|inquiry| inquiry.id == "dev_handcart")
                .expect("the orders pack");
            let today = sim.current_time.expect("the clock runs").game_days();
            cathedral_sim::orders::issue(sim, index, today).expect("the finding gives its order");
            let notice = sim
                .notices
                .live()
                .iter()
                .find(|notice| notice.from_finding())
                .expect("the order's notice")
                .id;
            let order = sim
                .notices
                .get_mut(notice)
                .and_then(|notice| notice.order.as_mut());
            order.expect("an order").received.clear();
            (notice, sim.characters[&singer].sheet.name.clone())
        })
    }

    /// Log `state` with `note` on the order `notice` carries, now.
    fn log_step(app: &mut App, notice: u64, state: cathedral_sim::orders::OrderState, note: &str) {
        in_the_sim(app, |sim| {
            let today = sim.current_time.expect("the clock runs").game_days();
            let order = sim
                .notices
                .get_mut(notice)
                .and_then(|notice| notice.order.as_mut());
            order.expect("an order").push(state, today, note.into());
        });
    }

    /// Wait for the Case tab to list the order's step `state` with `note`,
    /// and return the line: "SEARCHING — 08:00 on day 1 — not at the Tallage".
    fn shown_step(app: &mut App, state: cathedral_sim::orders::OrderState, note: &str) -> String {
        let (head, tail) = (format!("{} — ", state.label()), format!(" — {note}"));
        let mut line = None;
        update_until(app, note, |app| {
            line = texts(app)
                .into_iter()
                .find(|text| text.starts_with(&head) && text.ends_with(&tail));
            line.is_some()
        });
        line.expect("listed")
    }

    /// Run `edit` on the live sim.
    fn in_the_sim<T>(app: &mut App, edit: impl FnOnce(&mut cathedral_sim::World) -> T) -> T {
        let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
        edit(engine.world_mut().expect("the engine is live"))
    }

    /// M7 acceptance 1, at the screen: the status list shows each state of a
    /// finding's order as it happens. Every step is listed under its matter
    /// with the time it came, the ORDER line says where the order stands and
    /// who is carrying it out, each new step is toasted, and the request list
    /// carries it to DONE. The seizure, the commitment and the end of the
    /// hold are logged by the city itself, from the custody record.
    #[test]
    fn the_case_tab_lists_each_order_step_and_toasts_new_ones() {
        use cathedral_sim::orders::OrderState::*;
        let mut app = ready_dev_orders_app_saving_to(test_saves_dir());
        update_until(&mut app, "the matters", |app| matters(app).len() == 3);
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        let (notice, singer) = stage_the_handcart_order(&mut app);
        let toasted = |app: &App, step: &str| {
            toast(app).as_deref() == Some(format!("Order on {HANDCART}: {step}").as_str())
        };

        let issued = shown_step(&mut app, Issued, &format!("on the finding on {HANDCART}"));
        assert!(toasted(&app, &issued), "{:?}", toast(&app));
        let shown = texts(&mut app);
        assert!(
            shown.contains(&format!("ORDER against {singer} — ISSUED")),
            "{shown:?}"
        );
        let mut steps = vec![issued];
        for (state, note) in [
            (Received, "by word of mouth"),
            (Assigned, "sent after them"),
            (Searching, "The Tallage"),
            (Encountered, "seen near the Bell and Sluice yard"),
        ] {
            log_step(&mut app, notice, state, note);
            let step = shown_step(&mut app, state, note);
            assert!(toasted(&app, &step), "{step}: {:?}", toast(&app));
            steps.push(step);
        }

        // The sergeant takes her on the order, well away from the Stone House.
        let (gaol, sergeant) = in_the_sim(&mut app, |sim| {
            let (her, him) = (
                cathedral_sim::ActorId::from_raw(SINGER),
                cathedral_sim::ActorId::from_raw(SERGEANT),
            );
            let player = sim.player_id().expect("one player").clone();
            let me = &mut sim.characters.get_mut(&player).expect("the player").state;
            me.knows.insert(him.clone());
            for (who, x) in [(&her, 0.0), (&him, 1.2)] {
                let state = &mut sim.characters.get_mut(who).expect("in the city").state;
                state.position_m = cathedral_sim::Vec3::new(x, 0.91, 100.0);
                state.movement = None;
                state.intent = None;
            }
            let gaol = cathedral_sim::custody::stone_house(&sim.places).expect("the gaol");
            sim.custody
                .seize(her, him.clone(), Some(notice), gaol.clone(), 0.0);
            (gaol, sim.characters[&him].sheet.name.clone())
        });
        steps.push(shown_step(&mut app, Seized, "taken in charge"));
        let escorting = shown_step(&mut app, Escorting, &format!("to {}", gaol.name));
        assert!(toasted(&app, &escorting), "{:?}", toast(&app));
        let shown = texts(&mut app);
        let officer = format!("ORDER against {singer} — ESCORTING — {sergeant}");
        assert!(shown.contains(&officer), "{shown:?}");
        steps.push(escorting);

        // Inside, then let go before any review.
        in_the_sim(&mut app, |sim| {
            let her = cathedral_sim::ActorId::from_raw(SINGER);
            let state = &mut sim.characters.get_mut(&her).expect("in the city").state;
            state.position_m = gaol.point;
            state.movement = None;
            sim.custody.commit(&her, 0.0).expect("in charge");
        });
        let committed = shown_step(&mut app, Committed, &format!("held at {}", gaol.name));
        assert!(toasted(&app, &committed), "{:?}", toast(&app));
        steps.push(committed);
        in_the_sim(&mut app, |sim| {
            let her = cathedral_sim::ActorId::from_raw(SINGER);
            sim.custody.release(&her).expect("held");
        });
        let discharged = shown_step(&mut app, Discharged, "no longer held");
        assert!(toasted(&app, &discharged), "{:?}", toast(&app));

        let shown = texts(&mut app);
        let done = format!(
            "DONE — {HANDCART}: order against {singer} — DISCHARGED, {}",
            discharged
                .strip_prefix("DISCHARGED — ")
                .expect("a step line")
        );
        assert!(shown.contains(&done), "{shown:?}");
        let officer = format!("ORDER against {singer} — DISCHARGED — {sergeant}");
        assert!(shown.contains(&officer), "{shown:?}");
        steps.push(discharged);
        let at: Vec<usize> = steps
            .iter()
            .map(|step| {
                shown
                    .iter()
                    .position(|text| text == step)
                    .expect("still listed")
            })
            .collect();
        assert!(at.is_sorted(), "every step, oldest first: {shown:?}");
    }

    /// M7 acceptance 2, at the screen: each of D07's eight situations ends in
    /// a step of the order's log, and each is on the Case tab as it comes,
    /// under its matter and as the order's row in the request list, with the
    /// list's word for where it leaves the order. Each is staged as the one
    /// step the city logs for it; `orders_tests` and `rooms_tests` show the
    /// city logging them.
    #[test]
    fn every_d07_situation_shows_as_a_case_row() {
        use cathedral_sim::orders::OrderState::{Discharged, Searching, Suspended};
        let mut app = ready_dev_orders_app_saving_to(test_saves_dir());
        update_until(&mut app, "the matters", |app| matters(app).len() == 3);
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        let (notice, singer) = stage_the_handcart_order(&mut app);
        for (situation, state, note, row) in [
            (
                "absent",
                Suspended,
                "not found where the law knows to look; again at Lamplight",
                "PENDING",
            ),
            ("stale", Searching, "not at The Tallage", "UNDER WAY"),
            (
                "interrupted",
                Searching,
                "never reached The Tallage",
                "UNDER WAY",
            ),
            (
                "an escort interrupted",
                Suspended,
                "the escort came apart; again at Lamplight",
                "PENDING",
            ),
            (
                "locked",
                Searching,
                "through the inner door, under the order",
                "UNDER WAY",
            ),
            ("competing duty", Suspended, "called away", "PENDING"),
            (
                "no officer",
                Suspended,
                "every officer who has it is busy",
                "PENDING",
            ),
            (
                "already held",
                Suspended,
                "already held at The Stone House for another matter",
                "PENDING",
            ),
            (
                "recall",
                Suspended,
                "stood down: the order is recalled",
                "PENDING",
            ),
            ("recall", Discharged, "recalled", "DONE"),
        ] {
            log_step(&mut app, notice, state, note);
            let step = shown_step(&mut app, state, note);
            let when_and_note = step
                .strip_prefix(&format!("{} — ", state.label()))
                .expect("a step line");
            let row = format!(
                "{row} — {HANDCART}: order against {singer} — {}, {when_and_note}",
                state.label()
            );
            let shown = texts(&mut app);
            assert!(shown.contains(&row), "{situation}: {shown:?}");
            let order = format!("ORDER against {singer} — {}", state.label());
            assert!(shown.contains(&order), "{situation}: {shown:?}");
        }
    }

    /// M7 acceptance 5, at the screen, by the control. The miller's debt is
    /// offered under AGREEMENTS with a control to take it up. Out of his
    /// earshot it is refused in the city's own words. Beside him it is made:
    /// three of his sparks are put by, the row reads ACCEPTED and the control
    /// is gone. At its bell it is paid, the row reads DONE, and it is paid
    /// once.
    #[test]
    fn case_agree_reserves_and_the_row_turns_done_at_its_bell() {
        use cathedral_sim::agreements::AgreementState;
        let mut app = ready_dev_orders_app_saving_to(test_saves_dir());
        update_until(&mut app, "the agreements", |app| {
            case_agreements(app).len() == 2
        });
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        let miller = stand_from(&mut app, MILLER, 40.0);
        let line = format!(
            "{miller} pays you — three sparks paid at the Waning for a sack of grain carried up \
             to the mill from the river gate"
        );
        update_until(&mut app, "the miller by name", |app| {
            the_debt(app).line == line
        });
        let shown = texts(&mut app);
        assert!(shown.contains(&"AGREEMENTS".to_string()), "{shown:?}");
        assert!(shown.contains(&format!("PENDING — {line}")), "{shown:?}");

        click(&mut app, "Case agree: dev_debt");
        let refusal = format!("{miller} is not here to agree with");
        let broken_off = format!("BROKEN OFF — {refusal}");
        update_until(&mut app, "the refusal", |app| {
            texts(app).contains(&broken_off)
        });
        assert_eq!(toast(&app).as_deref(), Some(refusal.as_str()));
        assert_eq!(the_debt(&app).state, AgreementState::Offered);

        let player = cathedral_sim::ActorId::from_raw(PLAYER_ID);
        let purse = in_the_sim(&mut app, |sim| sim.wallet_sparks(&player));
        stand_from(&mut app, MILLER, 1.2);
        click(&mut app, "Case agree: dev_debt");
        update_until(&mut app, "the debt made", |app| {
            the_debt(app).state == AgreementState::Accepted
        });
        let (put_by, held_back, paid) = in_the_sim(&mut app, |sim| {
            let him = cathedral_sim::ActorId::from_raw(MILLER);
            let debt = sim
                .agreements
                .iter()
                .find(|agreement| agreement.id == "dev_debt")
                .expect("offered");
            let put_by: u32 = debt.reserved.iter().map(|(_, quantity)| quantity).sum();
            let held_back = sim.wallet_sparks(&him) - sim.spendable_sparks(&him);
            (put_by, held_back, sim.wallet_sparks(&player))
        });
        assert_eq!(put_by, 3);
        assert!(held_back >= 3, "nothing else can spend them: {held_back}");
        assert_eq!(paid, purse, "nothing is paid before its bell");
        app.update();
        let shown = texts(&mut app);
        assert!(shown.contains(&format!("ACCEPTED — {line}")), "{shown:?}");
        let controls: Vec<String> = {
            let world = app.world_mut();
            let mut names = world.query::<&Name>();
            names
                .iter(world)
                .map(|name| name.as_str().to_string())
                .filter(|name| name.starts_with("Case agree: "))
                .collect()
        };
        assert_eq!(controls, ["Case agree: dev_hush"], "the hush is still offered");
        assert_eq!(toast(&app), Some(format!("Agreement made: {line}")));
        let agreeing: Vec<_> = requests(&app)
            .into_iter()
            .filter(|row| row.state != case_ui::RequestState::Said)
            .map(|row| row.state)
            .collect();
        assert_eq!(
            agreeing,
            [case_ui::RequestState::BrokenOff],
            "only the refusal is listed: the request granted gives way to the agreement's own row"
        );

        // Its bell, the Waning, brought to now.
        in_the_sim(&mut app, |sim| {
            let now = sim.current_time.expect("the clock runs").game_days();
            let debt = sim
                .agreements
                .iter_mut()
                .find(|agreement| agreement.id == "dev_debt")
                .expect("offered");
            debt.due = Some(now);
        });
        let kept = format!("{line} — paid at the Waning");
        let done = format!("DONE — {kept}");
        update_until(&mut app, "the debt paid", |app| texts(app).contains(&done));
        assert_eq!(toast(&app), Some(format!("Agreement kept: {kept}")));
        for _ in 0..10 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            in_the_sim(&mut app, |sim| sim.wallet_sparks(&player)),
            purse + 3,
            "paid three, once"
        );
    }

    /// D06 at the screen: a load puts the saved order and the saved agreement
    /// back on the Case tab as they stood, and none of it is news. What the
    /// replaced city went on to do with them, the order discharged and the
    /// debt paid, goes with it.
    #[test]
    fn a_load_restores_order_and_agreement_rows_without_a_toast() {
        use cathedral_sim::agreements::AgreementState::{Accepted, Kept};
        use cathedral_sim::orders::OrderState::{Discharged, Searching};
        let saves = test_saves_dir();
        let mut app = ready_dev_orders_app_saving_to(saves.clone());
        update_until(&mut app, "the matters", |app| matters(app).len() == 3);
        let (notice, singer) = stage_the_handcart_order(&mut app);
        log_step(&mut app, notice, Searching, "The Tallage");
        stand_from(&mut app, MILLER, 1.2);
        in_the_sim(&mut app, |sim| {
            cathedral_sim::agreements::accept(sim, "dev_debt").expect("beside him")
        });
        let standing = |app: &App| {
            (
                case_orders(app).first().map(|order| order.state),
                case_agreements(app)
                    .iter()
                    .find(|agreement| agreement.id == "dev_debt")
                    .map(|agreement| agreement.state),
            )
        };
        update_until(&mut app, "the order and the debt", |app| {
            standing(app) == (Some(Searching), Some(Accepted))
        });
        save(&mut app, "ordered");

        log_step(&mut app, notice, Discharged, "recalled");
        in_the_sim(&mut app, |sim| {
            let now = sim.current_time.expect("the clock runs").game_days();
            let debt = sim
                .agreements
                .iter_mut()
                .find(|agreement| agreement.id == "dev_debt")
                .expect("offered");
            debt.due = Some(now);
        });
        update_until(&mut app, "the order discharged and the debt paid", |app| {
            standing(app) == (Some(Discharged), Some(Kept))
        });
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");

        load(&mut app, "ordered");
        update_until(&mut app, "the saved order and debt", |app| {
            standing(app) == (Some(Searching), Some(Accepted))
        });
        for _ in 0..5 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        let shown = texts(&mut app);
        let row = format!("UNDER WAY — {HANDCART}: order against {singer} — SEARCHING, ");
        assert!(
            shown
                .iter()
                .any(|text| text.starts_with(&row) && text.ends_with(" — The Tallage")),
            "{shown:?}"
        );
        let debt = format!("ACCEPTED — {}", the_debt(&app).line);
        assert!(shown.contains(&debt), "{shown:?}");
        assert!(
            !shown.iter().any(|text| text.starts_with("DONE — ")),
            "{shown:?}"
        );
        assert!(
            !toast(&app).is_some_and(|text| {
                text.starts_with("Order on") || text.starts_with("Agreement")
            }),
            "the saved record is no news: {:?}",
            toast(&app)
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// The rooms pack with the aftermath pack laid over it: the milk seller's
    /// agreements, the cheesemonger's favour and her north gallery door.
    fn ready_dev_aftermath_app() -> App {
        ready(fake_plugin_app(
            test_saves_dir(),
            &["world/dev_rooms.json", "world/dev_aftermath.json"],
        ))
    }

    /// The rooms pack's keeper, whose Lamplight errand carries the packet.
    const KEEPER: &str = "p00ao";
    /// Where `keeper_at_her_post` stands her, and the way to face her from
    /// before the shelf.
    const KEEPER_POST: Vec3 = Vec3::new(180.5, 4.06, -456.0);
    const FACING_THE_KEEPER: f32 = std::f32::consts::FRAC_PI_2;

    /// Where the host has the body of `actor`, once it has one.
    fn body_at(app: &mut App, actor: &str) -> Option<Vec3> {
        let world = app.world_mut();
        let mut bodies = world
            .query_filtered::<(&model::ActorId, &GlobalTransform), With<targeting::ActorTarget>>();
        bodies
            .iter(world)
            .find(|(id, _)| id.0 == actor)
            .map(|(_, at)| at.translation())
    }

    /// The last sample of the player's sight the host sent.
    fn sight_sent(app: &App) -> Option<cathedral_sim::things::Sighting> {
        let sent = &app.world().resource::<targeting::WatchSight>().0;
        sent.as_ref()
            .filter(|(actor, _)| actor.0 == KEEPER)
            .map(|(_, sighting)| *sighting)
    }

    /// Why a watch was broken off, if it was.
    fn broken_off(end: Option<cathedral_sim::things::End>) -> Option<String> {
        match end {
            Some(cathedral_sim::things::End::BrokenOff { why, .. }) => Some(why),
            _ => None,
        }
    }

    /// The sim's watch of the keeper: its last sample, and how the watch
    /// ended, if it has.
    fn the_watch(
        app: &App,
    ) -> (
        Option<cathedral_sim::things::Sighting>,
        Option<cathedral_sim::things::End>,
    ) {
        let engine = app.world().non_send::<local_engine::LocalEngine>();
        let things = &engine.world().expect("the engine is running").things;
        let watch = things.watch.as_ref().expect("a watch was begun");
        assert_eq!(watch.actor.as_str(), KEEPER);
        (
            things.sight.as_ref().map(|(_, sighting)| *sighting),
            watch.end.clone(),
        )
    }

    /// The keeper at her post with the packet in her hands, taken off the
    /// shelf by her errand while the player, a pace from the shelf and facing
    /// her, had her in sight, and the host has said so: the player's watch of
    /// her is under way. The errand is not due until Lamplight, so the round
    /// leaves her standing there with it. Returns her name.
    fn watching_the_keeper(app: &mut App) -> String {
        let name = keeper_at_her_post(app);
        stand_player_at(app, BEFORE_THE_SHELF, FACING_THE_KEEPER);
        update_until(app, "her body at her post", |app| {
            body_at(app, KEEPER).is_some_and(|at| (at - KEEPER_POST).with_y(0.0).length() < 0.1)
        });
        in_the_sim(app, |sim| {
            let keeper = cathedral_sim::ActorId::from_raw(KEEPER);
            sim.things.sight = Some((keeper.clone(), cathedral_sim::things::Sighting::Seen));
            cathedral_sim::things::errand_act(sim, &keeper);
            sim.touch_public_state();
        });
        update_until(app, "the keeper in sight", |app| {
            sight_sent(app) == Some(cathedral_sim::things::Sighting::Seen)
        });
        assert_eq!(the_watch(app), (Some(cathedral_sim::things::Sighting::Seen), None));
        name
    }

    /// M10 acceptance 3 at the host: a wall put up between the camera and the
    /// carrier is what the camera reports, and the engine breaks the watch
    /// off at once, saying so; the toast is the record's line for it.
    #[test]
    fn a_wall_between_camera_and_carrier_reports_walled() {
        use cathedral_sim::things::Sighting;
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        let keeper = watching_the_keeper(&mut app);
        let between = (BEFORE_THE_SHELF + KEEPER_POST) / 2.0;
        app.world_mut()
            .resource_mut::<crate::controller::CollisionWorld>()
            .add_box(between - Vec3::new(0.1, 2.0, 2.0), between + Vec3::new(0.1, 2.0, 2.0));
        update_until(&mut app, "the wall reported", |app| {
            sight_sent(app) == Some(Sighting::Walled)
        });
        let why = format!(
            "{keeper} passed behind a wall; the packet sealed with a red cross was out of sight \
             through that interval, so its identity is unverified"
        );
        update_until(&mut app, "the watch broken off", |app| {
            broken_off(the_watch(app).1).as_ref() == Some(&why)
        });
        let stopped =
            format!("You stopped watching {keeper} carry the packet sealed with a red cross at ");
        update_until(&mut app, "the break toasted", |app| {
            toast(app).is_some_and(|text| text.starts_with(&stopped) && text.ends_with(&why))
        });
    }

    /// A journal open over the city is looking away from it.
    #[test]
    fn an_open_journal_is_looking_away() {
        use cathedral_sim::things::Sighting;
        let mut app = ready_dev_rooms_app_saving_to(test_saves_dir());
        let keeper = watching_the_keeper(&mut app);
        // Said in the frame the journal opens; once the engine has broken the
        // watch off there is nobody to watch, and the sample is forgotten.
        tap_overlay_key(&mut app, journal_key());
        assert_eq!(sight_sent(&app), Some(Sighting::Away));
        let why = format!(
            "you lost sight of {keeper}; the packet sealed with a red cross was out of sight \
             through that interval, so its identity is unverified"
        );
        update_until(&mut app, "the watch broken off", |app| {
            broken_off(the_watch(app).1).as_ref() == Some(&why)
        });
    }

    /// D06 for the watch: saved while the carrier is in sight, the watch is
    /// still under way after a load, though the city it replaced lost sight
    /// of her. The host says nothing until the restored player and the
    /// restored body are where the save has them, so its first sample after
    /// the load is the one that sees her, and nothing breaks the watch first.
    #[test]
    fn a_load_mid_watch_keeps_the_watch() {
        use cathedral_sim::things::Sighting;
        let saves = test_saves_dir();
        let mut app = ready_dev_rooms_app_saving_to(saves.clone());
        watching_the_keeper(&mut app);
        save(&mut app, "watching");

        // In the city about to be replaced she steps behind the player.
        in_the_sim(&mut app, |sim| {
            let keeper = cathedral_sim::ActorId::from_raw(KEEPER);
            let behind = cathedral_sim::Vec3::new(183.8, 4.06, -456.3);
            sim.characters.get_mut(&keeper).expect("the keeper").state.position_m = behind;
            sim.touch_public_state();
        });
        update_until(&mut app, "the replaced city's watch lost", |app| {
            broken_off(the_watch(app).1).is_some()
        });

        load(&mut app, "watching");
        assert_eq!(
            the_watch(&app),
            (Some(Sighting::Seen), None),
            "the saved watch, still under way"
        );
        update_until(&mut app, "the first sample after the load", |app| {
            sight_sent(app).is_some()
        });
        for _ in 0..10 {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(sight_sent(&app), Some(Sighting::Seen));
        assert_eq!(
            the_watch(&app),
            (Some(Sighting::Seen), None),
            "no sample of the moment before the load broke it off"
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// M10 at the screen: each agreement on offer says when it would fall
    /// due, a favour is called in rather than agreed to, two of the cast are
    /// brought to one, and once made an agreement says when it is due and
    /// whether its payment is outstanding. Each matter says its lodging is
    /// sealed, and the one the hush withholds says lodging it breaks the
    /// player's agreement with its payer, whose terms are listed once. The
    /// player's watch is listed in the second person; an overlay
    /// over it breaks it off, which is toasted and listed.
    #[test]
    fn the_case_tab_shows_due_favour_seal_and_watch_rows() {
        use cathedral_sim::agreements::AgreementState::{Accepted, Offered, Unoffered};
        let mut app = ready_dev_aftermath_app();
        let (seller, cheesemonger, reviewer, today) = in_the_sim(&mut app, |sim| {
            let player = sim.player_id().expect("one player").clone();
            let ids = ["p008y", "p0091", "p009p"].map(cathedral_sim::ActorId::from_raw);
            let me = &mut sim.characters.get_mut(&player).expect("the player").state;
            me.knows.extend(ids.iter().cloned());
            let [seller, cheesemonger, reviewer] =
                ids.each_ref().map(|id| sim.characters[id].sheet.name.clone());
            let watched = sim
                .knowledge
                .key_of(&cathedral_sim::FactId::from_raw("dev.hall.shelf_watched"))
                .expect("the rooms pack's fact");
            let now = sim.current_time.expect("the clock runs");
            let telling = cathedral_sim::knowledge::Telling {
                from: Some(cathedral_sim::ActorId::from_raw("p009g")),
                hops: 1,
                heat: 1.0,
                view: Default::default(),
            };
            cathedral_sim::knowledge::learn(sim, &ids[0], watched, telling, Some(now.game_days()));
            // The favour waits for a finding's word; as if it had come.
            let favour = sim.agreements.iter_mut().find(|a| a.id == "dev_after_favour");
            favour.expect("the aftermath pack's favour").state = Offered;
            (seller, cheesemonger, reviewer, now.day)
        });
        update_until(&mut app, "the agreements on offer", |app| {
            case_agreements(app).len() == 3
        });
        assert!(
            in_the_sim(&mut app, |sim| sim
                .agreements
                .iter()
                .all(|agreement| agreement.state != Unoffered)),
            "telling the milk seller the yard is watched put hers on offer"
        );
        let waning = |day: i64| format!("the Waning, day {day}");
        let hush = format!(
            "{seller} pays you — two sparks paid now, and nothing about the light stone on the \
             milk board lodged with the First Seat, or told to anybody but the milk seller, \
             before the Waning"
        );
        let amends = format!(
            "{seller} pays {cheesemonger} — two sparks paid to the cheesemonger at the Waning for \
             the butter weighed short against a filed stone, and the milk seller owns to the stone"
        );
        let favour = format!(
            "{cheesemonger} pays you — one thing held out to the cheesemonger, carried up to the \
             shelf in the upper hall and set down there by the end of the Waning, once, for the \
             word put about against the light stone"
        );
        let offered = format!("Falls due at {} if agreed now", waning(today));
        let carried = format!("Carried by the end of {} if called in now", waning(today));

        // The watch, before the journal is open over it.
        let keeper = watching_the_keeper(&mut app);
        let watch = app.world().resource::<case_ui::PlayerCase>().watch.clone();
        let since = match watch.map(|watch| watch.state) {
            Some(cathedral_sim::CaseExaminationState::UnderWay { when }) => when,
            other => panic!("the watch is not under way: {other:?}"),
        };
        assert!(since.starts_with("carried from the shelf, watched since "), "{since}");
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        let stopped =
            format!("You stopped watching {keeper} carry the packet sealed with a red cross at ");
        update_until(&mut app, "the watch broken off by the journal", |app| {
            toast(app).is_some_and(|text| text.starts_with(&stopped))
        });
        let shown = texts(&mut app);
        let broken_row = format!("BROKEN OFF — {stopped}");
        assert!(
            shown.iter().any(|text| text.starts_with(&broken_row)),
            "{shown:?}"
        );
        assert!(shown.contains(&"AGREEMENTS".to_string()), "{shown:?}");
        for line in [&hush, &amends, &favour] {
            assert!(shown.contains(line), "{line} in {shown:?}");
        }
        assert_eq!(shown.iter().filter(|text| **text == offered).count(), 2, "{shown:?}");
        assert!(shown.contains(&carried), "{shown:?}");
        let sealed = format!("Lodged under seal: only {reviewer} reads it.");
        assert_eq!(shown.iter().filter(|text| **text == sealed).count(), 2, "{shown:?}");
        let controls = |app: &mut App| -> Vec<String> {
            let mut buttons = app.world_mut().query::<(&Name, &Children)>();
            let world = app.world();
            let mut controls: Vec<String> = buttons
                .iter(world)
                .filter(|(name, _)| name.as_str().starts_with("Case agree: "))
                .map(|(name, children)| {
                    let label = world.get::<Text>(children[0]).expect("a pill's label");
                    format!("{}: {}", name.as_str(), label.0)
                })
                .collect();
            controls.sort();
            controls
        };
        assert_eq!(
            controls(&mut app),
            [
                "Case agree: dev_after_amends: Bring them to agree",
                "Case agree: dev_after_favour: Call in this favour",
                "Case agree: dev_after_hush: Agree to this",
            ]
        );

        // Taken up beside the milk seller: the hush paid there and then, the
        // amends put by until the Waning.
        stand_from(&mut app, "p008y", 1.2);
        click(&mut app, "Case agree: dev_after_hush");
        click(&mut app, "Case agree: dev_after_amends");
        update_until(&mut app, "both made", |app| {
            case_agreements(app)
                .iter()
                .filter(|agreement| agreement.state == Accepted)
                .count()
                == 2
        });
        app.update();
        let shown = texts(&mut app);
        let due = format!("Due at {}", waning(today));
        let outstanding = format!("Due at {}; payment outstanding", waning(today));
        assert!(shown.contains(&due), "{shown:?}");
        assert!(shown.contains(&outstanding), "{shown:?}");
        let breaks = format!("Lodging this breaks your agreement with {seller}");
        assert_eq!(shown.iter().filter(|text| **text == breaks).count(), 1, "{shown:?}");
        assert_eq!(shown.iter().filter(|text| **text == hush).count(), 1, "{shown:?}");
        assert_eq!(
            controls(&mut app),
            ["Case agree: dev_after_favour: Call in this favour"]
        );
    }

    /// H at a door its owner gives leave to pass (M10): with no leave, the
    /// focus line offers H, the door refuses to open and says whose it is; H
    /// with its owner out of earshot says so; with her beside the player, H
    /// gives the leave, the door opens and H is offered no more.
    #[test]
    fn h_at_an_owned_door_asks_leave() {
        use cathedral_sim::rooms::DoorState::{Closed, Open};
        let mut app = ready_dev_aftermath_app();
        let rooms = cathedral_sim::rooms::Rooms::parse(cathedral_sim::rooms::ROOMS_JSON)
            .expect("rooms.json parses");
        let gallery = rooms
            .nodes
            .iter()
            .find(|node| node.id == "gallery_b")
            .expect("a rooms.json node")
            .at;
        let owner = in_the_sim(&mut app, |sim| {
            let player = sim.player_id().expect("one player").clone();
            let her = cathedral_sim::ActorId::from_raw("p0091");
            sim.things
                .grants
                .retain(|grant| !(grant.to == player && grant.scope == "dev_door_b"));
            let me = &mut sim.characters.get_mut(&player).expect("the player").state;
            me.knows.insert(her.clone());
            sim.characters[&her].sheet.name.clone()
        });
        stand_player_at(&mut app, gallery.as_vec3(), 0.0);
        assert_eq!(reached(&app), None, "no piece of furniture is in reach");
        assert_eq!(mirrored_doors(&app)[1], Closed);
        update_until(&mut app, "the focus line offering H", |app| {
            focus_line(&*app).contains("O: open the north gallery door · H: ask leave")
        });

        tap_overlay_key(&mut app, KeyCode::KeyO);
        let refused = format!("the north gallery door is {owner}'s; ask leave");
        update_until(&mut app, "the door refused", |app| {
            toast(app).as_deref() == Some(refused.as_str())
        });
        tap_overlay_key(&mut app, KeyCode::KeyH);
        let away = format!("{owner} is not here to ask");
        update_until(&mut app, "her absence", |app| {
            toast(app).as_deref() == Some(away.as_str())
        });
        assert_eq!(mirrored_doors(&app)[1], Closed);

        in_the_sim(&mut app, |sim| {
            let her = cathedral_sim::ActorId::from_raw("p0091");
            let body = &mut sim.characters.get_mut(&her).expect("the owner").state;
            body.position_m = gallery - cathedral_sim::Vec3::X;
            body.movement = None;
            sim.touch_public_state();
        });
        tap_overlay_key(&mut app, KeyCode::KeyH);
        let given = format!("{owner} gives you leave to pass the north gallery door until ");
        update_until(&mut app, "the leave", |app| {
            toast(app).is_some_and(|text| text.starts_with(&given))
        });
        tap_overlay_key(&mut app, KeyCode::KeyO);
        update_until(&mut app, "the door open", |app| mirrored_doors(app)[1] == Open);
        update_until(&mut app, "the focus line with leave", |app| {
            let line = focus_line(&*app);
            line.contains("O: close the north gallery door") && !line.contains("H: ask leave")
        });
    }

    /// Leave its owner has withdrawn is not to be had by asking (M11): at the
    /// door the focus line keeps O and stops offering H, and H, pressed
    /// anyway, says she has withdrawn it.
    #[test]
    fn a_withdrawn_leave_offers_no_h() {
        let mut app = ready_dev_aftermath_app();
        let rooms = cathedral_sim::rooms::Rooms::parse(cathedral_sim::rooms::ROOMS_JSON)
            .expect("rooms.json parses");
        let gallery = rooms
            .nodes
            .iter()
            .find(|node| node.id == "gallery_b")
            .expect("a rooms.json node")
            .at;
        let owner = in_the_sim(&mut app, |sim| {
            let player = sim.player_id().expect("one player").clone();
            let her = cathedral_sim::ActorId::from_raw("p0091");
            sim.things
                .grants
                .retain(|grant| !(grant.to == player && grant.scope == "dev_door_b"));
            let me = &mut sim.characters.get_mut(&player).expect("the player").state;
            me.knows.insert(her.clone());
            sim.characters[&her].sheet.name.clone()
        });
        stand_player_at(&mut app, gallery.as_vec3(), 0.0);
        update_until(&mut app, "the focus line offering H", |app| {
            focus_line(&*app).contains("O: open the north gallery door · H: ask leave")
        });

        in_the_sim(&mut app, |sim| {
            let player = sim.player_id().expect("one player").clone();
            let now = sim.current_time.expect("a clock").game_days();
            sim.things.grants.push(cathedral_sim::things::Grant {
                to: player,
                scope: "dev_door_b".to_string(),
                until: now,
                withdrawn: true,
            });
        });
        update_until(&mut app, "the focus line without H", |app| {
            let line = focus_line(&*app);
            line.contains("O: open the north gallery door") && !line.contains("H: ask leave")
        });
        tap_overlay_key(&mut app, KeyCode::KeyH);
        let withdrawn =
            format!("{owner} has withdrawn leave for you to pass the north gallery door, since ");
        update_until(&mut app, "the withdrawn refusal", |app| {
            toast(app).is_some_and(|text| text.starts_with(&withdrawn))
        });
    }

    /// M9 and M10 at the screen: the shipped case opens with its nine matters
    /// on the Case tab, and with the carter's hold among the orders, committed
    /// at the toll-house until the day of its review.
    #[test]
    fn the_shipped_case_opens_with_nine_matters_and_the_carter_held() {
        use cathedral_sim::orders::OrderState::{Committed, Issued};
        let mut app = ready(fake_plugin_app(test_saves_dir(), &["world/alibi_in_stone.json"]));
        update_until(&mut app, "the matters", |app| matters(app).len() == 9);
        let ids: Vec<String> = matters(&app).into_iter().map(|matter| matter.id).collect();
        assert_eq!(
            ids,
            [
                "alibi.hold",
                "alibi.cleared",
                "alibi.assault",
                "alibi.theft",
                "alibi.recovered",
                "alibi.wallet",
                "alibi.desk",
                "alibi.admitted",
                "alibi.handled",
            ]
        );
        let orders = case_orders(&app);
        let [hold] = orders.as_slice() else {
            panic!("one order, the hold: {orders:?}");
        };
        assert_eq!((hold.inquiry.as_str(), hold.state), ("alibi.hold", Committed));
        let states: Vec<_> = hold.steps.iter().map(|(state, _)| *state).collect();
        assert_eq!(states, [Issued, Committed]);
        // The fake host opens on day 0, so the Waning after the opening is
        // day 1's.
        let (_, held) = &hold.steps[1];
        assert!(
            held.ends_with(" — held at Tallage toll-house until the Waning, day 1"),
            "{held}"
        );

        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        let shown = texts(&mut app);
        for line in [
            format!("ORDER against {} — COMMITTED", hold.subject),
            format!("COMMITTED — {held}"),
            format!(
                "ACCEPTED — {}: order against {} — COMMITTED, {held}",
                hold.title, hold.subject
            ),
        ] {
            assert!(shown.contains(&line), "{line}: {shown:?}");
        }
    }

    /// The history pack's candles matter, which names a search of the desk.
    const CANDLES: &str = "dev_findings_candles";

    fn candles(app: &App) -> cathedral_sim::CaseInquiry {
        matters(app)
            .into_iter()
            .find(|matter| matter.id == CANDLES)
            .expect("the history pack")
    }

    /// M9 at the screen: a full finding that names a search shows the leave it
    /// gives the player under the matter, until when, and when it ran out.
    /// Asked about the matter under that leave, the desk's owner hands over its
    /// key, and the toast names it. A load puts the row back as the saved city
    /// had it, and the key back in her hands.
    #[test]
    fn a_finding_shows_its_leave_and_an_ask_under_it_hands_over_the_key() {
        let saves = test_saves_dir();
        let mut app = ready(fake_plugin_app(
            saves.clone(),
            &["world/dev_rooms.json", "world/dev_findings.json"],
        ));
        update_until(&mut app, "the candles matter", |app| {
            matters(app).iter().any(|matter| matter.id == CANDLES)
        });
        // The keeper's account of the slate, as the player has it once they
        // have lodged it, at her shoulder in the hall.
        let keeper = keeper_at_her_post(&mut app);
        stage_account(&mut app, "p00ao", "dev.findings.slate_count");
        update_until(&mut app, "her account", |app| !candles(app).accounts.is_empty());
        assert_eq!(candles(&app).warrant, None, "nothing is found yet");

        let (key, key_name, until_day) = in_the_sim(&mut app, |sim| {
            let held = sim.current_time.expect("the clock runs");
            let index = sim
                .inquiries
                .iter()
                .position(|inquiry| inquiry.id == CANDLES)
                .expect("the history pack");
            sim.inquiries[index].finding = Some(cathedral_sim::inquiry::Finding {
                held,
                accounts: 3,
                sources: 2,
                missing: Vec::new(),
            });
            let key = sim
                .usable_key(&cathedral_sim::ActorId::from_raw("p00ao"), "desk")
                .expect("the keeper holds the desk key");
            let name = sim.item_catalog.display_name(&sim.items[&key]);
            (model::item_id_from_sim(&key), name, held.day + 3)
        });
        update_until(&mut app, "the leave", |app| candles(app).warrant.is_some());
        let warrant = candles(&app).warrant.expect("the leave");
        assert_eq!(warrant.what, "the desk");
        assert!(warrant.live);
        assert!(warrant.until.ends_with(&format!(" on day {until_day}")), "{warrant:?}");
        let row = format!("LEAVE ON THE FINDING — the desk, until {}", warrant.until);
        tap_overlay_key(&mut app, journal_key());
        click(&mut app, "Journal tab: Case");
        update_until(&mut app, "the leave on the Case tab", |app| texts(app).contains(&row));
        save(&mut app, "found");

        face(&mut app, Some("p00ao"));
        click(&mut app, &format!("Case ask: {CANDLES}"));
        let took = format!("You take the {key_name} from {keeper}");
        update_until(&mut app, &took, |app| toast(app).as_deref() == Some(took.as_str()));
        update_until(&mut app, "the key in hand", |app| player_holds(app, &key));
        let handed = format!(", and hands you the {key_name}");
        update_until(&mut app, "the answer in the request list", |app| {
            texts(app)
                .iter()
                .any(|text| text.starts_with("DONE — ") && text.ends_with(&handed))
        });

        // Here the leave runs out: a search of no hours ends as it was found,
        // three days before the leave the save holds.
        in_the_sim(&mut app, |sim| {
            let matter = sim.inquiries.iter_mut().find(|inquiry| inquiry.id == CANDLES);
            let search = matter.and_then(|inquiry| inquiry.search.as_mut());
            search.expect("the desk's search").hours = 0.0;
        });
        let found_at = warrant.until.replace(
            &format!(" on day {until_day}"),
            &format!(" on day {}", until_day - 3),
        );
        let ran_out = format!("LEAVE ON THE FINDING — the desk, ran out at {found_at}");
        update_until(&mut app, "the leave run out", |app| texts(app).contains(&ran_out));

        load(&mut app, "found");
        update_until(&mut app, "the saved leave", |app| {
            candles(app).warrant == Some(warrant.clone())
        });
        update_until(&mut app, "the saved row", |app| texts(app).contains(&row));
        assert!(!player_holds(&app, &key), "the key is back in her hands");
        assert!(
            !toast(&app).is_some_and(|text| {
                text.starts_with("New account") || text.starts_with("The review")
            }),
            "the saved record is no news: {:?}",
            toast(&app)
        );
        let _ = std::fs::remove_dir_all(&saves);
    }

    /// M4 acceptance 8, at the screen: a case pack naming somebody this city
    /// lacks is refused before the cast comes online, and the HUD gives the
    /// loader's own reason.
    #[test]
    fn a_refused_case_pack_leaves_the_cast_offline_with_the_loaders_reason() {
        let dir = test_saves_dir();
        std::fs::create_dir_all(&dir).expect("writable");
        let pack = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/world/dev_cases.json"
        ))
        .expect("the dev pack")
        .replace("bn9et", "zz999");
        // An absolute path stands in for one under `assets/`: joined to the
        // asset directory it is still itself.
        let path = dir.join("unknown_reviewer.json");
        std::fs::write(&path, pack).expect("writable");
        let mut app = fake_plugin_app(dir.clone(), &[path.to_str().expect("a utf-8 path")]);
        update_until(&mut app, "the refusal", |app| {
            app.world().resource::<hud::SmartActorHudState>().connection
                == hud::ConnectionUiState::Offline
        });
        app.update();
        assert!(!app.world().resource::<SmartActorRuntime>().ready);
        let world = app.world_mut();
        let mut lines = world.query_filtered::<&Text, With<hud::ConnectionDetailText>>();
        let detail = &lines.single(world).expect("the HUD's status line").0;
        assert!(
            detail.contains(
                "case pack refused: inquiries[0].reviewer 'zz999' is not a person in this world"
            ),
            "{detail}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_ordinary_poll_leaves_the_journal_unflagged() {
        #[derive(Resource, Default)]
        struct FlaggedFrames {
            frames: u32,
            journal: u32,
        }
        fn count_flags(journal: Res<journal_ui::PlayerJournal>, mut counts: ResMut<FlaggedFrames>) {
            counts.frames += 1;
            counts.journal += u32::from(journal.is_changed());
        }
        let mut app = ready_fake_plugin_app();
        app.init_resource::<FlaggedFrames>()
            .add_systems(Last, count_flags);
        for _ in 0..30 {
            app.update();
            thread::sleep(Duration::from_millis(2));
        }
        let counts = app.world().resource::<FlaggedFrames>();
        assert_eq!(counts.frames, 30);
        assert!(
            counts.journal < counts.frames,
            "ordinary messages flagged the journal on all {} frames",
            counts.frames
        );
    }

    #[test]
    fn the_journal_and_the_map_refuse_to_open_over_each_other() {
        let mut app = ready_fake_plugin_app();
        crate::map::add_overlay_input_for_tests(&mut app);
        app.update();
        let j = journal_key();
        tap_overlay_key(&mut app, j);
        assert!(app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, KeyCode::KeyM);
        assert!(
            !app.world()
                .resource::<crate::map::MapState>()
                .open
        );
        tap_overlay_key(&mut app, KeyCode::KeyI);
        assert!(!app.world().resource::<InventoryUiState>().open);
        tap_overlay_key(&mut app, KeyCode::Enter);
        assert!(!app.world().resource::<chat::ChatInputState>().open);
        assert!(app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, j);
        {
            let world = app.world_mut();
            let mut cursors = world.query_filtered::<&CursorOptions, With<PrimaryWindow>>();
            let cursor = cursors.single(world).unwrap();
            assert_eq!(cursor.grab_mode, CursorGrabMode::Locked);
            assert!(!cursor.visible);
        }
        tap_overlay_key(&mut app, KeyCode::KeyM);
        assert!(
            app.world()
                .resource::<crate::map::MapState>()
                .open
        );
        tap_overlay_key(&mut app, j);
        assert!(!app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, KeyCode::KeyM);
        tap_overlay_key(&mut app, KeyCode::KeyI);
        assert!(app.world().resource::<InventoryUiState>().open);
        tap_overlay_key(&mut app, j);
        assert!(!app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, KeyCode::KeyI);
        tap_overlay_key(&mut app, KeyCode::Enter);
        assert!(app.world().resource::<chat::ChatInputState>().open);
        tap_overlay_key(&mut app, j);
        assert!(!app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<chat::ChatInputState>().open);
        tap_overlay_key(&mut app, j);
        assert!(app.world().resource::<JournalUiState>().open);
        // Settings owns Esc and takes over the journal's pointer in one frame.
        tap_overlay_key(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<ConfigMenuState>().open);
        assert!(!app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, j);
        assert!(!app.world().resource::<JournalUiState>().open);
        tap_overlay_key(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<ConfigMenuState>().open);
        tap_overlay_key(&mut app, j);
        let world = app.world_mut();
        let mut buttons =
            world.query_filtered::<&mut Interaction, With<journal_ui::JournalCloseButton>>();
        *buttons.single_mut(world).unwrap() = Interaction::Pressed;
        app.update();
        assert!(!app.world().resource::<JournalUiState>().open);
        let world = app.world_mut();
        let mut cursors = world.query_filtered::<&CursorOptions, With<PrimaryWindow>>();
        assert_eq!(
            cursors.single(world).unwrap().grab_mode,
            CursorGrabMode::Locked
        );
    }

    /// D05, the city never pauses: every overlay that takes the keyboard stops
    /// only the player's own feet. The engine is pumped regardless, so the clock
    /// the sun and the HUD read keeps turning and the cast keeps walking while
    /// the player reads, types, rummages, studies the map or sits in settings.
    #[test]
    fn the_city_keeps_running_under_every_input_capturing_overlay() {
        use std::collections::HashMap;

        type IsOpen = fn(&World) -> bool;

        fn run_for(app: &mut App, seconds: f64) {
            let until = std::time::Instant::now() + Duration::from_secs_f64(seconds);
            while std::time::Instant::now() < until {
                app.update();
                thread::sleep(Duration::from_millis(5));
            }
        }

        /// The published game time in days, and every walker's latest pose.
        fn published(app: &App) -> (f64, HashMap<model::ActorId, Vec3>) {
            let clock = app.world().resource::<WorldClockState>();
            let walkers = app
                .world()
                .resource::<model::MovementInbox>()
                .0
                .iter()
                .map(|(id, sample)| (id.clone(), sample.position))
                .collect();
            (clock.day as f64 + clock.fraction, walkers)
        }

        let mut app = ready_fake_plugin_app();
        crate::map::add_overlay_input_for_tests(&mut app);
        // A Bellday Dayspring: somebody is on their way somewhere.
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while std::time::Instant::now() < deadline
            && app.world().resource::<model::MovementInbox>().0.is_empty()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            !app.world().resource::<model::MovementInbox>().0.is_empty(),
            "fixture problem, not a D05 regression: nobody in the test city walked \
             within 10 s, so there is no walker to watch under the overlays"
        );

        let overlays: [(&str, KeyCode, KeyCode, IsOpen); 5] = [
            ("journal", journal_key(), journal_key(), |world: &World| {
                world.resource::<JournalUiState>().open
            }),
            ("chat", KeyCode::Enter, KeyCode::Escape, |world: &World| {
                world.resource::<chat::ChatInputState>().open
            }),
            ("inventory", KeyCode::KeyI, KeyCode::KeyI, |world: &World| {
                world.resource::<InventoryUiState>().open
            }),
            ("map", KeyCode::KeyM, KeyCode::KeyM, |world: &World| {
                world.resource::<crate::map::MapState>().open
            }),
            ("settings", KeyCode::Escape, KeyCode::Escape, |world: &World| {
                world.resource::<ConfigMenuState>().open
            }),
        ];
        for (name, open, close, is_open) in overlays {
            tap_overlay_key(&mut app, open);
            assert!(is_open(app.world()), "the {name} did not open");
            let (clock_before, walkers_before) = published(&app);
            run_for(&mut app, 0.6);
            assert!(is_open(app.world()), "the {name} closed on its own");
            let (clock_after, walkers_after) = published(&app);
            assert!(
                clock_after > clock_before,
                "the clock stood still under the {name}: {clock_before} -> {clock_after}"
            );
            assert!(
                walkers_after
                    .iter()
                    .any(|(id, at)| walkers_before.get(id).is_some_and(|before| before != at)),
                "nobody walked while the {name} was open ({} walkers before, {} after)",
                walkers_before.len(),
                walkers_after.len(),
            );
            tap_overlay_key(&mut app, close);
            assert!(!is_open(app.world()), "the {name} did not close");
        }
    }

    /// The key that changes the picture's style (`crate::art_style`) belongs to whichever
    /// overlay is open, and to the chat box, which takes ö and Ö as letters. A press that an
    /// overlay had is not made up for when it closes.
    #[test]
    fn no_overlay_and_no_word_in_the_chat_changes_the_style() {
        use crate::art_style::{ArtStyle, ArtStylePlugin};
        use bevy::{
            core_pipeline::tonemapping::Tonemapping,
            input::keyboard::{Key, KeyboardInput},
        };

        fn style(app: &mut App) -> (ArtStyle, Tonemapping) {
            let world = app.world_mut();
            let mut cameras = world.query::<(&ArtStyle, &Tonemapping)>();
            let (style, tone) = cameras.single(world).unwrap();
            (*style, *tone)
        }
        let original = (ArtStyle::Original, Tonemapping::AcesFitted);

        let mut app = ready_fake_plugin_app();
        crate::map::add_overlay_input_for_tests(&mut app);
        app.add_message::<KeyboardInput>()
            .add_plugins(ArtStylePlugin);
        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<crate::controller::PlayerCamera>>()
            .single(world)
            .unwrap();
        world.entity_mut(camera).insert(original);
        app.update();

        for (name, open, close) in [
            ("journal", journal_key(), journal_key()),
            ("chat", KeyCode::Enter, KeyCode::Escape),
            ("inventory", KeyCode::KeyI, KeyCode::KeyI),
            ("settings", KeyCode::Escape, KeyCode::Escape),
        ] {
            tap_overlay_key(&mut app, open);
            tap_overlay_key(&mut app, KeyCode::Semicolon);
            assert_eq!(style(&mut app), original, "Ö under the {name}");
            tap_overlay_key(&mut app, close);
            app.update();
            assert_eq!(style(&mut app), original, "Ö after the {name}");
        }

        let window = {
            let world = app.world_mut();
            let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
            windows.single(world).unwrap()
        };
        tap_overlay_key(&mut app, KeyCode::Enter);
        for letter in "öl Örebro".chars() {
            let key_code = match letter {
                'ö' | 'Ö' => KeyCode::Semicolon,
                _ => KeyCode::KeyL,
            };
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(letter.to_string().into()),
                state: bevy::input::ButtonState::Pressed,
                text: Some(letter.to_string().into()),
                repeat: false,
                window,
            });
            tap_overlay_key(&mut app, key_code);
        }
        let typed = {
            let world = app.world_mut();
            let mut lines = world.query_filtered::<&TextSpan, With<chat::ChatBeforeCursorSpan>>();
            lines.single(world).unwrap().0.clone()
        };
        assert_eq!(typed, "öl Örebro");
        assert_eq!(style(&mut app), original);
        tap_overlay_key(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<chat::ChatInputState>().open);
        assert_eq!(style(&mut app), original);

        // And with everything shut it is the player's again, one step for a press.
        tap_overlay_key(&mut app, KeyCode::Semicolon);
        assert_eq!(style(&mut app), (ArtStyle::Limewash, Tonemapping::Reinhard));
    }

    #[test]
    fn a_word_the_player_started_puts_the_stake_line_on_the_hud() {
        let mut app = ready_fake_plugin_app();
        {
            let world = app.world_mut();
            let mut lines = world.query_filtered::<&Node, With<hud::JournalStandingText>>();
            assert_eq!(lines.single(world).unwrap().display, Display::None);
        }
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugRaiseWord {
                who: "Ilse".into(),
                topic: "bed".into(),
                said: "the reeve wife was at the Bellstand after curfew".into(),
            })
            .expect("the command queue has room");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline
            && app
                .world()
                .resource::<hud::SmartActorHudState>()
                .journal_standing_text()
                .is_empty()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        let text = app
            .world()
            .resource::<hud::SmartActorHudState>()
            .journal_standing_text()
            .to_string();
        assert!(text.contains("A WORD OF YOURS IS GOING ROUND"), "{text:?}");
        let world = app.world_mut();
        let mut lines = world.query_filtered::<(&Text, &Node), With<hud::JournalStandingText>>();
        let (shown, node) = lines.single(world).unwrap();
        assert_eq!(shown.0, text);
        assert_eq!(node.display, Display::Flex);
    }

    /// The rejection notice through the real plugin: Ilse holds her coin out to
    /// the player, the player walks off up the street, and the HUD says in its
    /// own slot why the coin never changed hands. The sim's half of this is
    /// `engine_tests::walking_out_of_earshot_lapses_the_offer_and_tells_the_host_why`;
    /// this is the wire from that event to the words on screen.
    #[test]
    fn walking_away_from_an_offer_puts_the_reason_and_its_cause_on_the_hud() {
        let mut app = ready_fake_plugin_app();
        let ilse = cathedral_sim::ActorId::from_raw("k0fb1");
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            // Beside the player, so the offer is inside the 4 m it needs. Where
            // her round has her standing varies with the hour.
            sim.characters
                .get_mut(&ilse)
                .expect("Ilse is in the seeded cast")
                .state
                .position_m = cathedral_sim::Vec3::new(1.0, 0.91, 111.0);
            cathedral_sim::apply_action(
                sim,
                &ilse,
                "offer_item",
                &serde_json::json!({"item_id": "c0prs", "target": "player"}),
            )
            .expect("Ilse holds her coin out to the player");
        }

        // The card first: what the player is walking away from.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline
            && app
                .world()
                .resource::<hud::SmartActorHudState>()
                .offer_card
                .is_empty()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            app.world()
                .resource::<hud::SmartActorHudState>()
                .offer_card
                .contains("offers you"),
            "the offer card shows before the player leaves"
        );

        // Forty metres up the street. The position rides the 10 Hz hot channel,
        // so this takes a few frames of real time to land.
        {
            let world = app.world_mut();
            let mut players =
                world.query_filtered::<&mut Transform, With<crate::controller::PlayerController>>();
            players
                .single_mut(world)
                .expect("the player exists")
                .translation = Vec3::new(0.0, 0.91, 151.0);
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline
            && app
                .world()
                .resource::<hud::SmartActorHudState>()
                .offer_outcome_text()
                .is_none()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }

        let hud_state = app.world().resource::<hud::SmartActorHudState>();
        assert_eq!(
            hud_state.offer_outcome_text(),
            Some(
                "OFFER LAPSED\nYou and Ilse drifted more than 20 m apart — the spark stays with them"
            )
        );
        // The card it replaces is gone: the offer really ended, and the HUD is
        // not still inviting a [Y] that would now fail.
        assert!(hud_state.offer_card.is_empty());
    }

    /// The law's hands reach the screen (`law_and_order.md` M4). A sergeant
    /// takes the player in charge in the sim, and the HUD's standing line says
    /// so — the whole wire, from `world.custody` through the hot
    /// [`EngineMessage::LawStanding`] channel to words the player can read.
    ///
    /// The line is not decoration: custody the player cannot see is custody they
    /// cannot answer, and every rung of this feature owes them a named door out.
    #[test]
    fn being_taken_in_charge_puts_the_law_standing_line_on_the_hud() {
        let mut app = ready_fake_plugin_app();
        let ashe = cathedral_sim::ActorId::from_raw("p009x");
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            // Beside the player: `seize` is a four-metre verb, and its whole
            // point is that an officer must close on foot first.
            sim.characters
                .get_mut(&ashe)
                .expect("Havise Ashe is in the seeded cast")
                .state
                .position_m = cathedral_sim::Vec3::new(1.0, 0.91, 111.0);
        }
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugSeize {
                officer: "Havise Ashe".into(),
                target: None,
            })
            .expect("the command queue has room");

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline
            && app
                .world()
                .resource::<hud::SmartActorHudState>()
                .law_standing_text()
                .is_empty()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }

        let line = app
            .world()
            .resource::<hud::SmartActorHudState>()
            .law_standing_text()
            .to_string();
        assert!(
            line.contains("TAKEN YOU IN CHARGE"),
            "the standing line names the custody, got {line:?}"
        );
        // …and where they are walking you. Which posting that is depends on
        // where the sergeant happened to be standing, so ask the sim rather
        // than naming one here: the wire is what is under test, not the
        // geometry that decided the nearest door.
        let station = {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            sim.custody
                .iter()
                .find(|(prisoner, _)| prisoner.as_str() == PLAYER_ID)
                .expect("the player is in charge")
                .1
                .station
                .name
                .clone()
        };
        assert!(
            line.contains(&station),
            "…and where they are walking you ({station}), got {line:?}"
        );
        // The leash is explained the first time it is ever drawn: a player who
        // does not know they may step aside will not.
        assert!(
            line.contains("Walk with them"),
            "…and what the arrangement is, got {line:?}"
        );

        // …and it reaches the entity the player actually looks at, shown rather
        // than laid out at zero size. A standing line that lives only in a
        // resource is the same as no standing line at all.
        app.update();
        let world = app.world_mut();
        let (text, node) = world
            .query_filtered::<(&Text, &Node), With<hud::LawStandingText>>()
            .single(world)
            .expect("the standing line has a text entity");
        assert!(text.0.contains("TAKEN YOU IN CHARGE"), "got {:?}", text.0);
        assert_eq!(node.display, Display::Flex, "and it is not hidden");
    }

    /// …and so does the meter (`law_and_order.md` M4d). The strain bar is the
    /// host's half of that same line — the sim owns the words, the host owns the
    /// pull — and the two have to be composed by **one** writer, downstream of
    /// the drain, because the sim's half arrives constantly: `anchor_m` follows
    /// the grip, so every step an escorting officer takes republishes
    /// `LawStanding`. A bar written earlier in the frame is thrown away before
    /// anybody can see it, in precisely the situation the meter exists for.
    #[test]
    fn the_strain_bar_survives_the_standing_line_a_walking_officer_republishes() {
        let mut app = ready_fake_plugin_app();
        let ashe = cathedral_sim::ActorId::from_raw("p009x");
        let stand_ashe_at = |app: &mut App, at: cathedral_sim::Vec3| {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            sim.characters
                .get_mut(&ashe)
                .expect("Havise Ashe is in the seeded cast")
                .state
                .position_m = at;
        };
        // The standing line the sim has settled on, once it says `needle`.
        let settle_on = |app: &mut App, needle: &str| {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while std::time::Instant::now() < deadline
                && !app
                    .world()
                    .resource::<hud::SmartActorHudState>()
                    .law_standing_text()
                    .contains(needle)
            {
                app.update();
                thread::sleep(Duration::from_millis(5));
            }
            let line = app
                .world()
                .resource::<hud::SmartActorHudState>()
                .law_standing_text()
                .to_string();
            assert!(line.contains(needle), "expected {needle:?}, got {line:?}");
        };

        // Beside the player, taken in charge, and then a hand on the arm — the
        // command the host's own grab reflex sends.
        stand_ashe_at(&mut app, cathedral_sim::Vec3::new(1.0, 0.91, 111.0));
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugSeize {
                officer: "Havise Ashe".into(),
                target: None,
            })
            .expect("the command queue has room");
        settle_on(&mut app, "TAKEN YOU IN CHARGE");
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::PlayerGrabbed {
                holder_id: model::ActorId("p009x".into()),
            })
            .expect("the command queue has room");
        settle_on(&mut app, "HELD BY");

        // Half a meter's worth of pulling. This harness has no controller
        // plugin, so `strain_meter` never pumps — its arithmetic is unit-tested
        // in `custody.rs`, and what is on trial here is only whether a meter the
        // player has filled survives to the screen.
        app.world_mut()
            .resource_mut::<custody::PlayerCustodyState>()
            .strain = 0.5;
        // Havise takes a step, which is all it takes: the grip point moved, so
        // the sim republishes the whole standing line in this frame's drain.
        stand_ashe_at(&mut app, cathedral_sim::Vec3::new(1.4, 0.91, 111.0));
        app.update();

        let line = app
            .world()
            .resource::<hud::SmartActorHudState>()
            .law_standing_text()
            .to_string();
        assert!(line.contains("HELD BY"), "got {line:?}");
        assert!(
            line.contains("[#####-----]"),
            "the meter the player filled is still on the line, got {line:?}"
        );
        let world = app.world_mut();
        let (text, _) = world
            .query_filtered::<(&Text, &Node), With<hud::LawStandingText>>()
            .single(world)
            .expect("the standing line has a text entity");
        assert!(text.0.contains("[#####-----]"), "got {:?}", text.0);
    }

    /// …and an engine that dies with hold of the player lets them go
    /// (`law_and_order.md` M4c). A sim panic is a real ending — `LocalEngine`
    /// catches it, drops the engine and disconnects — and custody is the one
    /// projection that would outlive it: the tether clamps the player's desired
    /// position every fixed step, around an anchor nobody is standing at any
    /// more, and the `LawStanding` that would end the hold can never arrive,
    /// because the drain refuses every message once the engine is known dead.
    #[test]
    fn an_engine_that_dies_holding_the_player_lets_go_of_them() {
        let mut app = ready_fake_plugin_app();
        let ashe = cathedral_sim::ActorId::from_raw("p009x");
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            sim.characters
                .get_mut(&ashe)
                .expect("Havise Ashe is in the seeded cast")
                .state
                .position_m = cathedral_sim::Vec3::new(1.0, 0.91, 111.0);
        }
        let settle_on = |app: &mut App, needle: &str| {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while std::time::Instant::now() < deadline
                && !app
                    .world()
                    .resource::<hud::SmartActorHudState>()
                    .law_standing_text()
                    .contains(needle)
            {
                app.update();
                thread::sleep(Duration::from_millis(5));
            }
            let line = app
                .world()
                .resource::<hud::SmartActorHudState>()
                .law_standing_text()
                .to_string();
            assert!(line.contains(needle), "expected {needle:?}, got {line:?}");
        };

        // Taken in charge, then a hand on the arm — the command the host's own
        // grab reflex sends. Only a *held* player is tethered.
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugSeize {
                officer: "Havise Ashe".into(),
                target: None,
            })
            .expect("the command queue has room");
        settle_on(&mut app, "TAKEN YOU IN CHARGE");
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::PlayerGrabbed {
                holder_id: model::ActorId("p009x".into()),
            })
            .expect("the command queue has room");
        settle_on(&mut app, "HELD BY");
        assert!(
            app.world()
                .resource::<custody::PlayerCustodyState>()
                .tether(false)
                .is_some(),
            "the tether is on before the engine dies"
        );

        // The sim panics mid-poll.
        app.world_mut()
            .non_send_mut::<local_engine::LocalEngine>()
            .die_as_if_panicked();
        app.update();

        assert!(!app.world().resource::<SmartActorRuntime>().connected);
        assert!(
            app.world()
                .resource::<custody::PlayerCustodyState>()
                .tether(false)
                .is_none(),
            "a hold nobody is left to end must not outlive its engine"
        );
        // …and the line comes off the screen with it: an offline HUD claiming
        // the player is held names a door that no longer opens.
        assert_eq!(
            app.world()
                .resource::<hud::SmartActorHudState>()
                .law_standing_text(),
            ""
        );
        let world = app.world_mut();
        let (text, node) = world
            .query_filtered::<(&Text, &Node), With<hud::LawStandingText>>()
            .single(world)
            .expect("the standing line has a text entity");
        assert_eq!(text.0, "", "got {:?}", text.0);
        assert_eq!(node.display, Display::None, "and it is hidden");
    }

    /// …and the drawn arm comes off when the sim says the hand did
    /// (`law_and_order.md` M4c). An NPC's custody is in **no** snapshot — only
    /// the player's is projected — so the visible grip is fed entirely by world
    /// events: it goes on with `grab`, and the answering event is the only thing
    /// that can ever take it off again. Every clock-driven ending of a grip
    /// sends `let_go`, which this file's match used to drop into `_ => {}`, so
    /// an officer's arm stayed clamped to somebody nobody was holding any more
    /// for the rest of the run.
    ///
    /// The dead-man timer is the trigger because it leaves the pair standing
    /// exactly where they were. The 4 m grip-break backstop is the only other
    /// thing that can put an arm down, and a test it could explain would prove
    /// nothing at all.
    #[test]
    fn a_hand_the_sim_takes_off_an_arm_stops_being_drawn() {
        let mut app = ready_fake_plugin_app();
        let ilse = cathedral_sim::ActorId::from_raw("k0fb1");
        let ashe = cathedral_sim::ActorId::from_raw("p009x");

        // Where the officer's arm is aimed this frame, straight off the pose the
        // renderer reads — the thing the player actually sees.
        let grip_of = |app: &mut App, id: &str| -> Option<Vec3> {
            let world = app.world_mut();
            world
                .query::<(&model::ActorId, &body::BodyPoseState)>()
                .iter(world)
                .find(|(actor_id, _)| actor_id.0 == id)
                .and_then(|(_, pose)| pose.grip())
        };
        let body_at = |app: &mut App, id: &str| -> Vec3 {
            let world = app.world_mut();
            world
                .query::<(&model::ActorId, &Transform)>()
                .iter(world)
                .find(|(actor_id, _)| actor_id.0 == id)
                .map(|(_, transform)| transform.translation)
                .expect("the cast is spawned")
        };

        // Havise takes Ilse in charge — the stand-in stands her at arm's reach
        // first, exactly where an officer's own chase would end — and then puts
        // a hand on her arm, through the `grab` verb's own path.
        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugSeize {
                officer: "Havise Ashe".into(),
                target: Some("k0fb1".into()),
            })
            .expect("the command queue has room");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let held = engine
                .world_mut()
                .expect("the engine is live")
                .custody
                .holds(&ilse);
            drop(engine);
            if held {
                break;
            }
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            assert!(sim.custody.holds(&ilse), "the stand-in took her in charge");
            cathedral_sim::apply_action(
                sim,
                &ashe,
                "grab",
                &serde_json::json!({"person": "k0fb1"}),
            )
            .expect("an officer at arm's reach may take hold");
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline && grip_of(&mut app, "p009x").is_none() {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            grip_of(&mut app, "p009x").is_some(),
            "the `grab` event put her arm on Ilse's"
        );

        // Now starve the lane the holder's turn would come down: past
        // `CUSTODY_DEAD_MAN_SECONDS` the sim takes the hand off by itself, and
        // the only thing it says about it is `let_go`. Re-stamped every frame,
        // because a turn of Havise's own restarts that clock.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline && grip_of(&mut app, "p009x").is_some() {
            {
                let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
                let sim = engine.world_mut().expect("the engine is live");
                if let Some(record) = sim.custody.get_mut(&ilse) {
                    record.officer_last_turn = Some(-1.0e9);
                }
            }
            app.update();
            thread::sleep(Duration::from_millis(5));
        }

        assert_eq!(
            grip_of(&mut app, "p009x"),
            None,
            "the hand came off, so the arm does"
        );
        // …and not merely because they drifted: the pair are still a pace apart,
        // nowhere near the backstop that would explain this without the event.
        let apart = body_at(&mut app, "p009x").distance(body_at(&mut app, "k0fb1"));
        assert!(
            apart <= hands::GRIP_BREAKS_AT_M,
            "still well within reach of each other ({apart} m)"
        );
        // And the custody itself stands — the dead-man timer ends a grip and
        // never a custody — so what came off the screen is the hand, not the law.
        let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
        let sim = engine.world_mut().expect("the engine is live");
        assert!(sim.custody.holds(&ilse), "she is still in the law's charge");
        assert!(!sim.custody.is_held(&ilse), "but nobody has hold of her");
    }

    /// Pumps frames until a soundscape cue the drain writes matches, and hands
    /// back what `pick` took out of it. Deliberately no `thread::sleep`: the
    /// local engine drains its command queue on the very next poll, and real
    /// seconds passing would let the round walk the subjects out from under the
    /// assertion.
    fn pump_for_cue<T>(
        app: &mut App,
        mut pick: impl FnMut(crate::soundscape::SoundscapeCue) -> Option<T>,
        note: &str,
    ) -> T {
        for _ in 0..600 {
            app.update();
            let cues: Vec<crate::soundscape::SoundscapeCue> = app
                .world_mut()
                .resource_mut::<Messages<crate::soundscape::SoundscapeCue>>()
                .drain()
                .collect();
            for cue in cues {
                if let Some(found) = pick(cue) {
                    return found;
                }
            }
        }
        panic!("{note}");
    }

    /// The two custody cues are real clips at a real `Vec3`
    /// (`soundscape.rs`: `GatekeeperKeyRing` and `StoneHouseCellDoor` are
    /// scheduled at exactly the position handed over), and both used to be read
    /// off `ActorSnapshot::position_m` — the *cold* channel. `step_movement`
    /// never bumps the world revision, and `Engine::flush` pushes a poll's world
    /// events before the snapshot that poll owes, so that reading is always at
    /// least one revision behind the event being reacted to. The drive stand-ins
    /// are the extreme of it and the reason this test uses them: `debug_seize`
    /// teleports the officer to arm's reach and `debug_commit` puts everybody in
    /// the gaol, both inside the very poll whose event is then placed from the
    /// pose they held *before* it.
    #[test]
    fn the_custody_cues_sound_where_the_scene_is_and_not_a_revision_behind_it() {
        let mut app = ready_fake_plugin_app();
        let ilse = cathedral_sim::ActorId::from_raw("k0fb1");
        let ashe = cathedral_sim::ActorId::from_raw("p009x");
        // A corner of the Wick Ward, and a beat right across the city from it:
        // whichever of the two the cue picks up is unmistakable.
        let corner = Vec3::new(12.0, 0.91, 140.0);
        let far_beat = Vec3::new(-214.0, 0.91, 45.0);
        // The gaol as the *sim* knows it, so the door assertion below is not
        // merely the host agreeing with its own constant.
        let gaol = {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let sim = engine.world_mut().expect("the engine is live");
            let point = cathedral_sim::custody::stone_house(&sim.places)
                .expect("the Stone House is in the registry")
                .point;
            Vec3::new(point.x as f32, point.y as f32, point.z as f32)
        };

        hold_actor_at(&mut app, &ashe, far_beat, 3);
        hold_actor_at(&mut app, &ilse, corner, 3);

        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugSeize {
                officer: "Havise Ashe".into(),
                target: Some("k0fb1".into()),
            })
            .expect("the command queue has room");
        let keys = pump_for_cue(
            &mut app,
            |cue| match cue {
                crate::soundscape::SoundscapeCue::CustodyKeys { position } => Some(position),
                _ => None,
            },
            "the seizure never rattled any keys",
        );
        // At the woman being taken, which is where the officer now stands too —
        // `seize` is a four-metre verb — and not out on the beat she was walking
        // when the last snapshot went out.
        assert!(
            keys.distance(corner) < 1.5,
            "the keys rattled {:.0} m from the seizure, out at {:?}",
            keys.distance(corner),
            keys,
        );
        assert!(
            keys.distance(far_beat) > 100.0,
            "and emphatically not back on her old beat"
        );

        app.world()
            .resource::<bridge::BridgeHandle>()
            .try_send(bridge::BridgeCommand::DebugCommit {
                target: Some("k0fb1".into()),
            })
            .expect("the command queue has room");
        let door = pump_for_cue(
            &mut app,
            |cue| match cue {
                crate::soundscape::SoundscapeCue::GaolDoor { position } => Some(position),
                _ => None,
            },
            "the commitment never shut a door",
        );
        // The one door in the city that is a door, and it is a fitting of the
        // city: it shuts at the Stone House whatever the projection still
        // believes about where the prisoner is standing.
        assert!(
            door.distance(gaol) < 8.0,
            "the gaol door slammed {:.0} m from the gaol, out at {:?}",
            door.distance(gaol),
            door,
        );
    }

    /// Holds one of the cast at a fixed pose, exactly as `Engine::debug_commit`
    /// leaves somebody it has teleported: position, path and errand written in
    /// one poll, and the world revision bumped for it. Re-applied every frame
    /// because the round goes on running underneath — otherwise an errand laid
    /// mid-test would walk the subject off and the two channels would be
    /// disagreeing about something other than the thing under test.
    fn hold_actor_at(app: &mut App, actor_id: &cathedral_sim::ActorId, at: Vec3, frames: usize) {
        for _ in 0..frames {
            {
                let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
                let sim = engine.world_mut().expect("the engine is live");
                let character = sim
                    .characters
                    .get_mut(actor_id)
                    .expect("the actor is in the seeded cast");
                character.state.position_m =
                    cathedral_sim::Vec3::new(at.x.into(), at.y.into(), at.z.into());
                character.state.movement = None;
                character.state.intent = None;
                sim.touch_public_state();
            }
            app.update();
        }
    }

    /// Where the renderer is actually drawing somebody this frame, or `None`
    /// while the projection has no body for them at all.
    fn projected_body(app: &mut App, id: &str) -> Option<Vec3> {
        let world = app.world_mut();
        world
            .query_filtered::<(&model::ActorId, &Transform), With<actors::ActorView>>()
            .iter(world)
            .find(|(actor_id, _)| actor_id.0 == id)
            .map(|(_, transform)| transform.translation)
    }

    /// Asserts the drawn body stands where the authoritative pose says it does.
    /// Deliberately not an exact compare: interpolating between two samples of
    /// the same pose still costs `Vec3::lerp` a float ULP, and every failure
    /// these tests guard against is hundreds of metres wide.
    fn assert_body_stands_at(app: &mut App, id: &str, expected: Vec3, note: &str) {
        let body = projected_body(app, id).expect("the actor has a projected body");
        let drift = body.distance(expected);
        assert!(drift < 0.01, "{note}: {drift} m off {expected}");
    }

    /// The snapshot outranks a hot-channel sample it disagrees with.
    ///
    /// Between revisions the mirror's position for a walker is stale and
    /// `actors::drive_npc_bodies` overriding it is the whole point of the
    /// hot/cold split — but the sim also moves people by paths that ship no
    /// 20 Hz tick at all, and the documented one is the drive script's `commit`
    /// teleport into the Stone House. Nothing used to retire the sample from
    /// before such a move, so the body was written straight back out into the
    /// street it had been walking down and stood there until some errand
    /// happened to give it a new walk: `shot cell` photographed an empty cell.
    #[test]
    fn a_reposition_in_the_snapshot_retires_the_stale_movement_sample() {
        let mut app = ready_fake_plugin_app();
        let ilse = cathedral_sim::ActorId::from_raw("k0fb1");
        let street = Vec3::new(12.0, 0.91, 140.0);
        let gaol = Vec3::new(44.5, 0.91, -207.2);

        hold_actor_at(&mut app, &ilse, street, 4);
        assert_body_stands_at(
            &mut app,
            "k0fb1",
            street,
            "the projection has her out in the street",
        );

        // The walk she is on when the sim moves her: one 20 Hz sample, written
        // exactly as the `Movement` arm writes one.
        {
            let mut inbox = app.world_mut().resource_mut::<model::MovementInbox>();
            let sample = inbox.0.entry(model::ActorId("k0fb1".into())).or_default();
            sample.position = street;
            sample.speed = 2.1;
            sample.seq = sample.seq.wrapping_add(1);
        }
        app.update();
        app.update();
        assert_body_stands_at(
            &mut app,
            "k0fb1",
            street,
            "and the hot channel is what is driving her body",
        );

        // A revision bump that does not move her must not cost her that sample:
        // agreeing with the snapshot is precisely what an ordinary walker does.
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            engine
                .world_mut()
                .expect("the engine is live")
                .touch_public_state();
        }
        app.update();
        app.update();
        assert!(
            app.world()
                .resource::<model::MovementInbox>()
                .0
                .contains_key(&model::ActorId("k0fb1".into())),
            "a snapshot that agrees with the sample leaves it alone"
        );

        // …and now the teleport `commit` is: she is inside the Stone House, and
        // no movement tick ever said so.
        hold_actor_at(&mut app, &ilse, gaol, 4);
        assert_body_stands_at(
            &mut app,
            "k0fb1",
            gaol,
            &format!(
                "the snapshot outranks a sample from {} m up the street",
                street.distance(gaol).round()
            ),
        );

        // And the half-finished sweep went with the sample. Left behind, her
        // next step would open from the street pose it is still holding — and
        // its `seq` could even match the re-created channel's and be read as a
        // re-read of the tick that made it.
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<&model::ActorId, With<actors::NpcMotion>>()
                .iter(world)
                .all(|actor_id| actor_id.0 != "k0fb1"),
            "the interpolation the snapshot overruled was dropped with it"
        );
    }

    /// The same rule for the road parties, which is where it bites without a
    /// drive script. A carrier who leaves the city drops out of the snapshot and
    /// their actor view is despawned; when they re-enter at their gate they get
    /// a fresh entity standing on `party.gate_point`. The sample from the walk
    /// they departed on is still in the inbox, so the first thing the new body
    /// used to do was slide off the gate and back to wherever they had been days
    /// before.
    #[test]
    fn re_entering_at_a_gate_is_not_undone_by_a_pre_departure_sample() {
        let mut app = ready_fake_plugin_app();
        let ilse = cathedral_sim::ActorId::from_raw("k0fb1");
        let street = Vec3::new(12.0, 0.91, 140.0);
        let gate = Vec3::new(-4.0, 0.91, 246.0);

        hold_actor_at(&mut app, &ilse, street, 4);
        {
            let mut inbox = app.world_mut().resource_mut::<model::MovementInbox>();
            let sample = inbox.0.entry(model::ActorId("k0fb1".into())).or_default();
            sample.position = street;
            sample.speed = 2.1;
            sample.seq = sample.seq.wrapping_add(1);
        }
        app.update();
        assert_body_stands_at(
            &mut app,
            "k0fb1",
            street,
            "she is on the street with a live sample under her",
        );

        // Out through the gate with the party. She leaves the snapshot entirely,
        // and her body with it.
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            engine
                .world_mut()
                .expect("the engine is live")
                .transition_presence(
                    std::slice::from_ref(&ilse),
                    cathedral_sim::Presence::BeyondTheWalls,
                    &std::collections::BTreeMap::new(),
                )
                .expect("she may leave the city");
        }
        app.update();
        app.update();
        assert_eq!(
            projected_body(&mut app, "k0fb1"),
            None,
            "her actor view went with her"
        );
        assert!(
            !app.world()
                .resource::<model::MovementInbox>()
                .0
                .contains_key(&model::ActorId("k0fb1".into())),
            "and so did the sample: an actor the snapshot no longer carries has \
             no authoritative pose for one to agree with"
        );

        // …and back in days later, on the gate point the party re-enters at.
        {
            let mut engine = app.world_mut().non_send_mut::<local_engine::LocalEngine>();
            let mut entry = std::collections::BTreeMap::new();
            entry.insert(
                ilse.clone(),
                cathedral_sim::Vec3::new(gate.x.into(), gate.y.into(), gate.z.into()),
            );
            engine
                .world_mut()
                .expect("the engine is live")
                .transition_presence(
                    std::slice::from_ref(&ilse),
                    cathedral_sim::Presence::InCity,
                    &entry,
                )
                .expect("she may come home");
        }
        hold_actor_at(&mut app, &ilse, gate, 4);
        assert_body_stands_at(
            &mut app,
            "k0fb1",
            gate,
            "the new body stands on the gate it entered at",
        );
    }

    /// The seam's acceptance test: the whole plugin, the in-process engine, and
    /// the fake backends — no subprocess, no network, no `uv`.
    #[test]
    fn complete_plugin_reaches_ready_and_spawns_the_cast_headlessly() {
        let mut app = ready_fake_plugin_app();

        {
            let world = app.world_mut();
            let visibility = world
                .query_filtered::<&Visibility, With<hud::SmartActorStatusPanel>>()
                .single(world)
                .expect("the actor status panel exists");
            assert_eq!(*visibility, Visibility::Hidden);
            let labels = world
                .query::<&area_debug::AreaBoxLabel>()
                .iter(world)
                .count();
            assert_eq!(labels, 0, "no labels for boxes that nobody looks at");
        }

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyB);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        assert!(
            app.world()
                .resource::<area_debug::AreaDebugState>()
                .is_enabled()
        );
        {
            let world = app.world_mut();
            let visibility = world
                .query_filtered::<&Visibility, With<hud::SmartActorStatusPanel>>()
                .single(world)
                .expect("the actor status panel remains available");
            assert_eq!(*visibility, Visibility::Inherited);
        }
        assert_eq!(
            app.world()
                .resource::<area_debug::AreaDebugState>()
                .visible_area_ids()
                .len(),
            8
        );
        let expected_box_labels = app
            .world()
            .non_send::<local_engine::LocalEngine>()
            .area_map()
            .expect("the area map is loaded")
            .areas
            .iter()
            .map(|area| area.boxes.len())
            .sum::<usize>();
        let world = app.world_mut();
        assert_eq!(
            world
                .query::<&area_debug::AreaBoxLabel>()
                .iter(world)
                .count(),
            expected_box_labels
        );
        let (location_text, visibility) = world
            .query_filtered::<(&Text, &Visibility), With<area_debug::PlayerAreaDescription>>()
            .single(world)
            .expect("the area debug player label exists");
        assert!(location_text.0.contains("The Gradine"));
        assert_eq!(*visibility, Visibility::Inherited);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyB);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        assert!(
            !app.world()
                .resource::<area_debug::AreaDebugState>()
                .is_enabled()
        );
        let world = app.world_mut();
        let (_, visibility) = world
            .query_filtered::<(&Text, &Visibility), With<area_debug::PlayerAreaDescription>>()
            .single(world)
            .expect("the area debug player label remains available");
        assert_eq!(*visibility, Visibility::Hidden);
        let status_visibility = world
            .query_filtered::<&Visibility, With<hud::SmartActorStatusPanel>>()
            .single(world)
            .expect("the actor status panel remains available");
        assert_eq!(*status_visibility, Visibility::Hidden);

        let world = app.world_mut();
        let actor_count = world
            .query_filtered::<Entity, With<actors::ActorView>>()
            .iter(world)
            .count();
        let expected_cast = cathedral_backends::world_data::character_sources(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lore"),
        )
        .expect("the lore cast is readable")
        .len();
        let projected_npcs = world
            .resource::<model::WorldMirror>()
            .actors()
            .filter(|actor| actor.control == model::ActorControl::Llm)
            .count();
        assert_eq!(actor_count, projected_npcs);
        assert_eq!(
            expected_cast - projected_npcs,
            5,
            "the five fixed road actors begin beyond the walls"
        );
        let runtime_dir = world
            .resource::<bridge::BridgeHandle>()
            .runtime_dir()
            .to_path_buf();

        app.world_mut().write_message(InjectPlayerTranscript {
            text: "What's your name?".into(),
            target_id: Some(model::ActorId("k0fb1".into())),
        });
        let reply_deadline = std::time::Instant::now() + Duration::from_secs(8);
        let mut reply_bubble_seen = false;
        while std::time::Instant::now() < reply_deadline && !reply_bubble_seen {
            app.update();
            let world = app.world_mut();
            reply_bubble_seen = world
                .query_filtered::<Entity, With<speech::SpeechBubble>>()
                .iter(world)
                .next()
                .is_some();
            thread::sleep(Duration::from_millis(5));
        }
        assert!(reply_bubble_seen, "Ilse's fake reply was not presented");
        assert!(
            !app.world()
                .resource::<hud::SmartActorHudState>()
                .subtitle
                .is_empty()
        );
        assert_eq!(
            app.world()
                .resource::<hud::SmartActorHudState>()
                .player_transcript_text(),
            Some("You: What's your name?  ·  heard by 2 people looking your way")
        );

        app.world_mut().write_message(InjectPlayerTranscript {
            text: "Please offer me your coin".into(),
            target_id: Some(model::ActorId("k0fb1".into())),
        });
        let offer_deadline = std::time::Instant::now() + Duration::from_secs(8);
        while std::time::Instant::now() < offer_deadline
            && app
                .world()
                .resource::<model::WorldMirror>()
                .offer(&model::ItemId("c0prs".into()))
                .is_none()
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        app.update();
        let mirror = app.world().resource::<model::WorldMirror>();
        let coin_offer = mirror
            .offer(&model::ItemId("c0prs".into()))
            .expect("Ilse did not offer the coin");
        assert_eq!(coin_offer.giver_id.0, "k0fb1");
        assert_eq!(
            coin_offer.target_id.as_ref().map(|id| id.0.as_str()),
            Some("player")
        );
        assert!(
            mirror
                .actor(&model::ActorId("k0fb1".into()))
                .is_some_and(|ilse| ilse.holds.contains(&model::ItemId("c0prs".into())))
        );
        // npc_bodies M2: the offered coin sits in Ilse's RIGHT hand, not in
        // an above-head fan.
        let world = app.world_mut();
        let offered_coin_props: Vec<_> = world
            .query::<&hands::HeldProp>()
            .iter(world)
            .filter(|prop| prop.item_id.0 == "c0prs")
            .map(|prop| (prop.actor.0.clone(), prop.side))
            .collect();
        assert_eq!(
            offered_coin_props,
            vec![("k0fb1".to_string(), body::BodySide::Right)]
        );
        assert!(
            app.world()
                .resource::<hud::SmartActorHudState>()
                .offer_card
                .contains("spark")
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyY);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        let accept_deadline = std::time::Instant::now() + Duration::from_secs(4);
        while std::time::Instant::now() < accept_deadline
            && !app
                .world()
                .resource::<model::WorldMirror>()
                .actor(&model::ActorId("player".into()))
                .is_some_and(|player| player.holds.contains(&model::ItemId("c0prs".into())))
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        let mirror = app.world().resource::<model::WorldMirror>();
        assert!(
            mirror
                .actor(&model::ActorId("player".into()))
                .is_some_and(|player| player.holds.contains(&model::ItemId("c0prs".into())))
        );
        assert!(mirror.offer(&model::ItemId("c0prs".into())).is_none());

        app.update();
        assert_eq!(
            app.world()
                .resource::<ActorFocus>()
                .item
                .as_ref()
                .map(|focus| focus.actor_id.0.as_str()),
            Some("cb947")
        );
        // Select the coin by slot rather than relying on it being the only
        // thing the player holds. The player is seeded with a chalk pen
        // (`features/implemented/chalking_the_walls.md` M2), so slot 1 is the pen and the
        // spark this test is about is slot 2 — and the offer path, which is
        // what is under test here, has no opinion about inventory order.
        let coin_slot = app
            .world()
            .resource::<model::WorldMirror>()
            .actor(&model::ActorId("player".into()))
            .and_then(|player| player.holds.iter().position(|held| held.0 == "c0prs"))
            .expect("the player holds the spark by now");
        let slot_key = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3][coin_slot];
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(slot_key);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        let reoffer_deadline = std::time::Instant::now() + Duration::from_secs(4);
        while std::time::Instant::now() < reoffer_deadline
            && !app
                .world()
                .resource::<model::WorldMirror>()
                .offer(&model::ItemId("c0prs".into()))
                .is_some_and(|offer| {
                    offer.giver_id.0 == "player"
                        && offer.target_id.as_ref().is_some_and(|id| id.0 == "cb947")
                })
        {
            app.update();
            thread::sleep(Duration::from_millis(5));
        }
        let mirror = app.world().resource::<model::WorldMirror>();
        assert!(
            mirror
                .offer(&model::ItemId("c0prs".into()))
                .is_some_and(|offer| {
                    offer.giver_id.0 == "player"
                        && offer.target_id.as_ref().is_some_and(|id| id.0 == "cb947")
                })
        );
        assert!(
            mirror
                .actor(&model::ActorId("player".into()))
                .is_some_and(|player| player.holds.contains(&model::ItemId("c0prs".into())))
        );

        drop(app);
        let cleanup_deadline = std::time::Instant::now() + Duration::from_secs(2);
        while runtime_dir.exists() && std::time::Instant::now() < cleanup_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(!runtime_dir.exists());
    }
}

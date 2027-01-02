//! Esc-driven settings menu for the voice backends, and the saved cities.
//!
//! Each settings row shows the setting name, a cloud/local pill toggle, and
//! the live status of the selected backend. Choices persist to `config.ron`;
//! NPC voices only persist once the engine confirms the switch. Under them is a switch for the sway of
//! the picture when the player has drunk (`src/evening/sway.rs`).
//!
//! Below them, one row per save slot with a Load button (D06). The list is
//! read from the slots' header lines each time the menu opens, and scrolls
//! under the settings, which stay on screen however many slots there are. It ends
//! with how to come to the saves of the other city, if there are any.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use cathedral_backends::save;

use crate::config::PersistedConfig;
use crate::fonts::CathedralFonts;

use super::bridge::{self, TranscriptionBackend, TtsBackend};
use super::hud::{self, ConnectionUiState, SmartActorHudState, VoiceModelUiState};
use super::interaction::MicrophoneInputState;
use super::saving::{LoadRequest, SaveSlots};
use super::{SmartActorRuntime, request_tts_backend};

const SCRIM: Color = Color::srgba(0.01, 0.015, 0.03, 0.55);
const PANEL_SOLID: Color = Color::srgba(0.025, 0.03, 0.045, 0.96);
const CONTINUE_BG: Color = Color::srgba(0.12, 0.13, 0.17, 1.0);
const CONTINUE_BG_HOVER: Color = Color::srgba(0.20, 0.22, 0.27, 1.0);
const PILL_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
const PILL_SELECTED_LABEL: Color = Color::srgb(0.09, 0.10, 0.12);
const PILL_DISABLED_LABEL: Color = Color::srgba(0.70, 0.72, 0.74, 0.45);

#[derive(Resource, Debug, Default)]
pub struct ConfigMenuState {
    pub open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingRow {
    NpcVoices,
    PlayerVoice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BackendChoice {
    Cloud,
    Local,
}

#[derive(Component)]
pub(super) struct ConfigMenuRoot;

#[derive(Component)]
pub(super) struct ContinueButton;

#[derive(Component)]
pub(super) struct BackendPill {
    row: SettingRow,
    choice: BackendChoice,
}

#[derive(Component)]
pub(super) struct RowStatusText(SettingRow);

/// On or off for the sway of the picture after strong ale.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SwayPill(bool);

/// Where the slot rows go; refilled whenever the menu opens.
#[derive(Component)]
pub(super) struct SaveSlotList;

/// Loads its slot. Its `Name` is `Load slot <slot>`, so a drive script can
/// `click` it.
#[derive(Component)]
pub(super) struct LoadSlotButton(String);

/// D06's default, said where the player chooses a slot.
const TIME_STANDS_STILL: &str = "Time does not pass while the game is closed: \
     a saved city resumes at the moment it was saved.";

pub(super) fn spawn_config_menu(mut commands: Commands, fonts: Option<Res<CathedralFonts>>) {
    let body_font = fonts
        .as_deref()
        .map(CathedralFonts::body)
        .unwrap_or_default();
    let display_font = fonts
        .as_deref()
        .map(CathedralFonts::display)
        .unwrap_or_default();

    commands
        .spawn((
            Name::new("Config menu overlay"),
            ConfigMenuRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(SCRIM),
            ZIndex(40),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Name::new("Config menu panel"),
                    Node {
                        width: px(940),
                        max_width: percent(94),
                        max_height: percent(92),
                        padding: UiRect::axes(px(26), px(22)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(16),
                        border_radius: BorderRadius::all(px(10)),
                        ..default()
                    },
                    BackgroundColor(PANEL_SOLID),
                ))
                .with_children(|panel| {
                    spawn_continue_row(panel, display_font);
                    spawn_setting_row(
                        panel,
                        SettingRow::NpcVoices,
                        "NPC voices' text to speech (TTS) model",
                        "Cloud ElevenLabs",
                        "Local Pocket TTS",
                        &body_font,
                    );
                    spawn_setting_row(
                        panel,
                        SettingRow::PlayerVoice,
                        "Your voice's speech to text (STT) model",
                        "Cloud OpenAI",
                        "Local Canary-Qwen",
                        &body_font,
                    );
                    spawn_sway_row(panel, &body_font);
                    panel.spawn((
                        Text::new(format!("Saved cities. {TIME_STANDS_STILL}")),
                        TextFont {
                            font: body_font.clone(),
                            font_size: FontSize::Px(14.5),
                            ..default()
                        },
                        TextColor(hud::MUTED),
                    ));
                    panel.spawn((
                        Name::new("Save slot list"),
                        SaveSlotList,
                        Node {
                            width: percent(100),
                            // The one part of the panel that gives way: a long
                            // list scrolls instead of pushing Continue and the
                            // settings off the screen.
                            min_height: px(0),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(6),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ScrollPosition::default(),
                    ));
                });
        });
}

fn spawn_continue_row(panel: &mut ChildSpawnerCommands, font: FontSource) {
    panel
        .spawn((
            Name::new("Continue"),
            Button,
            ContinueButton,
            Node {
                width: percent(100),
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(14), px(10)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(CONTINUE_BG),
        ))
        .with_child((
            Text::new("Continue"),
            TextFont {
                font,
                font_size: FontSize::Px(19.0),
                ..default()
            },
            TextColor(hud::TEXT),
        ));
}

fn spawn_setting_row(
    panel: &mut ChildSpawnerCommands,
    row: SettingRow,
    label: &str,
    cloud_label: &str,
    local_label: &str,
    font: &FontSource,
) {
    let pill = |choice| BackendPill { row, choice };
    let pills = [
        (pill(BackendChoice::Cloud), cloud_label),
        (pill(BackendChoice::Local), local_label),
    ];
    spawn_row_of_pills(panel, label, pills, Some(RowStatusText(row)), font);
}

fn spawn_sway_row(panel: &mut ChildSpawnerCommands, font: &FontSource) {
    let pills = [(SwayPill(true), "On"), (SwayPill(false), "Off")];
    let label = "The picture sways when you have drunk strong ale";
    spawn_row_of_pills(panel, label, pills, None, font);
}

/// What the setting is, its two pills, and how it is with it, if there is anything to say of that.
fn spawn_row_of_pills(
    panel: &mut ChildSpawnerCommands,
    label: &str,
    pills: [(impl Component, &str); 2],
    status: Option<RowStatusText>,
    font: &FontSource,
) {
    panel
        .spawn((
            Name::new(format!("Setting row: {label}")),
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(16),
                ..default()
            },
        ))
        .with_children(|row_node| {
            row_node.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(hud::TEXT),
                Node {
                    width: px(340),
                    ..default()
                },
            ));
            row_node
                .spawn((
                    Name::new("Backend pill toggle"),
                    Node {
                        flex_direction: FlexDirection::Row,
                        padding: UiRect::all(px(3)),
                        column_gap: px(3),
                        border_radius: BorderRadius::all(px(999)),
                        ..default()
                    },
                    BackgroundColor(hud::LOADER_TRACK),
                ))
                .with_children(|pill_group| {
                    for (pill, label) in pills {
                        spawn_pill(pill_group, pill, label, font);
                    }
                });
            let Some(status) = status else {
                return;
            };
            row_node.spawn((
                status,
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: FontSize::Px(14.5),
                    ..default()
                },
                TextColor(hud::MUTED),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
        });
}

fn spawn_pill(
    group: &mut ChildSpawnerCommands,
    pill: impl Component,
    label: &str,
    font: &FontSource,
) {
    group
        .spawn((
            Name::new(format!("Pill: {label}")),
            Button,
            pill,
            Node {
                padding: UiRect::axes(px(14), px(6)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(999)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_child((
            Text::new(label),
            TextFont {
                font: font.clone(),
                font_size: FontSize::Px(13.5),
                ..default()
            },
            TextColor(hud::MUTED),
        ));
}

pub(super) fn toggle_config_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    map: Option<ResMut<crate::map::MapState>>,
    mut menu: ResMut<ConfigMenuState>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        // The map in the hands is put away first, and the menu waits for the next Escape.
        if let Some(mut map) = map.filter(|map| map.open && !menu.open) {
            map.open = false;
            return;
        }
        let open = !menu.open;
        set_menu_open(&mut menu, &mut cursor, open);
    }
}

fn set_menu_open(menu: &mut ConfigMenuState, cursor: &mut CursorOptions, open: bool) {
    menu.open = open;
    cursor.visible = open;
    cursor.grab_mode = if open {
        CursorGrabMode::None
    } else {
        CursorGrabMode::Locked
    };
}

/// One row per save slot, newest first, refilled each time the menu opens.
pub(super) fn refresh_save_slots(
    mut commands: Commands,
    menu: Res<ConfigMenuState>,
    slots: Option<Res<SaveSlots>>,
    fonts: Option<Res<CathedralFonts>>,
    list: Single<(Entity, Option<&Children>, &mut ScrollPosition), With<SaveSlotList>>,
) {
    if !menu.is_changed() || !menu.open {
        return;
    }
    let (list, rows, mut scroll) = list.into_inner();
    // Each opening starts at the newest slot.
    if scroll.0 != Vec2::ZERO {
        scroll.0 = Vec2::ZERO;
    }
    for row in rows.into_iter().flatten() {
        commands.entity(*row).despawn();
    }
    let font = fonts
        .as_deref()
        .map(CathedralFonts::body)
        .unwrap_or_default();
    let note = |text: &str| {
        (
            Text::new(text),
            TextFont {
                font: font.clone(),
                font_size: FontSize::Px(14.5),
                ..default()
            },
            TextColor(hud::MUTED),
        )
    };
    let Some(slots) = slots else {
        commands
            .entity(list)
            .with_child(note("Saving needs the actor engine, which config.ron disables."));
        return;
    };
    let found = save::list_slots(&slots.dir);
    if found.is_empty() {
        commands
            .entity(list)
            .with_child(note("No saved cities yet. F6 saves this one; F9 loads it back."));
    }
    let other = save::other_city(&slots.dir);
    let elsewhere = save::list_slots(&other.saves).len();
    commands.entity(list).with_children(|list| {
        for (slot, header) in found {
            list.spawn(Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(16),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(format!("{slot} — {}", header.label)),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(hud::TEXT),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
                row.spawn((
                    Name::new(format!("Load slot {slot}")),
                    Button,
                    LoadSlotButton(slot),
                    Node {
                        padding: UiRect::axes(px(14), px(6)),
                        border_radius: BorderRadius::all(px(8)),
                        ..default()
                    },
                    BackgroundColor(CONTINUE_BG),
                ))
                .with_child((
                    Text::new("Load"),
                    TextFont {
                        font: font.clone(),
                        font_size: FontSize::Px(14.5),
                        ..default()
                    },
                    TextColor(hud::TEXT),
                ));
            });
        }
        if elsewhere > 0 {
            list.spawn(note(&format!(
                "Saved in {}: {elsewhere}. To play there, start the game with CATHEDRAL_CITY={}.",
                other.told, other.name
            )));
        }
    });
}

/// The wheel moves the slot list while the menu is open.
pub(super) fn scroll_save_slots(
    menu: Res<ConfigMenuState>,
    wheel: Option<Res<AccumulatedMouseScroll>>,
    list: Single<(&ComputedNode, &mut ScrollPosition), With<SaveSlotList>>,
) {
    if !menu.open {
        return;
    }
    let Some(wheel) = wheel else { return };
    if wheel.delta.y == 0.0 {
        return;
    }
    let step = match wheel.unit {
        MouseScrollUnit::Line => 36.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    let (node, mut position) = list.into_inner();
    let max = ((node.content_size.y - node.size.y) * node.inverse_scale_factor).max(0.0);
    let y = (position.y - wheel.delta.y * step).clamp(0.0, max);
    if position.y != y {
        position.y = y;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_config_menu_buttons(
    mut menu: ResMut<ConfigMenuState>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    continue_clicks: Query<&Interaction, (Changed<Interaction>, With<ContinueButton>)>,
    pill_clicks: Query<(&Interaction, &BackendPill), Changed<Interaction>>,
    load_clicks: Query<(&Interaction, &LoadSlotButton), Changed<Interaction>>,
    mut loads: MessageWriter<LoadRequest>,
    handle: Option<Res<bridge::BridgeHandle>>,
    mut runtime: Option<ResMut<SmartActorRuntime>>,
    mut microphone: Option<ResMut<MicrophoneInputState>>,
    mut hud_state: ResMut<SmartActorHudState>,
) {
    if !menu.open {
        return;
    }
    if continue_clicks
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
    {
        set_menu_open(&mut menu, &mut cursor, false);
    }
    // Loading closes the menu: what the player chose to see is the city.
    for (interaction, button) in &load_clicks {
        if *interaction == Interaction::Pressed {
            loads.write(LoadRequest {
                slot: button.0.clone(),
            });
            set_menu_open(&mut menu, &mut cursor, false);
        }
    }
    for (interaction, pill) in &pill_clicks {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match pill.row {
            SettingRow::NpcVoices => {
                let (Some(handle), Some(runtime)) = (handle.as_deref(), runtime.as_deref_mut())
                else {
                    hud_state.toast("NPC voice selection is unavailable: actors are disabled");
                    continue;
                };
                let backend = match pill.choice {
                    BackendChoice::Cloud => TtsBackend::Cloud,
                    BackendChoice::Local => TtsBackend::Local,
                };
                request_tts_backend(runtime, handle, &mut hud_state, backend);
            }
            SettingRow::PlayerVoice => {
                let Some(microphone) = microphone.as_deref_mut() else {
                    hud_state.toast("Transcription selection is unavailable: actors are disabled");
                    continue;
                };
                let backend = match pill.choice {
                    BackendChoice::Cloud => TranscriptionBackend::Cloud,
                    BackendChoice::Local => TranscriptionBackend::Local,
                };
                if microphone.stt_backend != backend {
                    microphone.stt_backend = backend;
                    hud_state.toast(match backend {
                        TranscriptionBackend::Cloud => "Transcription: cloud model",
                        TranscriptionBackend::Local => "Transcription: local Canary-Qwen FP16",
                    });
                }
            }
        }
    }
}

/// Writes confirmed backend selections back to `config.ron`, whether they came
/// from the settings menu or the X/Z keyboard toggles.
pub(super) fn persist_backend_selections(
    mut runtime: Option<ResMut<SmartActorRuntime>>,
    microphone: Option<Res<MicrophoneInputState>>,
    persisted: Option<ResMut<PersistedConfig>>,
    mut hud_state: ResMut<SmartActorHudState>,
) {
    let Some(mut persisted) = persisted else {
        return;
    };
    let mut changed = false;
    if let Some(runtime) = runtime.as_deref_mut()
        && runtime.tts_selection_dirty
    {
        runtime.tts_selection_dirty = false;
        let backend = runtime.tts_selected.name();
        if persisted.0.smart_actors.tts_backend != backend {
            persisted.0.smart_actors.tts_backend = backend.into();
            changed = true;
        }
    }
    if let Some(microphone) = microphone.as_deref() {
        let backend = microphone.stt_backend.name();
        if persisted.0.smart_actors.stt_backend != backend {
            persisted.0.smart_actors.stt_backend = backend.into();
            changed = true;
        }
    }
    if changed && let Err(error) = persisted.save() {
        hud_state.toast(error);
    }
}

/// The switch of the sway: a press is kept at once, and the chosen pill is the light one.
pub(super) fn switch_the_sway(
    menu: Res<ConfigMenuState>,
    config: Option<ResMut<PersistedConfig>>,
    mut pills: Query<(&SwayPill, Ref<Interaction>, &mut BackgroundColor, &Children)>,
    mut labels: Query<&mut TextColor>,
    mut hud_state: ResMut<SmartActorHudState>,
) {
    let Some(mut config) = config.filter(|_| menu.open) else {
        return;
    };
    let pressed = pills.iter().find_map(|(pill, hand, ..)| {
        (hand.is_changed() && *hand == Interaction::Pressed).then_some(pill.0)
    });
    if let Some(on) = pressed.filter(|on| *on != config.0.evening.sway) {
        config.0.evening.sway = on;
        if let Err(error) = config.save() {
            hud_state.toast(error);
        }
    }
    for (pill, hand, mut background, children) in &mut pills {
        let (pill, label) = if pill.0 == config.0.evening.sway {
            (hud::TEXT, PILL_SELECTED_LABEL)
        } else if *hand == Interaction::None {
            (Color::NONE, hud::MUTED)
        } else {
            (PILL_HOVER, hud::TEXT)
        };
        background.0 = pill;
        for child in children {
            if let Ok(mut color) = labels.get_mut(*child) {
                color.0 = label;
            }
        }
    }
}

#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
pub(super) fn update_config_menu(
    menu: Res<ConfigMenuState>,
    runtime: Option<Res<SmartActorRuntime>>,
    microphone: Option<Res<MicrophoneInputState>>,
    hud_state: Res<SmartActorHudState>,
    mut root: Query<&mut Node, With<ConfigMenuRoot>>,
    mut pills: Query<(&BackendPill, &Interaction, &mut BackgroundColor, &Children)>,
    mut continue_button: Query<
        (&Interaction, &mut BackgroundColor),
        (Or<(With<ContinueButton>, With<LoadSlotButton>)>, Without<BackendPill>),
    >,
    mut statuses: Query<(&RowStatusText, &mut Text, &mut TextColor)>,
    mut pill_labels: Query<&mut TextColor, Without<RowStatusText>>,
) {
    let Ok(mut root_node) = root.single_mut() else {
        return;
    };
    let desired = if menu.open {
        Display::Flex
    } else {
        Display::None
    };
    if root_node.display != desired {
        root_node.display = desired;
    }
    if !menu.open {
        return;
    }

    let runtime = runtime.as_deref();
    // Show the requested backend immediately while the switch is confirming.
    let tts_target = runtime.map(|runtime| {
        runtime
            .tts_selection_pending
            .as_ref()
            .map_or(runtime.tts_selected, |(_, backend)| *backend)
    });
    let stt_selected = microphone
        .as_deref()
        .map(|microphone| microphone.stt_backend);

    for (interaction, mut background) in &mut continue_button {
        background.0 = if *interaction == Interaction::None {
            CONTINUE_BG
        } else {
            CONTINUE_BG_HOVER
        };
    }

    for (pill, interaction, mut background, children) in &mut pills {
        let selected = match (pill.row, pill.choice) {
            (SettingRow::NpcVoices, BackendChoice::Cloud) => tts_target == Some(TtsBackend::Cloud),
            (SettingRow::NpcVoices, BackendChoice::Local) => tts_target == Some(TtsBackend::Local),
            (SettingRow::PlayerVoice, BackendChoice::Cloud) => {
                stt_selected == Some(TranscriptionBackend::Cloud)
            }
            (SettingRow::PlayerVoice, BackendChoice::Local) => {
                stt_selected == Some(TranscriptionBackend::Local)
            }
        };
        let available = runtime.is_some_and(|runtime| match (pill.row, pill.choice) {
            (SettingRow::NpcVoices, BackendChoice::Cloud) => runtime.tts_cloud_available,
            (SettingRow::NpcVoices, BackendChoice::Local) => runtime.tts_local_available,
            (SettingRow::PlayerVoice, BackendChoice::Cloud) => runtime.stt_cloud_available,
            (SettingRow::PlayerVoice, BackendChoice::Local) => runtime.stt_local_available,
        });
        let (pill_background, label_color) = if selected {
            (hud::TEXT, PILL_SELECTED_LABEL)
        } else if !available {
            (Color::NONE, PILL_DISABLED_LABEL)
        } else if *interaction == Interaction::None {
            (Color::NONE, hud::MUTED)
        } else {
            (PILL_HOVER, hud::TEXT)
        };
        background.0 = pill_background;
        for child in children {
            if let Ok(mut label) = pill_labels.get_mut(*child) {
                label.0 = label_color;
            }
        }
    }

    for (row, mut text, mut color) in &mut statuses {
        let (value, value_color) = match row.0 {
            SettingRow::NpcVoices => tts_status_line(&hud_state, runtime),
            SettingRow::PlayerVoice => {
                stt_status_line(hud_state.connection, &hud_state, stt_selected)
            }
        };
        if text.0 != value {
            text.0 = value;
        }
        color.0 = value_color;
    }
}

fn tts_status_line(
    hud_state: &SmartActorHudState,
    runtime: Option<&SmartActorRuntime>,
) -> (String, Color) {
    match hud_state.connection {
        ConnectionUiState::Disabled => ("Disabled in config.ron".into(), hud::OFFLINE),
        ConnectionUiState::Starting => ("Starting…".into(), hud::DEGRADED),
        ConnectionUiState::Offline => ("Actor service offline".into(), hud::OFFLINE),
        ConnectionUiState::Online => match runtime {
            Some(runtime) if runtime.tts_selection_pending.is_some() => {
                ("Switching…".into(), hud::DEGRADED)
            }
            Some(runtime) if runtime.tts_selected == TtsBackend::Off => {
                ("Off — press X to cycle".into(), hud::MUTED)
            }
            Some(runtime) if !runtime.tts_available => ("Unavailable".into(), hud::OFFLINE),
            Some(_) => match hud_state.npc_voice_problem() {
                Some(problem) => (problem.into(), hud::OFFLINE),
                None => ("Working".into(), hud::ONLINE),
            },
            None => ("Unavailable".into(), hud::OFFLINE),
        },
    }
}

fn stt_status_line(
    connection: ConnectionUiState,
    hud_state: &SmartActorHudState,
    selected: Option<TranscriptionBackend>,
) -> (String, Color) {
    match connection {
        ConnectionUiState::Disabled => ("Disabled in config.ron".into(), hud::OFFLINE),
        ConnectionUiState::Starting => ("Starting…".into(), hud::DEGRADED),
        ConnectionUiState::Offline => ("Actor service offline".into(), hud::OFFLINE),
        ConnectionUiState::Online => {
            let Some(selected) = selected else {
                return ("Unavailable".into(), hud::OFFLINE);
            };
            let (state, detail) = hud_state.transcription_status(selected);
            let label = match state {
                VoiceModelUiState::Checking => "Checking…",
                VoiceModelUiState::NotLoaded => "Standby",
                VoiceModelUiState::Loading => "Loading…",
                VoiceModelUiState::Transcribing => "Transcribing…",
                VoiceModelUiState::Ready => "Working",
                VoiceModelUiState::Failed => "Failed",
                VoiceModelUiState::Unavailable => "Unavailable",
            };
            let detail: String = detail.chars().take(64).collect();
            let text = if detail.is_empty() {
                label.to_string()
            } else {
                format!("{label} — {detail}")
            };
            (text, state.color())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_spawns_hidden_with_all_controls() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_config_menu);
        app.update();

        let mut root_query = app
            .world_mut()
            .query_filtered::<&Node, With<ConfigMenuRoot>>();
        let root = root_query.single(app.world()).expect("menu root exists");
        assert_eq!(root.display, Display::None);

        let mut pill_query = app.world_mut().query::<&BackendPill>();
        assert_eq!(pill_query.iter(app.world()).count(), 4);

        let mut continue_query = app.world_mut().query::<&ContinueButton>();
        assert_eq!(continue_query.iter(app.world()).count(), 1);

        let mut status_query = app.world_mut().query::<&RowStatusText>();
        assert_eq!(status_query.iter(app.world()).count(), 2);

        let mut sway = app.world_mut().query::<&SwayPill>();
        let sway: Vec<bool> = sway.iter(app.world()).map(|pill| pill.0).collect();
        assert_eq!(sway, [true, false]);
    }

    /// The pill that holds is the light one, and a press on the other is heard only while the menu
    /// is open. What is kept here is not written to the disk: nothing is changed by the test.
    #[test]
    fn the_sway_has_a_switch() {
        let mut app = App::new();
        app.init_resource::<ConfigMenuState>()
            .init_resource::<SmartActorHudState>()
            .insert_resource(PersistedConfig(crate::config::AppConfig::default()))
            .add_systems(Startup, spawn_config_menu)
            .add_systems(Update, switch_the_sway);
        app.update();
        let lit = |app: &mut App| {
            let world = app.world_mut();
            let mut pills = world.query::<(&SwayPill, &BackgroundColor)>();
            let lit = pills.iter(world).filter(|(_, color)| color.0 == hud::TEXT);
            lit.map(|(pill, _)| pill.0).collect::<Vec<_>>()
        };
        assert!(lit(&mut app).is_empty(), "the menu is shut");
        app.world_mut().resource_mut::<ConfigMenuState>().open = true;
        app.update();
        assert_eq!(lit(&mut app), [true]);
        let mut config = app.world_mut().resource_mut::<PersistedConfig>();
        config.0.evening.sway = false;
        app.update();
        assert_eq!(lit(&mut app), [false]);
        // A press on the one that holds already changes nothing, and so writes nothing.
        let world = app.world_mut();
        let mut pills = world.query::<(Entity, &SwayPill)>();
        let off = pills.iter(world).find(|(_, pill)| !pill.0).unwrap().0;
        world.entity_mut(off).insert(Interaction::Pressed);
        app.update();
        assert!(!app.world().resource::<PersistedConfig>().0.evening.sway);
        assert_eq!(lit(&mut app), [false]);
    }

    #[test]
    fn a_long_slot_list_scrolls_inside_a_panel_that_fits_the_screen() {
        let mut app = App::new();
        app.init_resource::<ConfigMenuState>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(Startup, spawn_config_menu)
            .add_systems(Update, scroll_save_slots);
        app.update();
        let world = app.world_mut();
        let panel = world
            .query::<(&Name, &Node)>()
            .iter(world)
            .find(|(name, _)| name.as_str() == "Config menu panel")
            .map(|(_, node)| node.max_height)
            .unwrap();
        assert_eq!(panel, percent(92));
        let list = {
            let (entity, node) = world
                .query_filtered::<(Entity, &Node), With<SaveSlotList>>()
                .single(world)
                .unwrap();
            assert_eq!(node.overflow.y, OverflowAxis::Scroll);
            assert_eq!(node.min_height, px(0));
            entity
        };
        // 246 rows of 36 px under a 600 px window onto them, at scale 2.
        world.entity_mut(list).insert(ComputedNode {
            content_size: Vec2::new(880.0, 2.0 * 246.0 * 36.0),
            size: Vec2::new(880.0, 1200.0),
            inverse_scale_factor: 0.5,
            ..default()
        });
        let scrolled = |app: &App| app.world().get::<ScrollPosition>(list).unwrap().y;
        let turn = |app: &mut App, lines: f32| {
            app.world_mut()
                .resource_mut::<AccumulatedMouseScroll>()
                .delta
                .y = lines;
            app.update();
        };
        // Closed, the wheel is the game's.
        turn(&mut app, -3.0);
        assert_eq!(scrolled(&app), 0.0);
        app.world_mut().resource_mut::<ConfigMenuState>().open = true;
        turn(&mut app, -3.0);
        assert_eq!(scrolled(&app), 108.0);
        turn(&mut app, -1000.0);
        assert_eq!(scrolled(&app), 246.0 * 36.0 - 600.0);
        turn(&mut app, 1000.0);
        assert_eq!(scrolled(&app), 0.0);
    }

    #[test]
    fn the_menu_tells_how_to_come_to_the_saves_of_the_other_city() {
        let level = std::env::temp_dir().join(format!("cathedral-menu-{}", std::process::id()));
        let climbs = level.join("terraces");
        std::fs::create_dir_all(&climbs).unwrap();
        // The list reads no more of a slot than its first line.
        let header = save::SlotHeader {
            version: cathedral_sim::CHECKPOINT_VERSION,
            label: cathedral_sim::CheckpointLabel {
                day: 2,
                office: cathedral_sim::Office::Dayspring,
                area: None,
            },
            saved_at_unix: 0,
        };
        let line = serde_json::to_string(&header).unwrap() + "\n";
        let told = |dir: &std::path::Path| -> Vec<String> {
            let mut app = App::new();
            app.insert_resource(ConfigMenuState { open: true })
                .insert_resource(SaveSlots { dir: dir.into() })
                .add_systems(Startup, spawn_config_menu)
                .add_systems(Update, refresh_save_slots);
            app.update();
            let world = app.world_mut();
            let rows = world
                .query_filtered::<&Children, With<SaveSlotList>>()
                .single(world)
                .unwrap();
            let texts = rows.into_iter().filter_map(|row| world.get::<Text>(*row));
            texts.map(|text| text.0.clone()).collect()
        };
        let none = "No saved cities yet. F6 saves this one; F9 loads it back.";
        assert_eq!(told(&climbs), [none]);
        assert_eq!(told(&level), [none]);

        for slot in ["quick", "evening"] {
            std::fs::write(level.join(format!("{slot}.save")), &line).unwrap();
        }
        let level_ones = "Saved in the level city: 2. To play there, start the game with \
                          CATHEDRAL_CITY=level.";
        assert_eq!(told(&climbs), [none, level_ones]);
        // Two rows with their buttons, and no word of another city.
        assert!(told(&level).is_empty());

        std::fs::write(climbs.join("quick.save"), &line).unwrap();
        assert_eq!(told(&climbs), [level_ones]);
        let climbing_one = "Saved in the city that climbs: 1. To play there, start the game with \
                            CATHEDRAL_CITY=terraces.";
        assert_eq!(told(&level), [climbing_one]);
        let _ = std::fs::remove_dir_all(&level);
    }

    #[test]
    fn tts_status_reports_lifecycle() {
        let mut hud_state = SmartActorHudState::default();
        let mut runtime = SmartActorRuntime::starting(false);
        hud_state.connection = ConnectionUiState::Offline;
        assert_eq!(
            tts_status_line(&hud_state, Some(&runtime)).0,
            "Actor service offline"
        );
        hud_state.connection = ConnectionUiState::Online;

        runtime.connected = true;
        runtime.ready = true;
        runtime.tts_available = true;
        runtime.tts_selected = TtsBackend::Local;
        assert_eq!(tts_status_line(&hud_state, Some(&runtime)).0, "Working");
        runtime.tts_selected = TtsBackend::Cloud;
        hud_state.apply_npc_voice_status("degraded", Some("ElevenLabs is out of credits"));
        assert_eq!(
            tts_status_line(&hud_state, Some(&runtime)).0,
            "ElevenLabs is out of credits"
        );

        runtime.tts_selection_pending = Some(("tts-mode-1".into(), TtsBackend::Cloud));
        assert_eq!(tts_status_line(&hud_state, Some(&runtime)).0, "Switching…");

        runtime.tts_selection_pending = None;
        runtime.tts_selected = TtsBackend::Off;
        assert_eq!(
            tts_status_line(&hud_state, Some(&runtime)).0,
            "Off — press X to cycle"
        );
    }

    #[test]
    fn stt_status_follows_selected_backend() {
        let mut hud_state = SmartActorHudState::default();
        hud_state.set_transcription_capabilities(true, true);

        let (cloud, _) = stt_status_line(
            ConnectionUiState::Online,
            &hud_state,
            Some(TranscriptionBackend::Cloud),
        );
        assert!(cloud.starts_with("Working"), "was: {cloud}");

        hud_state.apply_transcription_status("local", "loading", Some("Downloading model"));
        let (local, _) = stt_status_line(
            ConnectionUiState::Online,
            &hud_state,
            Some(TranscriptionBackend::Local),
        );
        assert_eq!(local, "Loading… — Downloading model");
    }
}

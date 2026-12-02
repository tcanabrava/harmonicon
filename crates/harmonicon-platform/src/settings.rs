// SPDX-License-Identifier: MIT

//! Persisted player settings (audio levels, chosen note theme).
//!
//! Read at startup with [`figment`] — defaults layered under the on-disk file so
//! a missing or partial file still works — and written back with `serde_json`
//! whenever a setting changes. The file lives in the user's config directory at
//! `<config>/harmonicon/settings.json`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::assets_management::{SelectedNoteTheme2d, SelectedTheme, ShowNoteNumbers};
use crate::content_packs::ContentSources;
use harmonicon_audio::AudioSettings;
use harmonicon_audio::pitch_detect::PitchAlgorithm;
use harmonicon_core::instrument::InstrumentKind;

/// Whether adaptive difficulty (`gameplay::adaptive_difficulty`) gates note
/// visibility at all — a single global preference, not per-song (unlike the
/// "learned" progress it uses once on, which stays per-song in
/// `profile::SongRecord::phrase_learned`). Off by default: it's an opt-in
/// aid, not something a new player should discover mid-song via a pause
/// menu toggle they didn't know existed. Edited on the Options page;
/// `gameplay::adaptive_difficulty::setup_adaptive_difficulty` reads it when
/// seeding a song's live `AdaptiveDifficulty::enabled`, and the pause
/// menu's own toggle flips both this and that live resource together, for
/// an immediate mid-song effect that also persists as the new default.
#[derive(Resource, Default)]
pub struct AdaptiveDifficultyEnabled(pub bool);

/// Whether the game window runs borderless-fullscreen. Edited on the Options
/// page; `apply_fullscreen` mirrors this onto the primary window's
/// `WindowMode` whenever it changes (including once at startup, since the
/// Startup load marks it changed).
#[derive(Resource, Default)]
pub struct FullscreenEnabled(pub bool);

/// Whether scored note visuals (the falling-note highway in Play 2D)
/// use the fixed colorblind-safe blow/draw pair
/// (`theme::COLORBLIND_NOTE_COLORS`) instead of the active theme's own note
/// colors. Off by default, same "opt-in, not sprung on a new player"
/// reasoning as [`AdaptiveDifficultyEnabled`]. Edited on the Options page;
/// `gameplay_2d`'s note spawners/tinters read it (via
/// `theme::effective_note_colors`) alongside `theme::LoadedTheme::
/// note_colors` every time they resolve a note's blow/draw color.
#[derive(Resource, Default)]
pub struct ColorblindPalette(pub bool);

/// Whether the highway's decorative motion is stilled: the head pop on a hit
/// (a miss's shrink becomes immediate — it's a state, not a flourish), the
/// flowing technique animations on note tails and the hold shimmer, and the
/// skill tree's collapse and slide
/// transitions (which jump to their end state). The
/// notes themselves still scroll: that *is* the game, and the hit line never
/// moves either way. Off by default; edited on the Options page and read by
/// `gameplay::note_feedback::judged_scale`, the tail animators and
/// `lesson_tree::transition::transition_step`. Exists
/// ahead of any camera shake or larger pulse, so those can be gated from
/// day one rather than retrofitted.
#[derive(Resource, Default)]
pub struct ReducedMotion(pub bool);

/// The Bending Trainer's precision controls — its "Advanced" drawer.
///
/// **One resource rather than a resource per knob**, unlike every setting
/// above it: these are one screen's worth of preferences, always read
/// together, and each persisted resource is a field in both
/// `PersistedSettings` bundles — seven more would crowd out the settings
/// that genuinely are independent.
///
/// Every field is a *preference*, persisted here rather than on the player
/// profile, which holds per-target performance evidence
/// (`profile::DrillRecord`) instead. The one field that is a measurement
/// rather than a taste — [`natural_center_cents`](Self::natural_center_cents)
/// — is here because it describes the *instrument*, not the player's
/// progress: it stays true across every session with that harp and means
/// nothing about how well anyone plays it.
#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BendingTrainerSettings {
    /// How close to the target counts as centred, in cents.
    pub tolerance_cents: f32,
    /// Seconds centred before the drill credits a controlled attempt.
    pub hold_secs: f32,
    /// Seconds before an unfinished drill attempt ends (as a miss if the
    /// player was audibly trying, a skip otherwise).
    pub timeout_secs: f32,
    /// Concert-pitch reference. A real harp is not always at 440.
    pub a4_hz: f32,
    /// Seconds of pitch history the bend rail draws behind the live marker.
    pub trace_secs: f32,
    /// How hard the *drawn* path is smoothed, 0 (raw) to 0.9. Display only:
    /// the stability residual is always computed from raw samples, or
    /// "steadiness" would become a function of a display knob.
    pub trace_smoothing: f32,
    /// Metronome pulses per beat that the Repeated practice shape asks a
    /// bend on. 1 = on the beat.
    pub subdivision: u8,
    /// Whether the Advanced drawer is open, remembered across visits.
    pub advanced_open: bool,
    /// Measured natural-reed centre in cents, keyed `"{key}:{hole}"` (e.g.
    /// `"C:2"`) — captured by the readiness check, subtracted from readings
    /// on that hole. Real reeds sit where they sit; an equal-tempered table
    /// is an orientation, not ground truth.
    pub natural_center_cents: std::collections::HashMap<String, f32>,
}

impl Default for BendingTrainerSettings {
    fn default() -> Self {
        Self {
            tolerance_cents: 6.0,
            hold_secs: 0.5,
            timeout_secs: 12.0,
            a4_hz: 440.0,
            trace_secs: 3.0,
            trace_smoothing: 0.0,
            subdivision: 1,
            advanced_open: false,
            natural_center_cents: std::collections::HashMap::new(),
        }
    }
}

impl BendingTrainerSettings {
    /// Inclusive bounds for each knob, as `(min, max)`. Public so the UI's
    /// steppers and [`clamped`](Self::clamped) cannot disagree about what
    /// is reachable.
    pub const TOLERANCE_CENTS: (f32, f32) = (1.0, 30.0);
    pub const HOLD_SECS: (f32, f32) = (0.1, 3.0);
    pub const TIMEOUT_SECS: (f32, f32) = (4.0, 60.0);
    /// Roughly A415 (baroque) to A466 — the range a real instrument or
    /// ensemble might actually ask for.
    pub const A4_HZ: (f32, f32) = (415.0, 466.0);
    pub const TRACE_SECS: (f32, f32) = (1.0, 10.0);
    pub const TRACE_SMOOTHING: (f32, f32) = (0.0, 0.9);
    pub const SUBDIVISION: (u8, u8) = (1, 4);

    /// The same values with every knob forced back inside its bounds.
    /// `settings.json` is a plain file a player can edit, and a
    /// `tolerance_cents` of `0` or a `trace_secs` of `-1` would otherwise
    /// reach the trainer's maths as a divide-by-zero or an empty window.
    #[must_use]
    pub fn clamped(mut self) -> Self {
        let clamp = |v: f32, (lo, hi): (f32, f32)| if v.is_finite() { v.clamp(lo, hi) } else { lo };
        self.tolerance_cents = clamp(self.tolerance_cents, Self::TOLERANCE_CENTS);
        self.hold_secs = clamp(self.hold_secs, Self::HOLD_SECS);
        self.timeout_secs = clamp(self.timeout_secs, Self::TIMEOUT_SECS);
        self.a4_hz = clamp(self.a4_hz, Self::A4_HZ);
        self.trace_secs = clamp(self.trace_secs, Self::TRACE_SECS);
        self.trace_smoothing = clamp(self.trace_smoothing, Self::TRACE_SMOOTHING);
        self.subdivision = self.subdivision.clamp(Self::SUBDIVISION.0, Self::SUBDIVISION.1);
        self
    }

    /// Key for [`natural_center_cents`](Self::natural_center_cents) — the
    /// harp key and hole, since a measured reed centre belongs to one
    /// physical instrument, not to a (hole, technique) skill the way
    /// `profile::DrillRecord` does.
    #[must_use]
    pub fn center_key(harp_key: &str, hole: u8) -> String {
        format!("{harp_key}:{hole}")
    }
}

/// "My instruments": what the player holds, remembered across songs and
/// sessions. The pre-song page opens on these rather than on the chart's
/// own, and saves each answer back here, so a player tuned to Drop D or
/// owning a B-foot flute says so once.
///
/// `None` means "whatever each chart asks for": the default, and what
/// picking a chart's own tuning ("as written") goes back to.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyInstruments {
    /// The last choice from Select Instrument in the full app.
    pub active: Option<InstrumentKind>,
    /// The instrument selected by a dedicated launcher for this session.
    #[serde(skip)]
    pub fixed_instrument: Option<InstrumentKind>,
    pub clarinet_key: Option<harmonicon_core::instrument::clarinet::ClarinetKey>,
    /// The guitar's tuning, by `harmonicon_core::instrument::guitar::Tuning`
    /// id (`"drop-d"`). An id no tuning has any more reads as `None`.
    pub guitar_tuning: Option<String>,
    /// Bass tuning is independent of the guitar, using the bass preset ids.
    pub bass_tuning: Option<String>,
    pub bass_capo: Option<u8>,
    pub cavaquinho_tuning: Option<String>,
    pub cavaquinho_capo: Option<u8>,
    /// The fret the guitar's capo sits on, `Some(0)` for none.
    pub guitar_capo: Option<u8>,
    /// The flute's foot joint.
    pub flute_foot: Option<harmonicon_core::instrument::flute::FootJoint>,
    /// How Play 2D draws a flute part, switched from its pause menu.
    pub flute_view: FluteView,
    /// The singer's voice type, deciding the range a voice is trained and
    /// scored in. `None` follows each song's own.
    pub voice_type: Option<harmonicon_core::instrument::voice::VoiceType>,
}

impl MyInstruments {
    /// The launcher takes precedence over the player's saved choice.
    pub fn active(&self) -> InstrumentKind {
        self.fixed_instrument.or(self.active).unwrap_or_default()
    }

    /// Apply saved family settings at the inventory boundary, shared by trainer
    /// entry points. Unconfigured families retain their registered defaults.
    pub fn trainer_instrument(
        &self,
        kind: harmonicon_core::instrument::InstrumentKind,
    ) -> harmonicon_core::instrument::Instrument {
        use harmonicon_core::instrument::Instrument;
        let mut instrument = kind.default_instrument();
        match &mut instrument {
            Instrument::Fretted(setup) => {
                if let Some(preset) = self
                    .fretted_tuning(setup.kind)
                    .and_then(|id| setup.tuning_presets().iter().find(|preset| preset.id == id))
                {
                    setup.strings = preset.strings.to_vec();
                }
                setup.capo = self.fretted_capo(setup.kind).unwrap_or(0).min(setup.frets);
            }
            Instrument::Flute(setup) => setup.foot = self.flute_foot.unwrap_or_default(),
            Instrument::Clarinet(setup) => setup.key = self.clarinet_key.unwrap_or_default(),
            Instrument::Voice(setup) => setup.voice_type = self.voice_type.unwrap_or_default(),
            _ => {}
        }
        instrument
    }

    pub fn fretted_tuning(
        &self,
        kind: harmonicon_core::instrument::fretted_strings::FrettedKind,
    ) -> Option<&str> {
        use harmonicon_core::instrument::fretted_strings::FrettedKind;
        match kind {
            FrettedKind::Guitar => self.guitar_tuning.as_deref(),
            FrettedKind::Bass => self.bass_tuning.as_deref(),
            FrettedKind::Cavaquinho => self.cavaquinho_tuning.as_deref(),
        }
    }
    pub fn set_fretted_tuning(
        &mut self,
        kind: harmonicon_core::instrument::fretted_strings::FrettedKind,
        value: Option<String>,
    ) {
        use harmonicon_core::instrument::fretted_strings::FrettedKind;
        *match kind {
            FrettedKind::Guitar => &mut self.guitar_tuning,
            FrettedKind::Bass => &mut self.bass_tuning,
            FrettedKind::Cavaquinho => &mut self.cavaquinho_tuning,
        } = value;
    }
    pub fn fretted_capo(
        &self,
        kind: harmonicon_core::instrument::fretted_strings::FrettedKind,
    ) -> Option<u8> {
        use harmonicon_core::instrument::fretted_strings::FrettedKind;
        match kind {
            FrettedKind::Guitar => self.guitar_capo,
            FrettedKind::Bass => self.bass_capo,
            FrettedKind::Cavaquinho => self.cavaquinho_capo,
        }
    }
    pub fn set_fretted_capo(
        &mut self,
        kind: harmonicon_core::instrument::fretted_strings::FrettedKind,
        value: Option<u8>,
    ) {
        use harmonicon_core::instrument::fretted_strings::FrettedKind;
        *match kind {
            FrettedKind::Guitar => &mut self.guitar_capo,
            FrettedKind::Bass => &mut self.bass_capo,
            FrettedKind::Cavaquinho => &mut self.cavaquinho_capo,
        } = value;
    }
}

/// How a flute part is drawn: as its fingerings on the flute's keys, or as
/// its notes on a row per pitch the song uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FluteView {
    #[default]
    Fingering,
    Notes,
}

/// How the Song Editor's action buttons (transport strip, mod panel,
/// timeline tools, ...) render their icon/label — see
/// `song_editor::panel_widgets::spawn_button_shell`, which is the one place
/// that reads this. `TextOnly` is the default so an existing player's UI
/// doesn't change until they opt in.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum ActionButtonStyle {
    IconOnly,
    TextBesideIcon,
    #[default]
    TextOnly,
}

impl ActionButtonStyle {
    /// All three styles, in the order the Options combobox lists them.
    pub fn all() -> &'static [ActionButtonStyle] {
        &[
            ActionButtonStyle::IconOnly,
            ActionButtonStyle::TextBesideIcon,
            ActionButtonStyle::TextOnly,
        ]
    }

    /// Locale key for this style's combobox label — a real UI phrase,
    /// unlike `PitchAlgorithm::label`'s bare acronyms, so this goes through
    /// `loc.msg` rather than being shown directly.
    pub fn loc_key(self) -> &'static str {
        match self {
            ActionButtonStyle::IconOnly => "options-button-style-icon-only",
            ActionButtonStyle::TextBesideIcon => "options-button-style-text-beside-icon",
            ActionButtonStyle::TextOnly => "options-button-style-text-only",
        }
    }

    /// Inverse of [`loc_key`](Self::loc_key) resolved against `loc` — for UI
    /// that deals in the combobox's plain selected string rather than the
    /// enum itself. `None` for anything that isn't one of [`Self::all`]'s
    /// current labels.
    pub fn from_localized_label(
        loc: &crate::localization::Localization,
        label: &str,
    ) -> Option<Self> {
        use crate::localization::LocalizationExt;
        Self::all().iter().copied().find(|s| &*loc.msg(s.loc_key()) == label)
    }
}

/// The on-disk shape of the settings. `#[serde(default)]` lets an older or
/// hand-edited file omit fields and still load.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
struct Settings {
    music_volume: f32,
    metronome_volume: f32,
    input_latency_ms: i32,
    note_theme_2d: String,
    ui_theme: String,
    pitch_algorithm: PitchAlgorithm,
    input_device: String,
    show_note_numbers: bool,
    adaptive_difficulty_enabled: bool,
    fullscreen: bool,
    colorblind_palette: bool,
    reduced_motion: bool,
    action_button_style: ActionButtonStyle,
    bending_trainer: BendingTrainerSettings,
    content_sources: ContentSources,
    my_instruments: MyInstruments,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music_volume: 0.8,
            metronome_volume: 0.7,
            input_latency_ms: 0,
            note_theme_2d: "circular".into(),
            ui_theme: "dark".into(),
            pitch_algorithm: PitchAlgorithm::default(),
            input_device: String::new(),
            show_note_numbers: false,
            adaptive_difficulty_enabled: false,
            fullscreen: false,
            colorblind_palette: false,
            reduced_motion: false,
            action_button_style: ActionButtonStyle::default(),
            bending_trainer: BendingTrainerSettings::default(),
            content_sources: ContentSources::default(),
            my_instruments: MyInstruments::default(),
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    super::paths::config_file("settings.json")
}

/// Defaults overlaid with whatever the file provides; see
/// [`super::paths::load_json_over_defaults`] for why one bad field costs only
/// that field.
fn load_settings() -> Settings {
    settings_path().map(|path| super::paths::load_json_over_defaults(&path)).unwrap_or_default()
}

#[cfg(test)]
fn settings_from_json(text: &str) -> (Settings, Vec<String>) {
    super::paths::json_over_defaults(text)
}

fn save_settings(settings: &Settings) {
    let Some(path) = settings_path() else {
        warn!("No writable config directory; settings not saved");
        return;
    };
    if let Some(parent) = path.parent()
        && let Err(err) = std::fs::create_dir_all(parent)
    {
        warn!("Could not create config dir {}: {err}", parent.display());
        return;
    }
    match serde_json::to_string_pretty(settings) {
        Ok(json) => {
            if let Err(err) = harmonicon_core::config_file::write_atomic(&path, &json) {
                warn!("Could not write settings to {}: {err}", path.display());
            }
        }
        Err(err) => warn!("Could not serialize settings: {err}"),
    }
}

/// How long to wait after the last settings change before actually writing
/// to disk. Without this, dragging a volume slider (which changes
/// `AudioSettings` every frame) would rewrite `settings.json` every frame
/// too; debouncing coalesces a burst of changes into one write.
const SAVE_DEBOUNCE_SECS: f32 = 0.5;

/// Seconds left before a pending settings change is written to disk.
/// `None` means nothing has changed since the last save.
#[derive(Resource, Default)]
struct PendingSave(Option<f32>);

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioSettings>()
            .init_resource::<AdaptiveDifficultyEnabled>()
            .init_resource::<FullscreenEnabled>()
            .init_resource::<ColorblindPalette>()
            .init_resource::<ReducedMotion>()
            .init_resource::<ActionButtonStyle>()
            .init_resource::<BendingTrainerSettings>()
            .init_resource::<ContentSources>()
            .init_resource::<MyInstruments>()
            .init_resource::<PendingSave>()
            .add_systems(Startup, apply_loaded_settings)
            // Save whenever a persisted resource changes. The Startup load
            // also marks them changed, so the file is created on first run
            // (after one debounce interval).
            .add_systems(
                Update,
                (
                    mark_settings_dirty.run_if(|s: PersistedSettings| s.is_changed()),
                    tick_pending_save,
                    apply_fullscreen,
                )
                    .chain(),
            )
            // Don't lose a change made just before quitting to the debounce
            // window — flush it immediately once exit is requested.
            .add_systems(Last, flush_pending_save_on_exit);
    }
}

/// Loads the saved settings into the live resources at startup. `pub` so
/// other Startup systems that need the loaded values (e.g. audio capture
/// reading `AudioSettings::input_device`) can order themselves `.after` it.
pub fn apply_loaded_settings(mut live: PersistedSettingsMut) {
    let settings = load_settings();
    info!("Loaded settings: {settings:?}");
    live.apply(settings);
}

/// Every resource persisted to `settings.json`, read-only. A new setting is
/// a field here and in [`PersistedSettingsMut`], plus a line in
/// [`to_settings`](Self::to_settings) and [`PersistedSettingsMut::apply`];
/// the load, change-detection and save systems then cover it.
#[derive(SystemParam)]
struct PersistedSettings<'w> {
    audio: Res<'w, AudioSettings>,
    theme_2d: Res<'w, SelectedNoteTheme2d>,
    ui_theme: Res<'w, SelectedTheme>,
    note_numbers: Res<'w, ShowNoteNumbers>,
    adaptive_difficulty: Res<'w, AdaptiveDifficultyEnabled>,
    fullscreen: Res<'w, FullscreenEnabled>,
    colorblind_palette: Res<'w, ColorblindPalette>,
    reduced_motion: Res<'w, ReducedMotion>,
    action_button_style: Res<'w, ActionButtonStyle>,
    bending_trainer: Res<'w, BendingTrainerSettings>,
    content_sources: Res<'w, ContentSources>,
    my_instruments: Res<'w, MyInstruments>,
}

impl PersistedSettings<'_> {
    fn is_changed(&self) -> bool {
        self.audio.is_changed()
            || self.theme_2d.is_changed()
            || self.ui_theme.is_changed()
            || self.note_numbers.is_changed()
            || self.adaptive_difficulty.is_changed()
            || self.fullscreen.is_changed()
            || self.colorblind_palette.is_changed()
            || self.reduced_motion.is_changed()
            || self.action_button_style.is_changed()
            || self.bending_trainer.is_changed()
            || self.content_sources.is_changed()
            || self.my_instruments.is_changed()
    }

    fn to_settings(&self) -> Settings {
        Settings {
            music_volume: self.audio.music_volume,
            metronome_volume: self.audio.metronome_volume,
            input_latency_ms: self.audio.input_latency_ms,
            pitch_algorithm: self.audio.pitch_algorithm,
            input_device: self.audio.input_device.clone(),
            note_theme_2d: self.theme_2d.0.clone(),
            ui_theme: self.ui_theme.0.id().into(),
            show_note_numbers: self.note_numbers.0,
            adaptive_difficulty_enabled: self.adaptive_difficulty.0,
            fullscreen: self.fullscreen.0,
            colorblind_palette: self.colorblind_palette.0,
            reduced_motion: self.reduced_motion.0,
            action_button_style: *self.action_button_style,
            bending_trainer: self.bending_trainer.clone(),
            content_sources: self.content_sources.clone(),
            my_instruments: self.my_instruments.clone(),
        }
    }
}

/// The writable twin of [`PersistedSettings`], used once, at startup.
#[derive(SystemParam)]
pub struct PersistedSettingsMut<'w> {
    audio: ResMut<'w, AudioSettings>,
    theme_2d: ResMut<'w, SelectedNoteTheme2d>,
    ui_theme: ResMut<'w, SelectedTheme>,
    note_numbers: ResMut<'w, ShowNoteNumbers>,
    adaptive_difficulty: ResMut<'w, AdaptiveDifficultyEnabled>,
    fullscreen: ResMut<'w, FullscreenEnabled>,
    colorblind_palette: ResMut<'w, ColorblindPalette>,
    reduced_motion: ResMut<'w, ReducedMotion>,
    action_button_style: ResMut<'w, ActionButtonStyle>,
    bending_trainer: ResMut<'w, BendingTrainerSettings>,
    content_sources: ResMut<'w, ContentSources>,
    my_instruments: ResMut<'w, MyInstruments>,
}

impl PersistedSettingsMut<'_> {
    fn apply(&mut self, settings: Settings) {
        self.audio.music_volume = settings.music_volume;
        self.audio.metronome_volume = settings.metronome_volume;
        self.audio.input_latency_ms = settings.input_latency_ms;
        self.audio.pitch_algorithm = settings.pitch_algorithm;
        self.audio.input_device = settings.input_device;
        self.theme_2d.0 = settings.note_theme_2d;
        self.ui_theme.0 = crate::theme::Appearance::from_saved(&settings.ui_theme);
        self.note_numbers.0 = settings.show_note_numbers;
        self.adaptive_difficulty.0 = settings.adaptive_difficulty_enabled;
        self.fullscreen.0 = settings.fullscreen;
        self.colorblind_palette.0 = settings.colorblind_palette;
        self.reduced_motion.0 = settings.reduced_motion;
        *self.action_button_style = settings.action_button_style;
        // Clamped on the way in, not just on the way out: `settings.json` is
        // a plain file, and an out-of-range value would otherwise reach the
        // trainer's maths before the player ever opens the drawer.
        *self.bending_trainer = settings.bending_trainer.clamped();
        *self.content_sources = settings.content_sources;
        *self.my_instruments = MyInstruments {
            fixed_instrument: self.my_instruments.fixed_instrument,
            ..settings.my_instruments
        };
    }
}

/// (Re)starts the debounce countdown — called only when something actually
/// changed this frame, so a burst of changes (e.g. dragging a slider)
/// coalesces into one save `SAVE_DEBOUNCE_SECS` after the last of them.
fn mark_settings_dirty(mut pending: ResMut<PendingSave>) {
    pending.0 = Some(SAVE_DEBOUNCE_SECS);
}

/// Advances a pending-save countdown by `dt` seconds. Returns whether the
/// save should fire now, and the countdown's new state.
fn tick_debounce(remaining: Option<f32>, dt: f32) -> (bool, Option<f32>) {
    let Some(remaining) = remaining else {
        return (false, None);
    };
    let remaining = remaining - dt;
    if remaining > 0.0 { (false, Some(remaining)) } else { (true, None) }
}

/// Ticks the debounce countdown; once it elapses, writes the current
/// resource values to disk exactly once.
fn tick_pending_save(time: Res<Time>, mut pending: ResMut<PendingSave>, live: PersistedSettings) {
    // Nothing pending is the usual state; don't rewrite it every frame.
    if pending.0.is_none() {
        return;
    }
    let (should_save, remaining) = tick_debounce(pending.0, time.delta_secs());
    pending.0 = remaining;
    if should_save {
        save_settings(&live.to_settings());
    }
}

/// Flushes a pending save immediately when the app is exiting, so a change
/// made just before quitting isn't lost to the debounce window.
fn flush_pending_save_on_exit(
    mut exit: MessageReader<AppExit>,
    mut pending: ResMut<PendingSave>,
    live: PersistedSettings,
) {
    if exit.read().next().is_none() || pending.0.is_none() {
        return;
    }
    pending.0 = None;
    save_settings(&live.to_settings());
}

/// Mirrors [`FullscreenEnabled`] onto the primary window's `WindowMode`.
/// Borderless (not exclusive) fullscreen, so toggling doesn't require a
/// video-mode change/re-negotiation with the display server.
fn apply_fullscreen(
    fullscreen: Res<FullscreenEnabled>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !fullscreen.is_changed() {
        return;
    }
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    window.mode = if fullscreen.0 {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{Localization, LocalizationExt};
    use figment::{
        Figment,
        providers::{Format, Json, Serialized},
    };

    // ── BendingTrainerSettings ───────────────────────────────────────────

    #[test]
    fn trainer_defaults_reproduce_the_previously_hardcoded_behaviour() {
        let s = BendingTrainerSettings::default();
        assert_eq!(s.tolerance_cents, 6.0);
        assert_eq!(s.hold_secs, 0.5);
        assert_eq!(s.timeout_secs, 12.0);
        assert_eq!(s.a4_hz, 440.0);
        assert_eq!(s.trace_secs, 3.0);
        assert_eq!(s.trace_smoothing, 0.0, "smoothing is opt-in, not default");
        assert_eq!(s.subdivision, 1);
        assert!(!s.advanced_open);
        assert_eq!(s.clone().clamped(), s, "defaults must be inside bounds");
    }

    #[test]
    fn a_hand_edited_settings_file_cannot_push_a_knob_out_of_range() {
        let wild = BendingTrainerSettings {
            tolerance_cents: 0.0,
            hold_secs: -4.0,
            timeout_secs: 9_000.0,
            a4_hz: 12.0,
            trace_secs: f32::NAN,
            trace_smoothing: 5.0,
            subdivision: 250,
            ..default()
        }
        .clamped();
        assert_eq!(wild.tolerance_cents, BendingTrainerSettings::TOLERANCE_CENTS.0);
        assert_eq!(wild.hold_secs, BendingTrainerSettings::HOLD_SECS.0);
        assert_eq!(wild.timeout_secs, BendingTrainerSettings::TIMEOUT_SECS.1);
        assert_eq!(wild.a4_hz, BendingTrainerSettings::A4_HZ.0);
        // NaN can't be clamped into range — it takes the floor rather than
        // propagating into the trace window's arithmetic.
        assert_eq!(wild.trace_secs, BendingTrainerSettings::TRACE_SECS.0);
        assert_eq!(wild.trace_smoothing, BendingTrainerSettings::TRACE_SMOOTHING.1);
        assert_eq!(wild.subdivision, BendingTrainerSettings::SUBDIVISION.1);
    }

    #[test]
    fn an_older_settings_file_loads_with_trainer_defaults() {
        let older: Settings =
            serde_json::from_str(r#"{"music_volume":0.5,"input_latency_ms":20}"#).unwrap();
        assert_eq!(older.music_volume, 0.5);
        assert_eq!(older.input_latency_ms, 20);
        assert_eq!(older.bending_trainer, BendingTrainerSettings::default());
    }

    #[test]
    fn my_instruments_follow_each_chart_until_the_player_says_otherwise() {
        let older: Settings = serde_json::from_str(r#"{"music_volume":0.5}"#).unwrap();
        assert_eq!(older.my_instruments, MyInstruments::default());
        assert_eq!(older.my_instruments.guitar_tuning, None);
        assert_eq!(older.my_instruments.flute_foot, None);
        assert_eq!(older.my_instruments.flute_view, FluteView::Fingering);
        assert_eq!(older.my_instruments.active(), InstrumentKind::Harmonica);
    }

    #[test]
    fn my_instruments_round_trip_through_the_settings_file() {
        let mine = MyInstruments {
            active: Some(harmonicon_core::instrument::InstrumentKind::Flute),
            fixed_instrument: None,
            clarinet_key: Some(harmonicon_core::instrument::clarinet::ClarinetKey::A),
            cavaquinho_tuning: Some("cavaquinho-natural".into()),
            cavaquinho_capo: Some(0),
            bass_tuning: Some("bass-five".into()),
            bass_capo: Some(0),
            guitar_tuning: Some("drop-d".into()),
            guitar_capo: Some(2),
            flute_foot: Some(harmonicon_core::instrument::flute::FootJoint::B),
            flute_view: FluteView::Notes,
            voice_type: Some(harmonicon_core::instrument::voice::VoiceType::Baritone),
        };
        let json =
            serde_json::to_string(&Settings { my_instruments: mine.clone(), ..default() }).unwrap();
        assert!(json.contains(r#""flute_foot":"b""#), "{json}");
        assert!(json.contains(r#""flute_view":"notes""#), "{json}");
        assert!(json.contains(r#""active":"flute""#), "{json}");
        assert!(json.contains(r#""voice_type":"baritone""#), "{json}");
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.my_instruments, mine);
    }

    #[test]
    fn a_fixed_instrument_overrides_the_saved_choice_only_for_this_launch() {
        let mine = MyInstruments {
            active: Some(InstrumentKind::Guitar),
            fixed_instrument: Some(InstrumentKind::Harmonica),
            ..default()
        };
        assert_eq!(mine.active(), InstrumentKind::Harmonica);
        let json = serde_json::to_string(&mine).unwrap();
        let saved: MyInstruments = serde_json::from_str(&json).unwrap();
        assert_eq!(saved.active(), InstrumentKind::Guitar);
        assert_eq!(saved.fixed_instrument, None);
    }

    #[test]
    fn a_measured_reed_centre_is_keyed_by_harp_and_hole() {
        // Not by technique: one reed, whatever is asked of it.
        assert_eq!(BendingTrainerSettings::center_key("C", 2), "C:2");
        assert_eq!(BendingTrainerSettings::center_key("F#", 10), "F#:10");
    }

    // ── AdaptiveDifficultyEnabled ────────────────────────────────────────────────

    #[test]
    fn adaptive_difficulty_is_off_by_default() {
        assert!(!AdaptiveDifficultyEnabled::default().0);
        assert!(!Settings::default().adaptive_difficulty_enabled);
    }

    #[test]
    fn missing_adaptive_difficulty_field_defaults_off_via_serde_default() {
        // An older settings.json predating this field should load with it
        // off, not silently on.
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.adaptive_difficulty_enabled);
    }

    // ── ContentSources ───────────────────────────────────────────────────────

    /// Through figment, as `load_settings` reads it: the file's list must
    /// *replace* the default one, or a removed official repository would
    /// come back on every start.
    fn layered(file: &str) -> Settings {
        Figment::from(Serialized::defaults(Settings::default()))
            .merge(Json::string(file))
            .extract()
            .unwrap()
    }

    #[test]
    fn one_unreadable_field_costs_only_that_field() {
        // A newer build's algorithm name, read by an older one: the rest of
        // the file (calibration, sources) must survive it.
        let (settings, dropped) = settings_from_json(
            r#"{"music_volume":0.25,"input_latency_ms":37,"pitch_algorithm":"Crepe","fullscreen":"yes"}"#,
        );
        assert_eq!(settings.music_volume, 0.25);
        assert_eq!(settings.input_latency_ms, 37);
        assert_eq!(settings.pitch_algorithm, PitchAlgorithm::default());
        assert!(!settings.fullscreen);
        assert_eq!(dropped, vec!["fullscreen".to_string(), "pitch_algorithm".to_string()]);
    }

    #[test]
    fn a_sound_file_drops_nothing_and_garbage_falls_back_whole() {
        let (settings, dropped) = settings_from_json(r#"{"music_volume":0.25}"#);
        assert_eq!(settings.music_volume, 0.25);
        assert!(dropped.is_empty());
        let (settings, dropped) = settings_from_json("{ not json");
        assert_eq!(settings.music_volume, Settings::default().music_volume);
        assert_eq!(dropped, vec!["(the whole file)".to_string()]);
    }

    #[test]
    fn a_settings_file_without_sources_gets_the_official_repositories() {
        assert_eq!(layered("{}").content_sources, ContentSources::default());
    }

    #[test]
    fn a_players_repository_list_replaces_the_defaults() {
        let s =
            layered(r#"{"content_sources":{"lessons":[],"songs":[{"path":"/home/me/songs"}]}}"#);
        assert!(s.content_sources.lessons.is_empty());
        assert_eq!(
            s.content_sources.songs,
            [harmonicon_packs::repo::RepoSpec::Local { path: "/home/me/songs".into() }]
        );
    }

    // ── FullscreenEnabled ────────────────────────────────────────────────────

    #[test]
    fn fullscreen_is_off_by_default() {
        assert!(!FullscreenEnabled::default().0);
        assert!(!Settings::default().fullscreen);
    }

    #[test]
    fn missing_fullscreen_field_defaults_off_via_serde_default() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.fullscreen);
    }

    // ── ColorblindPalette ────────────────────────────────────────────────────

    #[test]
    fn colorblind_palette_is_off_by_default() {
        assert!(!ColorblindPalette::default().0);
        assert!(!Settings::default().colorblind_palette);
    }

    #[test]
    fn missing_colorblind_palette_field_defaults_off_via_serde_default() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.colorblind_palette);
    }

    // ── ReducedMotion ────────────────────────────────────────────────────────

    #[test]
    fn reduced_motion_is_off_by_default_and_when_the_field_is_missing() {
        assert!(!ReducedMotion::default().0);
        assert!(!Settings::default().reduced_motion);
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.reduced_motion);
    }

    // ── ActionButtonStyle ────────────────────────────────────────────────────

    #[test]
    fn action_button_style_defaults_to_text_only() {
        assert_eq!(ActionButtonStyle::default(), ActionButtonStyle::TextOnly);
        assert_eq!(Settings::default().action_button_style, ActionButtonStyle::TextOnly);
    }

    #[test]
    fn missing_action_button_style_field_defaults_via_serde_default() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.action_button_style, ActionButtonStyle::TextOnly);
    }

    #[test]
    fn from_localized_label_round_trips_every_style() {
        let loc = Localization::default();
        for style in ActionButtonStyle::all() {
            // `Localization::default()` has no bundle loaded, so `loc.msg`
            // falls back to the key itself — this only exercises the
            // round trip through whatever `loc.msg` actually returns, not
            // real translated text.
            let label = loc.msg(style.loc_key());
            assert_eq!(ActionButtonStyle::from_localized_label(&loc, &label), Some(*style));
        }
    }

    #[test]
    fn from_localized_label_rejects_unknown_text() {
        let loc = Localization::default();
        assert_eq!(ActionButtonStyle::from_localized_label(&loc, "not a real label"), None);
    }

    // ── tick_debounce ────────────────────────────────────────────────────────

    #[test]
    fn no_pending_save_stays_idle() {
        assert_eq!(tick_debounce(None, 0.1), (false, None));
    }

    #[test]
    fn counts_down_without_firing_before_it_elapses() {
        let (fired, remaining) = tick_debounce(Some(0.5), 0.1);
        assert!(!fired);
        assert!((remaining.unwrap() - 0.4).abs() < 1e-6);
    }

    #[test]
    fn fires_once_the_countdown_elapses() {
        assert_eq!(tick_debounce(Some(0.05), 0.1), (true, None));
    }

    #[test]
    fn fires_exactly_at_zero() {
        assert_eq!(tick_debounce(Some(0.1), 0.1), (true, None));
    }
}

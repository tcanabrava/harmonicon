// SPDX-License-Identifier: MIT

//! The UI zoom slider: `UiScale` as a percentage, snapping to
//! `dialogs::ui_scale::ZOOM_LEVELS` with a labelled mark under the track
//! for each. The slider only reaches as far as
//! `dialogs::ui_scale::UiScaleLimit` allows for the current window, and
//! every committed change asks "keep this zoom?" with a
//! countdown that puts the old zoom back if nobody answers — so a zoom that
//! hides the dialog's own buttons still undoes itself.

use super::*;

use bevy::ui_widgets::SliderDragState;
use harmonicon_ui::dialogs::confirm_dialog::{ConfirmChosen, DialogId, OpenConfirmDialog};
use harmonicon_ui::dialogs::slider_marks::{SliderMark, SliderMarks, spawn_slider_marks};
use harmonicon_ui::dialogs::ui_scale::{
    MIN_SCALE, UiScaleLimit, ZOOM_LEVELS, levels_up_to, nearest_level,
};

/// Colour of the level marks, matching the value readout beside the track.
const MARK_COLOR: Color = Color::srgb(0.6, 0.6, 0.7);

/// Width of the zoom track and its marks strip.
const ZOOM_TRACK_WIDTH: f32 = 220.0;

/// Holds the zoom track and its marks strip, one above the other.
#[derive(Component, Default, Clone)]
pub(super) struct ZoomSliderColumn;

/// The keep-zoom dialog's id.
const ZOOM_CONFIRM: DialogId = DialogId("options-zoom");

/// How long the keep-zoom dialog waits before reverting.
const ZOOM_REVERT_SECS: f32 = 15.0;

/// The zoom to go back to if the open keep-zoom dialog is declined or
/// times out; `None` while no zoom change is awaiting confirmation.
#[derive(Resource, Default)]
pub(super) struct PendingZoomRevert(pub(super) Option<f32>);

/// Marks the zoom slider's own track, so its `SliderValue` can be told apart
/// from the volume/latency sliders', which also carry one.
#[derive(Component, Default, Clone)]
pub(super) struct ZoomSlider;

/// The fill bar inside the zoom slider track.
#[derive(Component, Default, Clone)]
pub(super) struct ZoomSliderFill;

pub(super) fn zoom_label_text(loc: &Localization, scale: f32) -> String {
    loc.msg_args("options-zoom-label", &[("percent", (scale * 100.0).round().to_string())]).into()
}

/// Where `scale` sits between `MIN_SCALE` and the window's zoom limit
/// `max`, as a `0.0..=1.0` fraction — shared by the slider's initial spawn
/// position and its live fill width. A window too small to zoom at all
/// (`max == MIN_SCALE`) reads as empty.
pub(super) fn zoom_fraction(scale: f32, max: f32) -> f32 {
    if max <= MIN_SCALE {
        return 0.0;
    }
    ((scale - MIN_SCALE) / (max - MIN_SCALE)).clamp(0.0, 1.0)
}

/// Commits the dragged/stepped value to the real `UiScale` only once the
/// interaction is finished (`is_final`), never on every drag frame:
/// `UiScale` changing forces Bevy to re-rasterize every visible glyph at
/// the new effective size, and applying that continuously mid-drag risks
/// the same GPU-memory-exhaustion crash `dialogs::ui_scale`'s doc comment
/// describes for the keyboard shortcut. The live drag preview comes from
/// `SliderValue` instead (mirrored onto the fill/label by
/// [`update_zoom_slider_visuals`]), which costs nothing to update every
/// frame.
///
/// Remembers the zoom in force before the first unconfirmed change, so
/// declining reverts to the last *confirmed* zoom, and opens the timed
/// keep-zoom dialog.
pub(super) fn set_zoom(
    ev: On<ValueChange<f32>>,
    mut ui_scale: ResMut<UiScale>,
    limit: Res<UiScaleLimit>,
    mut pending: ResMut<PendingZoomRevert>,
    mut confirm: MessageWriter<OpenConfirmDialog>,
    loc: Res<Localization>,
) {
    let value = nearest_level(ev.value, limit.0);
    if !ev.is_final || ui_scale.0 == value {
        return;
    }
    pending.0.get_or_insert(ui_scale.0);
    ui_scale.0 = value;
    confirm.write(OpenConfirmDialog {
        purpose: ZOOM_CONFIRM,
        message: loc.msg("options-zoom-keep").to_string(),
        auto_decline_secs: Some(ZOOM_REVERT_SECS),
    });
}

/// Settles the keep-zoom dialog: Yes keeps the new zoom, No (a click,
/// Escape, or the countdown running out) restores the previous one. Runs
/// in every state, so the answer is never missed.
pub(super) fn resolve_zoom_confirm(
    mut chosen: MessageReader<ConfirmChosen>,
    mut pending: ResMut<PendingZoomRevert>,
    mut ui_scale: ResMut<UiScale>,
) {
    for answer in chosen.read().filter(|c| c.purpose == ZOOM_CONFIRM) {
        if let Some(previous) = pending.0.take()
            && !answer.confirmed
        {
            ui_scale.0 = previous;
        }
    }
}

/// A labelled zoom slider — the only way to change `UiScale`; an earlier
/// Arrow Up/Down keyboard shortcut was removed because it conflicted with
/// Tab/arrow-key UI navigation.
pub(super) fn spawn_zoom_slider(
    commands: &mut Commands,
    parent: Entity,
    scale: f32,
    max_scale: f32,
    loc: &Localization,
) {
    let label = String::from(loc.msg("options-zoom"));
    let tooltip = String::from(loc.msg("options-zoom-tooltip"));
    let row = spawn_slider_row(commands, parent, &label, &tooltip);
    let frac = zoom_fraction(scale, max_scale);

    let column = commands
        .spawn_scene(bsn! {
            Node {
                width: {Val::Px(ZOOM_TRACK_WIDTH)},
                flex_direction: {FlexDirection::Column},
                row_gap: {Val::Px(3.0)},
                // Space above the track to balance the marks below it, so
                // the track stays level with the row's label.
                padding: {UiRect::top(Val::Px(25.0))},
            }
            ZoomSliderColumn
        })
        .id();
    commands.entity(row).add_child(column);

    let track = commands
        .spawn_scene(zoom_slider_scene(scale, frac))
        .insert((SliderRange::new(MIN_SCALE, max_scale), SliderStep(level_step())))
        .id();
    commands.entity(column).add_child(track);
    spawn_slider_marks(commands, column, &zoom_marks(loc, max_scale), MARK_COLOR);

    spawn_slider_value_label(commands, row, zoom_label_text(loc, scale), ZoomLabel);
}

/// The keyboard step: one level. The levels are evenly spaced, so stepping
/// from a level always lands on the next one.
fn level_step() -> f32 {
    ZOOM_LEVELS[1] - ZOOM_LEVELS[0]
}

/// One mark per level the window allows, captioned with its percentage.
pub(super) fn zoom_marks(loc: &Localization, max_scale: f32) -> Vec<SliderMark> {
    levels_up_to(max_scale)
        .map(|level| SliderMark {
            fraction: zoom_fraction(level, max_scale),
            label: zoom_label_text(loc, level),
        })
        .collect()
}

/// The zoom slider track: a `bsn!` `Slider` + fill, wired to [`set_zoom`].
pub(super) fn zoom_slider_scene(value: f32, frac: f32) -> impl Scene {
    bsn! {
        Slider { track_click: {TrackClick::Snap} }
        TabIndex(0)
        SliderValue({value})
        Node { width: {Val::Percent(100.0)}, height: {Val::Px(14.0)} }
        BackgroundColor({TRACK_BG})
        ZoomSlider
        on(set_zoom)
        Children [
            Node { width: {Val::Percent(frac * 100.0)}, height: {Val::Percent(100.0)} }
            BackgroundColor({Color::srgb(0.55, 0.45, 0.85)})
            ZoomSliderFill
            Pickable { should_block_lower: {false}, is_hoverable: {false} }
        ]
    }
}

/// Mirrors changed slider values onto the fill and percentage label.
pub(super) fn update_zoom_slider_visuals(
    loc: Res<Localization>,
    limit: Res<UiScaleLimit>,
    sliders: Query<Ref<SliderValue>, With<ZoomSlider>>,
    mut fills: Query<&mut Node, With<ZoomSliderFill>>,
    mut labels: Query<&mut Text, With<ZoomLabel>>,
) {
    let Ok(value) = sliders.single() else {
        return;
    };
    if !value.is_changed() && !loc.is_changed() && !limit.is_changed() {
        return;
    }
    // The fill and readout jump between levels while dragging, previewing
    // the level a release will pick.
    let level = nearest_level(value.0, limit.0);
    for mut node in &mut fills {
        let width = Val::Percent(zoom_fraction(level, limit.0) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    let label = zoom_label_text(&loc, level);
    for mut text in &mut labels {
        if text.0 != label {
            text.0.clone_from(&label);
        }
    }
}

/// Keeps the slider's own `SliderValue` in step with `UiScale` if it changes
/// outside the slider. `SliderValue` is an immutable component (replace via
/// `insert`, not `&mut`), same as every other `bevy_ui_widgets` value type.
pub(super) fn sync_zoom_slider_from_ui_scale(
    ui_scale: Res<UiScale>,
    sliders: Query<(Entity, &SliderValue), With<ZoomSlider>>,
    mut commands: Commands,
) {
    if !ui_scale.is_changed() {
        return;
    }
    for (entity, value) in &sliders {
        if value.0 != ui_scale.0 {
            commands.entity(entity).insert(SliderValue(ui_scale.0));
        }
    }
}

/// Narrows or widens the slider's range when the window's zoom limit
/// changes (a resize while the Options page is open). Like `SliderValue`,
/// `SliderRange` is immutable and replaced via `insert`.
pub(super) fn sync_zoom_slider_range(
    limit: Res<UiScaleLimit>,
    loc: Res<Localization>,
    sliders: Query<Entity, With<ZoomSlider>>,
    columns: Query<(Entity, &Children), With<ZoomSliderColumn>>,
    strips: Query<(), With<SliderMarks>>,
    mut commands: Commands,
) {
    if !limit.is_changed() && !loc.is_changed() {
        return;
    }
    for entity in &sliders {
        commands.entity(entity).insert(SliderRange::new(MIN_SCALE, limit.0));
    }
    for (column, children) in &columns {
        for child in children.iter().filter(|c| strips.contains(*c)) {
            commands.entity(child).despawn();
        }
        spawn_slider_marks(&mut commands, column, &zoom_marks(&loc, limit.0), MARK_COLOR);
    }
}

/// Settles a released slider onto the nearest level. A drag moves the
/// slider continuously (Bevy's slider rounds only to decimal places), so
/// without this it would rest between two marks after a release.
pub(super) fn snap_zoom_slider_to_level(
    limit: Res<UiScaleLimit>,
    sliders: Query<(Entity, &SliderValue, Option<&SliderDragState>), With<ZoomSlider>>,
    mut commands: Commands,
) {
    for (entity, value, drag) in &sliders {
        if drag.is_some_and(|d| d.dragging) {
            continue;
        }
        let level = nearest_level(value.0, limit.0);
        if value.0 != level {
            commands.entity(entity).insert(SliderValue(level));
        }
    }
}

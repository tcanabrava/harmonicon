// SPDX-License-Identifier: MIT

//! Reusable "are you sure?" Yes/No modal, decoupled from its callers via
//! messages the same way `dialogs::file_dialog` is. Open one by writing
//! [`OpenConfirmDialog`] with a [`DialogId`] you choose and a message; read
//! the result by reading [`ConfirmChosen`] messages whose `purpose` matches
//! your id and checking `.confirmed`. Only one confirm dialog can be open at
//! a time (a second [`OpenConfirmDialog`] while one is already open replaces
//! it, same as `FileDialog`'s own single-dialog assumption).
//!
//! With [`OpenConfirmDialog::auto_decline_secs`] set, the dialog shows a
//! countdown and answers No by itself when it runs out — for a change that
//! can leave the player unable to reach the dialog's buttons (a UI zoom
//! that pushes them off-screen), where silence must mean "put it back".

use bevy::input_focus::AutoFocus;
use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use harmonicon_platform::theme::{LoadedTheme, MODAL_BACKDROP_BG, ThemeSurface};

use super::button;
pub use super::file_dialog::DialogId;
use harmonicon_platform::localization::{Localization, LocalizationExt};

/// Request to open the confirm dialog.
#[derive(Message)]
pub struct OpenConfirmDialog {
    pub purpose: DialogId,
    pub message: String,
    /// Answer No automatically after this many seconds, showing the time
    /// left. `None` waits for the player indefinitely.
    pub auto_decline_secs: Option<f32>,
}

/// Emitted once the user picks Yes or No (or cancels via Escape/backdrop,
/// which reads the same as No).
#[derive(Message)]
pub struct ConfirmChosen {
    pub purpose: DialogId,
    pub confirmed: bool,
}

#[derive(Resource, Default)]
struct ConfirmDialogOpen(Option<DialogId>);

/// Seconds left before the open dialog answers No by itself; `None` when
/// the open dialog (if any) has no timeout.
#[derive(Resource, Default)]
struct ConfirmCountdown(Option<f32>);

#[derive(Component)]
struct ConfirmDialogRoot;

/// The "Reverting in N seconds" line of a timed dialog.
#[derive(Component, Default, Clone)]
struct ConfirmCountdownText;

/// Whole seconds left to show, rounded up so the line never reads 0 while
/// the dialog is still open.
fn countdown_seconds(remaining_secs: f32) -> u32 {
    remaining_secs.max(0.0).ceil() as u32
}

/// The countdown line's text.
fn countdown_text(loc: &Localization, remaining_secs: f32) -> String {
    let secs = countdown_seconds(remaining_secs);
    loc.msg_args("dialog-auto-decline", &[("seconds", secs.to_string())]).into()
}

fn handle_open(
    mut requests: MessageReader<OpenConfirmDialog>,
    mut open: ResMut<ConfirmDialogOpen>,
    mut countdown: ResMut<ConfirmCountdown>,
    roots: Query<Entity, With<ConfirmDialogRoot>>,
    mut commands: Commands,
    loc: Res<Localization>,
    theme: Res<LoadedTheme>,
) {
    let Some(req) = requests.read().last() else {
        return;
    };
    for e in &roots {
        commands.entity(e).despawn();
    }
    open.0 = Some(req.purpose);
    countdown.0 = req.auto_decline_secs;

    let purpose = req.purpose;
    let palette = theme.palette();
    // Empty and collapsed for an untimed dialog, so both kinds share a scene.
    let (countdown_label, countdown_display) = match req.auto_decline_secs {
        Some(secs) => (countdown_text(&loc, secs), Display::Flex),
        None => (String::new(), Display::None),
    };
    commands
        .spawn_scene(bsn! {
            Node {
                position_type: {PositionType::Absolute},
                left: {Val::Px(0.0)},
                top: {Val::Px(0.0)},
                width: {Val::Percent(100.0)},
                height: {Val::Percent(100.0)},
                flex_direction: {FlexDirection::Column},
                align_items: {AlignItems::Center},
                justify_content: {JustifyContent::Center},
            }
            BackgroundColor({MODAL_BACKDROP_BG})
            GlobalZIndex(400)
            Children [
                Node {
                    flex_direction: {FlexDirection::Column},
                    align_items: {AlignItems::Center},
                    row_gap: {Val::Px(18.0)},
                    padding: {UiRect::all(Val::Px(24.0))},
                    max_width: {Val::Px(480.0)},
                    border: {UiRect::all(Val::Px(1.0))},
                }
                ~{ThemeSurface::Panel}
                ~{BorderColor::all(palette.border)}
                Children [
                    Text({req.message.clone()})
                    TextFont { font_size: {FontSize::Px(16.0)} }
                    TextColor({palette.text})
                    TextLayout { justify: {Justify::Center} }
                    --
                    Text({countdown_label})
                    Node { display: {countdown_display} }
                    TextFont { font_size: {FontSize::Px(14.0)} }
                    TextColor({palette.muted})
                    ConfirmCountdownText
                    --
                    Node {
                        flex_direction: {FlexDirection::Row},
                        column_gap: {Val::Px(12.0)},
                    }
                    Children [
                        @choice_button(purpose, true, &loc.msg("dialog-yes"))
                        --
                        // Focus starts inside the dialog, or Tab would walk
                        // the page behind it (a modal TabGroup only holds
                        // focus that is already in it). On No, so a second
                        // Enter can't confirm something destructive.
                        @choice_button(purpose, false, &loc.msg("dialog-no"))
                        AutoFocus
                    ]
                ]
            ]
        })
        .insert((
            ConfirmDialogRoot,
            // Modal: Tab/Shift+Tab cycles the Yes/No buttons without
            // leaking to whatever page opened this dialog.
            TabGroup::modal(),
        ));
}

fn choice_button(purpose: DialogId, confirmed: bool, label: &str) -> impl Scene {
    button::small(
        label,
        move |_: On<Activate>,
              mut open: ResMut<ConfirmDialogOpen>,
              mut countdown: ResMut<ConfirmCountdown>,
              roots: Query<Entity, With<ConfirmDialogRoot>>,
              mut chosen: MessageWriter<ConfirmChosen>,
              mut commands: Commands| {
            countdown.0 = None;
            respond(purpose, confirmed, &mut open, &roots, &mut chosen, &mut commands);
        },
    )
}

fn respond(
    purpose: DialogId,
    confirmed: bool,
    open: &mut ConfirmDialogOpen,
    roots: &Query<Entity, With<ConfirmDialogRoot>>,
    chosen: &mut MessageWriter<ConfirmChosen>,
    commands: &mut Commands,
) {
    open.0 = None;
    for e in roots {
        commands.entity(e).despawn();
    }
    chosen.write(ConfirmChosen { purpose, confirmed });
}

/// Escape cancels the open dialog (reads as No), consuming the keypress so
/// an unrelated "go back" Escape handler ordered `.after` this one doesn't
/// also fire on the same press — same reasoning as `dialogs::combobox`'s
/// `close_open_comboboxes_on_escape`.
fn close_on_escape(
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    mut open: ResMut<ConfirmDialogOpen>,
    mut countdown: ResMut<ConfirmCountdown>,
    roots: Query<Entity, With<ConfirmDialogRoot>>,
    mut chosen: MessageWriter<ConfirmChosen>,
    mut commands: Commands,
) {
    let Some(purpose) = open.0 else {
        return;
    };
    if !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }
    keyboard.clear_just_pressed(KeyCode::Escape);
    countdown.0 = None;
    respond(purpose, false, &mut open, &roots, &mut chosen, &mut commands);
}

/// Runs a timed dialog's clock: refreshes the countdown line each frame
/// and answers No once it reaches zero.
fn tick_countdown(
    time: Res<Time>,
    loc: Res<Localization>,
    mut open: ResMut<ConfirmDialogOpen>,
    mut countdown: ResMut<ConfirmCountdown>,
    roots: Query<Entity, With<ConfirmDialogRoot>>,
    mut labels: Query<&mut Text, With<ConfirmCountdownText>>,
    mut chosen: MessageWriter<ConfirmChosen>,
    mut commands: Commands,
) {
    let (Some(purpose), Some(remaining)) = (open.0, countdown.0) else {
        return;
    };
    let remaining = remaining - time.delta_secs();
    if remaining <= 0.0 {
        countdown.0 = None;
        respond(purpose, false, &mut open, &roots, &mut chosen, &mut commands);
        return;
    }
    countdown.0 = Some(remaining);
    let label = countdown_text(&loc, remaining);
    for mut text in &mut labels {
        if text.0 != label {
            text.0.clone_from(&label);
        }
    }
}

pub struct ConfirmDialogPlugin;

impl Plugin for ConfirmDialogPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<OpenConfirmDialog>()
            .add_message::<ConfirmChosen>()
            .init_resource::<ConfirmDialogOpen>()
            .init_resource::<ConfirmCountdown>()
            .add_systems(Update, (handle_open, close_on_escape, tick_countdown).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input_focus::InputFocus;

    #[test]
    fn opening_the_dialog_focuses_no() {
        // A modal TabGroup only keeps focus that is already inside it, so
        // without this Tab walked the page behind the dialog.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::scene::ScenePlugin))
            .init_resource::<InputFocus>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Localization>()
            .init_resource::<LoadedTheme>()
            .add_plugins(ConfirmDialogPlugin);
        app.world_mut().write_message(OpenConfirmDialog {
            purpose: DialogId("test"),
            message: "Delete it?".into(),
            auto_decline_secs: None,
        });
        for _ in 0..3 {
            app.update();
        }
        let focused = app.world().resource::<InputFocus>().get().expect("nothing was focused");
        let mut labels = app.world_mut().query::<(&ChildOf, &Text)>();
        let label = labels
            .iter(app.world())
            .find(|(parent, _)| parent.parent() == focused)
            .map(|(_, text)| text.0.clone());
        assert_eq!(label.as_deref(), Some("dialog-no"));
    }

    #[test]
    fn a_timed_dialog_answers_no_when_its_countdown_runs_out() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::scene::ScenePlugin))
            .init_resource::<InputFocus>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Localization>()
            .init_resource::<LoadedTheme>()
            .add_plugins(ConfirmDialogPlugin);
        app.world_mut().write_message(OpenConfirmDialog {
            purpose: DialogId("timed"),
            message: "Keep it?".into(),
            auto_decline_secs: Some(0.0),
        });
        app.update();
        let answers: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<ConfirmChosen>>()
            .drain()
            .map(|c| (c.purpose, c.confirmed))
            .collect();
        assert_eq!(answers, vec![(DialogId("timed"), false)]);
        let mut roots = app.world_mut().query::<&ConfirmDialogRoot>();
        assert_eq!(roots.iter(app.world()).count(), 0);
    }

    #[test]
    fn countdown_rounds_up_to_whole_seconds() {
        assert_eq!(countdown_seconds(15.0), 15);
        assert_eq!(countdown_seconds(14.2), 15);
        assert_eq!(countdown_seconds(0.01), 1);
        assert_eq!(countdown_seconds(-1.0), 0);
    }
}

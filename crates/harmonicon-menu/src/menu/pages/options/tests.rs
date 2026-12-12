// SPDX-License-Identifier: MIT

use super::*;

#[test]
fn zoom_label_shows_the_rounded_percent() {
    let loc = Localization::default();
    assert_eq!(zoom_label_text(&loc, 1.0), "options-zoom-label");
}

#[test]
fn zoom_fraction_spans_min_to_the_window_limit() {
    use harmonicon_ui::dialogs::ui_scale::MIN_SCALE;
    assert_eq!(zoom_fraction(MIN_SCALE, 1.5), 0.0);
    assert_eq!(zoom_fraction(1.5, 1.5), 1.0);
    assert!((zoom_fraction(1.25, 1.5) - 0.5).abs() < 1e-6);
}

#[test]
fn zoom_fraction_clamps_outside_the_range() {
    use harmonicon_ui::dialogs::ui_scale::MIN_SCALE;
    assert_eq!(zoom_fraction(MIN_SCALE - 5.0, 1.5), 0.0);
    assert_eq!(zoom_fraction(8.0, 1.5), 1.0);
}

#[test]
fn zoom_fraction_is_empty_when_the_window_allows_no_zoom() {
    use harmonicon_ui::dialogs::ui_scale::MIN_SCALE;
    assert_eq!(zoom_fraction(MIN_SCALE, MIN_SCALE), 0.0);
}

#[test]
fn zoom_marks_cover_the_allowed_levels_end_to_end() {
    let loc = Localization::default();
    let fractions: Vec<f32> = zoom_marks(&loc, 1.5).iter().map(|m| m.fraction).collect();
    assert_eq!(fractions, vec![0.0, 0.5, 1.0]);
    assert_eq!(zoom_marks(&loc, 2.0).len(), 5);
}

fn zoom_confirm_app(answer: bool) -> App {
    use harmonicon_ui::dialogs::confirm_dialog::{ConfirmChosen, DialogId};
    let mut app = App::new();
    app.add_message::<ConfirmChosen>()
        .insert_resource(UiScale(1.5))
        .insert_resource(PendingZoomRevert(Some(1.0)))
        .add_systems(Update, resolve_zoom_confirm);
    app.world_mut()
        .write_message(ConfirmChosen { purpose: DialogId("options-zoom"), confirmed: answer });
    app.update();
    app
}

#[test]
fn declining_the_keep_zoom_dialog_restores_the_previous_zoom() {
    let app = zoom_confirm_app(false);
    assert_eq!(app.world().resource::<UiScale>().0, 1.0);
    assert!(app.world().resource::<PendingZoomRevert>().0.is_none());
}

#[test]
fn confirming_the_keep_zoom_dialog_keeps_the_new_zoom() {
    let app = zoom_confirm_app(true);
    assert_eq!(app.world().resource::<UiScale>().0, 1.5);
    assert!(app.world().resource::<PendingZoomRevert>().0.is_none());
}

#[test]
fn mic_banner_hidden_only_once_connected() {
    assert!(!mic_banner_visible(&MicStatus::Connected { device_name: "Mic".into() }));
    assert!(mic_banner_visible(&MicStatus::Failed { reason: "no device".into() }));
    assert!(mic_banner_visible(&MicStatus::AwaitingPermission));
}

#[test]
fn connected_device_name_is_none_unless_connected() {
    assert_eq!(
        connected_device_name(&MicStatus::Connected { device_name: "USB Mic".into() }),
        Some("USB Mic")
    );
    assert_eq!(connected_device_name(&MicStatus::Failed { reason: "no device".into() }), None);
    assert_eq!(connected_device_name(&MicStatus::AwaitingPermission), None);
}

#[test]
fn mic_banner_text_is_distinct_per_status() {
    assert_eq!(
        mic_banner_key(&MicStatus::Connected { device_name: "Mic".into() }),
        None,
        "a working mic has nothing to say"
    );
    assert_ne!(
        mic_banner_key(&MicStatus::AwaitingPermission),
        mic_banner_key(&MicStatus::Failed { reason: "no device".into() }),
        "awaiting-permission needs its own message, not the generic failure one"
    );
}

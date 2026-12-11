// SPDX-License-Identifier: MIT

//! Bounds on the UI zoom (`UiScale`), and the plugin that keeps the live
//! value inside them.
//!
//! The layouts are fixed-pixel and designed for a 1920×1080 window, so
//! zooming in shrinks the *logical* screen they have to fit in (window size
//! divided by `UiScale`). Past a point the Options page's own zoom slider
//! is pushed off-screen and the game can't be put back. Two limits stop
//! that: an absolute [`MAX_SCALE`], and [`max_scale_for_window`], which
//! keeps at least [`MIN_LOGICAL_SIZE`] of logical screen. [`UiScaleLimit`]
//! holds the smaller of the two for the current window, and
//! [`UiScaleLimitPlugin`] clamps `UiScale` to it, including when the window
//! shrinks after a zoom was chosen.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// The natural size; the UI never zooms out below it.
pub const MIN_SCALE: f32 = 1.0;
/// The absolute ceiling, whatever the window size.
pub const MAX_SCALE: f32 = 2.0;

/// The smallest logical screen (window size divided by `UiScale`) a zoom
/// may leave the layouts. The Song Editor's meta form needs ~1122px of
/// width before it clips; 720 rows keeps the Options page reachable.
pub const MIN_LOGICAL_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

/// The largest zoom that still leaves [`MIN_LOGICAL_SIZE`] of logical
/// screen in a window of `window_logical` size, within
/// [`MIN_SCALE`]..=[`MAX_SCALE`]. A window already smaller than
/// [`MIN_LOGICAL_SIZE`] gets [`MIN_SCALE`]: no zoom at all.
pub fn max_scale_for_window(window_logical: Vec2) -> f32 {
    let fit = (window_logical / MIN_LOGICAL_SIZE).min_element();
    if fit.is_finite() { fit.clamp(MIN_SCALE, MAX_SCALE) } else { MIN_SCALE }
}

/// The highest zoom allowed for the current primary window — see
/// [`max_scale_for_window`].
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct UiScaleLimit(pub f32);

impl Default for UiScaleLimit {
    fn default() -> Self {
        Self(MAX_SCALE)
    }
}

/// Recomputes [`UiScaleLimit`] from the primary window, writing it only when
/// it changes so `is_changed` readers (the zoom slider's range) stay quiet.
fn update_ui_scale_limit(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut limit: ResMut<UiScaleLimit>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let max = max_scale_for_window(Vec2::new(window.width(), window.height()));
    if limit.0 != max {
        limit.0 = max;
    }
}

/// Pulls `UiScale` back inside `MIN_SCALE..=limit` whenever it strays.
fn clamp_ui_scale(limit: Res<UiScaleLimit>, mut ui_scale: ResMut<UiScale>) {
    let clamped = ui_scale.0.clamp(MIN_SCALE, limit.0);
    if ui_scale.0 != clamped {
        ui_scale.0 = clamped;
    }
}

pub struct UiScaleLimitPlugin;

impl Plugin for UiScaleLimitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiScaleLimit>()
            .add_systems(Update, (update_ui_scale_limit, clamp_ui_scale).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_hd_allows_one_and_a_half() {
        assert_eq!(max_scale_for_window(Vec2::new(1920.0, 1080.0)), 1.5);
    }

    #[test]
    fn the_tighter_axis_wins() {
        // Ultrawide: width would allow 2.7x, height only 1.5x.
        assert_eq!(max_scale_for_window(Vec2::new(3440.0, 1080.0)), 1.5);
    }

    #[test]
    fn large_windows_stop_at_the_absolute_ceiling() {
        assert_eq!(max_scale_for_window(Vec2::new(7680.0, 4320.0)), MAX_SCALE);
    }

    #[test]
    fn small_or_degenerate_windows_get_no_zoom() {
        assert_eq!(max_scale_for_window(Vec2::new(1024.0, 600.0)), MIN_SCALE);
        assert_eq!(max_scale_for_window(Vec2::ZERO), MIN_SCALE);
    }

    #[test]
    fn ui_scale_is_clamped_to_the_limit() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(UiScale(8.0))
            .insert_resource(UiScaleLimit(1.5))
            .add_systems(Update, clamp_ui_scale);
        app.update();
        assert_eq!(app.world().resource::<UiScale>().0, 1.5);
    }
}

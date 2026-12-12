// SPDX-License-Identifier: MIT

//! The UI zoom (`UiScale`): its fixed [`ZOOM_LEVELS`], their bounds, and
//! the plugin that keeps the live value on one of them.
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

/// Every zoom the player can pick, smallest first. Fixed stops rather than
/// a continuous range: the Options slider snaps to them and labels each.
pub const ZOOM_LEVELS: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

/// The natural size; the UI never zooms out below it.
pub const MIN_SCALE: f32 = ZOOM_LEVELS[0];
/// The absolute ceiling, whatever the window size.
pub const MAX_SCALE: f32 = ZOOM_LEVELS[ZOOM_LEVELS.len() - 1];

/// Slack for float comparisons against a level.
const LEVEL_EPSILON: f32 = 1e-3;

/// The levels allowed up to and including `limit`; always at least
/// [`MIN_SCALE`].
pub fn levels_up_to(limit: f32) -> impl Iterator<Item = f32> {
    ZOOM_LEVELS
        .into_iter()
        .filter(move |&level| level == MIN_SCALE || level <= limit + LEVEL_EPSILON)
}

/// The allowed level (up to `limit`) nearest to `scale`.
pub fn nearest_level(scale: f32, limit: f32) -> f32 {
    levels_up_to(limit)
        .min_by(|a, b| (a - scale).abs().total_cmp(&(b - scale).abs()))
        .unwrap_or(MIN_SCALE)
}

/// The smallest logical screen (window size divided by `UiScale`) a zoom
/// may leave the layouts. The Song Editor's meta form needs ~1122px of
/// width before it clips; 720 rows keeps the Options page reachable.
pub const MIN_LOGICAL_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

/// The largest of [`ZOOM_LEVELS`] that still leaves [`MIN_LOGICAL_SIZE`]
/// of logical screen in a window of `window_logical` size. A window already
/// smaller than [`MIN_LOGICAL_SIZE`] gets [`MIN_SCALE`]: no zoom at all.
pub fn max_scale_for_window(window_logical: Vec2) -> f32 {
    let fit = (window_logical / MIN_LOGICAL_SIZE).min_element();
    if !fit.is_finite() {
        return MIN_SCALE;
    }
    levels_up_to(fit).last().unwrap_or(MIN_SCALE)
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

/// Puts `UiScale` back on an allowed level whenever it strays: above the
/// window's limit, or between two levels.
fn clamp_ui_scale(limit: Res<UiScaleLimit>, mut ui_scale: ResMut<UiScale>) {
    let level = nearest_level(ui_scale.0.min(limit.0), limit.0);
    if ui_scale.0 != level {
        ui_scale.0 = level;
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
    fn the_limit_rounds_down_to_a_level() {
        // 2048x1152 fits 1.6x, which isn't a level.
        assert_eq!(max_scale_for_window(Vec2::new(2048.0, 1152.0)), 1.5);
    }

    #[test]
    fn levels_stop_at_the_limit() {
        assert_eq!(levels_up_to(1.5).collect::<Vec<_>>(), vec![1.0, 1.25, 1.5]);
        assert_eq!(levels_up_to(1.0).collect::<Vec<_>>(), vec![1.0]);
        assert_eq!(levels_up_to(0.5).collect::<Vec<_>>(), vec![1.0]);
    }

    #[test]
    fn nearest_level_snaps_within_the_limit() {
        assert_eq!(nearest_level(1.3, 2.0), 1.25);
        assert_eq!(nearest_level(1.4, 2.0), 1.5);
        assert_eq!(nearest_level(1.9, 1.5), 1.5);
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

    #[test]
    fn ui_scale_between_levels_snaps_to_one() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(UiScale(1.3))
            .insert_resource(UiScaleLimit(2.0))
            .add_systems(Update, clamp_ui_scale);
        app.update();
        assert_eq!(app.world().resource::<UiScale>().0, 1.25);
    }
}

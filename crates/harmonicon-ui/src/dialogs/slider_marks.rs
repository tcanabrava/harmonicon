// SPDX-License-Identifier: MIT

//! Labelled tick marks under a slider track: one short line and a caption
//! per [`SliderMark`], placed at its fraction of the track's width.
//!
//! Spawn it as the track's sibling, directly below it, in a container as
//! wide as the track; the marks are positioned in percent, so they line up
//! with the track at any width. They are display only (`Pickable::IGNORE`),
//! so a click meant for the slider is never swallowed by a caption. The
//! caller owns what the marks mean, and whether the slider snaps to them.

use bevy::picking::Pickable;
use bevy::prelude::*;

/// Height of the marks strip: tick plus caption.
const STRIP_HEIGHT: f32 = 22.0;
const TICK_HEIGHT: f32 = 6.0;
const CAPTION_FONT: f32 = 13.0;

/// One mark: where it sits along the track (`0.0` is the start, `1.0` the
/// end) and its caption.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderMark {
    pub fraction: f32,
    pub label: String,
}

/// Marks the strip's root entity, so a caller can find and replace it when
/// the set of marks changes.
#[derive(Component, Default, Clone)]
pub struct SliderMarks;

/// Spawns a marks strip as the last child of `parent` and returns it.
pub fn spawn_slider_marks(
    commands: &mut Commands,
    parent: Entity,
    marks: &[SliderMark],
    color: Color,
) -> Entity {
    let strip = commands
        .spawn_scene(bsn! {
            Node {
                width: {Val::Percent(100.0)},
                height: {Val::Px(STRIP_HEIGHT)},
            }
            SliderMarks
            Pickable { should_block_lower: {false}, is_hoverable: {false} }
        })
        .id();
    for mark in marks {
        let left = Val::Percent(mark.fraction.clamp(0.0, 1.0) * 100.0);
        let label = mark.label.clone();
        // A zero-width column at the mark's position: centring its wider
        // children around it centres the tick and caption on the mark.
        let anchor = commands
            .spawn_scene(bsn! {
                Node {
                    position_type: {PositionType::Absolute},
                    left: {left},
                    top: {Val::Px(0.0)},
                    width: {Val::Px(0.0)},
                    flex_direction: {FlexDirection::Column},
                    align_items: {AlignItems::Center},
                    row_gap: {Val::Px(1.0)},
                }
                Pickable { should_block_lower: {false}, is_hoverable: {false} }
                Children [
                    Node { width: {Val::Px(2.0)}, height: {Val::Px(TICK_HEIGHT)} }
                    BackgroundColor({color})
                    Pickable { should_block_lower: {false}, is_hoverable: {false} }
                    --
                    Text({label})
                    TextFont { font_size: {FontSize::Px(CAPTION_FONT)} }
                    TextColor({color})
                    TextLayout { linebreak: {LineBreak::NoWrap} }
                    Pickable { should_block_lower: {false}, is_hoverable: {false} }
                ]
            })
            .id();
        commands.entity(strip).add_child(anchor);
    }
    commands.entity(parent).add_child(strip);
    strip
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_anchor_per_mark_with_its_caption() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::scene::ScenePlugin));
        let parent = app.world_mut().spawn(Node::default()).id();
        let marks = vec![
            SliderMark { fraction: 0.0, label: "100%".into() },
            SliderMark { fraction: 1.0, label: "150%".into() },
        ];
        app.world_mut().commands().queue(move |world: &mut World| {
            let mut commands = world.commands();
            spawn_slider_marks(&mut commands, parent, &marks, Color::WHITE);
        });
        app.update();
        app.update();

        let mut strips = app.world_mut().query_filtered::<&Children, With<SliderMarks>>();
        let anchors = strips.single(app.world()).expect("one strip").len();
        assert_eq!(anchors, 2);
        let mut texts = app.world_mut().query::<&Text>();
        let mut labels: Vec<_> = texts.iter(app.world()).map(|t| t.0.clone()).collect();
        labels.sort();
        assert_eq!(labels, vec!["100%", "150%"]);
    }
}

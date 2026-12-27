//! The pieces the lab's screen is made of: words, rows and buttons a finger can hit.
use bevy::prelude::*;
use strata_panels::lab::Press;

use super::screen::LabPick;
use crate::game::{words, EDGE, GOLD, PANEL, TEXT};
use crate::panels::Base;

/// The least a finger can hit, in pixels.
pub(super) const FINGER: f32 = 44.0;

/// Spawns the pieces of the screen, each under its parent.
pub(super) struct Pen<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub font: Handle<Font>,
}

impl Pen<'_, '_> {
    pub fn text(&mut self, parent: Entity, text: impl Into<String>, size: f32, color: Color) {
        let words = words(&self.font, text, size, color);
        self.commands.spawn((words, ChildOf(parent)));
    }

    pub fn column(&mut self, parent: Entity, gap: f32) -> Entity {
        self.boxed(parent, FlexDirection::Column, gap)
    }

    pub fn row(&mut self, parent: Entity, gap: f32) -> Entity {
        self.boxed(parent, FlexDirection::Row, gap)
    }

    pub fn boxed(&mut self, parent: Entity, flex_direction: FlexDirection, gap: f32) -> Entity {
        let node = Node {
            flex_direction,
            column_gap: px(gap),
            row_gap: px(gap),
            ..default()
        };
        self.commands.spawn((node, ChildOf(parent))).id()
    }

    /// A button; `on` marks the one that is chosen or that matters most.
    pub fn button(&mut self, parent: Entity, press: Press, on: bool, node: Node) -> Entity {
        let base = if on { EDGE } else { PANEL };
        self.commands
            .spawn((
                LabPick(press),
                Base(base),
                Node {
                    min_height: px(FINGER),
                    padding: UiRect::axes(px(12), px(8)),
                    border: UiRect::all(px(1)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(2),
                    ..node
                },
                BackgroundColor(base),
                BorderColor::all(if on { GOLD } else { EDGE }),
                ChildOf(parent),
            ))
            .id()
    }

    pub fn label_button(
        &mut self,
        parent: Entity,
        label: &str,
        press: Press,
        on: bool,
        node: Node,
    ) {
        let button = self.button(parent, press, on, node);
        self.text(button, label, 17.0, if on { GOLD } else { TEXT });
    }
}

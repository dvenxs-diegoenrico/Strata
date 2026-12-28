//! The items of a panel that say something of a person and lead to what happened: a feeling on its
//! bar with the reason beside it, and a thing told with a quieter word under it. Both take as many
//! lines as they need, and a mark at the end says which of them open.
use bevy::prelude::*;
use strata_panels::sheet::CELLS;
use strata_panels::Action;

use crate::panels::{words, Base, Press, EDGE, GOLD, MUTED, TEXT};

/// One cell of a bar, and what lies between two.
const CELL: Vec2 = Vec2::new(9.0, 12.0);
const BETWEEN: f32 = 2.0;
/// The longest name of a feeling fits.
const NAME: f32 = 78.0;

/// The line an entry is laid out on, which can be pressed when it opens something.
fn line(commands: &mut Commands, parent: Entity, action: Option<Action>, ruled: bool) -> Entity {
    let line = commands
        .spawn((
            Node {
                column_gap: px(10),
                padding: UiRect::axes(px(0), px(3)),
                border: UiRect::bottom(px(if ruled { 1 } else { 0 })),
                ..default()
            },
            BorderColor::all(EDGE),
            ChildOf(parent),
        ))
        .id();
    if let Some(action) = action {
        commands.entity(line).insert((
            Press(action),
            Base(Color::NONE),
            BackgroundColor(Color::NONE),
        ));
    }
    line
}

/// The mark of what opens. Its room is kept where there is none, so that the words line up.
fn mark(commands: &mut Commands, line: Entity, font: &Handle<Font>, opens: bool) {
    let sign = if opens { "›" } else { "" };
    commands.spawn((
        Node {
            width: px(10),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(line),
        children![words(font, sign, 16.0, GOLD)],
    ));
}

/// Room for words that wrap within what the rest of the line leaves.
fn room() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        flex_basis: px(0),
        flex_grow: 1.0,
        min_width: px(0),
        row_gap: px(1),
        ..default()
    }
}

pub fn gauge(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    (name, cells, color): (&str, u32, Color),
    note: &str,
    action: Option<Action>,
) {
    let line = line(commands, parent, action, false);
    commands.spawn((
        Node {
            width: px(NAME),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(line),
        children![words(font, name, 16.0, TEXT)],
    ));
    let bar = commands
        .spawn((
            Node {
                column_gap: px(BETWEEN),
                flex_shrink: 0.0,
                margin: UiRect::top(px(4)),
                ..default()
            },
            ChildOf(line),
        ))
        .id();
    for cell in 0..CELLS {
        commands.spawn((
            Node {
                width: px(CELL.x),
                height: px(CELL.y),
                ..default()
            },
            BackgroundColor(if cell < cells { color } else { EDGE }),
            ChildOf(bar),
        ));
    }
    commands.spawn((
        room(),
        ChildOf(line),
        children![words(font, note, 15.0, MUTED)],
    ));
    mark(commands, line, font, action.is_some());
}

/// A heading and what it says, on the columns of the bars.
pub fn named(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    name: &str,
    text: &str,
    color: Color,
) {
    let line = line(commands, parent, None, false);
    commands.spawn((
        Node {
            width: px(NAME),
            flex_shrink: 0.0,
            // The small letters of a heading stand on the line of the words beside them.
            margin: UiRect::top(px(3)),
            ..default()
        },
        ChildOf(line),
        children![words(font, name.to_uppercase(), 13.0, GOLD)],
    ));
    commands.spawn((
        room(),
        ChildOf(line),
        children![words(font, text, 16.0, color)],
    ));
}

pub fn told(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    text: &str,
    note: &str,
    action: Option<Action>,
) {
    let line = line(commands, parent, action, !note.is_empty());
    let room = commands.spawn((room(), ChildOf(line))).id();
    commands.spawn((words(font, text, 16.0, TEXT), ChildOf(room)));
    if !note.is_empty() {
        commands.spawn((words(font, note, 14.0, MUTED), ChildOf(room)));
    }
    mark(commands, line, font, action.is_some());
}

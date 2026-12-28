//! The items of a panel that say something of a person and lead to what happened: a feeling on its
//! bar with the reason beside it, and a thing told with a quieter word under it. Both take as many
//! lines as they need, and a mark at the end says which of them open.
use bevy::prelude::*;
use strata_panels::sheet::CELLS;
use strata_panels::Action;

use crate::panels::{words, Base, Press, Scrolls, EDGE, GOLD, MUTED, PANEL, TEXT};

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

/// The sign that a page goes on under what is seen of it.
#[derive(Component)]
pub struct Below;

const FADE: f32 = 40.0;

/// Over the last line of what is seen, which it darkens into the sheet. It takes no room, and is
/// hidden until [`show_below`] finds that there is more.
pub fn below(font: &Handle<Font>) -> impl Bundle + use<> {
    (
        Below,
        Visibility::Hidden,
        Node {
            height: px(FADE),
            // The row above ends where this one does: the gap between rows, and its own height.
            margin: UiRect::top(px(-FADE - 10.0)),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            PANEL.with_alpha(0.0).into(),
            // Nothing shows behind the words.
            ColorStop::percent(PANEL, 40.0),
            PANEL.into(),
        ])),
        children![words(font, "sigue más abajo", 13.0, GOLD)],
    )
}

/// Shows the sign while there is something further down, and takes it away at the end of the page.
pub fn show_below(
    bodies: Query<(&ComputedNode, &ScrollPosition), With<Scrolls>>,
    mut signs: Query<&mut Visibility, With<Below>>,
) {
    let more = bodies.iter().any(|(node, at)| {
        let hidden = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        hidden - at.0.y > 4.0
    });
    let want = if more {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut sign in &mut signs {
        sign.set_if_neq(want);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of 500 seen 300 at a time, on a screen of twice the points.
    #[test]
    fn the_sign_shows_until_the_end_of_the_page() {
        let mut app = App::new();
        app.add_systems(Update, show_below);
        let sign = app.world_mut().spawn((Below, Visibility::Hidden)).id();
        let shown = |app: &mut App, content: f32, read_to: f32| {
            let world = app.world_mut();
            let page = world.spawn((
                Scrolls,
                ScrollPosition(Vec2::Y * read_to),
                ComputedNode {
                    size: Vec2::new(400.0, 600.0),
                    content_size: Vec2::new(400.0, content * 2.0),
                    inverse_scale_factor: 0.5,
                    ..default()
                },
            ));
            let page = page.id();
            app.update();
            app.world_mut().despawn(page);
            *app.world().get::<Visibility>(sign).unwrap() == Visibility::Inherited
        };
        assert!(shown(&mut app, 500.0, 0.0));
        assert!(shown(&mut app, 500.0, 190.0));
        assert!(!shown(&mut app, 500.0, 200.0), "the end");
        assert!(!shown(&mut app, 300.0, 0.0), "it all fits");
    }
}

//! The warnings over the island (`strata_panels::alerts`), at the top right: what is coming, to
//! which town and in how many days. A press on one opens that town's government, where the orders
//! against it are. They only show while the island is on the screen, never over a sheet.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::alerts::{alerts, Board};
use strata_panels::{Kind, View};

use crate::game::{self, Game};
use crate::hud::UiFont;
use crate::panels::{Base, Panels, ALARM};
use crate::sim::Sim;

pub struct WarningsPlugin;

impl Plugin for WarningsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Warnings>()
            .add_systems(Update, (read_warnings, draw_warnings).chain());
    }
}

/// The warnings on the screen, and the world and the day they were last read for.
#[derive(Resource, Default)]
pub struct Warnings {
    pub board: Board,
    read: Option<(u32, u32)>,
}

#[derive(Component)]
pub struct WarningsRoot;

/// A warning, and the town whose government it opens.
#[derive(Component, Clone, Copy)]
pub struct Warning(pub usize);

pub fn read_warnings(time: Res<Time<Real>>, sim: Res<Sim>, mut warnings: ResMut<Warnings>) {
    let day = (sim.generation(), sim.calendar().day_index);
    let last = warnings.read.replace(day);
    if last.is_some_and(|(world, _)| world != day.0) {
        warnings.board = Board::default();
    }
    // Between two days only the ones already gone change, as their time runs out.
    let quiet = warnings.board.rows.iter().all(|row| row.live);
    if last == Some(day) && quiet {
        return;
    }
    warnings
        .board
        .read(alerts(sim.world()), time.elapsed_secs_f64());
}

/// Whether the island is what the player looks at.
fn in_view(game: &Game, panels: &Panels) -> bool {
    !(game.title.open
        || game.lab
        || game.founding
        || game.welcoming()
        || game.loading().is_some()
        || panels.is_open())
}

/// What is drawn: each row's words, town, urgency and whether it still stands, and the count of the
/// rest.
type Drawn = (Vec<(String, usize, bool, bool)>, usize);

pub fn draw_warnings(
    mut commands: Commands,
    game: Res<Game>,
    panels: Res<Panels>,
    warnings: Res<Warnings>,
    font: Option<Res<UiFont>>,
    roots: Query<Entity, With<WarningsRoot>>,
    mut drawn: Local<Drawn>,
) {
    let want: Drawn = if in_view(&game, &panels) {
        let (rows, more) = warnings.board.shown();
        let rows = rows
            .iter()
            .map(|row| {
                let alert = &row.alert;
                (alert.text.clone(), alert.town, alert.urgent, row.live)
            })
            .collect();
        (rows, more)
    } else {
        Drawn::default()
    };
    if want == *drawn {
        return;
    }
    *drawn = want.clone();
    for root in &roots {
        commands.entity(root).despawn();
    }
    let (rows, more) = want;
    if rows.is_empty() {
        return;
    }
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    let root = commands
        .spawn((
            WarningsRoot,
            Node {
                position_type: PositionType::Absolute,
                // Under the status line, which on a tablet reaches past the middle of the screen.
                top: px(46),
                right: px(16),
                max_width: percent(46),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(6),
                ..default()
            },
        ))
        .id();
    for (text, town, urgent, live) in rows {
        let edge = match (live, urgent) {
            (false, _) => game::EDGE,
            (true, false) => game::GOLD,
            (true, true) => ALARM,
        };
        let ink = if live { game::TEXT } else { game::MUTED };
        commands.spawn((
            Warning(town),
            Base(game::PANEL),
            Node {
                padding: UiRect::axes(px(14), px(9)),
                border: UiRect {
                    left: px(4),
                    ..UiRect::all(px(1))
                },
                ..default()
            },
            BackgroundColor(game::PANEL),
            BorderColor::all(edge),
            ChildOf(root),
            children![game::words(&font, text, 16.0, ink)],
        ));
    }
    if more > 0 {
        let text = format!("y {more} más, en Gobierno (O)");
        commands.spawn((
            ChildOf(root),
            children![game::words(&font, text, 14.0, game::TEXT)],
            Node::default(),
        ));
    }
}

/// A press on a warning opens the government of its town. It takes the press, so the island behind
/// does not get it too.
pub fn press_warning(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    drawn: Query<(&Warning, &ComputedNode, &UiGlobalTransform)>,
    mut panels: ResMut<Panels>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let cursor = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position);
    let hit = cursor.and_then(|at| {
        let mut rows = drawn.iter();
        rows.find(|(_, node, transform)| node.contains_point(**transform, at))
    });
    if let Some((warning, ..)) = hit {
        buttons.clear_just_pressed(MouseButton::Left);
        panels.view = Some(View::new(Kind::Government, warning.0));
    }
}

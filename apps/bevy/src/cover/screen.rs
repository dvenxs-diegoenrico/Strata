//! What is written over the pictures of the menu: the name of each way of playing, what is done
//! there and what the scene shows, with a button for each; and the curtain between them.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::pictures::{source, Picture};

use super::Cover;
use crate::game::{words, Game, BACK, EDGE, GOLD, MENU_WIDTH, MUTED, PANEL, TEXT};
use crate::hud::UiFont;
use crate::panels::{Base, Panels};
use crate::seats::Stage;
use crate::sim::Sim;

#[derive(Component)]
pub struct CoverRoot;

/// The button of a picture.
#[derive(Component, Clone, Copy)]
pub struct Turn(pub Picture);

/// What falls over a picture while the next one is set.
#[derive(Component)]
pub struct Curtain;

const MARGIN: f32 = 18.0;

/// Left and right go through the pictures, while the seed is not being typed.
pub(super) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    panels: Res<Panels>,
    mut cover: ResMut<Cover>,
) {
    if !cover.open || !game.on_menu(&panels) || game.title.editing {
        return;
    }
    let steps = isize::from(keys.just_pressed(KeyCode::ArrowRight))
        - isize::from(keys.just_pressed(KeyCode::ArrowLeft));
    if steps != 0 {
        let now = cover.next.or(cover.on).unwrap_or(Picture::Island);
        cover.choose(now.step(steps));
    }
}

pub(super) fn clicks(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    turns: Query<(&Turn, &ComputedNode, &UiGlobalTransform)>,
    mut cover: ResMut<Cover>,
) {
    if !cover.open || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let cursor = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position);
    let hit = cursor.and_then(|cursor| {
        turns
            .iter()
            .find(|(_, node, transform)| node.contains_point(**transform, cursor))
    });
    if let Some((turn, ..)) = hit {
        cover.press(turn.0);
    }
}

/// The picture whose button is lit, and what is written over it once it can be seen.
type Written = (Picture, Vec<String>);

fn written(cover: &Cover, stage: &Stage, sim: &Sim) -> Option<Written> {
    if !cover.open {
        return None;
    }
    let picture = cover.next.or(cover.on)?;
    let mut lines = vec![picture.line().to_owned()];
    if let Some(subject) = cover.subject().filter(|_| cover.on == Some(picture)) {
        let year = cover.world(sim).month() / 12 + 1;
        let scene = stage.caption().trim_end_matches('.');
        let mut told = source(!subject.tale, year);
        if !scene.is_empty() {
            told = format!("{scene} · {told}");
        }
        lines.push(told);
    }
    Some((picture, lines))
}

/// Writes it again when it changes.
pub(super) fn draw(
    mut commands: Commands,
    cover: Res<Cover>,
    stage: Option<Res<Stage>>,
    sim: Res<Sim>,
    font: Option<Res<UiFont>>,
    roots: Query<Entity, With<CoverRoot>>,
    mut drawn: Local<Option<Written>>,
) {
    let want = stage.and_then(|stage| written(&cover, &stage, &sim));
    if *drawn == want {
        return;
    }
    drawn.clone_from(&want);
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some((picture, lines)) = want else {
        return;
    };
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    let root = commands
        .spawn((
            CoverRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(MENU_WIDTH + MARGIN),
                right: px(MARGIN),
                bottom: px(MARGIN),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(8),
                ..default()
            },
            GlobalZIndex(19),
        ))
        .id();
    let paper = commands
        .spawn((
            Node {
                max_width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                padding: UiRect::axes(px(16), px(10)),
                border: UiRect::left(px(3)),
                ..default()
            },
            BackgroundColor(PANEL.with_alpha(0.9)),
            BorderColor::all(GOLD),
            ChildOf(root),
        ))
        .id();
    commands.spawn((words(&font, picture.title(), 26.0, TEXT), ChildOf(paper)));
    for (line, color) in lines.into_iter().zip([TEXT, MUTED]) {
        let size = if color == TEXT { 17.0 } else { 15.0 };
        commands.spawn((words(&font, line, size, color), ChildOf(paper)));
    }
    let row = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    for each in Picture::ALL {
        let lit = each == picture;
        let base = if lit { EDGE } else { PANEL.with_alpha(0.9) };
        commands.spawn((
            Turn(each),
            Base(base),
            Node {
                // Tall enough for a finger.
                min_height: px(40),
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(14), px(8)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(base),
            BorderColor::all(if lit { GOLD } else { EDGE }),
            ChildOf(row),
            children![words(
                &font,
                each.title(),
                16.0,
                if lit { GOLD } else { TEXT }
            )],
        ));
    }
}

/// The curtain hangs behind the menu's column and the words, over the picture.
pub(super) fn draw_curtain(
    mut commands: Commands,
    cover: Res<Cover>,
    mut curtains: Query<(Entity, &mut BackgroundColor), With<Curtain>>,
) {
    let shade = BACK.with_alpha(cover.dark);
    match curtains.iter_mut().next() {
        Some((curtain, _)) if !cover.open || cover.dark <= 0.0 => {
            commands.entity(curtain).despawn();
        }
        Some((_, mut color)) => color.0 = shade,
        None if cover.open && cover.dark > 0.0 => {
            commands.spawn((
                Curtain,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(shade),
                GlobalZIndex(18),
            ));
        }
        None => {}
    }
}

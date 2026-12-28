//! The line under the scene that says what is to be seen, and a button for each scene.
use bevy::prelude::*;

use super::{line, Act, Stage, PANEL};
use crate::game::Game;
use crate::hud::UiFont;
use crate::panels::Base;

#[derive(Component)]
pub struct CaptionRoot;

/// The button of a scene.
#[derive(Component, Clone, Copy)]
pub struct Pick(pub Act);

/// A button that goes up or down the hill of a family.
#[derive(Component, Clone, Copy)]
pub struct Walk(pub i32);

type Written = (String, Vec<Act>, Option<Act>, bool);

/// The line under the scene that says what is to be seen, and a button for each scene.
pub(super) fn caption(
    mut commands: Commands,
    stage: Res<Stage>,
    game: Res<Game>,
    font: Option<Res<UiFont>>,
    roots: Query<Entity, With<CaptionRoot>>,
    mut drawn: Local<Option<Written>>,
) {
    const TEXT: Color = Color::srgb_u8(244, 235, 207);
    const GOLD: Color = Color::srgb_u8(240, 190, 103);
    const EDGE: Color = Color::srgb_u8(55, 72, 63);
    const PAPER: Color = Color::srgba_u8(24, 36, 35, 225);
    let want = stage
        .on
        // The start menu has words of its own.
        .filter(|_| stage.open && stage.set.is_some() && stage.billed.is_none())
        .map(|on| {
            let guided = game.tour.is_some();
            (stage.caption.clone(), stage.reel.clone(), Some(on), guided)
        });
    if *drawn == want {
        return;
    }
    *drawn = want.clone();
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some((text, reel, on, guided)) = want else {
        return;
    };
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    let words = |text: String, size: f32, color: Color| {
        (
            Text::new(text),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
        )
    };
    let root = commands
        .spawn((
            CaptionRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                right: px(PANEL),
                // Over the strip of the guide while it speaks.
                bottom: px(if guided { 128 } else { 18 }),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(8),
                ..default()
            },
            GlobalZIndex(9),
        ))
        .id();
    commands.spawn((
        Node {
            // A long line folds before the panel.
            max_width: percent(100),
            padding: UiRect::axes(px(14), px(8)),
            border: UiRect::left(px(3)),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor::all(GOLD),
        ChildOf(root),
        children![words(text, 18.0, TEXT)],
    ));
    let line = || Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(8),
        row_gap: px(6),
        ..default()
    };
    let button = |title: &str, chosen: bool| {
        let base = if chosen { EDGE } else { PAPER };
        (
            Base(base),
            Node {
                padding: UiRect::axes(px(12), px(6)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(if chosen { GOLD } else { EDGE }),
            BackgroundColor(base),
            children![words(
                title.to_owned(),
                15.0,
                if chosen { GOLD } else { TEXT }
            )],
        )
    };
    if on == Some(line::Scene::Slope.into()) && stage.rows.0 > 1 {
        let row = commands.spawn((line(), ChildOf(root))).id();
        for (title, steps) in [("Generación anterior", -1), ("Generación siguiente", 1)] {
            let to = stage.row() as i32 + steps;
            if (0..stage.rows.0 as i32).contains(&to) {
                commands.spawn((Walk(steps), button(title, false), ChildOf(row)));
            }
        }
    }
    if reel.len() < 2 {
        return;
    }
    let row = commands.spawn((line(), ChildOf(root))).id();
    for scene in reel {
        let chosen = Some(scene) == on;
        commands.spawn((Pick(scene), button(scene.title(), chosen), ChildOf(row)));
    }
}

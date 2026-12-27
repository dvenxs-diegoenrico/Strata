//! The line under the scene that says what is to be seen, and a button for each scene.
use bevy::prelude::*;

use super::life::Scene;
use super::{Stage, PANEL};
use crate::game::Game;
use crate::hud::UiFont;
use crate::panels::Base;

#[derive(Component)]
pub struct CaptionRoot;

/// The button of a scene.
#[derive(Component, Clone, Copy)]
pub struct Pick(pub Scene);

type Written = (String, Vec<Scene>, Option<Scene>, bool);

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
        .filter(|_| stage.open && stage.set.is_some())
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
            padding: UiRect::axes(px(14), px(8)),
            border: UiRect::left(px(3)),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor::all(GOLD),
        ChildOf(root),
        children![words(text, 18.0, TEXT)],
    ));
    if reel.len() < 2 {
        return;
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
    for scene in reel {
        let chosen = Some(scene) == on;
        let base = if chosen { EDGE } else { PAPER };
        commands.spawn((
            Pick(scene),
            Base(base),
            Node {
                padding: UiRect::axes(px(12), px(6)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(if chosen { GOLD } else { EDGE }),
            BackgroundColor(base),
            ChildOf(row),
            children![words(
                scene.title().to_owned(),
                15.0,
                if chosen { GOLD } else { TEXT }
            )],
        ));
    }
}

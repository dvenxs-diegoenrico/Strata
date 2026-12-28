//! The lab's first page: the questions to choose from, the island and the years.
use bevy::prelude::*;
use strata_panels::lab::{self as words_of, Lab, Press, Question};

use super::pen::Pen;
use super::screen::{LabRoot, Shown};
use crate::game::{BACK, EDGE, GOLD, MUTED, TEXT};

/// Room between the edge of the page and its words. The bench shows around the page.
const PAD: f32 = 14.0;

pub(super) fn draw_questions(pen: &mut Pen, shown: &Shown) {
    let lab = &shown.lab;
    let window = shown.room.window;
    let columns = if window.x < 900.0 { 2.0 } else { 3.0 };
    let wide = (window.x - 80.0).min(1160.0);
    let root = pen
        .commands
        .spawn((
            LabRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(25),
        ))
        .id();
    let page = pen
        .commands
        .spawn((
            Node {
                width: px(wide + 2.0 * (PAD + 2.0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
                padding: UiRect::all(px(PAD)),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(BACK),
            BorderColor::all(EDGE),
            ChildOf(root),
        ))
        .id();
    pen.text(page, words_of::HEADING, 24.0, GOLD);
    pen.text(page, words_of::INTRO, 18.0, TEXT);
    let gap = 10.0;
    let cards = pen
        .commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(gap),
                row_gap: px(gap),
                ..default()
            },
            ChildOf(page),
        ))
        .id();
    let width = (wide - gap * (columns - 1.0)) / columns;
    for question in lab.cards() {
        draw_card(pen, cards, lab, question, width);
    }
    let settings = pen
        .commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: px(gap),
                row_gap: px(gap),
                ..default()
            },
            ChildOf(page),
        ))
        .id();
    let more = if lab.page + 1 < Lab::pages() {
        format!("Más reglas ({} de {})", lab.page + 1, Lab::pages())
    } else {
        "Volver a las primeras".into()
    };
    pen.label_button(settings, &more, Press::Page, false, default());
    let seed = format!("Isla {} · otra al azar", lab.seed);
    pen.label_button(settings, &seed, Press::Seed, false, default());
    for years in words_of::LENGTHS {
        let label = format!("{years} años");
        pen.label_button(
            settings,
            &label,
            Press::Years(years),
            years == lab.years,
            default(),
        );
    }
    let foot = pen.row(page, 10.0);
    pen.label_button(foot, "Volver al menú", Press::Close, false, default());
    pen.label_button(
        foot,
        "Soltar las islas",
        Press::Start,
        !lab.asked.is_empty(),
        default(),
    );
    let side = pen.column(foot, 2.0);
    let count = lab.count();
    pen.text(side, count, 17.0, TEXT);
    pen.text(
        side,
        lab.notice.unwrap_or(lab.note()),
        15.0,
        if lab.notice.is_some() { GOLD } else { MUTED },
    );
}

fn draw_card(pen: &mut Pen, parent: Entity, lab: &Lab, question: Question, width: f32) {
    let order = lab.asked.iter().position(|&asked| asked == question);
    let card = pen.button(
        parent,
        Press::Ask(question),
        order.is_some(),
        Node {
            width: px(width),
            min_height: px(74),
            ..default()
        },
    );
    let (ask, color) = match order {
        Some(at) => (format!("{} · {}", at + 1, question.ask()), GOLD),
        None => (question.ask(), TEXT),
    };
    pen.text(card, ask, 17.0, color);
    pen.text(card, question.note(), 14.0, MUTED);
}

//! The panel beside the living islands: the year, the questions and the verdicts of one of them.
use bevy::prelude::*;
use strata_panels::lab::verdict::so_far;
use strata_panels::lab::{self as words_of, Level, Press, Verdict};
use strata_sim::lab::trial::{Measure, Reading};

use super::pen::Pen;
use super::screen::{LabRoot, Shown};
use super::Bench;
use crate::game::{BACK, EDGE, GOLD, MUTED, PANEL, TEXT};

pub(super) fn draw_panel(pen: &mut Pen, shown: &Shown, bench: &Bench) {
    let (lab, room) = (&shown.lab, shown.room);
    let Some(islands) = &bench.islands else {
        return;
    };
    let size = room.panel_size();
    let whole = |length: f32| {
        if length > 0.0 {
            px(length)
        } else {
            percent(100)
        }
    };
    let root = pen
        .commands
        .spawn((
            LabRoot,
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                bottom: px(0),
                width: whole(size.x),
                height: whole(size.y),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(16), px(14)),
                row_gap: px(9),
                border: UiRect::left(px(1)),
                ..default()
            },
            BackgroundColor(BACK),
            BorderColor::all(GOLD),
            GlobalZIndex(20),
        ))
        .id();
    let head = pen.row(root, 8.0);
    pen.commands
        .entity(head)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.align_items = AlignItems::Center;
        });
    let left = pen
        .commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                ..default()
            },
            ChildOf(head),
        ))
        .id();
    let (done, all) = shown.progress;
    let finished = done == all;
    pen.text(
        left,
        format!("Año {} de {}", shown.year, islands.years()),
        22.0,
        TEXT,
    );
    pen.text(left, words_of::progress(done, all), 14.0, MUTED);
    if !finished {
        let label = if lab.paused { "Seguir" } else { "Pausa" };
        pen.label_button(head, label, Press::Pause, lab.paused, default());
    }
    pen.label_button(head, "Preguntas", Press::Questions, false, default());
    pen.label_button(head, "Menú", Press::Close, false, default());
    if lab.asked.len() > 1 {
        let tabs = pen.row(root, 6.0);
        for at in 0..lab.asked.len() {
            pen.label_button(
                tabs,
                &(at + 1).to_string(),
                Press::Show(at),
                at == lab.shown,
                Node {
                    flex_grow: 1.0,
                    align_items: AlignItems::Center,
                    ..default()
                },
            );
        }
    }
    let Some(question) = lab.asked.get(lab.shown) else {
        return;
    };
    pen.text(root, question.ask(), 20.0, GOLD);
    let lived = islands.lived();
    for verdict in lab.verdicts(lab.shown, &lived) {
        let (with, without) = (islands.history(lab.shown + 1), islands.history(0));
        draw_verdict(pen, root, &verdict, with, without, islands.years());
    }
    let lands = pen.row(root, 8.0);
    let half = || Node {
        width: percent(50),
        ..default()
    };
    for (island, label) in [
        (lab.shown + 1, "Vivir en esta isla"),
        (0, "Vivir en la de siempre"),
    ] {
        let sure = lab.confirm == Some(island);
        let label = if sure { "Sí, ir a vivir ahí" } else { label };
        pen.label_button(lands, label, Press::Land(island), sure, half());
    }
    if let Some(notice) = lab.notice {
        pen.text(root, notice, 15.0, GOLD);
    }
}

/// Size of the plot at the right of a verdict, and of its marks.
const PLOT: Vec2 = Vec2::new(116.0, 58.0);
const MARK: f32 = 3.0;
const MARKS: usize = 26;

fn draw_verdict(
    pen: &mut Pen,
    parent: Entity,
    verdict: &Verdict,
    with: &[Reading],
    without: &[Reading],
    years: u32,
) {
    let edge = match verdict.level {
        Level::Clear => GOLD,
        Level::Hint => MUTED,
        _ => EDGE,
    };
    let card = pen
        .commands
        .spawn((
            Node {
                width: percent(100),
                padding: UiRect::axes(px(12), px(8)),
                border: UiRect::left(px(4)),
                column_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(edge),
            ChildOf(parent),
        ))
        .id();
    let side = pen
        .commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                row_gap: px(2),
                ..default()
            },
            ChildOf(card),
        ))
        .id();
    pen.text(side, verdict.name(), 14.0, MUTED);
    let color = if verdict.level == Level::Clear {
        GOLD
    } else {
        TEXT
    };
    if verdict.level == Level::Waiting {
        // Meanwhile, the two islands on the table as they are now.
        let now = |side: &[Reading]| side.last().map_or(0, |r| r.get(verdict.measure));
        pen.text(side, so_far(now(with), now(without)), 17.0, color);
    } else {
        pen.text(side, verdict.headline(), 19.0, color);
        pen.text(side, verdict.numbers(), 15.0, TEXT);
    }
    pen.text(side, verdict.luck(), 14.0, MUTED);
    let plot = pen
        .commands
        .spawn((
            Node {
                width: px(PLOT.x),
                height: px(PLOT.y),
                flex_shrink: 0.0,
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BorderColor::all(EDGE),
            ChildOf(card),
        ))
        .id();
    let read =
        |side: &[Reading]| -> Vec<u64> { side.iter().map(|r| r.get(verdict.measure)).collect() };
    for (series, color) in [(read(without), MUTED), (read(with), GOLD)] {
        for at in marks(&series, top(with, without, verdict.measure), years) {
            pen.commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(MARK),
                    height: px(MARK),
                    ..default()
                },
                BackgroundColor(color),
                ChildOf(plot),
            ));
        }
    }
}

fn top(with: &[Reading], without: &[Reading], measure: Measure) -> u64 {
    with.iter()
        .chain(without)
        .map(|reading| reading.get(measure))
        .max()
        .unwrap_or(0)
        .max(1)
}

/// Where the marks of a yearly series go in the plot: at most `MARKS`, from the left over the
/// years of the experiment, with `top` at the upper edge.
fn marks(series: &[u64], top: u64, years: u32) -> Vec<Vec2> {
    let step = (years as usize).div_ceil(MARKS).max(1);
    let room = PLOT - Vec2::splat(MARK + 1.0);
    series
        .iter()
        .enumerate()
        .filter(|(year, _)| year % step == 0)
        .map(|(year, &value)| {
            Vec2::new(
                room.x * year as f32 / years.max(1) as f32,
                room.y * (1.0 - value as f32 / top as f32),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marks_stay_in_the_plot_and_are_few() {
        for years in words_of::LENGTHS {
            let series: Vec<u64> = (0..u64::from(years)).map(|year| year * 7).collect();
            let marks = marks(&series, 7 * u64::from(years), years);
            assert!(!marks.is_empty() && marks.len() <= MARKS);
            assert!(marks
                .iter()
                .all(|at| at.x >= 0.0 && at.x < PLOT.x && at.y >= 0.0 && at.y < PLOT.y));
        }
        assert!(marks(&[], 1, 50).is_empty());
    }
}

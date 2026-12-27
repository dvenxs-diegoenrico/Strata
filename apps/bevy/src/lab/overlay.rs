//! What the lab writes over the bench: the name under each island, the towns that can be looked at
//! up close, and the headline of the news the camera went to see.
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use strata_panels::lab::news::{News, Sign};
use strata_panels::lab::verdict::thousands;
use strata_panels::lab::{Level, Press, View};
use strata_sim::demo_world::TOWN_NAMES;

use super::pen::{Pen, FINGER};
use super::screen::{LabPick, LabRoot, Shown};
use super::stage::Table;
use super::workshop::{self, EDGE};
use crate::camera::Orbit;
use crate::catalog;
use crate::game::{words, BACK, GOLD, MUTED, PANEL, TEXT};
use crate::look::PixelView;
use crate::panels::{Base, Lit};

/// Something written at a place of the sea, which it follows.
#[derive(Component)]
pub(super) struct Label {
    at: Vec3,
    width: f32,
    /// How much of the bench it may cover, where its neighbours need the rest.
    room: Option<f32>,
}

const NAME: f32 = 210.0;
const BRASS: Color = Color::srgb(0.70, 0.56, 0.30);
const BRIGHT: Color = Color::srgb(0.91, 0.76, 0.42);
const PAPER: Color = Color::srgb(0.91, 0.87, 0.78);
const ENGRAVED: Color = Color::srgb(0.13, 0.11, 0.09);
const TAG: f32 = 82.0;
const WAR: Color = Color::srgb(0.93, 0.47, 0.38);
const SICK: Color = Color::srgb(0.78, 0.62, 0.92);
const WATER: Color = Color::srgb(0.55, 0.78, 0.92);
const GOOD: Color = Color::srgb(0.62, 0.84, 0.55);

/// The color a piece of news is told in.
pub(super) fn ink(sign: Sign) -> Color {
    match sign {
        Sign::War | Sign::Revolt | Sign::Riot | Sign::Fire | Sign::Eruption => WAR,
        Sign::Plague => SICK,
        Sign::Flood => WATER,
        Sign::Hunger | Sign::Blight => GOLD,
        Sign::Peace | Sign::Knowledge | Sign::Town => GOOD,
        Sign::Gap => TEXT,
    }
}

pub(super) fn draw(pen: &mut Pen, shown: &Shown, table: &Table) {
    names(pen, shown);
    verdicts(pen, shown);
    troubles(pen, shown);
    towns(pen, shown, table);
    if let Some(news) = &shown.shot {
        headline(pen, shown, news);
    }
}

/// The name under each island on show, and how many live there.
fn names(pen: &mut Pen, shown: &Shown) {
    let lab = &shown.lab;
    let Some(layout) = &shown.layout else { return };
    let below = layout.frame.size().y * 0.5 + EDGE + 0.2;
    for stand in &layout.stands {
        let island = stand.island;
        let at = stand.middle + Vec3::Z * below;
        let on = island > 0 && island == lab.shown + 1;
        // The name is engraved in brass, brighter for the question on screen.
        let plate = if on { BRIGHT } else { BRASS };
        let label = pen
            .commands
            .spawn((
                LabRoot,
                Label {
                    at,
                    width: NAME,
                    room: None,
                },
                LabPick(Press::Look(View::One(island))),
                Base(plate),
                Lit(BRIGHT),
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(NAME),
                    min_height: px(FINGER),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(px(8), px(3)),
                    border: UiRect::all(px(2)),
                    ..default()
                },
                BackgroundColor(plate),
                BorderColor::all(if on { TEXT } else { ENGRAVED }),
                GlobalZIndex(12),
            ))
            .id();
        let name = lab.island_name(island);
        let name = if island == 0 {
            name.to_string()
        } else {
            format!("{island} · {name}")
        };
        pen.text(label, name, 16.0, ENGRAVED);
        let people = shown.people.get(island).copied().unwrap_or(0);
        let count = format!("{} habitantes", thousands(people as u64));
        pen.text(label, count, 14.0, ENGRAVED);
    }
}

/// What each scale weighs, and what it says once its verdict is in.
fn verdicts(pen: &mut Pen, shown: &Shown) {
    let Some(layout) = &shown.layout else { return };
    let scales = workshop::scales(layout);
    let room = scales[1].x - scales[0].x;
    for (verdict, at) in shown.verdicts.iter().zip(scales) {
        let slip = pen
            .commands
            .spawn((
                LabRoot,
                Label {
                    at: workshop::slip(layout, at),
                    width: NAME,
                    room: Some(room),
                },
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
                GlobalZIndex(12),
            ))
            .id();
        // What was found says what it is about; when nothing was, the measure has to.
        let found = matches!(verdict.level, Level::Clear | Level::Hint);
        let mut lines = Vec::new();
        if !found {
            lines.push(verdict.name().to_string());
        }
        if verdict.level != Level::Waiting {
            lines.push(verdict.headline());
        }
        for line in lines {
            let words = words(&pen.font, line, 14.0, ENGRAVED);
            let centred = TextLayout::justify(Justify::Center);
            pen.commands
                .spawn((words, centred, BackgroundColor(PAPER), ChildOf(slip)));
        }
    }
}

/// What each town is going through, over its roofs: from far away its people are too small.
fn troubles(pen: &mut Pen, shown: &Shown) {
    for &(at, sign) in &shown.troubles {
        let at = at - Vec3::Z * 0.5;
        let tag = pen
            .commands
            .spawn((
                LabRoot,
                Label {
                    at,
                    width: TAG,
                    room: None,
                },
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(TAG),
                    margin: UiRect::top(px(-34)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::bottom(px(2)),
                    ..default()
                },
                BackgroundColor(PANEL.with_alpha(0.75)),
                BorderColor::all(ink(sign)),
                GlobalZIndex(11),
            ))
            .id();
        pen.text(tag, sign.word(), 14.0, ink(sign));
    }
}

/// The row over the islands: all of them, or one town in both, and whether the camera goes to
/// the news.
fn towns(pen: &mut Pen, shown: &Shown, table: &Table) {
    let lab = &shown.lab;
    let bar = pen
        .commands
        .spawn((
            LabRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(12),
                width: px((shown.room.free().x - 24.0).max(200.0)),
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(6),
                row_gap: px(6),
                ..default()
            },
            GlobalZIndex(13),
        ))
        .id();
    let all = lab.view == View::All;
    pen.label_button(bar, "Todas", Press::Look(View::All), all, default());
    for (town, name) in TOWN_NAMES.iter().enumerate().take(table.count()) {
        let view = View::Town(town);
        let on = lab.view == view;
        pen.label_button(bar, name, Press::Look(view), on, default());
    }
    let follow = if lab.follow {
        "Cámara: va a las noticias"
    } else {
        "Cámara: quieta"
    };
    pen.label_button(bar, follow, Press::Follow, lab.follow, default());
}

fn headline(pen: &mut Pen, shown: &Shown, news: &News) {
    let free = shown.room.free();
    let width = (free.x - 48.0).min(560.0);
    let banner = pen
        .commands
        .spawn((
            LabRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px((free.x - width) / 2.0),
                top: px(72),
                width: px(width),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(2),
                padding: UiRect::axes(px(16), px(10)),
                border: UiRect::vertical(px(2)),
                ..default()
            },
            BackgroundColor(BACK),
            BorderColor::all(ink(news.sign)),
            GlobalZIndex(14),
        ))
        .id();
    pen.text(banner, news.title.clone(), 24.0, ink(news.sign));
    pen.text(banner, shown.lab.island_name(news.island), 14.0, MUTED);
    pen.text(banner, news.detail.clone(), 15.0, TEXT);
}

/// Hangs each name at its place as the camera moves.
pub(super) fn place_labels(
    view: Option<Res<PixelView>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Transform, &Projection), With<Orbit>>,
    mut labels: Query<(&Label, &mut Node, &mut Visibility)>,
) {
    let (Some(view), Ok((camera, Projection::Perspective(lens)))) = (view, cameras.single()) else {
        return;
    };
    for (label, mut node, mut visibility) in &mut labels {
        let Some(at) = catalog::on_screen(camera, lens.fov, view.grid, label.at) else {
            continue;
        };
        let mut width = label.width;
        if let Some(room) = label.room {
            let end = label.at + Vec3::X * room;
            let end = catalog::on_screen(camera, lens.fov, view.grid, end);
            width = end.map_or(width, |end| width.min(end.x - at.x - 8.0));
            node.width = px(width);
        }
        node.left = px(at.x - width / 2.0);
        // With six islands the last row of names would hang out of the window.
        let lowest = windows.iter().next().map_or(f32::MAX, Window::height) - FINGER - 8.0;
        node.top = px((at.y - FINGER * 0.15).min(lowest));
        *visibility = Visibility::Inherited;
    }
}

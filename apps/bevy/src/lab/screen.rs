//! What the lab draws over the sea: the page of questions, then the panel with the year and the
//! verdicts beside the living islands, and a name under each island. Drawn again when it changes.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::lab::news::{News, Sign};
use strata_panels::lab::{Lab, Press, Stage, Verdict, View};
use strata_sim::lab::DAYS_PER_YEAR;

use super::ask::draw_questions;
use super::overlay;
use super::pen::Pen;
use super::verdicts::draw_panel;
use super::{stage, Bench};
use crate::game::{entropy, Game};
use crate::hud::UiFont;
use crate::panels::Panels;
use crate::seasons::Season;
use crate::seats::{Frame, BY_THE_MENU};
use crate::sim::Sim;

/// A button of the lab.
#[derive(Component, Clone, Copy, Debug)]
pub struct LabPick(pub Press);

/// Everything the lab draws hangs from these.
#[derive(Component)]
pub struct LabRoot;

/// The panel's width beside the islands, and its share of a window that is higher than wide,
/// where it goes below them.
const WIDE: f32 = 430.0;
const BELOW: f32 = 0.56;
/// What the row of towns and a headline take over the islands.
pub(super) const BAR: f32 = 62.0;
pub(super) const BANNER: f32 = 96.0;

/// The window, and how the lab shares it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub window: Vec2,
    /// Beside the start menu, with its words below, and no panel.
    pub pictured: bool,
}

impl Room {
    pub fn of(windows: &Query<&Window, With<PrimaryWindow>>, pictured: bool) -> Self {
        let window = windows
            .iter()
            .next()
            .map_or(Vec2::new(1280.0, 864.0), Window::size);
        Self {
            window: window.max(Vec2::splat(200.0)),
            pictured,
        }
    }

    fn upright(&self) -> bool {
        self.window.x < self.window.y
    }

    /// What the panel takes: a column at the right, or the lower part of an upright window.
    pub fn panel_size(&self) -> Vec2 {
        if self.pictured {
            let Frame { left, below, .. } = BY_THE_MENU;
            Vec2::new(left.min(self.window.x * 0.6), below)
        } else if self.upright() {
            Vec2::new(0.0, self.window.y * BELOW)
        } else {
            Vec2::new(WIDE.min(self.window.x * 0.46), 0.0)
        }
    }

    pub fn free(&self) -> Vec2 {
        self.window - self.panel_size()
    }

    pub fn aspect(&self) -> f32 {
        let free = self.free();
        free.x / free.y
    }
}

/// Everything on the screen, to draw it again only when it changes.
#[derive(Clone, PartialEq)]
pub(super) struct Shown {
    pub lab: Lab,
    pub room: Room,
    pub year: u32,
    pub season: Season,
    pub progress: (usize, usize),
    pub people: Vec<usize>,
    /// The latest news of the islands on show, newest first.
    pub news: Vec<News>,
    /// The news the camera went to see.
    pub shot: Option<News>,
    pub layout: Option<stage::Layout>,
    /// What the towns are going through, and where on the table.
    pub troubles: Vec<(Vec3, Sign)>,
    /// What the scales weigh.
    pub verdicts: Vec<Verdict>,
}

/// News the panel has room for.
const NEWS: usize = 7;

pub(super) fn keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut bench: ResMut<Bench>,
    mut game: ResMut<Game>,
    mut sim: ResMut<Sim>,
    mut panels: ResMut<Panels>,
    time: Res<Time<Real>>,
) {
    if !bench.open {
        return;
    }
    let Some(lab) = &mut bench.lab else { return };
    let living = lab.stage == Stage::Living;
    let press = if keys.just_pressed(KeyCode::Escape) {
        match (living, lab.view) {
            (true, View::All) => Press::Questions,
            (true, view) => Press::Look(view),
            _ => Press::Close,
        }
    } else if keys.just_pressed(KeyCode::Space) && living {
        Press::Pause
    } else if keys.just_pressed(KeyCode::Enter) && !living {
        Press::Start
    } else {
        return;
    };
    // The menu under the lab must not answer the same key.
    keys.reset_all();
    if let Some(order) = lab.press(press, entropy(&time)) {
        bench.carry_out(
            order,
            &mut game,
            &mut sim,
            &mut panels,
            time.elapsed_secs_f64(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn clicks(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    picks: Query<(&LabPick, &ComputedNode, &UiGlobalTransform)>,
    time: Res<Time<Real>>,
    mut bench: ResMut<Bench>,
    mut game: ResMut<Game>,
    mut sim: ResMut<Sim>,
    mut panels: ResMut<Panels>,
) {
    if !bench.open || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(cursor) = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position)
    else {
        return;
    };
    let hit = picks
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, cursor))
        .map(|(pick, ..)| pick.0);
    let (Some(press), Some(lab)) = (hit, &mut bench.lab) else {
        return;
    };
    // What the press opens must not answer it too.
    buttons.clear_just_pressed(MouseButton::Left);
    if let Some(order) = lab.press(press, entropy(&time)) {
        bench.carry_out(
            order,
            &mut game,
            &mut sim,
            &mut panels,
            time.elapsed_secs_f64(),
        );
    }
}

fn shown(lab: &Lab, bench: &Bench, table: &stage::Table, room: Room) -> Shown {
    let islands = bench.islands.as_ref();
    let day = islands.map_or(0, |all| all.day());
    let on_show = lab.on_show();
    let seen = |news: &&News| on_show.contains(&news.island);
    Shown {
        lab: lab.clone(),
        room,
        year: islands.map_or(0, |all| all.year()),
        season: Season::at(day % DAYS_PER_YEAR * 12 / DAYS_PER_YEAR),
        progress: islands.map_or((0, 0), |all| all.progress()),
        // To the nearest five: a number that never rests can't be read.
        people: islands.map_or(Vec::new(), |all| {
            let count = |world: &strata_sim::demo_world::World| world.population() / 5 * 5;
            all.worlds().iter().map(count).collect()
        }),
        news: bench
            .news
            .iter()
            .rev()
            .filter(seen)
            .take(NEWS)
            .cloned()
            .collect(),
        shot: bench.director.news().cloned(),
        layout: table.layout.clone(),
        troubles: table.troubles(),
        verdicts: islands.map_or(Vec::new(), |all| lab.verdicts(lab.shown, &all.lived())),
    }
}

pub(super) fn draw(
    mut commands: Commands,
    bench: Res<Bench>,
    table: Res<stage::Table>,
    font: Option<Res<UiFont>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    roots: Query<Entity, With<LabRoot>>,
    mut drawn: Local<Option<Shown>>,
) {
    let want = bench
        .lab
        .as_ref()
        .filter(|_| bench.open)
        .map(|lab| shown(lab, &bench, &table, Room::of(&windows, false)));
    if want == *drawn {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    (*drawn).clone_from(&want);
    let Some(shown) = want else { return };
    let mut pen = Pen {
        commands,
        font: font.map(|font| font.0.clone()).unwrap_or_default(),
    };
    match shown.lab.stage {
        Stage::Asking => draw_questions(&mut pen, &shown),
        Stage::Living => {
            draw_panel(&mut pen, &shown, &bench);
            overlay::draw(&mut pen, &shown, &table);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upright_window_puts_the_panel_below() {
        let wide = Room {
            window: Vec2::new(1180.0, 740.0),
            pictured: false,
        };
        let upright = Room {
            window: Vec2::new(820.0, 1100.0),
            pictured: false,
        };
        assert_eq!((wide.panel_size().y, upright.panel_size().x), (0.0, 0.0));
        assert!(wide.free().x > 700.0 && upright.free().y > 400.0);
    }
}

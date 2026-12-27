//! What the lab draws over the sea: the page of questions, then the panel with the year and the
//! verdicts beside the living islands, and a name under each island. Drawn again when it changes.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::lab::verdict::thousands;
use strata_panels::lab::{Lab, Press, Stage};
use strata_sim::lab::trial::Measure;

use super::ask::draw_questions;
use super::pen::{Pen, FINGER};
use super::verdicts::draw_panel;
use super::{table, Bench};
use crate::camera::Orbit;
use crate::catalog;
use crate::game::{entropy, Game, EDGE, GOLD, MUTED, PANEL, TEXT};
use crate::hud::UiFont;
use crate::look::PixelView;
use crate::panels::{Base, Panels};
use crate::sim::Sim;

/// A button of the lab.
#[derive(Component, Clone, Copy, Debug)]
pub struct LabPick(pub Press);

/// Everything the lab draws hangs from these.
#[derive(Component)]
pub struct LabRoot;

/// The name under an island of the table.
#[derive(Component)]
pub(super) struct Label {
    at: Vec3,
}

/// The panel's width beside the islands, and its share of a window that is higher than wide,
/// where it goes below them.
const WIDE: f32 = 430.0;
const BELOW: f32 = 0.56;
const LABEL: f32 = 210.0;

/// The window, and how the lab shares it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub window: Vec2,
}

impl Room {
    pub fn of(windows: &Query<&Window, With<PrimaryWindow>>) -> Self {
        let window = windows
            .iter()
            .next()
            .map_or(Vec2::new(1280.0, 864.0), Window::size);
        Self {
            window: window.max(Vec2::splat(200.0)),
        }
    }

    fn upright(&self) -> bool {
        self.window.x < self.window.y
    }

    /// What the panel takes: a column at the right, or the lower part of an upright window.
    pub fn panel_size(&self) -> Vec2 {
        if self.upright() {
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
    pub progress: (usize, usize),
    people: Vec<usize>,
}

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
        match (living, lab.looking) {
            (true, Some(island)) => Press::Look(island),
            (true, None) => Press::Questions,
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

pub(super) fn draw(
    mut commands: Commands,
    bench: Res<Bench>,
    font: Option<Res<UiFont>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    roots: Query<Entity, With<LabRoot>>,
    mut drawn: Local<Option<Shown>>,
) {
    let islands = bench.islands.as_ref();
    let want = bench.lab.as_ref().filter(|_| bench.open).map(|lab| Shown {
        lab: lab.clone(),
        room: Room::of(&windows),
        year: islands.map_or(0, |all| all.year()),
        progress: islands.map_or((0, 0), |all| all.progress()),
        // The count of people follows the year: a number that never rests can't be read.
        people: islands.map_or(Vec::new(), |all| {
            (0..all.worlds().len())
                .map(|at| match all.history(at).last() {
                    Some(reading) => reading.get(Measure::Population) as usize,
                    None => all.worlds()[at].population(),
                })
                .collect()
        }),
    });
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
            draw_labels(&mut pen, &shown, &bench);
        }
    }
}

fn draw_labels(pen: &mut Pen, shown: &Shown, bench: &Bench) {
    let lab = &shown.lab;
    let Some(terrain) = bench
        .islands
        .as_ref()
        .and_then(|islands| islands.worlds().first()?.campaign())
        .map(|campaign| campaign.terrain())
    else {
        return;
    };
    let size = table::size(terrain);
    let grid = table::grid(shown.people.len(), shown.room.aspect());
    for (island, people) in shown.people.iter().enumerate() {
        // Up close, only the name of the island looked at.
        if lab.looking.is_some_and(|looking| looking != island) {
            continue;
        }
        let at = table::place(island, grid, size) + Vec3::Z * size.y * 0.5;
        let on = island == 0 || island == lab.shown + 1;
        let label = pen
            .commands
            .spawn((
                LabRoot,
                Label { at },
                LabPick(Press::Look(island)),
                Base(PANEL.with_alpha(0.9)),
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(LABEL),
                    min_height: px(FINGER),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(px(8), px(4)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(PANEL.with_alpha(0.9)),
                BorderColor::all(if on { GOLD } else { EDGE }),
                GlobalZIndex(12),
            ))
            .id();
        let name = lab.island_name(island);
        let name = if island == 0 {
            name.to_string()
        } else {
            format!("{island} · {name}")
        };
        pen.text(label, name, 15.0, if island == 0 { TEXT } else { GOLD });
        let count = if lab.looking.is_some() {
            format!("{} habitantes · ver todas", thousands(*people as u64))
        } else {
            format!("{} habitantes", thousands(*people as u64))
        };
        pen.text(label, count, 14.0, MUTED);
    }
}

/// Hangs each name under its island as the camera moves.
pub(super) fn place_labels(
    view: Option<Res<PixelView>>,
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
        node.left = px(at.x - LABEL / 2.0);
        node.top = px(at.y - FINGER);
        *visibility = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upright_window_puts_the_panel_below() {
        let wide = Room {
            window: Vec2::new(1180.0, 740.0),
        };
        let upright = Room {
            window: Vec2::new(820.0, 1100.0),
        };
        assert_eq!((wide.panel_size().y, upright.panel_size().x), (0.0, 0.0));
        assert!(wide.free().x > 700.0 && upright.free().y > 400.0);
    }
}

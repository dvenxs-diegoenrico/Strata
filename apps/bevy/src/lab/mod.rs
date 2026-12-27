//! The lab on the screen: from the menu the player asks one to five questions, and an island for
//! each lives beside one with the usual rules, until each question has its verdicts. Any island
//! can then be lived on. Questions and words are `strata_panels::lab`; this module makes the
//! islands live (`run`), models them on the sea (`table`) and draws the screen (`screen`).
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use strata_panels::lab::{Lab, Order, Stage};

use crate::camera::{self, Orbit, FIELD_OF_VIEW};
use crate::game::Game;
use crate::look::ToonMaterial;
use crate::panels::Panels;
use crate::seasons::Climate;
use crate::sim::{Sim, SimClock};
use crate::{relief_mesh, Paints};

mod ask;
#[cfg(not(target_arch = "wasm32"))]
mod helpers;
#[cfg(target_arch = "wasm32")]
#[path = "helpers_web.rs"]
mod helpers;
mod pen;
mod run;
mod screen;
pub mod table;
mod verdicts;

pub use run::Islands;
pub use screen::{LabPick, LabRoot};

/// The lab: what its screen shows and the islands of its experiment. Both stay when the player
/// goes to live on an island, to come back to the table and try another.
#[derive(Resource, Default)]
pub struct Bench {
    pub lab: Option<Lab>,
    pub islands: Option<Islands>,
    /// The lab is on the screen since the last frame.
    open: bool,
    /// Where the camera was on the island in play.
    away: Option<Orbit>,
    lots: Vec<table::Lots>,
    /// The year the models of the table were built for.
    built: Option<u32>,
}

impl Bench {
    /// Follow what the screen asked for.
    pub fn carry_out(
        &mut self,
        order: Order,
        game: &mut Game,
        sim: &mut Sim,
        panels: &mut Panels,
        now: f64,
    ) {
        match order {
            Order::Start => {
                // The old islands go first: two tables would not fit in a tablet's memory.
                self.islands = None;
                self.islands = self.lab.as_ref().map(Islands::new);
                self.built = None;
            }
            Order::Drop => self.islands = None,
            Order::Close => game.lab = false,
            Order::Land(island) => {
                let (Some(lab), Some(islands)) = (&mut self.lab, &self.islands) else {
                    return;
                };
                let Some(world) = islands.worlds().get(island) else {
                    return;
                };
                game.settle(world.clone(), lab.island_name(island), sim, panels, now);
                lab.playing = true;
                // `settle` built another island: the camera starts in its middle.
                self.away = None;
            }
        }
    }
}

pub struct LabPlugin;

impl Plugin for LabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bench>().add_systems(
            Update,
            (
                open_and_close,
                screen::keys,
                screen::clicks,
                live,
                lay_table,
                build_towns,
                screen::draw,
                hold_camera,
                screen::place_labels,
            )
                .chain()
                .after(crate::keep_focus_on_ground),
        );
    }
}

/// Follows the menu: the lab opens on the menu's seed and difficulty, and closing it gives the
/// camera back to the island in play.
fn open_and_close(
    mut bench: ResMut<Bench>,
    game: Res<Game>,
    mut clock: ResMut<SimClock>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    if game.lab == bench.open {
        return;
    }
    bench.open = game.lab;
    clock.remainder = 0.0;
    if game.lab {
        bench.away = cameras.iter().next().map(|(orbit, _)| *orbit);
        let title = &game.title;
        let playing = title.started;
        match &mut bench.lab {
            Some(lab) => {
                lab.playing = playing;
                lab.notice = None;
                lab.confirm = None;
            }
            None => {
                let seed = title.seed().unwrap_or(crate::SEED);
                bench.lab = Some(Lab::new(seed, title.difficulty, playing));
            }
        }
    } else if let Some(away) = bench.away.take() {
        for (mut orbit, mut transform) in &mut cameras {
            *orbit = away;
            *transform = orbit.transform();
        }
    }
}

fn live(mut bench: ResMut<Bench>) {
    let bench = &mut *bench;
    let (Some(lab), Some(islands)) = (&bench.lab, &mut bench.islands) else {
        return;
    };
    islands.collect();
    if bench.open && !lab.paused {
        islands.live();
    }
}

/// The models of the islands and their towns.
type OnTable = Or<(With<table::Model>, With<table::ModelTowns>)>;

/// Puts the islands of a new experiment on the table, and takes the old ones away.
#[allow(clippy::too_many_arguments)]
fn lay_table(
    mut commands: Commands,
    mut bench: ResMut<Bench>,
    paints: Res<Paints>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    models: Query<Entity, OnTable>,
    mut laid: Local<usize>,
) {
    let count = bench.islands.as_ref().map_or(0, |all| all.worlds().len());
    if bench.built.is_some() && count == *laid {
        return;
    }
    if *laid == 0 && count == 0 {
        return;
    }
    for model in &models {
        commands.entity(model).despawn();
    }
    *laid = count;
    let bench = &mut *bench;
    let Some(islands) = &bench.islands else {
        bench.built = None;
        return;
    };
    let palette = &paints.0;
    let Some(first) = islands.worlds().first() else {
        return;
    };
    let Some(terrain) = first.campaign().map(|campaign| campaign.terrain()) else {
        return;
    };
    // Every island of an experiment is the same land, so they share one mesh.
    let climate = Climate::of(first);
    let land = meshes.add(relief_mesh(table::land(terrain, palette, &climate)));
    let paint = materials.add(table::material(palette));
    let (size, room) = (table::size(terrain), screen::Room::of(&windows));
    let grid = table::grid(count, room.aspect());
    for at in 0..count {
        let there = Transform::from_translation(table::place(at, grid, size))
            .with_scale(Vec3::splat(table::SCALE));
        commands.spawn((
            table::Model(at),
            Mesh3d(land.clone()),
            MeshMaterial3d(paint.clone()),
            there,
        ));
        commands.spawn((
            table::ModelTowns(at),
            Mesh3d(meshes.add(relief_mesh(default()))),
            MeshMaterial3d(paint.clone()),
            there,
        ));
    }
    bench.lots = vec![table::Lots::of(terrain, &climate); count];
    bench.built = Some(u32::MAX);
}

/// Builds the houses and flags of the models again when a year ends on the table.
fn build_towns(
    mut bench: ResMut<Bench>,
    paints: Res<Paints>,
    mut meshes: ResMut<Assets<Mesh>>,
    models: Query<(&table::ModelTowns, &Mesh3d)>,
) {
    let bench = &mut *bench;
    let Some(islands) = &bench.islands else {
        return;
    };
    let year = islands.year();
    if bench.built.is_none_or(|built| built == year) || models.is_empty() {
        return;
    }
    bench.built = Some(year);
    for (&table::ModelTowns(at), mesh) in &models {
        let (Some(world), Some(lots)) = (islands.worlds().get(at), bench.lots.get_mut(at)) else {
            continue;
        };
        if let Some(campaign) = world.campaign() {
            // A hamlet that became a town needs ground of its own.
            if campaign.terrain().towns.len() != lots.towns() {
                *lots = table::Lots::of(campaign.terrain(), &Climate::of(world));
            }
        }
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            *mesh = relief_mesh(table::towns(world, lots, &paints.0));
        }
    }
}

/// The table is seen from higher than an island in play, so its far islands don't shrink.
const TILT: f32 = 1.16;

/// What `Orbit` takes from the gaze to look down at `TILT` from this far.
fn pitch_down(distance: f32) -> f32 {
    camera::pitch_at(distance) - TILT
}

/// Keeps the camera on the table, or on the island looked at, in the part of the window that the
/// panel leaves free.
fn hold_camera(
    time: Res<Time<Real>>,
    bench: Res<Bench>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
    mut arrived: Local<bool>,
) {
    if !bench.open {
        *arrived = false;
        return;
    }
    let room = screen::Room::of(&windows);
    let Some(lab) = &bench.lab else { return };
    let looking = lab.looking.filter(|_| lab.stage == Stage::Living);
    let size = bench
        .islands
        .as_ref()
        .and_then(|islands| islands.worlds().first()?.campaign())
        .map_or(Vec2::splat(36.0), |c| table::size(c.terrain()));
    let count = bench.islands.as_ref().map_or(1, |all| all.worlds().len());
    let grid = table::grid(count, room.aspect());
    let (middle, extent) = match looking {
        Some(at) => (table::place(at, grid, size), size),
        None => (table::PLACE, table::extent(grid, size)),
    };
    let (focus, distance) = room.view(middle, extent);
    let ease = if *arrived {
        (time.delta_secs() * 5.0).min(1.0)
    } else {
        1.0
    };
    *arrived = true;
    for (mut orbit, mut transform) in &mut cameras {
        orbit.focus = orbit.focus.lerp(focus, ease);
        orbit.distance += (distance - orbit.distance) * ease;
        orbit.yaw = 0.0;
        orbit.lift = pitch_down(distance);
        *transform = orbit.transform();
    }
}

/// Room left around the table: its near side shows bigger than its middle.
const MARGIN: f32 = 1.09;

impl screen::Room {
    /// Where the camera looks, and from how far, to have `extent` of sea around `middle` in the
    /// free part of the window.
    fn view(&self, middle: Vec3, extent: Vec2) -> (Vec3, f32) {
        let lens = (FIELD_OF_VIEW / 2.0).tan();
        let tilt = TILT.sin();
        let free = self.free() / self.window.y;
        let distance = (extent.x / free.x).max(extent.y * tilt / free.y) / (2.0 * lens) * MARGIN;
        // The middle of the free part is not the middle of the window.
        let unit = 2.0 * distance * lens / self.window.y;
        let aside = self.panel_size() * unit / 2.0;
        let near = extent.y * 0.035;
        (
            middle + Vec3::new(aside.x, 0.0, aside.y / tilt + near),
            distance,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::screen::Room;
    use super::*;

    #[test]
    fn the_table_fits_beside_the_panel() {
        for window in [
            Vec2::new(1280.0, 864.0),
            Vec2::new(1180.0, 740.0),
            Vec2::new(820.0, 1100.0),
        ] {
            let room = Room { window };
            for count in 2..=6 {
                let size = Vec2::new(38.0, 33.0);
                let grid = table::grid(count, room.aspect());
                let (focus, distance) = room.view(table::PLACE, table::extent(grid, size));
                let lens = (FIELD_OF_VIEW / 2.0).tan();
                // The left edge of the table is inside the window, and its right edge before
                // the panel.
                let unit = 2.0 * distance * lens / window.y;
                let left = (table::PLACE.x - table::extent(grid, size).x / 2.0 - focus.x) / unit;
                let right = (table::PLACE.x + table::extent(grid, size).x / 2.0 - focus.x) / unit;
                assert!(left >= -window.x / 2.0, "{window} {count}");
                assert!(right <= window.x / 2.0 - room.panel_size().x + 1.0);
            }
        }
    }
}

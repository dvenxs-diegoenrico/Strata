//! The lab on the screen: from the menu the player asks one to five questions, and an island for
//! each lives beside one with the usual rules, until each question has its verdicts. Any island
//! can then be lived on. Questions and words are `strata_panels::lab`; this module makes the
//! islands live (`run`), shows them alive on trays of water (`table`, `plots`, `pieces`, `folk`, `alive`)
//! set on a workbench with the scales of the verdicts (`workshop`, `balance`)
//! and draws the screen (`screen`). The camera goes by itself to the news (`Director`).
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use strata_panels::lab::news::News;
use strata_panels::lab::{Director, Lab, Order, Question, Stage, View};
use strata_panels::pictures::Picture;
use strata_sim::demo_world::TOWN_COUNT;

use crate::camera::{self, Orbit, FIELD_OF_VIEW};
use crate::cover::{self, Cover};
use crate::game::Game;
use crate::hd2d::HdLook;
use crate::panels::Panels;
use crate::sim::{Sim, SimClock};

pub mod alive;
mod ask;
mod balance;
mod folk;
#[cfg(not(target_arch = "wasm32"))]
mod helpers;
#[cfg(target_arch = "wasm32")]
#[path = "helpers_web.rs"]
mod helpers;
mod overlay;
mod pen;
mod pieces;
mod plots;
mod run;
mod screen;
pub mod sea;
pub mod stage;
pub mod table;
mod verdicts;
mod workshop;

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
    /// It is the picture beside the start menu (`cover`): islands and bench with nothing written.
    pictured: bool,
    /// The islands on it are the menu's own, not an experiment of the player.
    sample: bool,
    /// The island in play when the camera left it.
    generation: u32,
    /// Where the camera was on the island in play.
    away: Option<Orbit>,
    /// The table has to be laid for islands that just began.
    fresh: bool,
    director: Director,
    /// What happened on every island, oldest first.
    news: Vec<News>,
}

/// News kept to read: the rest is in the chronicle of each island.
const KEPT: usize = 400;

impl Bench {
    /// The table is what the player sees, to work at or beside the menu.
    pub(self) fn on(&self) -> bool {
        self.open || self.pictured
    }

    /// Two islands for the picture of the menu, when the player has none of their own.
    /// One time whole, and the next a town of both, up close.
    fn set_a_sample(&mut self, game: &Game, round: usize) {
        if self.islands.is_none() {
            self.start_a_sample(game);
        }
        if let Some(lab) = self.lab.as_mut().filter(|_| self.sample) {
            lab.view = if round.is_multiple_of(2) {
                View::All
            } else {
                View::Town(round / 2 % TOWN_COUNT)
            };
        }
    }

    fn start_a_sample(&mut self, game: &Game) {
        let seed = game.title.seed().unwrap_or(crate::SEED);
        let mut lab = Lab::new(seed, game.title.difficulty, false);
        lab.asked = Question::all().into_iter().take(1).collect();
        lab.stage = Stage::Living;
        lab.follow = false;
        self.islands = Some(Islands::sample(&lab));
        self.lab = Some(lab);
        self.sample = true;
        self.fresh = true;
    }

    fn drop_the_sample(&mut self) {
        if std::mem::take(&mut self.sample) {
            self.lab = None;
            self.islands = None;
            self.fresh = true;
        }
    }

    /// Keeps what happened, to be read.
    pub fn note(&mut self, news: Vec<News>) {
        self.news.extend(news);
        let old = self.news.len().saturating_sub(KEPT);
        self.news.drain(..old);
    }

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
                self.fresh = true;
                self.director = Director::default();
                self.news.clear();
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
        app.init_resource::<Bench>()
            .init_resource::<Cover>()
            .init_resource::<stage::Table>()
            .add_systems(
                Update,
                (
                    open_and_close,
                    screen::keys,
                    screen::clicks,
                    live,
                    alive::lay,
                    alive::draw,
                    workshop::set_out,
                    screen::draw,
                    hold_camera,
                    overlay::place_labels,
                )
                    .chain()
                    .after(crate::keep_focus_on_ground)
                    .after(cover::Directed)
                    // The stage gives the camera back before the bench takes it.
                    .after(crate::seats::Opened),
            );
    }
}

/// Follows the menu: the lab opens on the menu's seed and difficulty, and closing it gives the
/// camera back to the island in play.
fn open_and_close(
    mut bench: ResMut<Bench>,
    game: Res<Game>,
    sim: Res<Sim>,
    cover: Res<Cover>,
    mut clock: ResMut<SimClock>,
    look: Option<ResMut<HdLook>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let pictured = !game.lab && cover.on() == Some(Picture::Lab);
    if !cover.is_open() && !pictured {
        // Its islands take memory: they go with the menu, or before the player's own come.
        bench.drop_the_sample();
    }
    if game.lab == bench.open && pictured == bench.pictured {
        return;
    }
    let before = bench.on();
    (bench.open, bench.pictured) = (game.lab, pictured);
    if let Some(mut look) = look {
        look.weather = !bench.on();
    }
    clock.remainder = 0.0;
    if bench.on() && !before {
        bench.away = cameras.iter().next().map(|(orbit, _)| *orbit);
        bench.generation = sim.generation();
    }
    if pictured {
        bench.set_a_sample(&game, cover.round(Picture::Lab));
    } else if game.lab {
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
    } else if let Some(away) = bench
        .away
        .take()
        // Another island came meanwhile, with a camera of its own.
        .filter(|_| bench.generation == sim.generation())
    {
        for (mut orbit, mut transform) in &mut cameras {
            *orbit = away;
            *transform = orbit.transform();
        }
    }
}

fn live(mut bench: ResMut<Bench>, mut table: ResMut<stage::Table>, time: Res<Time<Real>>) {
    let bench = &mut *bench;
    let still = !bench.on() || (bench.pictured && !bench.sample);
    let (Some(lab), Some(islands)) = (&mut bench.lab, &mut bench.islands) else {
        return;
    };
    islands.collect();
    if still {
        return;
    }
    let now = time.elapsed_secs_f64();
    let mut fresh = Vec::new();
    if !lab.paused {
        let pace = lab.pace(bench.director.news().is_some());
        fresh = islands.live(pace, time.delta_secs());
    }
    alive::hear(&mut table, &fresh, now);
    if bench.pictured {
        return;
    }
    if islands.year() < islands.years() {
        bench.director.direct(lab, &fresh, now);
    }
    bench.note(fresh);
}

/// The table is seen from higher than an island in play, so its far islands don't shrink.
const TILT: f32 = 1.16;

/// What `Orbit` takes from the gaze to look down at `TILT` from this far.
fn pitch_down(distance: f32) -> f32 {
    camera::pitch_at(distance) - TILT
}

/// Keeps the camera on what is on the table, in the part of the window that the panel leaves free.
fn hold_camera(
    bench: Res<Bench>,
    table: Res<stage::Table>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    if !bench.on() {
        return;
    }
    let room = screen::Room::of(&windows, bench.pictured);
    let living = bench
        .lab
        .as_ref()
        .is_some_and(|lab| lab.stage == Stage::Living);
    let (focus, distance) = match table.layout.as_ref().filter(|_| living) {
        Some(layout) => {
            let (grid, size) = (layout.grid, layout.frame.size());
            // The scales lie in front: the middle of it all is nearer than that of the islands.
            let front = workshop::front(table::islands(grid, size).y);
            let middle = table::PLACE + Vec3::Z * front / 2.0;
            let news = f32::from(u8::from(bench.director.news().is_some()));
            let top = if bench.pictured {
                0.0
            } else {
                screen::BAR + screen::BANNER * news
            };
            room.view(middle, table::extent(grid, size), top)
        }
        // The questions cover the middle of the bench.
        None => (table::PLACE, room.across(workshop::WIDE)),
    };
    for (mut orbit, mut transform) in &mut cameras {
        // What is on the table changes at once, so the camera does too.
        orbit.focus = focus;
        orbit.distance = distance;
        orbit.yaw = 0.0;
        orbit.lift = pitch_down(distance);
        *transform = orbit.transform();
    }
}

/// Room left around the table: its near side shows bigger than its middle.
const MARGIN: f32 = 1.09;

impl screen::Room {
    /// How far the camera has to be to see this much across the whole window.
    fn across(&self, wide: f32) -> f32 {
        let lens = (FIELD_OF_VIEW / 2.0).tan();
        wide * self.window.y / self.window.x / (2.0 * lens)
    }

    /// Where the camera looks, and from how far, to have `extent` of sea around `middle` in the
    /// free part of the window, under a strip of `top` pixels that the lab writes on.
    fn view(&self, middle: Vec3, extent: Vec2, top: f32) -> (Vec3, f32) {
        let lens = (FIELD_OF_VIEW / 2.0).tan();
        let tilt = TILT.sin();
        let free = (self.free() - Vec2::Y * top) / self.window.y;
        let distance = (extent.x / free.x).max(extent.y * tilt / free.y) / (2.0 * lens) * MARGIN;
        // The middle of the free part is not the middle of the window.
        let unit = 2.0 * distance * lens / self.window.y;
        let mut aside = (self.panel_size() - Vec2::Y * top) * unit / 2.0;
        if self.pictured {
            // The menu is at the left, where the lab has nothing.
            aside.x = -aside.x;
        }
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
            let room = Room {
                window,
                pictured: false,
            };
            for count in 2..=6 {
                let size = Vec2::new(30.0, 26.0);
                let grid = table::grid(count, size, room.aspect());
                let (focus, distance) =
                    room.view(table::PLACE, table::extent(grid, size), screen::BAR);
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

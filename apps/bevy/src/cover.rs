//! The pictures of the start menu. Beside the menu's column the island takes turns with a living
//! scene of each way of playing it: a life, a family, a town and whoever rules it, and the bench
//! of the lab. The scenes are those of the game itself (`seats`, `lab`): this module only says
//! which is on, whose it is (`cast`), and lowers a curtain between them.
//! They are read from the game in play. Before there is one they come from a small island that is
//! grown for the menu (`Tale`) and let go when the menu closes.
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use strata_panels::pictures::Picture;
use strata_sim::demo_world::World as Isle;

use crate::game::{Game, MENU_WIDTH};
use crate::panels::Panels;
use crate::seats::{Act, Seat};
use crate::sim::Sim;

mod cast;
mod screen;

pub use cast::Tale;
pub use screen::{CoverRoot, Curtain, Turn};

/// Seconds each picture is seen; the hill of a family takes longer to go down.
const TURN: f32 = 11.0;
const HILL: f32 = 17.0;
/// Seconds the island is seen when the menu opens.
const FIRST: f32 = 3.0;
/// Seconds the curtain takes to fall and to rise, and how long it waits for the shapes.
const FALL: f32 = 0.3;
const RISE: f32 = 0.6;
const WAIT: f32 = 0.3;
/// The least room beside the menu for the words of a picture.
const LEAST: f32 = 330.0;

/// Who is on stage and in which scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Subject {
    pub seat: Seat,
    pub act: Act,
    /// From the island grown for the menu, not from the game in play.
    pub tale: bool,
}

/// Which picture is beside the menu.
#[derive(Resource, Default)]
pub struct Cover {
    open: bool,
    /// The picture on show. None with no menu, and for a moment between two of them: each has its
    /// own camera, and the last gives it back before the next takes it.
    on: Option<Picture>,
    next: Option<Picture>,
    subject: Option<Subject>,
    /// Seconds it has been on.
    since: f32,
    /// The player chose it: it stays, with other scenes of the same.
    held: bool,
    /// How far down the curtain is, from 0 to 1.
    dark: f32,
    /// How many times each picture has been shown, so each time shows something else.
    turns: [usize; Picture::ALL.len()],
    /// An island of the menu's own is needed.
    wanted: bool,
    tale: Option<Tale>,
    /// The seed in the menu: whoever changes it wants to see its island.
    seed: String,
}

impl Cover {
    pub fn on(&self) -> Option<Picture> {
        self.on
    }

    /// A picture other than the island is on, or about to be.
    pub fn hides_the_island(&self) -> bool {
        let coming = self.next.or(self.on);
        self.open && coming.is_some_and(|picture| picture != Picture::Island)
    }

    /// There is a menu to stand beside.
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn subject(&self) -> Option<Subject> {
        self.subject.filter(|_| self.on.is_some())
    }

    /// The island the picture is read from.
    pub fn world<'a>(&'a self, sim: &'a Sim) -> &'a Isle {
        self.tale
            .as_ref()
            .filter(|_| self.subject.is_some_and(|subject| subject.tale))
            .map_or(sim.world(), Tale::world)
    }

    /// Shows a picture and stays on it.
    pub fn choose(&mut self, picture: Picture) {
        self.held = true;
        if self.next.or(self.on) != Some(picture) {
            self.next = Some(picture);
        }
    }

    /// A press on its button: once more on the one that is on brings another of its scenes.
    fn press(&mut self, picture: Picture) {
        if self.next.is_none() && self.on == Some(picture) && picture != Picture::Island {
            self.next = Some(picture);
        }
        self.choose(picture);
    }

    /// How many times this picture had been shown before now.
    pub fn round(&self, picture: Picture) -> usize {
        self.turns[picture as usize].saturating_sub(1)
    }

    /// For captures: this picture at its `turn`th scene, with its island already grown.
    pub fn pose(&mut self, picture: Picture, turn: usize) {
        self.wanted = true;
        let tale = self.tale.get_or_insert_with(Tale::default);
        while !tale.grow() {}
        self.turns = [turn; Picture::ALL.len()];
        self.choose(picture);
    }

    fn close(&mut self, started: bool) {
        let tale = self.tale.take().filter(|_| !started);
        *self = Self {
            turns: self.turns,
            tale,
            ..default()
        };
    }

    /// Who the next picture is about. False when there is nobody yet, on any island.
    fn cast(&mut self, picture: Picture, sim: &Sim, started: bool) -> bool {
        let turn = self.turns[picture as usize];
        self.subject = None;
        if matches!(picture, Picture::Island | Picture::Lab) {
            return true;
        }
        let own = started.then(|| cast::pick(sim.world(), picture, turn));
        let mut found = own.flatten().map(|cast| (cast, false));
        if found.is_none() {
            self.wanted = true;
            let tale = self.tale.as_mut().filter(|tale| tale.is_grown());
            found = tale.and_then(|tale| {
                if picture == Picture::Life {
                    tale.turn_the_year();
                }
                cast::pick(tale.world(), picture, turn).map(|cast| (cast, true))
            });
        }
        self.subject = found.map(|((seat, act), tale)| Subject { seat, act, tale });
        self.subject.is_some()
    }

    /// Moves the curtain and the pictures on by `passed` seconds.
    fn direct(&mut self, sim: &Sim, started: bool, passed: f32) {
        self.since += passed;
        if self.next.is_none() {
            if self.since >= self.turn() {
                let on = self.on.unwrap_or(Picture::Island);
                match on {
                    // Nothing else to see in these: they stay.
                    Picture::Island | Picture::Lab if self.held => {}
                    _ if self.held => self.next = Some(on),
                    _ => self.next = Some(on.step(1)),
                }
            } else if self.since > WAIT {
                self.dark = (self.dark - passed / RISE).max(0.0);
            }
        }
        let Some(next) = self.next else {
            return;
        };
        if self.on.is_none() {
            if self.cast(next, sim, started) {
                self.turns[next as usize] += 1;
                self.on = Some(next);
                self.next = None;
                self.since = 0.0;
            } else if !self.held {
                self.next = Some(next.step(1));
            }
            return;
        }
        if self.wanted && self.tale.as_ref().is_none_or(|tale| !tale.is_grown()) && !started {
            // The curtain waits for the island of the menu.
            return;
        }
        self.dark = (self.dark + passed / FALL).min(1.0);
        if self.dark >= 1.0 {
            self.on = None;
            self.subject = None;
        }
    }

    fn turn(&self) -> f32 {
        let hill = Act::Line(crate::seats::line::Scene::Slope);
        if self.subject.is_some_and(|subject| subject.act == hill) {
            HILL
        } else {
            TURN
        }
    }
}

/// Room for a picture beside the menu, in a window `width` wide.
pub fn has_room(width: f32) -> bool {
    width - MENU_WIDTH >= LEAST
}

/// Opens with the menu and closes with it, and passes from one picture to the next.
fn direct(
    mut cover: ResMut<Cover>,
    game: Res<Game>,
    panels: Res<Panels>,
    sim: Res<Sim>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let width = windows.iter().next().map_or(1280.0, Window::width);
    let started = game.title.started;
    if !game.on_menu(&panels) || game.loading().is_some() || !has_room(width) {
        if cover.open {
            cover.close(started);
        }
        return;
    }
    let cover = &mut *cover;
    if !cover.open {
        cover.open = true;
        cover.wanted |= !started;
        cover.seed.clone_from(&game.title.seed_text);
        cover.on = Some(Picture::Island);
        cover.since = TURN - FIRST;
    }
    if cover.seed != game.title.seed_text || game.title.editing {
        cover.seed.clone_from(&game.title.seed_text);
        cover.choose(Picture::Island);
    }
    if cover.wanted {
        cover.tale.get_or_insert_with(Tale::default).grow();
    }
    cover.direct(&sim, started, time.delta_secs().min(0.1));
}

/// When the cover settles what is on, before the stage and the bench look at it.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Directed;

pub struct CoverPlugin;

impl Plugin for CoverPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cover>().add_systems(
            Update,
            (
                (screen::keys, screen::clicks, direct)
                    .chain()
                    .after(crate::keep_focus_on_ground)
                    .in_set(Directed),
                screen::draw
                    .after(Directed)
                    .before(crate::panels::panel_hover),
                screen::draw_curtain.after(Directed),
            ),
        );
    }
}

#[cfg(test)]
mod tests;

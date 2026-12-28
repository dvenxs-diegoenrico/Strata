//! The end of a game. A game lasts a number of years (`strata_sim::campaign`, `length.rs`); on the
//! last day its closing page opens once by itself, and again each time the player presses play.
//! The island can still be walked and its panels read.
use bevy::prelude::*;
use strata_panels::{Kind, View};

use crate::panels::Panels;
use crate::sim::{Sim, SimClock};

pub fn show_ending(
    sim: Res<Sim>,
    mut clock: ResMut<SimClock>,
    mut panels: ResMut<Panels>,
    mut shown: Local<Option<u32>>,
) {
    if !sim.world().finished() {
        return;
    }
    // Whatever is being read goes first: a farewell, if the followed life ended on the last day.
    if panels.is_open() {
        return;
    }
    let first = *shown != Some(sim.generation());
    if first || clock.speed > 0 {
        *shown = Some(sim.generation());
        clock.set_speed(0);
        panels.view = Some(View::new(Kind::Ending, 0));
    }
}

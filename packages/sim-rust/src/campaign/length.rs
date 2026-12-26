//! How long a game lasts. It is a value of the game and not a rule of the program: whatever asks
//! "is there time left?" (`finished`, merchants, ships, the drought watch, weekly activities)
//! reads `end_day`. A game lasts 100 years unless it is started as a long one, of 200; its save
//! says so (layout-2 extra flag 20 and one more header word), so a game keeps the length it was
//! started with.
use super::*;
use crate::demo_world::{END_MONTH, LONG_END_MONTH};

pub(super) const CLASSIC_END_DAY: u32 = END_MONTH * DAYS_PER_MONTH;

impl Campaign {
    /// The last day of the game.
    pub fn end_day(&self) -> u32 {
        self.end_day
    }

    /// Whether this game lasts longer than the classic 100 years.
    pub fn long_game(&self) -> bool {
        self.end_day > CLASSIC_END_DAY
    }

    pub(crate) fn set_end_month(&mut self, month: u32) -> Result<(), &'static str> {
        if month != END_MONTH && month != LONG_END_MONTH {
            return Err("Duración de partida desconocida.");
        }
        if self.day > 0 {
            return Err("La duración de la partida solo se fija al empezar.");
        }
        self.end_day = month * DAYS_PER_MONTH;
        Ok(())
    }
}

impl World {
    /// The month the game ends.
    pub fn end_month(&self) -> u32 {
        self.campaign
            .as_ref()
            .map_or(END_MONTH, |c| c.end_day / DAYS_PER_MONTH)
    }

    /// Make this game last until `month` (`END_MONTH` or `LONG_END_MONTH`). Only before the first
    /// day of a campaign.
    pub fn use_end_month(&mut self, month: u32) -> Result<(), &'static str> {
        self.campaign
            .as_mut()
            .ok_or("No es una campaña.")?
            .set_end_month(month)
    }

    /// For the tools that play a number of years: a long game when it needs more than 100, and
    /// a classic one, unchanged, when it does not.
    pub fn last_at_least(&mut self, years: u32) -> Result<(), &'static str> {
        if years > END_MONTH / 12 {
            self.use_end_month(LONG_END_MONTH)?;
        }
        Ok(())
    }
}

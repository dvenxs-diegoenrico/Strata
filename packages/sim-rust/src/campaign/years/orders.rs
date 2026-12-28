//! What the player asks of the year of the life they follow, and what they order.
use super::*;

impl World {
    /// The page of the year of the followed person; `None` for anyone else, for the dead, without
    /// the `choices` layer and once the game is over.
    pub fn year_page(&self, person: usize) -> Option<YearPage> {
        if self.finished() {
            return None;
        }
        self.campaign.as_ref()?.year_page(self, person)
    }

    /// Adds a leaning to the year of the followed person, or takes it out and gives back the weeks
    /// not lived yet. A command, so it is replayed.
    pub fn lean(&mut self, person: usize, leaning: usize, on: bool) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.lean(world, person, leaning, on))
    }

    /// Turns the year of the followed person into exactly these leanings, a bit each, and begins it
    /// if it was due. Everything is checked first: it is all done, or nothing changes and nothing
    /// is recorded. Only what differs is ordered.
    pub fn plan_year(&mut self, person: usize, picks: u32) -> Result<(), &'static str> {
        let page = self
            .year_page(person)
            .ok_or("No llevas la vida de esta persona.")?;
        let wanted = |option: &LeaningOption| picks >> option.index & 1 == 1;
        let known = page
            .options
            .iter()
            .fold(0, |bits, option| bits | 1 << option.index);
        if picks & !known != 0 {
            return Err("A esta edad no puede hacer eso.");
        }
        let changes = page.options.iter().filter(|o| o.chosen != wanted(o));
        let refused = changes
            .clone()
            .filter_map(|option| option.blocked)
            .find(|&reason| reason != NO_DAYS);
        if let Some(reason) = refused {
            return Err(reason);
        }
        page.days_left(picks).ok_or(NO_DAYS)?;
        let orders = changes.clone().count() + usize::from(!page.begun);
        let taken = self.campaign().map_or(0, |campaign| campaign.inputs.len());
        if orders > 0 && taken + orders > MAX_INPUTS {
            return Err(NO_ORDERS);
        }
        // What is dropped goes first: its days may be what the rest needs.
        for on in [false, true] {
            for option in changes.clone().filter(|option| wanted(option) == on) {
                self.lean(person, option.index, on)?;
            }
        }
        if !page.begun {
            self.begin_year(person)?;
        }
        Ok(())
    }

    /// The year begins as it was planned; with nothing picked, character decides it all.
    pub fn begin_year(&mut self, person: usize) -> Result<(), &'static str> {
        self.seat_order(|campaign, _| campaign.begin_year(person))
    }

    /// Whether the followed person has a year waiting to begin: their first, or a birthday passed.
    pub fn year_due(&self, person: usize) -> bool {
        self.alive(person)
            && !self.finished()
            && self
                .campaign()
                .and_then(|campaign| campaign.year.as_ref())
                .is_some_and(|year| year.person == person && !year.begun)
    }

    /// Runs an order of the followed life, which needs the world beside the campaign.
    pub(in super::super) fn seat_order(
        &mut self,
        order: impl FnOnce(&mut Campaign, &mut World) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        if self.finished() {
            return Err("La partida terminó.");
        }
        let mut campaign = self
            .campaign
            .take()
            .ok_or("Esta partida usa las reglas mensuales.")?;
        let result = order(&mut campaign, self);
        self.campaign = Some(campaign);
        result
    }
}

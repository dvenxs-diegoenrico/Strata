//! The year of a life (`data/people/years.json`, option `choices`). Each birthday the followed
//! person gets a page: the free weeks of the year ahead and the leanings that can fill them. A
//! leaning is a weekly activity the person could pick anyway, so it feeds the rules that exist and
//! adds none of its own. The rest of the weeks, and every week of anyone else, are decided by
//! character (`people.rs`).
//!
//! The page is a pure function of the state. The year is not a state of the world: opening it
//! changes no person, coin, event or roll.
use super::{people::is_neighbour, rules::verbs, *};

mod page;
mod rules;
#[cfg(test)]
mod tests;
pub use page::{LeaningOption, YearPage, NO_DAYS};
use rules::{rules, Leaning};

/// Weekly turns in a year.
const YEAR_TURNS: u32 = 48;
/// One leaning per activity, and going along to a parent's work. A pick has six bits in the save
/// (`replay.rs`).
const LEANINGS: usize = Activity::ALL.len() + 1;

const NO_ORDERS: &str = "Se alcanzó el límite de órdenes de la partida.";

/// The year the followed person is living.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Year {
    person: usize,
    /// The day of the next birthday, or of the end of the game.
    end: u32,
    free: u32,
    begun: bool,
    chosen: [bool; LEANINGS],
    /// Weeks of each leaning still to come, and already lived.
    ahead: [u32; LEANINGS],
    lived: [u32; LEANINGS],
    /// Planned weeks and turns left when the plan last changed: they are spread evenly by adding
    /// the first to `credit` each turn and taking a week each time it reaches the second.
    pace: [u32; 2],
    credit: u32,
    start: Start,
    /// Deaths of the home and the nearest kin, noted as they happen: a wedding or a move later in
    /// the year would hide whose they were.
    losses: Vec<usize>,
    /// It began on a birthday, not when the player took up this life halfway.
    whole: bool,
    last_year: Vec<String>,
    last_whole: bool,
}

/// How the year began, to tell at its end what changed, and the bad weeks counted since.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Start {
    coins: u64,
    job: Option<Job>,
    events: usize,
    hungry: u32,
    ill: u32,
}

impl Year {
    fn set_pace(&mut self, turns: u32) {
        self.pace = [self.ahead.iter().sum(), turns];
        self.credit = 0;
    }
}

impl Campaign {
    /// Weekly turns of `person` after today and up to the day `end`.
    fn turns_until(&self, person: usize, end: u32) -> u32 {
        let offset = self.lives[person].offset;
        let past = |day: u32| (day + DAYS_PER_WEEK - offset) / DAYS_PER_WEEK;
        past(end) - past(self.day)
    }

    pub(super) fn free_weeks(&self, world: &World, person: usize) -> u32 {
        let rules = rules();
        let small = self.lives[person]
            .children
            .iter()
            .filter(|&&child| {
                let child = &world.people[child];
                child.died.is_none() && child.age(world.month) < rules.small_child.under_age
            })
            .count() as u32;
        let stage = life().stage(world.people[person].age(world.month));
        let owed = rules.owed_weeks.of(stage)
            + (small * rules.small_child.weeks).min(rules.small_child.most);
        let bought = self.ordered_weeks(person);
        (YEAR_TURNS.saturating_sub(owed).max(rules.least_free_weeks) + bought).min(YEAR_TURNS)
    }

    fn open_year(&mut self, world: &World, person: usize, last: (Vec<String>, bool)) {
        let since = (world.month as i32 - world.people[person].born).rem_euclid(12) as u32;
        let end = ((world.month + 12 - since) * DAYS_PER_MONTH).min(self.end_day());
        let turns = self.turns_until(person, end);
        // A year taken up halfway has its share of the free weeks.
        let free = (self.free_weeks(world, person) * turns).div_ceil(YEAR_TURNS);
        // A year with no room for anything the player could pick begins on its own.
        let room = rules().leanings.iter().any(|leaning| {
            leaning.weeks <= free.min(turns) && self.offered(world, person, leaning)
        });
        self.year = Some(Box::new(Year {
            person,
            end,
            free,
            begun: !room,
            chosen: [false; LEANINGS],
            ahead: [0; LEANINGS],
            lived: [0; LEANINGS],
            pace: [0; 2],
            credit: 0,
            start: Start {
                coins: self.homes[self.lives[person].household].coins,
                job: self.job(person),
                events: self.events.len(),
                hungry: 0,
                ill: 0,
            },
            losses: Vec::new(),
            whole: since == 0 && self.day.is_multiple_of(DAYS_PER_MONTH),
            last_year: last.0,
            last_whole: last.1,
        }));
    }

    /// The player takes up `person`'s life: whatever was planned for another is dropped.
    pub(super) fn first_year(&mut self, world: &World, person: usize) {
        if self.choices_on {
            self.open_year(world, person, (Vec::new(), true));
        }
    }

    /// The end of a day: a birthday closes the year and opens the page of the next.
    pub(super) fn turn_year(&mut self, world: &World) {
        let Some(year) = &self.year else { return };
        let (person, end) = (year.person, year.end);
        if world.people[person].died.is_some() {
            self.year = None;
        } else if self.day >= end {
            let (lived, lost): (u32, u32) = (year.lived.iter().sum(), year.ahead.iter().sum());
            self.moments.totals.planned_weeks += lived + lost;
            self.moments.totals.lost_weeks += lost;
            let told = (self.year_told(year), year.whole);
            self.open_year(world, person, told);
        }
    }

    /// Whether this person is of an age for a leaning.
    fn offered(&self, world: &World, person: usize, leaning: &Leaning) -> bool {
        let stage = life().stage(world.people[person].age(world.month));
        verbs()[leaning.activity() as usize].allows(stage)
            && (!leaning.at_work || self.may_go_along(world, person))
    }

    /// What this person's plan does with their weekly turn, if it is a planned one, and whether
    /// they spend it at a parent's work. A week of
    /// hunger or illness, or one already ordered (`busy`), yields: it is made up later while turns
    /// remain.
    pub(super) fn planned(
        &mut self,
        world: &World,
        person: usize,
        busy: bool,
    ) -> Option<(Activity, bool)> {
        let mut year = self.year.take_if(|year| year.person == person)?;
        let (hungry, ill) = {
            let life = &self.lives[person];
            (life.hunger > 0, life.condition.is_some())
        };
        year.start.hungry += u32::from(hungry);
        year.start.ill += u32::from(ill);
        let mut taken = None;
        if year.begun {
            year.credit += year.pace[0];
            if year.credit >= year.pace[1] && !(busy || hungry || ill) {
                let next = (0..LEANINGS)
                    .filter(|&index| {
                        let leaning = &rules().leanings[index];
                        year.ahead[index] > 0
                            && self.offered(world, person, leaning)
                            && self.out_of_reach(world, person, leaning).is_none()
                    })
                    .max_by_key(|&index| (year.ahead[index], std::cmp::Reverse(index)));
                if let Some(index) = next {
                    year.credit -= year.pace[1];
                    year.ahead[index] -= 1;
                    year.lived[index] += 1;
                    let leaning = &rules().leanings[index];
                    taken = Some((leaning.activity(), leaning.at_work));
                }
            }
        }
        self.year = Some(year);
        taken
    }

    pub(super) fn room_for_order(&self) -> Result<(), &'static str> {
        if self.inputs.len() >= MAX_INPUTS {
            return Err(NO_ORDERS);
        }
        Ok(())
    }

    /// Checks that the player holds this year and may give one more order.
    fn held_year(&self, person: usize) -> Result<&Year, &'static str> {
        self.room_for_order()?;
        self.year
            .as_deref()
            .filter(|year| year.person == person)
            .ok_or("No llevas la vida de esta persona.")
    }

    fn lean(
        &mut self,
        world: &World,
        person: usize,
        leaning: usize,
        on: bool,
    ) -> Result<(), &'static str> {
        self.held_year(person)?;
        let page = self
            .year_page(world, person)
            .ok_or("Esta persona ya falleció.")?;
        let option = page
            .options
            .iter()
            .find(|option| option.index == leaning)
            .ok_or("A esta edad no puede hacer eso.")?;
        if option.chosen == on {
            return Err("Tu año ya está así.");
        }
        if let Some(reason) = option.blocked {
            return Err(reason);
        }
        let mut year = self.year.take().expect("checked above");
        year.chosen[leaning] = on;
        year.ahead[leaning] = if on {
            rules().leanings[leaning].weeks
        } else {
            0
        };
        year.set_pace(self.turns_until(person, year.end));
        self.year = Some(year);
        self.inputs.push(Input::Lean {
            tick: self.day * HOURS_PER_DAY,
            person,
            leaning: leaning as u8,
            on,
        });
        Ok(())
    }

    fn begin_year(&mut self, person: usize) -> Result<(), &'static str> {
        if self.held_year(person)?.begun {
            return Err("Este año ya empezó.");
        }
        let mut year = self.year.take().expect("checked above");
        year.begun = true;
        year.set_pace(self.turns_until(person, year.end));
        self.year = Some(year);
        self.inputs.push(Input::Begin {
            tick: self.day * HOURS_PER_DAY,
            person,
        });
        Ok(())
    }

    /// Weeks that can still be given away: free ones not taken, and never more than are to come.
    fn weeks_left(&self, year: &Year) -> u32 {
        let ahead: u32 = year.ahead.iter().sum();
        let lived: u32 = year.lived.iter().sum();
        year.free.saturating_sub(ahead + lived).min(
            self.turns_until(year.person, year.end)
                .saturating_sub(ahead),
        )
    }

    /// Someone of another home in town who thinks as badly of `person` as a rival does, or whom
    /// `person` holds for one: the worst, ties to the lowest id.
    pub(super) fn rival(&self, world: &World, person: usize) -> Option<usize> {
        let mine = &self.lives[person];
        let of = |from: &Life, to: usize| {
            from.opinions
                .iter()
                .find(|(peer, _)| *peer == to)
                .map_or(0, |(_, opinion)| *opinion)
        };
        world
            .living
            .iter()
            .copied()
            .filter(|&id| {
                let town = world.people[person].town;
                is_neighbour(&world.people, &self.lives, id, town, mine.household)
            })
            .map(|id| (of(&self.lives[id], person).min(of(mine, id)), id))
            .filter(|(opinion, _)| *opinion <= rules().rival_opinion)
            .min()
            .map(|(_, id)| id)
    }

    /// Why this person cannot do this now, whatever the days left.
    fn out_of_reach(
        &self,
        world: &World,
        person: usize,
        leaning: &Leaning,
    ) -> Option<&'static str> {
        let activity = leaning.activity();
        let coins = self.homes[self.lives[person].household].coins;
        if verbs()[activity as usize].unaffordable(coins) {
            Some("En casa no alcanza el dinero.")
        } else if activity == Activity::Quarrel && self.rival(world, person).is_none() {
            Some("No tienes rivales.")
        } else if leaning.at_work && world.trade_of_home(self, person).is_none() {
            Some("Nadie en casa tiene oficio.")
        } else {
            None
        }
    }
}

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
    pub(super) fn seat_order(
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

//! The year of a life (`data/people/years.json`, option `choices`). Each birthday the followed
//! person gets a page: the free weeks of the year ahead and the leanings that can fill them. A
//! leaning is a weekly activity the person could pick anyway, so it feeds the rules that exist and
//! adds none of its own. The rest of the weeks, and every week of anyone else, are decided by
//! character (`people.rs`).
//!
//! The page is a pure function of the state. The year is not a state of the world: opening it
//! changes no person, coin, event or roll.
use super::{rules::verbs, *};
use serde::Deserialize;
use std::sync::OnceLock;

/// Weekly turns in a year.
const YEAR_TURNS: u32 = 48;
/// One leaning per activity at most, so a pick fits in the save (`replay.rs`).
const LEANINGS: usize = Activity::ALL.len();

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    owed_weeks: OwedWeeks,
    small_child: SmallChild,
    least_free_weeks: u32,
    no_wage: String,
    rival_opinion: i8,
    most_events: usize,
    leanings: [Leaning; LEANINGS],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OwedWeeks {
    infant: u32,
    child: u32,
    youth: u32,
    young: u32,
    prime: u32,
    elder: u32,
    twilight: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SmallChild {
    under_age: u32,
    weeks: u32,
    most: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Leaning {
    /// What the data calls it; the save keeps the position in the list.
    #[serde(rename = "id")]
    _id: String,
    activity: String,
    weeks: u32,
    label: String,
    gives: String,
    costs: String,
}

impl Leaning {
    fn activity(&self) -> Activity {
        Activity::ALL
            .into_iter()
            .find(|activity| activity.key() == self.activity)
            .expect("a leaning names an activity")
    }
}

impl OwedWeeks {
    fn of(&self, stage: usize) -> u32 {
        [
            self.infant,
            self.child,
            self.youth,
            self.young,
            self.prime,
            self.elder,
            self.twilight,
        ][stage]
    }
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/people/years.json"))
            .expect("Strata year data");
        assert!(rules.note.len() < 1_000 && rules.least_free_weeks > 0);
        for leaning in &rules.leanings {
            assert!((1..=YEAR_TURNS).contains(&leaning.weeks));
            leaning.activity();
        }
        rules
    })
}

/// One way to spend part of the year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaningOption {
    pub index: usize,
    pub label: &'static str,
    pub gives: &'static str,
    /// What it takes besides the days; empty when nothing.
    pub costs: String,
    pub days: u32,
    pub chosen: bool,
    /// Days of it already lived this year.
    pub lived: u32,
    pub blocked: Option<&'static str>,
}

/// The page of a followed life's year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearPage {
    pub person: usize,
    pub age: u32,
    pub free_days: u32,
    pub left_days: u32,
    /// What the year that ended left; empty on the first page.
    pub last_year: Vec<String>,
    pub options: Vec<LeaningOption>,
    /// The year is under way; until then its page is due.
    pub begun: bool,
}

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
    last_year: Vec<String>,
}

impl Campaign {
    /// Weekly turns of `person` after today and up to the day `end`.
    fn turns_until(&self, person: usize, end: u32) -> u32 {
        let offset = self.lives[person].offset;
        let past = |day: u32| (day + DAYS_PER_WEEK - offset) / DAYS_PER_WEEK;
        past(end) - past(self.day)
    }

    fn free_weeks(&self, world: &World, person: usize) -> u32 {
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
        YEAR_TURNS.saturating_sub(owed).max(rules.least_free_weeks)
    }

    fn open_year(&mut self, world: &World, person: usize, last_year: Vec<String>) {
        let since = (world.month as i32 - world.people[person].born).rem_euclid(12) as u32;
        let end = ((world.month + 12 - since) * DAYS_PER_MONTH).min(self.end_day());
        let turns = self.turns_until(person, end);
        // A year taken up halfway has its share of the free weeks.
        let free = (self.free_weeks(world, person) * turns).div_ceil(YEAR_TURNS);
        self.year = Some(Box::new(Year {
            person,
            end,
            free,
            begun: false,
            chosen: [false; LEANINGS],
            ahead: [0; LEANINGS],
            lived: [0; LEANINGS],
            last_year,
        }));
    }

    /// The player takes up `person`'s life: whatever was planned for another is dropped.
    pub(super) fn first_year(&mut self, world: &World, person: usize) {
        if self.choices_on {
            self.open_year(world, person, Vec::new());
        }
    }

    /// The end of a day: a birthday closes the year and opens the page of the next.
    pub(super) fn turn_year(&mut self, world: &World) {
        let Some(year) = &self.year else { return };
        let (person, end) = (year.person, year.end);
        if world.people[person].died.is_some() {
            self.year = None;
        } else if self.day >= end {
            self.open_year(world, person, Vec::new());
        }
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
    fn rival(&self, world: &World, person: usize) -> Option<usize> {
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
                world.people[id].town == world.people[person].town
                    && self.lives[id].household != mine.household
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
        activity: Activity,
    ) -> Option<&'static str> {
        let reserve = verbs()[activity as usize].reserve;
        if reserve > 0 && self.homes[self.lives[person].household].coins <= reserve {
            Some("En casa no alcanza el dinero.")
        } else if activity == Activity::Quarrel && self.rival(world, person).is_none() {
            Some("No tienes rivales.")
        } else {
            None
        }
    }

    fn year_page(&self, world: &World, person: usize) -> Option<YearPage> {
        let year = self.year.as_ref().filter(|year| year.person == person)?;
        let resident = world.people.get(person)?;
        if resident.died.is_some() {
            return None;
        }
        let age = resident.age(world.month);
        let stage = life().stage(age);
        let left = self.weeks_left(year);
        let earns = life().stages[stage].work_permille > 0;
        let options = rules()
            .leanings
            .iter()
            .enumerate()
            .filter(|(_, leaning)| verbs()[leaning.activity() as usize].allows(stage))
            .map(|(index, leaning)| {
                let unpaid = (earns && !leaning.activity().works()).then_some(&*rules().no_wage);
                let costs = [
                    Some(&*leaning.costs).filter(|text| !text.is_empty()),
                    unpaid,
                ];
                LeaningOption {
                    index,
                    label: &leaning.label,
                    gives: &leaning.gives,
                    costs: costs.into_iter().flatten().collect::<Vec<_>>().join(", "),
                    days: leaning.weeks * DAYS_PER_WEEK,
                    chosen: year.chosen[index],
                    lived: year.lived[index] * DAYS_PER_WEEK,
                    blocked: if year.chosen[index] {
                        None
                    } else {
                        self.out_of_reach(world, person, leaning.activity())
                            .or((leaning.weeks > left).then_some("No te quedan días."))
                    },
                }
            })
            .collect();
        Some(YearPage {
            person,
            age,
            free_days: year.free * DAYS_PER_WEEK,
            left_days: left * DAYS_PER_WEEK,
            last_year: year.last_year.clone(),
            options,
            begun: year.begun,
        })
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
}

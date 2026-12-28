//! Ovens and hand mills in homes: who has one, who lends it, who learns with it, and how it ends.
//! A home without one boils its grain and lives as it always did.
use super::making::Work;
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
pub(super) mod tests;

/// What a home can own to make its bread. Stable order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Thing {
    Oven,
    HandMill,
}

impl Thing {
    const ALL: [Self; 2] = [Self::Oven, Self::HandMill];

    pub fn name(self) -> &'static str {
        match self {
            Self::Oven => "un horno",
            Self::HandMill => "un molino de mano",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skill {
    Building,
    Baking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owned {
    pub thing: Thing,
    pub since: u32,
    /// Permille: at 1000 it is broken, and gone.
    pub wear: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ThingRule {
    pub know: u16,
    pub gather_days: u32,
    pub build_days: u32,
    pub wood: u64,
    wear_month: u16,
    wear_guest: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Things {
    oven: ThingRule,
    hand_mill: ThingRule,
}

impl Things {
    pub fn of(&self, thing: Thing) -> &ThingRule {
        match thing {
            Thing::Oven => &self.oven,
            Thing::HandMill => &self.hand_mill,
        }
    }

    pub fn valid(&self) -> bool {
        Thing::ALL.iter().all(|&thing| {
            let rule = self.of(thing);
            rule.gather_days > 0 && rule.build_days > 0 && rule.wear_month + rule.wear_guest < 1_000
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Baking {
    month: u16,
    most: u16,
    child_month: u16,
    child_from: u32,
    child_to: u32,
    good: u16,
    wants_from: u16,
}

impl Baking {
    pub fn valid(&self) -> bool {
        self.most <= 1_000 && self.child_from <= self.child_to
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Lending {
    pub guests: usize,
    pub friend_from: i8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Gives {
    from_age: u32,
    home_bread: u8,
    good_bread: u8,
    hand_mill: u8,
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HomeTotals {
    /// Things made, by `Way`.
    pub made: [u32; 4],
    pub mended: u32,
    pub inherited: u32,
    pub broken: u32,
    pub burnt: u32,
    /// Paid from home to home for materials and building.
    pub coins: u64,
}

/// What was left in a house nobody lives in.
#[derive(Debug, Clone)]
pub(super) struct Vacant {
    pub things: Vec<Owned>,
    pub day: u32,
    /// Homes founded from this number on may be the ones that move in.
    pub next_home: usize,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Homes {
    /// What each person has learnt by building, on top of their trade, and of baking.
    pub(super) building: Vec<u16>,
    pub(super) baking: Vec<u16>,
    pub(super) owned: BTreeMap<usize, Vec<Owned>>,
    pub(super) works: Vec<Work>,
    /// The home whose oven each guest home uses.
    pub(super) guests: BTreeMap<usize, usize>,
    /// Comfort and energy of the week that each home's table gives, looked at every month.
    pub(super) table: Vec<(u8, u8)>,
    /// The day after the last on which somebody of the home was hungry.
    calm_from: Vec<u32>,
    pub(super) vacant: [Vec<Vacant>; MAX_TOWNS],
    /// An average worker's pay of the day before, by town.
    pub(super) day_wage: [u64; MAX_TOWNS],
    pub(super) away: BTreeSet<usize>,
    /// People who eat bread, by town: each burns a little more wood.
    pub(super) eaters: [u32; MAX_TOWNS],
    pub(super) first_told: [bool; MAX_TOWNS],
    pub(super) totals: HomeTotals,
}

impl Homes {
    pub(super) fn fit(&mut self, people: usize, homes: usize) {
        self.building.resize(people, 0);
        self.baking.resize(people, 0);
        self.table.resize(homes, (0, 0));
        self.calm_from.resize(homes, 0);
    }
}

/// Whether someone of this age eats at the table what its bread gives.
pub(in super::super) fn at_the_table(age: u32) -> bool {
    age >= rules().gives.from_age
}

impl Campaign {
    /// What a person knows of building or baking, 0 to 1000. Building comes with the craft trade,
    /// or a little with strength, and with each thing built.
    pub fn skill_in(&self, person: usize, skill: Skill) -> u16 {
        let homes = &self.goods.homes;
        match skill {
            Skill::Baking => homes.baking.get(person).copied().unwrap_or(0),
            Skill::Building => {
                let rule = &rules().making;
                let craft = careers::track_by_id("craft");
                let trade = self
                    .job(person)
                    .filter(|job| Some(usize::from(job.track)) == craft)
                    .map_or(0, |job| u32::from(job.skill) * rule.craft_permille / 1_000);
                let arms = u32::from(self.lives[person].genes[1]) * rule.strength_most / 255;
                let learnt = homes.building.get(person).copied().unwrap_or(0);
                (trade.max(arms) + u32::from(learnt)).min(1_000) as u16
            }
        }
    }

    /// The ovens and mills of a home.
    pub fn owned(&self, household: usize) -> &[Owned] {
        let owned = self.goods.homes.owned.get(&household);
        owned.map_or(&[], Vec::as_slice)
    }

    pub(super) fn has(&self, home: usize, thing: Thing) -> bool {
        self.owned(home).iter().any(|one| one.thing == thing)
    }

    /// The household whose oven a home bakes in, its own included.
    pub fn bakes_in(&self, household: usize) -> Option<usize> {
        if self.has(household, Thing::Oven) {
            return Some(household);
        }
        let host = *self.goods.homes.guests.get(&household)?;
        let near = self.homes[host].town == self.homes[household].town;
        (near && self.has(host, Thing::Oven)).then_some(host)
    }

    /// Homes with an oven of their own, and homes in all.
    pub fn homes_with_ovens(&self) -> (usize, usize) {
        let homes = self.active_homes.iter();
        let with = homes.filter(|&&home| self.has(home, Thing::Oven)).count();
        (with, self.active_homes.len())
    }

    pub fn home_totals(&self) -> HomeTotals {
        self.goods.homes.totals
    }

    /// What a home's table gives in comfort and energy each week, on top of what grain always gave.
    pub(in super::super) fn home_table(&self, home: usize) -> (u8, u8) {
        let table = self.goods.homes.table.get(home);
        table.copied().unwrap_or((0, 0))
    }

    /// Wood that the ovens of a town burn in a month.
    pub(in super::super) fn oven_wood(&self, town: usize) -> u64 {
        u64::from(self.goods.homes.eaters[town])
    }

    /// Who bakes for a home: its adult who knows most, then the eldest.
    pub(super) fn baker(&self, world: &World, home: usize) -> Option<usize> {
        let month = self.day / DAYS_PER_MONTH;
        let grown = |&id: &usize| world.people[id].age(month) > rules().baking.child_to;
        let members = self.homes[home].members.iter().copied();
        members.filter(grown).min_by_key(|&id| {
            let knows = self.skill_in(id, Skill::Baking);
            (std::cmp::Reverse(knows), world.people[id].born, id)
        })
    }

    /// Notes what an average worker of each town was paid today.
    pub(in super::super) fn note_day_wages(&mut self, world: &World, paid: &[u64; MAX_TOWNS]) {
        if !self.goods.on {
            return;
        }
        let mut workers = [0; MAX_TOWNS];
        for &id in &world.living {
            let life = &self.lives[id];
            let works = life.activity.works() || life.practitioner;
            workers[world.people[id].town] +=
                u64::from(works && !self.making_today(id) && self.workplace(id).is_none());
        }
        for (wage, (paid, workers)) in self
            .goods
            .homes
            .day_wage
            .iter_mut()
            .zip(paid.iter().zip(workers))
        {
            *wage = paid.checked_div(workers).unwrap_or(0);
        }
    }

    /// The month of the homes' ovens and mills.
    pub(super) fn monthly_homes(&mut self, world: &World) {
        self.goods.homes.fit(self.lives.len(), self.homes.len());
        for &id in &world.living {
            if self.lives[id].hunger > 0 {
                self.goods.homes.calm_from[self.lives[id].household] =
                    self.day + rules().making.calm_days;
            }
        }
        self.wear_things();
        self.move_in();
        for town in 0..self.town_count {
            self.lend_ovens(world, town);
            self.decide_things(world, town);
        }
        self.set_tables(world);
    }

    fn wear_things(&mut self) {
        let mut guests: BTreeMap<usize, u16> = BTreeMap::new();
        for &host in self.goods.homes.guests.values() {
            *guests.entry(host).or_default() += 1;
        }
        let mut broken = 0;
        self.goods.homes.owned.retain(|home, things| {
            things.retain_mut(|one| {
                let rule = rules().things.of(one.thing);
                let shared = guests.get(home).copied().unwrap_or(0);
                one.wear += rule.wear_month + rule.wear_guest * shared;
                broken += u32::from(one.wear >= 1_000);
                one.wear < 1_000
            });
            !things.is_empty()
        });
        self.goods.homes.totals.broken += broken;
    }

    /// Each home, once a year, mends what it has or gets what it lacks.
    fn decide_things(&mut self, world: &World, town: usize) {
        let rule = &rules().making;
        let month = self.day / DAYS_PER_MONTH;
        let turn = |home: usize| (home as u32 + month).is_multiple_of(rule.turn_months);
        let mut hands = None;
        let here = |home: &usize| self.homes[*home].town == town;
        let homes: Vec<usize> = self.active_homes.iter().copied().filter(here).collect();
        for home in homes {
            let worn = self.owned(home).iter().find(|one| one.wear >= rule.mend_at);
            let worn = worn.map(|one| one.thing);
            let calm = self.goods.homes.calm_from[home].max(rule.calm_days) <= self.day;
            let missing = Thing::ALL
                .into_iter()
                .find(|&thing| !self.has(home, thing))
                .filter(|&thing| turn(home) && calm && self.wants(world, home, thing));
            let Some((thing, mend)) = worn
                .map(|thing| (thing, true))
                .or(missing.map(|thing| (thing, false)))
            else {
                continue;
            };
            let hands = hands.get_or_insert_with(|| self.hands_for_hire(world, town));
            self.start_work(world, home, thing, mend, hands);
        }
    }

    /// Bread spreads by those who have baked it: a home gets an oven when somebody in it can build
    /// one, or has baked in another's. A mill comes after an oven.
    fn wants(&self, world: &World, home: usize, thing: Thing) -> bool {
        let members = self.homes[home].members.iter();
        let know = rules().things.of(thing).know;
        let builds = members
            .into_iter()
            .any(|&id| self.skill_in(id, Skill::Building) >= know);
        let baker = self.baker(world, home);
        builds
            || baker.is_some_and(|id| self.skill_in(id, Skill::Baking) >= rules().baking.wants_from)
    }

    /// Whoever bakes learns, whoever watches learns a little, and the table is set for the month.
    fn set_tables(&mut self, world: &World) {
        let (rule, gives) = (&rules().baking, &rules().gives);
        let month = self.day / DAYS_PER_MONTH;
        self.goods.homes.eaters = [0; MAX_TOWNS];
        self.goods.homes.table.fill((0, 0));
        for index in 0..self.active_homes.len() {
            let home = self.active_homes[index];
            if self.bakes_in(home).is_none() {
                continue;
            }
            let Some(baker) = self.baker(world, home) else {
                continue;
            };
            let baking = &mut self.goods.homes.baking;
            if baking[baker] < rule.most {
                baking[baker] = (baking[baker] + rule.month).min(rule.most);
            }
            let knows = baking[baker];
            for &id in &self.homes[home].members {
                let age = world.people[id].age(month);
                if (rule.child_from..=rule.child_to).contains(&age) && baking[id] < knows {
                    baking[id] = (baking[id] + rule.child_month).min(knows);
                }
            }
            let bread = if knows >= rule.good {
                gives.good_bread
            } else {
                gives.home_bread
            };
            let mill = self.has(home, Thing::HandMill);
            let ease = if mill { gives.hand_mill } else { 0 };
            self.goods.homes.table[home] = (bread, ease);
            self.goods.homes.eaters[self.homes[home].town] += self.homes[home].members.len() as u32;
        }
    }
}

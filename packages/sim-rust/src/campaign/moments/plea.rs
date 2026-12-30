//! The moment of a plea: a home that cannot pay its bread turns to whoever in town likes it best
//! and could spare some days of it, a week at most.
use super::super::wording::{self, GAVE, LENT, NO_BREAD, REFUSED};
use super::*;

#[cfg(test)]
mod tests;

/// Answers to a plea, in the order of the card.
pub(super) const GIVE: usize = 0;
pub(super) const LEND: usize = 1;
pub(super) const REFUSE: usize = 2;

impl Campaign {
    /// The last thing of a month's last day, so that the followed life, who answers once the day
    /// is over, finds everything as residents did. One throw of `campaign.surprises` for each
    /// home that finds someone to ask, whoever that is. All ask before anyone answers, so no plea
    /// hangs from how soon another was answered; a home is asked once, so its coins are promised
    /// once.
    pub(in super::super) fn monthly_pleas(&mut self, world: &mut World) {
        if !self.surprises_on || !self.day.is_multiple_of(DAYS_PER_MONTH) {
            return;
        }
        let day = self.day;
        self.moments.asked_until.retain(|_, until| day < *until);
        let mut homes = self.active_homes.clone();
        homes.sort_unstable();
        let mut pleas = Vec::new();
        for home in homes {
            if let Some(asker) = self.pleader(world, home) {
                pleas.extend(self.plead(world, home, asker));
            }
        }
        for plea in pleas {
            self.arise(world, plea);
        }
    }

    /// Who asks for a home where someone is hungry because it could not pay their bread: its
    /// oldest adult. A home the lenders of the credit layer already lent to asks as well: it went
    /// hungry all the same.
    fn pleader(&self, world: &World, home: usize) -> Option<usize> {
        let members = &self.homes[home].members;
        let borrows = self.household_debt(home) > 0 && !self.surprise_rules().plea.debtors_ask;
        if borrows || !members.iter().any(|&id| self.unpaid_hunger(id)) {
            return None;
        }
        let adults = members.iter().copied();
        adults
            .filter(|&id| world.people[id].age(world.month) >= 16)
            .min_by_key(|&id| (self.lives[id].born_day, id))
    }

    pub(super) fn unpaid_hunger(&self, person: usize) -> bool {
        let life = &self.lives[person];
        life.hunger > 0 && life.unfed_unaffordable > 0
    }

    fn plead(&mut self, world: &mut World, home: usize, asker: usize) -> Option<Moment> {
        let rule = &self.surprise_rules().plea;
        let bread = self.day_cost(home, world);
        let person = self.kindest(world, asker, rule.least_days() * bread)?;
        let dice = throw(world);
        let owes = self.in_debt(home);
        let home = self.lives[person].household;
        let days = self.spare_days(home, bread);
        let until = self.day + rule.season_days;
        self.moments.asked_until.insert(home, until);
        Some(Moment {
            person,
            usual: self.usual_help(person, owes, dice),
            about: About::Plea {
                asker,
                amount: days * bread,
                days,
                home,
            },
        })
    }

    /// As many whole days of bread, at this much each, as this home can spare.
    pub(super) fn spare_days(&self, home: usize, bread: u64) -> u64 {
        let rule = &self.surprise_rules().plea;
        let spare = self.purse(home) / rule.purse_times;
        (spare / bread.max(1)).min(rule.bread_days)
    }

    /// Whether those who owe can ask for bread too.
    pub(in super::super) fn debtors_ask(&self) -> bool {
        self.surprise_rules().plea.debtors_ask
    }

    /// The adult of another home of the town who thinks best of the asker, and well, among the
    /// homes that hold enough today and were left in peace for a season.
    fn kindest(&self, world: &World, asker: usize, amount: u64) -> Option<usize> {
        let town = world.people[asker].town;
        let own = self.lives[asker].household;
        let enough = amount * self.surprise_rules().plea.purse_times;
        let able = |home: usize| {
            let resting = self.moments.asked_until.get(&home);
            home != own
                && self.purse(home) >= enough
                && resting.is_none_or(|&until| self.day >= until)
        };
        let people = world.living.iter().copied();
        people
            .filter(|&id| world.people[id].town == town && able(self.lives[id].household))
            .filter(|&id| world.people[id].age(world.month) >= 16)
            .map(|id| (self.opinion_of(id, asker), std::cmp::Reverse(id)))
            .filter(|(opinion, _)| *opinion > 0)
            .max()
            .map(|(_, std::cmp::Reverse(id))| id)
    }

    /// What character does with this throw of the dice (0 to 999). Nobody lends to a home that
    /// `owes`: of those who would, some give and the others refuse.
    pub(super) fn usual_help(&self, person: usize, owes: bool, dice: u32) -> usize {
        let rule = &self.surprise_rules().plea;
        let give = rule.give_permille * u32::from(self.lives[person].traits[3]) / 255;
        let instead = rule.lend_permille * rule.give_debtor_permille / 1_000;
        if dice < give + if owes { instead } else { 0 } {
            GIVE
        } else if !owes && dice < give + rule.lend_permille {
            LEND
        } else {
            REFUSE
        }
    }

    /// While both live in the same town, the one asked in the home that was, and not together.
    pub(super) fn plea_stands(
        &self,
        world: &World,
        person: usize,
        asker: usize,
        home: usize,
    ) -> bool {
        let other = &world.people[asker];
        other.died.is_none()
            && other.town == world.people[person].town
            && self.lives[person].household == home
            && self.lives[asker].household != home
    }

    /// Whether this home has a debt: anyone's in it to a neighbour, or one of the credit layer.
    pub(super) fn in_debt(&self, home: usize) -> bool {
        let members = &self.homes[home].members;
        self.household_debt(home) > 0 || members.iter().any(|id| self.obligations.contains_key(id))
    }

    /// What this home holds but the levy it was asked about today: any other home has paid its
    /// own by now.
    pub(in super::super) fn purse(&self, home: usize) -> u64 {
        let waiting = self.moments.waiting.iter();
        let due = waiting.map(|moment| match &moment.about {
            About::Levy(levy) if levy.home == home => levy.due,
            _ => 0,
        });
        self.homes[home].coins.saturating_sub(due.sum())
    }

    /// Why each answer cannot be given now.
    fn plea_blocked(&self, person: usize, asker: usize, amount: u64) -> [Option<&'static str>; 3] {
        let texts = &self.surprise_rules().plea;
        let poor = self.homes[self.lives[person].household].coins < amount;
        let owes = self.in_debt(self.lives[asker].household);
        let no_coin = poor.then_some(texts.no_coin.as_str());
        [
            no_coin,
            no_coin.or(owes.then_some(texts.owes.as_str())),
            None,
        ]
    }

    /// Whoever would help and cannot any more refuses.
    pub(super) fn act_plea(
        &mut self,
        world: &World,
        person: usize,
        asker: usize,
        amount: u64,
        option: usize,
    ) {
        let rule = &self.surprise_rules().plea;
        let option = match self.plea_blocked(person, asker, amount)[option] {
            Some(_) => REFUSE,
            None => option,
        };
        let who = [person, asker];
        let cause = self.home_hunger(world, asker);
        let name = world.people[person].name(person);
        let other = world.people[asker].name(asker);
        if option != REFUSE {
            let homes = who.map(|id| self.lives[id].household);
            ledger::transfer(&mut self.homes, homes[0], homes[1], amount);
        }
        let mut thinks = 0;
        match option {
            GIVE => {
                thinks = rule.give_opinion;
                self.shift_standing(person, rule.give_standing);
                let text = format!("{name}{GAVE}{} a {other}{NO_BREAD}.", coins(amount));
                let event = self.told(world, &who, cause, text);
                self.psyche_tone(event, KINDNESS);
            }
            LEND => {
                let terms = cards::neighbour_loan();
                let (back, days) = (terms.back(amount), terms.due_days);
                let text = format!(
                    "{name}{LENT}{} a {other}{NO_BREAD}; debe devolver {back} en {days} días.",
                    coins(amount)
                );
                let event = self.told(world, &who, cause, text);
                self.owe(asker, person, amount, event, terms);
            }
            _ => {
                thinks = rule.refuse_opinion;
                let text = format!("{name}{REFUSED}{other}{NO_BREAD}.");
                self.told(world, &who, cause, text);
            }
        }
        if thinks != 0 {
            self.move_opinion(asker, person, thinks);
        }
    }

    /// The hunger behind a plea, of the asker before anyone else of the home; when it was not told
    /// yet, the shortage of the town or, without one, the climate that set the year's harvest, as
    /// for the loans of a town.
    fn home_hunger(&self, world: &World, asker: usize) -> Option<usize> {
        let town = world.people[asker].town;
        let home = &self.homes[self.lives[asker].household];
        let others = home.members.iter().copied().filter(|&id| id != asker);
        std::iter::once(asker)
            .chain(others)
            .filter(|&id| self.unpaid_hunger(id))
            .find_map(|id| self.told_hunger(id))
            .or(self.shortage_causes[town])
            .or(self.weather_causes[town])
    }

    /// The event of the hunger this person goes through, and not of an earlier one: between that
    /// and today's they had to eat for days, and then go without for as many as are counted.
    fn told_hunger(&self, person: usize) -> Option<usize> {
        let life = &self.lives[person];
        let unfed = u32::from(life.unfed_no_grain) + u32::from(life.unfed_unaffordable);
        let apart = u32::from(HUNGER_TOLD / HUNGER_FED) + unfed;
        self.present_hunger(person).filter(|&event| {
            life.hunger >= HUNGER_TOLD || self.day < self.events[event].day + apart
        })
    }

    pub(super) fn plea_face(
        &self,
        world: &World,
        person: usize,
        asker: usize,
        [amount, days]: [u64; 2],
    ) -> Face {
        let texts = &self.surprise_rules().plea;
        let members = &self.homes[self.lives[asker].household].members;
        let unfed = members.iter().map(|&id| self.lives[id].unfed_unaffordable);
        let count = |days: u64| match days {
            1 => texts.one_day.clone(),
            days => texts.days.replace("{count}", &days.to_string()),
        };
        let unfed = count(unfed.max().unwrap_or(0).into());
        let bread = match days {
            7 => texts.week.clone(),
            days => count(days),
        };
        let home = if members.len() == 1 {
            &texts.alone
        } else {
            &texts.family
        };
        let terms = cards::neighbour_loan();
        let before = self.pleas_before(person, asker);
        let ways = &wording::wordings().plea;
        // Lent last time, and not paid back yet.
        let owed = self.obligations.get(&asker);
        let owed = owed.filter(|debt| {
            debt.creditor == person && before.last.is_some_and(|(_, event)| event == debt.event)
        });
        let last = owed.map_or_else(
            || ways.ending(before).to_owned(),
            |debt| ways.owed.replace("{owed}", &coins(debt.amount)),
        );
        let fill = |text: &str| {
            text.replace("{home}", home)
                .replace("{name}", &world.people[person].name(person))
                .replace("{other}", &world.people[asker].name(asker))
                .replace("{coins}", &coins(amount))
                .replace("{people}", &members.len().to_string())
                .replace("{days}", &unfed)
                .replace("{bread}", &bread)
                .replace("{back}", &terms.back(amount).to_string())
                .replace("{term}", &terms.due_days.to_string())
                .replace("{last}", &last)
                .replace("{times}", &wording::times(before))
                .replace(
                    "{regard}",
                    rules().matches.regard.of(self.opinion_of(asker, person)),
                )
        };
        Face {
            choices: &texts.options,
            situation: fill(ways.pick(&texts.situation, person, before)),
            costs: texts.options.iter().map(|o| fill(&o.cost)).collect(),
            blocked: self.plea_blocked(person, asker, amount).to_vec(),
            risk: vec![(LEND, Risk::Medium)],
        }
    }
}

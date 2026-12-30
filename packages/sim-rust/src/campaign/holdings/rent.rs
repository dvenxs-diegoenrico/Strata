//! Rents and arrears, the care of houses, and what an owner does with somebody who cannot pay.
use super::felt::{FORGIVEN, OWES, PUT_OUT};
use super::*;
use crate::campaign::moments::MomentKind;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rents {
    /// A month's rent by custom is the median household's month over this.
    pub custom_divisor: u64,
    /// Days of bread a household keeps before it pays: what is missing is owed.
    pub bread_days: u64,
    /// Months owed before the owner has to decide.
    pub patience: u32,
    /// The owner is somebody who forgives, puts out, or waits for the winter to pass.
    pub fair_from: u8,
    pub greedy_from: u8,
    pub pious_from: u8,
    /// An owner with less bread than this many days in the purse is in need.
    pub need_days: u64,
    /// Days that nobody lets a house to a household that was put out.
    pub closed_days: u32,
    pub put_out_opinion: i8,
    pub winter_opinion: i8,
    pub owes: String,
    pub forgives: String,
    pub puts_out: String,
}

/// The care of a house, in permille of its condition a month.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct HouseCare {
    pub upkeep: u64,
    pub kept: u16,
    pub unpaid: u16,
    pub empty: u16,
    pub ruin: u16,
}

/// What a household owes for its roof.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Arrears {
    pub coins: u64,
    pub months: u32,
    pub house: usize,
    pub event: Option<usize>,
    /// What the owner has said they will do.
    told: Option<Mercy>,
}

impl Arrears {
    /// The house has another owner: the coin is still owed, the wait begins anew.
    pub(super) fn start_again(&mut self) {
        (self.months, self.event, self.told) = (0, None, None);
    }
}

/// What an owner does about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mercy {
    Wait,
    Forgive,
    PutOut,
}

impl Campaign {
    /// What a household owes for its roof.
    pub fn owed(&self, household: usize) -> u64 {
        let arrears = self.holdings.arrears.get(&household);
        arrears.map_or(0, |arrears| arrears.coins)
    }

    /// What a household earned last month.
    pub(super) fn income(&self, home: usize) -> u64 {
        self.holdings.income.get(home).map_or(0, |income| income[1])
    }

    pub(in super::super) fn note_income(&mut self, home: usize, wages: u64) {
        if self.holdings.on {
            let income = &mut self.holdings.income;
            if income.len() <= home {
                income.resize(self.homes.len(), [0; 2]);
            }
            income[home][0] += wages;
        }
    }

    /// The first of the month: rents are set and paid, owners decide, houses are cared for, and
    /// whoever has coin to spare builds where people lack a roof.
    pub(in super::super) fn monthly_rents(&mut self, world: &World) {
        if !self.holdings.on {
            return;
        }
        for income in &mut self.holdings.income {
            *income = [0, income[0]];
        }
        self.count_months();
        self.landlords_month();
        let new_year = (self.day / DAYS_PER_MONTH).is_multiple_of(12);
        for town in 0..self.town_count {
            let homes: Vec<usize> = (self.active_homes.iter().copied())
                .filter(|&home| self.homes[home].town == town)
                .collect();
            let lived: BTreeSet<usize> = homes
                .iter()
                .filter_map(|&home| match self.roof(home) {
                    Roof::Own(house) | Roof::Rented(house) => Some(house),
                    _ => None,
                })
                .collect();
            for id in 0..self.holdings.all.len() {
                let house = &self.holdings.all[id];
                let here = house.town == town && house.kind == HoldingKind::House && !house.gone;
                if here && (new_year || !lived.contains(&id)) {
                    self.rent_house(id);
                }
            }
            for &home in &homes {
                if let Roof::Rented(house) = self.roof(home) {
                    self.pay_rent(world, home, house);
                } else {
                    self.holdings.arrears.remove(&home);
                }
            }
            self.care_for_houses(town, &lived);
            self.build_to_let(world, town, &homes, &lived);
        }
        self.monthly_choices(world);
    }

    /// Writes down a house's rent: what the custom is, as its owner asks more or less than it.
    pub(super) fn rent_house(&mut self, house: usize) {
        if self.holdings.all[house].kind == HoldingKind::House {
            self.holdings.all[house].rent = self.customary(house);
        }
    }

    pub(super) fn pay_rent(&mut self, world: &World, home: usize, house: usize) {
        let holding = &self.holdings.all[house];
        // The town asks nothing for a roof of its own.
        if self.payee(holding.parts[0].owner).is_none() {
            self.holdings.arrears.remove(&home);
            return;
        }
        let mut arrears = (self.holdings.arrears.get(&home).copied()).unwrap_or_default();
        arrears.house = house;
        if self.time_is_up(home) {
            arrears.told = None;
        }
        let holding = &self.holdings.all[house];
        let due = holding.rent + arrears.coins;
        let bread = self.bread_cost(home) * rules().rents.bread_days;
        let paid = due.min(self.purse(home).saturating_sub(bread));
        self.give_owners(home, house, paid);
        arrears.coins = due - paid;
        if arrears.coins == 0 {
            if arrears.months >= rules().rents.patience {
                self.owner_was_repaid(house);
            }
            self.holdings.arrears.remove(&home);
            return;
        }
        arrears.months += 1;
        let patience = rules().rents.patience;
        if arrears.months == patience {
            let line = &rules().rents.owes;
            arrears.event = Some(self.tell_rent(world, home, house, line, None, Some(OWES)));
        }
        self.holdings.arrears.insert(home, arrears);
        if arrears.months >= patience {
            // Whoever looks after their own things is waited for.
            let owner = self.landlord(house);
            let minds = |id| self.minds_property(id) && !self.left_rents(id);
            let theirs = |id: usize| self.lives[id].household;
            let asks = |id| self.asks_home(world, theirs(id), MomentKind::Rent);
            let mercy = match arrears.told {
                Some(told) => told,
                None if owner.is_some_and(asks) => self.owner_says(world, home, house),
                None if owner.is_some_and(minds) => Mercy::Wait,
                None => return self.judge_debt(world, home, house),
            };
            self.settle_arrears(world, home, house, mercy);
        } else if self.landlord(house).is_some() {
            self.ask_tenant(world, home, house, arrears.months);
        }
    }

    /// Pays all that is owed at once, bread or no bread.
    pub(super) fn pay_arrears(&mut self, world: &World, home: usize, house: usize, line: &str) {
        let owed = self.owed(home);
        if owed == 0 || self.purse(home) < owed {
            return;
        }
        self.give_owners(home, house, owed);
        self.holdings.arrears.remove(&home);
        self.tell_rent(world, home, house, line, None, None);
    }

    /// What an owner left to character does about a debt today.
    pub(super) fn judge_debt(&mut self, world: &World, home: usize, house: usize) {
        let mercy = self.mercy(world, home, house);
        if mercy != Mercy::Wait || !self.end_old_debt(world, home, house) {
            self.settle_arrears(world, home, house, mercy);
        }
    }

    /// From now on a household owes this and no more, and the wait begins anew.
    pub(super) fn agree_on(&mut self, home: usize, coins: u64) {
        if coins == 0 {
            self.holdings.arrears.remove(&home);
        } else if let Some(arrears) = self.holdings.arrears.get_mut(&home) {
            arrears.coins = coins;
            arrears.start_again();
        }
    }

    /// The owner keeps to an answer while the debt lasts.
    pub(super) fn answered(&mut self, home: usize, mercy: Mercy) {
        if let Some(arrears) = self.holdings.arrears.get_mut(&home) {
            arrears.told = Some(mercy);
        }
    }

    pub(super) fn settle_arrears(
        &mut self,
        world: &World,
        home: usize,
        house: usize,
        mercy: Mercy,
    ) {
        let Some(arrears) = self.holdings.arrears.get(&home) else {
            return;
        };
        let event = arrears.event;
        match mercy {
            Mercy::Wait => {}
            Mercy::Forgive => {
                self.holdings.arrears.remove(&home);
                let line = &rules().rents.forgives;
                self.tell_rent(world, home, house, line, event, Some(FORGIVEN));
                self.tenant_learns(world, home, false);
            }
            Mercy::PutOut => {
                self.put_out(world, home, house, event, &rules().rents.puts_out);
            }
        }
    }

    /// Rent, from a purse to each owner.
    fn give_owners(&mut self, home: usize, house: usize, coins: u64) {
        let month = (self.day / DAYS_PER_MONTH % 12) as usize;
        let holding = &mut self.holdings.all[house];
        for told in [&mut holding.earned, &mut holding.paid] {
            told[month] = told[month].saturating_add(coins as u32);
        }
        for part in holding.parts.clone() {
            if let Some(owner) = self.payee(part.owner) {
                let share = coins * u64::from(part.permille) / 1_000;
                self.note_takings(owner, month, share as i64);
            }
        }
        self.pay_parts(home, house, coins);
    }

    /// The person who decides for a house, if it is somebody alive.
    pub(super) fn landlord(&self, holding: usize) -> Option<usize> {
        match self.holdings.all[holding].parts[0].owner {
            Owner::Person(id) if self.lives[id].death.is_none() => Some(id),
            _ => None,
        }
    }

    /// What character and need make of a tenant who owes too much.
    pub(super) fn mercy(&self, world: &World, home: usize, house: usize) -> Mercy {
        let rule = &rules().rents;
        let Some(owner) = self.landlord(house) else {
            return Mercy::Forgive;
        };
        let theirs = self.lives[owner].household;
        let [wealth, .., faith, _, _, fairness] = self.lives[owner].values[..7] else {
            return Mercy::Wait;
        };
        if fairness > rule.fair_from || self.kin_homes(world, home).any(|kin| kin == theirs) {
            return Mercy::Forgive;
        }
        let first_of_winter = self.day / DAYS_PER_MONTH % 12 == 11;
        if first_of_winter && faith > rule.pious_from {
            return Mercy::Wait;
        }
        let bread = self.bread_cost(theirs) * rule.need_days;
        if wealth > rule.greedy_from || self.purse(theirs) < bread {
            Mercy::PutOut
        } else {
            Mercy::Wait
        }
    }

    pub(super) fn put_out(
        &mut self,
        world: &World,
        home: usize,
        house: usize,
        cause: Option<usize>,
        line: &str,
    ) {
        let rule = &rules().rents;
        let Some(owner) = self.landlord(house) else {
            return;
        };
        self.tell_rent(world, home, house, line, cause, Some(PUT_OUT));
        self.tenant_learns(world, home, true);
        self.holdings.evictions += 1;
        self.holdings.set_roof(home, Roof::Rough);
        self.holdings.barred.insert(home, (house, self.day));
        self.holdings.put_out.insert(owner, self.day);
        let grown = |&id: &usize| world.people[id].age(world.month) >= 16;
        let adults: Vec<usize> = self.homes[home]
            .members
            .iter()
            .copied()
            .filter(grown)
            .collect();
        for &id in &adults {
            self.move_opinion(id, owner, rule.put_out_opinion);
        }
        if matches!(self.day / DAYS_PER_MONTH % 12, 11 | 0 | 1) {
            let friends: BTreeSet<usize> = adults
                .iter()
                .flat_map(|&id| self.lives[id].opinions.iter())
                .filter(|&&(peer, opinion)| opinion > 0 && peer != owner)
                .map(|&(peer, _)| peer)
                .filter(|&peer| self.lives[peer].death.is_none())
                .collect();
            for friend in friends {
                self.move_opinion(friend, owner, rule.winter_opinion);
            }
        }
    }

    pub(super) fn tell_rent(
        &mut self,
        world: &World,
        home: usize,
        house: usize,
        line: &str,
        cause: Option<usize>,
        tone: Option<i8>,
    ) -> usize {
        let head = self.homes[home].members[0];
        let owner = self.landlord(house);
        let text = line
            .replace("{tenant}", &world.people[head].name(head))
            .replace(
                "{owner}",
                &owner.map_or(String::new(), |id| world.people[id].name(id)),
            );
        let actors: Vec<usize> = std::iter::once(head).chain(owner).collect();
        let town = self.holdings.all[house].town;
        let event = self.event_add(EventKind::Holding, Some(town), &actors, cause, text);
        if let Some(tone) = tone {
            self.psyche_tone(event, tone);
        }
        self.holdings.all[house].tell(event);
        event
    }

    /// Whoever holds a house pays for its care; one that nobody lives in goes to ruin.
    pub(super) fn care_for_houses(&mut self, town: usize, lived: &BTreeSet<usize>) {
        let care = &rules().house_care;
        let cost = self.indexed(care.upkeep);
        for index in 0..self.scene.houses[town].len() {
            let dwelling = self.scene.houses[town][index];
            let Some(house) = dwelling.holding.map(|id| id as usize) else {
                continue;
            };
            if dwelling.state(self.day) != DwellingState::Standing {
                continue;
            }
            let owner = self.holdings.all[house].parts[0].owner;
            let state = self.holdings.all[house].condition;
            let state = if !lived.contains(&house) {
                state.saturating_sub(care.empty)
            } else if self.keep_up(owner, town, cost) {
                (state + care.kept).min(1_000)
            } else {
                state.saturating_sub(care.unpaid)
            };
            self.holdings.all[house].condition = state;
            if state <= care.ruin {
                self.scene.leave_house(town, index, self.day);
            }
        }
    }

    /// The richest household that can spare it builds a house to let, where more families lack a
    /// roof than there are empty ones. One a month.
    fn build_to_let(
        &mut self,
        world: &World,
        town: usize,
        homes: &[usize],
        lived: &BTreeSet<usize>,
    ) {
        let without = |&&home: &&usize| matches!(self.roof(home), Roof::Lodging(_) | Roof::Rough);
        let lacking = homes.iter().filter(without).count();
        let coming = |dwelling: &&Dwelling| {
            let house = dwelling.holding.map(|id| id as usize);
            !matches!(dwelling.fallen, Some(Fall::Abandoned(_)))
                && house.is_none_or(|house| !lived.contains(&house))
        };
        let empty = self.scene.houses[town].iter().filter(coming).count();
        if lacking <= empty || !self.wood_for_houses(town) {
            return;
        }
        let cost = self.house_cost();
        let spare = |&home: &usize| {
            let year = self.bread_cost(home) * u64::from(DAYS_PER_YEAR);
            self.purse(home)
                .checked_sub(cost + year)
                .map(|left| (left, home))
        };
        let Some((_, home)) = (homes.iter())
            .filter(|home| !self.holdings.minded.contains_key(home))
            .filter_map(spare)
            .max()
        else {
            return;
        };
        if self.pay_works(home, town, false) {
            let heads = self.heads(world, home);
            let dwelling = self.start_house(town);
            self.new_house(town, dwelling, &heads);
        }
    }
}

#[cfg(test)]
mod tests;

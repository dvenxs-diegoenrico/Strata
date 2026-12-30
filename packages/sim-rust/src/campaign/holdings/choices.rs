//! What residents do with what they own, once a quarter and by need and temper, without dice.
use super::asked::Means;
use super::*;
use crate::campaign::moments::MomentKind;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Choices {
    /// A household with less bread than this many days in its purse is in need.
    pub need_days: u64,
    /// What a seller comes down each month without a buyer, and where it stops.
    pub down_permille: u64,
    pub least_ask_permille: u64,
    pub old_age: u32,
    /// Days of bread somebody with plenty keeps after buying; those who care most for standing
    /// make do with this much less, in permille.
    pub plenty_days: u64,
    /// The same for each thing they let already.
    pub let_days: u64,
    /// What somebody keeps who buys or builds for their own use.
    pub use_days: u64,
    /// Days that whoever would only let a thing waits for whoever would use it.
    pub first_refusal_days: u32,
    pub status_permille: u64,
    pub greedy_from: u8,
    pub fair_from: u8,
    pub rent_step: u16,
}

/// Who holds what, written down once for a month's choices instead of asked for each household.
pub(super) struct Register {
    /// Whether somebody lives in each house.
    lived: Vec<bool>,
    /// What each household has a part in, ascending.
    of_home: Vec<Vec<usize>>,
    /// What the towns own.
    public: Vec<usize>,
}

/// Something for sale: since when.
pub(super) type Offers = BTreeMap<usize, u32>;

impl Campaign {
    /// What is on sale in a town and what is asked for it: what its people offer, and all that
    /// came to the town for want of heirs.
    pub fn on_sale(&self, town: usize) -> Vec<(usize, u64)> {
        self.asked_of(town, 0..self.holdings.all.len())
    }

    fn asked_of(&self, town: usize, among: impl Iterator<Item = usize>) -> Vec<(usize, u64)> {
        let here = |&id: &usize| self.holdings.all[id].town == town && !self.holdings.all[id].gone;
        among
            .filter(here)
            .filter_map(|id| Some((id, self.asked(id)?)))
            .collect()
    }

    pub(super) fn register(&self) -> Register {
        let mut lived = vec![false; self.holdings.all.len()];
        for &home in &self.active_homes {
            if let Some(house) = self.roof(home).house() {
                lived[house] = true;
            }
        }
        let mut of_home = vec![Vec::new(); self.homes.len()];
        let mut public = Vec::new();
        for (id, holding) in self.holdings.all.iter().enumerate() {
            if holding.gone {
                continue;
            }
            if matches!(holding.parts[0].owner, Owner::Town(_)) {
                public.push(id);
            }
            for part in &holding.parts {
                if let Some(home) = self.payee(part.owner) {
                    if of_home[home].last() != Some(&id) {
                        of_home[home].push(id);
                    }
                }
            }
        }
        Register {
            lived,
            of_home,
            public,
        }
    }

    /// What is asked for a thing that is on sale: less each month that nobody takes it.
    pub fn asked(&self, holding: usize) -> Option<u64> {
        let rule = &rules().choices;
        let ask = match self.holdings.all[holding].parts[0].owner {
            Owner::Common => return None,
            Owner::Town(_) => 1_000,
            Owner::Person(_) => {
                let since = *self.holdings.offers.get(&holding)?;
                let months = u64::from((self.day - since) / DAYS_PER_MONTH);
                1_000u64
                    .saturating_sub(months * rule.down_permille)
                    .max(rule.least_ask_permille)
            }
        };
        Some((self.price(holding) * ask / 1_000).max(1))
    }

    /// What somebody would pay for a thing: what is asked, or its price if it is not on sale.
    pub fn cost_of(&self, holding: usize) -> u64 {
        self.asked(holding).unwrap_or_else(|| self.price(holding))
    }

    /// A month of property, after rents: dues, offers, purchases and new rents.
    pub(super) fn monthly_choices(&mut self, world: &World) {
        self.collect_dues(world);
        let month = self.day / DAYS_PER_MONTH;
        let day = self.day;
        self.holdings
            .minded
            .retain(|_, since| day < *since + DAYS_PER_YEAR);
        self.forget_answers();
        if month.is_multiple_of(12) {
            self.yearly_rents();
            for wanted in &mut self.holdings.wanted {
                *wanted = wanted.map(|count| count / 2);
            }
        }
        let register = self.register();
        for home in self.active_homes.clone() {
            // Whoever sees to their own things is still asked, if they are asked at all.
            let theirs = home as u32 % 3 == month % 3
                && (!self.holdings.minded.contains_key(&home)
                    || self.asks_home(world, home, MomentKind::Deal));
            if theirs && self.grown_head(world, home).is_some() {
                self.look_at_property(world, home, &register);
            }
        }
        self.count_worth();
    }

    pub(super) fn look_at_property(&mut self, world: &World, home: usize, register: &Register) {
        let own = |id: &usize| {
            let holding = &self.holdings.all[*id];
            let decides = self.payee(holding.parts[0].owner) == Some(home);
            decides && !holding.gone && holding.town == self.homes[home].town
        };
        let mut theirs = register.of_home[home].clone();
        theirs.retain(own);
        // What would be missed least goes first.
        let used = |id: usize| self.uses(home, id);
        let rank = |id: usize| match (self.holdings.all[id].kind, used(id)) {
            (HoldingKind::House, false) => 0,
            (HoldingKind::Field, false) => 1,
            (HoldingKind::Field, true) => 2,
            (HoldingKind::House, true) => 3,
            (HoldingKind::Workshop(_), false) => 1,
            (HoldingKind::Workshop(_), true) => 2,
        };
        theirs.sort_by_key(|&id| (rank(id), id));
        let rule = &rules().choices;
        let bread = self.bread_cost(home);
        let need = self.purse(home) < bread * rule.need_days
            && self.income(home) < bread * u64::from(DAYS_PER_MONTH);
        let empty = |id: usize| rank(id) == 0 && !register.lived[id];
        let minded = self.holdings.minded.contains_key(&home);
        let mut selling: Vec<usize> = if need {
            // One thing at a time.
            theirs.iter().copied().take(1).collect()
        } else if self.old_and_alone(world, home) {
            theirs.iter().copied().filter(|&id| rank(id) < 2).collect()
        } else {
            theirs.iter().copied().filter(|&id| empty(id)).collect()
        };
        selling.retain(|&id| !minded && !self.is_kept(id));
        let town = self.homes[home].town;
        for &id in &theirs {
            if !selling.contains(&id) {
                self.holdings.offers.remove(&id);
            } else if !self.holdings.offers.contains_key(&id) {
                self.holdings.offers.insert(id, self.day);
                self.holdings.wanted[town][1] += 1;
            }
        }
        if !need {
            self.buy_something(world, home, register);
        }
        self.approach(world, home, &theirs, register);
    }

    fn old_and_alone(&self, world: &World, home: usize) -> bool {
        let members = &self.homes[home].members;
        let old = |&id: &usize| world.people[id].age(world.month) > rules().choices.old_age;
        let child = |&id: &usize| {
            let mut children = self.lives[id].children.iter();
            children.any(|&child| world.people[child].died.is_none() && members.contains(&child))
        };
        members.iter().all(old) && !members.iter().any(child)
    }

    /// What somebody keeps back who buys a thing to let: bread for a year, and more for each one
    /// they let already.
    fn kept_back(&self, world: &World, home: usize, register: &Register) -> u64 {
        let rule = &rules().choices;
        let head = self.heads(world, home)[0];
        let status = u64::from(self.lives[head].values[1]).min(100);
        let less = 1_000 - status * rule.status_permille / 100;
        let theirs = register.of_home[home].iter().filter(|&&id| {
            let holding = &self.holdings.all[id];
            !holding.gone
                && self.payee(holding.parts[0].owner) == Some(home)
                && !self.uses(home, id)
        });
        let days = rule.plenty_days + theirs.count() as u64 * rule.let_days;
        self.bread_cost(home) * days * less / 1_000
    }

    /// Whether people of a household live in a house or work a field.
    pub(super) fn uses(&self, home: usize, holding: usize) -> bool {
        match self.holdings.all[holding].kind {
            HoldingKind::House => self.roof(home).house() == Some(holding),
            HoldingKind::Field => {
                let mut members = self.homes[home].members.iter();
                members.any(|&id| self.field_of(id) == Some(holding))
            }
            HoldingKind::Workshop(kind) => {
                let mut members = self.homes[home].members.iter();
                self.homes[home].town == self.holdings.all[holding].town
                    && members.any(|&id| self.workplace(id) == Some(kind))
            }
        }
    }

    /// Whoever has no house or land of their own gets them first, for what a family can spare;
    /// whoever has plenty buys what gives most for its price, a relative's first if it is alike.
    fn buy_something(&mut self, world: &World, home: usize, register: &Register) {
        let rule = &rules().choices;
        let town = self.homes[home].town;
        let Means {
            lacks,
            to_use,
            to_let,
        } = self.means_to_buy(world, home, register);
        let looks = to_let > 0 || lacks.contains(&true) && to_use > 0;
        if !looks {
            return;
        }
        let kin: BTreeSet<usize> = self.kin_homes(world, home).collect();
        // Whoever is asked is not shown another thing for a while.
        let rested = self.is_rested(home) || !self.asks_home(world, home, MomentKind::Deal);
        let offered = self.holdings.offers.keys().chain(&register.public);
        let best = self
            .asked_of(town, offered.copied())
            .into_iter()
            .filter(|&(id, _)| self.own_permille(home, &self.holdings.all[id]) == 0)
            .filter(|&(id, _)| rested && !self.is_spoken_for(id))
            .filter_map(|(id, ask)| {
                let since = self.holdings.offers.get(&id);
                let waited = since.is_none_or(|&day| self.day >= day + rule.first_refusal_days);
                // A house is a home if it is empty or already theirs to live in, and gives
                // something to whoever lets it only while others live there.
                let is_house = self.holdings.all[id].kind == HoldingKind::House;
                let empty = is_house && !register.lived[id];
                let is_shop = self.holdings.all[id].kind.place() == 2;
                let livable = !(is_house || is_shop) || empty || self.uses(home, id);
                let use_it = lacks[self.holdings.all[id].kind.place()] && livable;
                let can = use_it && ask <= to_use || waited && !empty && ask <= to_let;
                let seller = self.payee(self.holdings.all[id].parts[0].owner);
                let related = seller.is_some_and(|home| kin.contains(&home));
                let gives = self.customary(id) * 1_000 / ask;
                let choice = (use_it, self.uses(home, id), gives, related);
                let most = if use_it { to_use.max(to_let) } else { to_let };
                can.then_some((choice, std::cmp::Reverse(id), ask, most))
            })
            .max();
        if let Some((_, std::cmp::Reverse(id), ask, most)) = best {
            if !self.ask_about_sale(world, id, home, ask, most) {
                self.change_hands(world, id, home, ask, None);
            }
        } else if !self.holdings.minded.contains_key(&home)
            && lacks[HoldingKind::House.place()]
            && self.house_cost() <= to_use
        {
            let crews = self.free_crews(world, town);
            self.raise_house(world, home, town, crews);
        }
        // Counted after: nobody makes a thing dearer for themselves by wanting it.
        self.holdings.wanted[town][0] += 1;
    }

    /// What a household could spend on a thing to use or to let.
    pub(super) fn means_to_buy(&self, world: &World, home: usize, register: &Register) -> Means {
        let rule = &rules().choices;
        let owns = |kind| {
            let mut all = register.of_home[home]
                .iter()
                .map(|&id| &self.holdings.all[id]);
            all.any(|h| h.kind.place() == kind && !h.gone && self.own_permille(home, h) > 0)
        };
        // Without the option nobody can have a workshop, so nobody looks for one.
        let shop = |&id: &usize| self.bosses_enabled() && self.workplace(id).is_some();
        let farms = |&id: &usize| self.standing_of(id).is_some();
        let lacks = [
            self.homes[home].members.iter().any(farms) && !owns(0),
            !owns(1),
            self.homes[home].members.iter().any(shop) && !owns(2),
        ];
        let (purse, bread) = (self.purse(home), self.bread_cost(home));
        // Whoever does not earn their bread will need the coin for it.
        let earns = self.income(home) >= bread * u64::from(DAYS_PER_MONTH);
        let days = if earns {
            rule.use_days
        } else {
            rule.plenty_days
        };
        let to_use = purse.saturating_sub(bread * days);
        let to_let = purse.saturating_sub(self.kept_back(world, home, register));
        Means {
            lacks,
            to_use,
            to_let,
        }
    }

    /// Once a year, owners who care for wealth ask a little more of a field while somebody would
    /// still take it, and one that nobody works goes back to the custom. The fair never do.
    fn yearly_rents(&mut self) {
        let rule = &rules().choices;
        let mut worked = vec![false; self.holdings.all.len()];
        for id in 0..self.holdings.toil.len() {
            if let Some(field) = self.field_of(id) {
                worked[field] = true;
            }
        }
        for (id, worked) in worked.into_iter().enumerate() {
            let holding = &self.holdings.all[id];
            let Some(owner) = self
                .landlord(id)
                .filter(|_| holding.kind == HoldingKind::Field)
            else {
                continue;
            };
            if self
                .holdings
                .minded
                .contains_key(&self.lives[owner].household)
            {
                continue;
            }
            let values = &self.lives[owner].values;
            let greedy = values[0] > rule.greedy_from && values[6] <= rule.fair_from;
            let before = holding.rent_permille;
            if !worked {
                self.holdings.all[id].rent_permille = rules().owner_permille;
            } else if greedy && before + rule.rent_step <= rules().prices.field_rent[1] {
                self.holdings.all[id].rent_permille += rule.rent_step;
                if self.left_to_a_stranger(id) <= rules().fields.labourer_weight {
                    self.holdings.all[id].rent_permille = before;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;

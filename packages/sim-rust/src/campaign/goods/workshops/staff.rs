//! Who works in a town's workshops, how many people that serves, and what each of them pays.
use super::*;

impl Campaign {
    /// Whether somebody could leave the fields for a workshop, or stay in one.
    fn hireable(&self, world: &World, town: usize, id: usize) -> bool {
        let rule = &rules().workshops;
        let person = &world.people[id];
        let age = person.age(self.day / DAYS_PER_MONTH);
        let rules_town = self.seat(town).is_some_and(|seat| seat.ruler == id);
        person.town == town
            && (rule.from_age..rule.to_age).contains(&age)
            && person.died.is_none()
            && !self.lives[id].practitioner
            && !rules_town
            && !self.has_post(id)
    }

    fn has_post(&self, person: usize) -> bool {
        let held = self.posts.iter().flatten().flatten();
        held.into_iter().any(|holder| holder.person == person)
    }

    fn best_for(
        &self,
        world: &World,
        town: usize,
        kind: WorkshopKind,
        taken: &[usize],
    ) -> Option<usize> {
        let skill = match kind {
            WorkshopKind::Mill => Skill::Building,
            WorkshopKind::Bakery | WorkshopKind::Brewery => Skill::Baking,
        };
        let here = world.living.iter().copied();
        here.filter(|&id| {
            !taken.contains(&id) && self.workplace(id).is_none() && self.hireable(world, town, id)
        })
        .min_by_key(|&id| (std::cmp::Reverse(self.skill_in(id, skill)), id))
    }

    /// Who would run a new oven: somebody who already bakes as well as a good hand.
    pub(super) fn first_baker(&self, world: &World, town: usize) -> Option<usize> {
        self.best_for(world, town, WorkshopKind::Bakery, &[])
            .filter(|&id| self.skill_in(id, Skill::Baking) >= rules().good_hand.knows())
    }

    /// People at work in the town's workshops.
    pub(super) fn shop_hands(&self, town: usize) -> usize {
        let shops = self.goods.shops.open[town].iter();
        shops.map(|shop| shop.workers.len()).sum()
    }

    /// The most they can be: a small part of the town's hands, and one at least.
    pub(super) fn shop_room(&self, world: &World, town: usize) -> usize {
        let grown = self.hand_count(world, town) as usize + self.shop_hands(town);
        (grown * rules().workshops.hands_permille / 1_000).max(1)
    }

    /// Fills each workshop with the hands its customers need, never over a small part of the town.
    pub(super) fn staff_shops(&mut self, world: &World, town: usize) {
        if self.goods.shops.open[town].is_empty() {
            return;
        }
        let rule = &rules().workshops;
        let mut room = self.shop_room(world, town);
        let mut shops = std::mem::take(&mut self.goods.shops.open[town]);
        for shop in &mut shops {
            shop.workers.retain(|&id| {
                let stays = self.hireable(world, town, id);
                if !stays {
                    self.goods.shops.staff.remove(&id);
                }
                stays
            });
        }
        let asked = self.goods.neighbours.asked[town];
        let water = self.techniques(town).contains(&rule.water_mill.as_str());
        let miller = shops.iter().any(|shop| {
            shop.kind == WorkshopKind::Mill && shop.closed_until <= self.day && room > 1
        });
        let beer = self.beer_wanted(town);
        // Bread before flour, which is ground for it, and beer last.
        shops.sort_by_key(|shop| {
            (
                shop.kind == WorkshopKind::Brewery,
                shop.kind != WorkshopKind::Bakery,
            )
        });
        let banned = self.brewing_banned(town);
        for shop in &mut shops {
            // Those who came last month and a few more; whoever asks, in a new one.
            let more = shop.served * 11 / 10;
            let week = match shop.kind {
                WorkshopKind::Mill => rule.miller_days(if more > 0 { more } else { asked }, water),
                WorkshopKind::Bakery => {
                    rule.baker_days(if more > 0 { more.min(asked) } else { asked }, miller)
                }
                // Half as much again, to grow into.
                WorkshopKind::Brewery => days_a_week(beer * 3 / 2, rule.beer.brewer_serves),
            };
            // A place is kept for the miller, or everybody would grind by hand.
            let kept = usize::from(shop.kind == WorkshopKind::Bakery && miller);
            let shut =
                shop.closed_until > self.day || (banned && shop.kind == WorkshopKind::Brewery);
            let need = if shut {
                0
            } else {
                (week.div_ceil(DAYS_PER_WEEK) as usize).min(room.saturating_sub(kept))
            };
            for id in shop.workers.drain(need.min(shop.workers.len())..) {
                self.goods.shops.staff.remove(&id);
            }
            while shop.workers.len() < need {
                let Some(id) = self.best_for(world, town, shop.kind, &shop.workers) else {
                    break;
                };
                shop.workers.push(id);
                // Whoever baked for the street does it here from now on.
                self.leave_the_street(town, id);
            }
            room -= shop.workers.len();
            let workers = shop.workers.len().max(1) as u32;
            shop.days = week.div_ceil(workers).min(DAYS_PER_WEEK);
            for &id in &shop.workers {
                self.goods.shops.staff.insert(id, (shop.kind, shop.days));
            }
        }
        shops.sort_by_key(|shop| shop.kind);
        self.goods.shops.open[town] = shops;
    }

    /// A new month of customers.
    pub(in super::super) fn clear_counters(&mut self, town: usize) {
        for shop in &mut self.goods.shops.open[town] {
            shop.served = 0;
        }
    }

    /// People the town's oven can serve this month.
    pub(in super::super) fn oven_room(&self, town: usize) -> usize {
        let Some(index) = self.working(town, WorkshopKind::Bakery) else {
            return 0;
        };
        let rule = &rules().workshops;
        let mill = self.working(town, WorkshopKind::Mill).is_some();
        let percent = if mill { 100 } else { rule.by_hand_percent };
        let bakery = &self.goods.shops.open[town][index];
        let week = bakery.workers.len() as u32 * bakery.days;
        let room = (week * rule.baker_serves * 100 / (percent * DAYS_PER_WEEK))
            .min(self.goods.neighbours.asked[town]);
        // On bare hills there is wood for half of them.
        let bare = self.forest_state[town] == StockState::Spent;
        room as usize / (1 + usize::from(bare))
    }

    /// Sets what each workshop asks of a person for the month: its wages and a little more, shared
    /// among those who came last month (in a new one, among most of those it can serve); never more than the neighbour asks for baking at home.
    pub(super) fn price_shops(&mut self, town: usize) {
        let rule = &rules().workshops;
        let room = self.oven_room(town) as u64;
        let most = self.hand_price(town);
        let average = self.goods.homes.day_wage[town];
        let share = |campaign: &Self, kind: WorkshopKind| {
            let index = campaign.working(town, kind)?;
            let shop = &campaign.goods.shops.open[town][index];
            let day: u64 = shop
                .workers
                .iter()
                .map(|&id| average * u64::from(campaign.wage_permille(id)) / 1_000)
                .sum();
            let month = day * u64::from(shop.days * DAYS_PER_MONTH / DAYS_PER_WEEK);
            let came = match (shop.served, kind) {
                // Some of those who asked will go to a relative's.
                (0, _) => room * 4 / 5,
                (served, WorkshopKind::Bakery) => u64::from(served).min(room),
                (served, _) => u64::from(served),
            };
            let people = came.max(1);
            Some((month * rule.margin_percent).div_ceil(people * 100).max(1))
        };
        let mill = share(self, WorkshopKind::Mill).map(|price| price.min(most.div_ceil(2)));
        let oven = share(self, WorkshopKind::Bakery);
        for shop in &mut self.goods.shops.open[town] {
            shop.price = match shop.kind {
                WorkshopKind::Mill => mill.unwrap_or(0),
                WorkshopKind::Bakery => {
                    oven.map_or(0, |price| (price + mill.unwrap_or(0)).min(most))
                }
                // Set each week, with the price of grain.
                WorkshopKind::Brewery => continue,
            };
        }
    }

    /// Takes a home's coin for the month into a workshop's till.
    pub(in super::super) fn sell_making(
        &mut self,
        town: usize,
        kind: WorkshopKind,
        home: usize,
        coins: u64,
    ) {
        let people = self.homes[home].members.len() as u32;
        let index = self.working(town, kind).expect("a workshop at work");
        self.homes[home].coins -= coins;
        let shop = &mut self.goods.shops.open[town][index];
        shop.till += coins;
        shop.income += coins;
        shop.served += people;
    }

    /// The oven pays the mill for the flour of everyone it serves.
    pub(in super::super) fn pay_for_flour(&mut self, town: usize) {
        for shop in &mut self.goods.shops.open[town] {
            shop.fresh &= shop.closed_until > self.day;
        }
        let ovens = self.working(town, WorkshopKind::Bakery);
        let (Some(oven), Some(mill)) = (ovens, self.working(town, WorkshopKind::Mill)) else {
            return;
        };
        let served = self.goods.shops.open[town][oven].served;
        let price = self.goods.shops.open[town][mill].price;
        let coins = (u64::from(served) * price).min(self.goods.shops.open[town][oven].till);
        let shops = &mut self.goods.shops.open[town];
        shops[oven].till -= coins;
        shops[oven].wages += coins;
        shops[mill].till += coins;
        shops[mill].income += coins;
        shops[mill].served += served;
    }
}

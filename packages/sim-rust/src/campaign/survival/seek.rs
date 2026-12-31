//! The day of a home that cannot pay its bread: who goes out, how, and what they bring back.
use super::super::intervention::GRAIN_PER_DAY;
use super::*;

/// What is still to be found in each town today: rations of the woods and of the sea, and errands.
pub(in super::super) type Wild = [[u32; 3]; MAX_TOWNS];

impl Campaign {
    pub(in super::super) fn wild_today(&self) -> Wild {
        std::array::from_fn(|town| {
            if !self.survival.on || town >= self.town_count {
                return [0; 3];
            }
            // What the land gives does not grow with the town: a crowded one shares it among more.
            // Errands follow the coin its business moves.
            let rule = rules();
            let land = self.terrain.towns.get(town).map(|site| site.yields);
            let (wood, fish) = land.map_or((0, 0), |land| (land.wood, land.fish));
            let left = |most: u32, (left, full): (u64, u64)| {
                if self.ecology_enabled() && full > 0 {
                    (u64::from(most) * left.min(full) / full) as u32
                } else {
                    most
                }
            };
            let woods = |per_ration: u32| left(wood / per_ration, self.forest(town));
            let sea = left(fish / rule.sea_per_ration, self.fish_stock(town));
            debug_assert_eq!(sea, self.sea_rations(town));
            [
                woods(rule.wood_per_ration),
                sea + woods(rule.trap_wood_per_ration),
                (self.firm_to_spare(town) / self.indexed(rule.firm_per_errand)) as u32,
            ]
        })
    }

    /// What the sea gives a town's lines in a day, in rations: the sea's part of `wild_today`,
    /// for whoever watches (`onlooker.rs`).
    fn sea_rations(&self, town: usize) -> u32 {
        let fish = self
            .terrain
            .towns
            .get(town)
            .map_or(0, |site| site.yields.fish);
        let most = fish / rules().sea_per_ration;
        let (left, full) = self.fish_stock(town);
        if self.ecology_enabled() && full > 0 {
            (u64::from(most) * left.min(full) / full) as u32
        } else {
            most
        }
    }

    /// The town has no grain left to sell to this home: coins are no use and only the wild can feed them.
    fn nothing_to_buy(&self, home: usize) -> bool {
        let mouths = self.homes[home].members.len() as u32;
        self.markets[self.homes[home].town].grain < mouths * GRAIN_PER_DAY
    }

    /// Nobody gives this home its bread, it cannot buy it and somebody in it is already hungry: as
    /// things stand, everyone in it goes out for food.
    fn goes_out(&self, home: usize) -> bool {
        let hungry = |&id: &usize| self.lives[id].hunger >= rules().seek_from;
        self.survival.on
            && (!self.bread_provided(home) || self.nothing_to_buy(home))
            && self.homes[home].members.iter().any(hungry)
    }

    /// The home can pay its bread, or the town gives it.
    fn bread_provided(&self, home: usize) -> bool {
        let town = self.homes[home].town;
        self.homes[home].coins >= self.bread_cost(home)
            || self.ration_orders[town].is_some()
            || self.state && self.treasury[town] >= u64::from(self.markets[town].price)
            || self.posito_on && self.day < self.posito_open[town] && self.posito[town] > 0
    }

    /// Whether this person will have to look for food tomorrow, as things stand. Read-only.
    pub fn must_fend(&self, world: &World, person: usize) -> bool {
        world.people[person].died.is_none()
            && world.people[person].age(world.month) >= rules().from_age
            && self.goes_out(self.lives[person].household)
    }

    /// Everyone of a home that cannot pay today's bread goes out for it. Coins go to the home's
    /// purse; what comes back is how many people the food of the wild will feed.
    pub(in super::super) fn seek_food(
        &mut self,
        world: &mut World,
        home: usize,
        wild: &mut Wild,
    ) -> u32 {
        if !self.goes_out(home) {
            return 0;
        }
        let empty = self.nothing_to_buy(home);
        // For whoever watches the day (`onlooker.rs`), and read by no rule: where they went out,
        // whether only for want of grain to buy, and whether the sea gives anything today.
        let town = self.homes[home].town;
        let dearth = self.bread_provided(home);
        let shore = self.sea_rations(town) > 0;
        let mut found = 0;
        for id in self.homes[home].members.clone() {
            if world.people[id].age(world.month) < rules().from_age {
                continue;
            }
            let mut odds = self.take_a_way(world, id);
            if empty && odds.way > TRAP {
                let [gather, trap] = [GATHER, TRAP].map(|way| self.odds(world, id, way));
                odds = if trap.permille > gather.permille {
                    trap
                } else {
                    gather
                };
            }
            let rng = world.rng.stream("campaign.survival");
            let lucky = roll(rng.expect("survival stream"), 1_000) < odds.permille;
            let feeds = 1 + u32::from(self.survival_skill(id)[odds.way]) / rules().feeds_per_skill;
            let won = lucky && self.bring_home(world, id, odds.way, feeds, wild, &mut found);
            self.onlooker.saw_fend(FendSeen {
                day: self.day,
                town,
                person: id,
                way: odds.way as u8,
                won,
                dearth,
                shore,
                giver: None,
                coins: 0,
            });
            self.after_the_day(world, id, odds.way, won);
        }
        found
    }

    /// How they do it: as chosen for the followed life; else what suits them best, thought over
    /// once a week.
    fn take_a_way(&mut self, world: &World, id: usize) -> Odds {
        let wits = &self.survival.wits[id];
        if let Some(way) = wits.way {
            if wits.chosen || self.day % DAYS_PER_WEEK != self.lives[id].offset {
                return self.odds(world, id, usize::from(way));
            }
        }
        let best = self.best_way(world, id);
        self.survival.wits[id].way = Some(best.way as u8);
        best
    }

    fn bring_home(
        &mut self,
        world: &World,
        id: usize,
        way: usize,
        feeds: u32,
        wild: &mut Wild,
        found: &mut u32,
    ) -> bool {
        let town = world.people[id].town;
        let home = self.lives[id].household;
        let pay = u64::from(self.markets[town].price) * u64::from(feeds);
        match way {
            GATHER | TRAP => {
                let left = &mut wild[town][way];
                let taken = feeds.min(*left);
                *left -= taken;
                *found += taken;
                self.survival.totals.wild += u64::from(taken);
                taken > 0
            }
            ERRANDS => {
                // The business keeps what it lives on.
                let left = &mut wild[town][ERRANDS];
                if *left == 0 || self.firm_to_spare(town) < pay {
                    return false;
                }
                *left -= 1;
                self.markets[town].firm -= pay;
                self.homes[home].coins += pay;
                self.survival.totals.earned += pay;
                self.onlooker.fend_paid(None, pay);
                true
            }
            _ => {
                let Some(giver) = self
                    .friend_with_bread(world, id)
                    .or_else(|| self.giver_at_random(world, id))
                else {
                    return false;
                };
                transfer(&mut self.homes, giver, home, pay);
                let again = self.day + rules().giver_rests;
                self.survival.gave.insert(giver, again);
                self.survival.totals.given += pay;
                self.onlooker.fend_paid(Some(giver), pay);
                true
            }
        }
    }

    /// The coin of the town's business beyond what it lives on.
    fn firm_to_spare(&self, town: usize) -> u64 {
        let keeps = self.indexed(rules().firm_keeps);
        self.markets[town].firm.saturating_sub(keeps)
    }

    fn can_give(&self, home: usize, asker: usize) -> bool {
        let town = self.homes[home].town;
        let line = u64::from(self.markets[town].price) * rules().giver_days;
        home != self.lives[asker].household
            && !self.homes[home].members.is_empty()
            && self.homes[home].coins >= line
            && self
                .survival
                .gave
                .get(&home)
                .is_none_or(|&again| self.day >= again)
    }

    /// The home of whoever thinks best of them in town and has bread to spare.
    pub(super) fn friend_with_bread(&self, world: &World, asker: usize) -> Option<usize> {
        let town = world.people[asker].town;
        let peers = self.lives[asker].opinions.iter().map(|&(peer, _)| peer);
        peers
            .filter(|&peer| world.people[peer].died.is_none() && world.people[peer].town == town)
            .map(|peer| (self.opinion_of(peer, asker), peer))
            .filter(|&(opinion, peer)| {
                opinion >= rules().friend_from && self.can_give(self.lives[peer].household, asker)
            })
            .max_by_key(|&(opinion, peer)| (opinion, std::cmp::Reverse(peer)))
            .map(|(_, peer)| self.lives[peer].household)
    }

    /// A door that opens: the first home with enough, from a place that changes with the day.
    fn giver_at_random(&self, world: &World, asker: usize) -> Option<usize> {
        let town = world.people[asker].town;
        let count = self.active_homes.len();
        let from = (self.day as usize * 31 + asker * 17) % count.max(1);
        (0..count.min(60))
            .map(|step| self.active_homes[(from + step) % count])
            .find(|&home| self.homes[home].town == town && self.can_give(home, asker))
    }

    /// What the day leaves: practice, and the story if it goes on.
    fn after_the_day(&mut self, world: &mut World, id: usize, way: usize, won: bool) {
        let rule = rules();
        let quick = rule.learn_genes * (i32::from(self.lives[id].genes[0]) - 128) / 128;
        let gain = if won { rule.learn_win } else { rule.learn_fail };
        self.improve(id, way, (gain + quick).max(1) as u16, FULL as u16);
        let totals = &mut self.survival.totals;
        totals.days += 1;
        totals.good_days += u64::from(won);
        totals.by_way[way] += 1;
        let wits = &mut self.survival.wits[id];
        wits.days = wits.days.saturating_add(1);
        if wits.days >= rule.tell_days && wits.told.is_none() {
            self.tell_seeking(world, id, way);
        }
    }
}

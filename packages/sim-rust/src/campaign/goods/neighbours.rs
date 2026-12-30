//! Bread for others: the neighbour who bakes best does it for those who can pay, at home and after
//! the fields. A home pays for the making alone; its grain is bought or given as it always was.
use super::*;
use std::collections::BTreeMap;

#[cfg(test)]
pub(super) mod tests;

/// What a home has others make this month. Stable order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    #[default]
    None,
    Flour,
    Bread,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct GoodHand {
    residents_each: u32,
    from_age: u32,
    to_age: u32,
    knows: u16,
    /// People served outside their own home.
    serves: usize,
    wage_share: u64,
    keep_bread_days: u64,
    friend_from: i8,
    enemy_from: i8,
    comfort: u8,
    energy: u8,
    begins: String,
    ends: String,
}

impl GoodHand {
    pub fn knows(&self) -> u16 {
        self.knows
    }

    pub fn valid(&self) -> bool {
        self.residents_each > 0 && self.wage_share > 0 && self.enemy_from < self.friend_from
    }
}

/// Totals over the game, by town and by product (flour, bread).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GoodsTotals {
    /// People served, counted once for each month.
    pub people: [[u64; 2]; MAX_TOWNS],
    pub coins: [[u64; 2]; MAX_TOWNS],
}

#[derive(Debug, Clone, Copy)]
struct Placed {
    order: Order,
    town: usize,
    /// Made in the town's own oven or mill, not by a neighbour.
    shop: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Neighbours {
    /// Ascending ids, by town.
    hands: [Vec<usize>; MAX_TOWNS],
    orders: BTreeMap<usize, Placed>,
    /// People of the homes that could pay for bread this month, served or not.
    pub asked: [u32; MAX_TOWNS],
    totals: GoodsTotals,
    /// The news of the first of all, by town.
    pub first: [Option<usize>; MAX_TOWNS],
}

impl Campaign {
    /// What a home has ordered this month. It ends if the home empties or leaves the town.
    pub fn order(&self, household: usize) -> Order {
        let home = &self.homes[household];
        let placed = self.goods.neighbours.orders.get(&household);
        placed
            .filter(|placed| placed.town == home.town && !home.members.is_empty())
            .map_or(Order::None, |placed| placed.order)
    }

    /// Whether a home's order of the month is made in the town's workshops.
    pub(super) fn bought_in_shop(&self, household: usize) -> bool {
        let placed = self.goods.neighbours.orders.get(&household);
        placed.is_some_and(|placed| placed.shop)
    }

    /// Those who bake for others at home, in ascending order.
    pub fn good_hands(&self, town: usize) -> &[usize] {
        &self.goods.neighbours.hands[town]
    }

    /// Coins a month for each person of a home that orders.
    pub fn making_price(&self, town: usize, order: Order) -> u64 {
        match order {
            Order::None => 0,
            Order::Flour => self.shop_price(town, WorkshopKind::Mill),
            Order::Bread => self.shop_price(town, WorkshopKind::Bakery).max(
                u64::from(self.working(town, WorkshopKind::Bakery).is_none())
                    * self.hand_price(town),
            ),
        }
    }

    fn shop_price(&self, town: usize, kind: WorkshopKind) -> u64 {
        let shop = self.working(town, kind);
        shop.map_or(0, |i| self.workshops(town)[i].price)
    }

    /// What the neighbour who bakes at home asks for a month of one person's bread.
    pub fn hand_price(&self, town: usize) -> u64 {
        let wage = self.goods.homes.day_wage[town];
        wage.div_ceil(rules().good_hand.wage_share).max(1)
    }

    /// Whoever goes to work in the town's oven bakes for nobody at home.
    pub(super) fn leave_the_street(&mut self, town: usize, person: usize) {
        self.goods.neighbours.hands[town].retain(|&id| id != person);
    }

    pub fn goods_totals(&self) -> GoodsTotals {
        self.goods.neighbours.totals
    }

    /// Weeks that a home's order leaves free in a year.
    pub(in super::super) fn ordered_weeks(&self, person: usize) -> u32 {
        let weeks = &rules().free_weeks;
        match self.order(self.lives[person].household) {
            Order::None => 0,
            Order::Flour => weeks.flour,
            Order::Bread => weeks.bread,
        }
    }

    /// The month's bakers and whom they serve.
    pub(super) fn monthly_orders(&mut self, world: &World) {
        self.goods.homes.fit(self.lives.len(), self.homes.len());
        for town in 0..self.town_count {
            self.choose_hands(world, town);
            self.take_orders(world, town);
        }
    }

    fn may_bake(&self, world: &World, town: usize, id: usize) -> bool {
        let rule = &rules().good_hand;
        let person = &world.people[id];
        person.died.is_none()
            && person.town == town
            && self.workplace(id).is_none()
            && self.goods.places[town].step >= GoodsStep::GoodHand
            && person.age(self.day / DAYS_PER_MONTH) < rule.to_age
    }

    fn choose_hands(&mut self, world: &World, town: usize) {
        let rule = &rules().good_hand;
        let old = std::mem::take(&mut self.goods.neighbours.hands[town]);
        let (mut hands, gone): (Vec<_>, Vec<_>) = old
            .into_iter()
            .partition(|&id| self.may_bake(world, town, id));
        for id in gone {
            self.tell_hand(world, town, id, false);
        }
        let places = (world.towns[town].population / rule.residents_each) as usize;
        if hands.len() < places && self.goods.places[town].step >= GoodsStep::GoodHand {
            let month = self.day / DAYS_PER_MONTH;
            let mut able: Vec<(u16, usize)> = world
                .living
                .iter()
                .copied()
                .filter(|&id| self.may_bake(world, town, id) && !hands.contains(&id))
                .filter(|&id| world.people[id].age(month) >= rule.from_age)
                .filter(|&id| self.seat(town).is_none_or(|seat| seat.ruler != id))
                .filter(|&id| self.has(self.lives[id].household, Thing::Oven))
                .map(|id| (self.skill_in(id, Skill::Baking), id))
                .filter(|&(knows, _)| knows >= rule.knows)
                .collect();
            able.sort_by_key(|&(knows, id)| (std::cmp::Reverse(knows), id));
            for (_, id) in able {
                // One to a home: the oven is one.
                let home = self.lives[id].household;
                if hands.len() == places {
                    break;
                }
                if hands
                    .iter()
                    .all(|&other| self.lives[other].household != home)
                {
                    hands.push(id);
                    self.tell_hand(world, town, id, true);
                }
            }
        }
        hands.sort_unstable();
        self.goods.neighbours.hands[town] = hands;
    }

    /// The death or the move that took somebody from their work this last month.
    pub(super) fn just_gone(&self, person: usize) -> Option<usize> {
        let history = self.lives[person].history.iter().rev().copied();
        history.into_iter().find(|&event| {
            let event = &self.events[event];
            event.day + DAYS_PER_MONTH >= self.day
                && matches!(event.kind, EventKind::Death | EventKind::Relocation)
        })
    }

    fn tell_hand(&mut self, world: &World, town: usize, id: usize, begins: bool) {
        let rule = &rules().good_hand;
        let line = if begins { &rule.begins } else { &rule.ends };
        let text = line
            .replace("{name}", &world.people[id].name(id))
            .replace("{town}", TOWN_NAMES[town]);
        // Begins with the oven they were given or built, if it was told; ends with a death or a
        // move of this month, or with what the town forgot. Age has no news behind it.
        let place = &self.goods.places[town];
        let cause = if begins {
            let own = self.lives[id].history.iter().rev().copied();
            let mut own = own.into_iter();
            let made = [EventKind::Goods, EventKind::Homemade];
            own.find(|&event| made.contains(&self.events[event].kind))
                .or(place.event)
        } else {
            self.just_gone(id)
                .or(place.event.filter(|_| place.step < GoodsStep::GoodHand))
        };
        let rival = self.rival_of(town, id).filter(|_| begins);
        let told = match rival {
            Some((boss, event)) => {
                let text = Self::rival_line()
                    .replace("{name}", &world.people[id].name(id))
                    .replace("{boss}", &world.people[boss].name(boss))
                    .replace("{town}", TOWN_NAMES[town]);
                self.event_add(EventKind::Goods, Some(town), &[id, boss], Some(event), text)
            }
            None => self.event_add(EventKind::Goods, Some(town), &[id], cause, text),
        };
        if begins {
            self.goods.neighbours.first[town].get_or_insert(told);
        }
    }

    /// Homes of the town in this month's order, each with how many they are and whether they can pay.
    fn take_orders(&mut self, world: &World, town: usize) {
        let homes = &self.homes;
        self.goods
            .neighbours
            .orders
            .retain(|&home, _| homes[home].town != town);
        self.goods.neighbours.asked[town] = 0;
        self.clear_counters(town);
        if self.goods.places[town].step < GoodsStep::GoodHand {
            return;
        }
        let here: Vec<usize> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&home| self.homes[home].town == town && !self.homes[home].members.is_empty())
            .collect();
        let count = here.len();
        let start = (self.day / DAYS_PER_MONTH) as usize;
        let price = self.hand_price(town);
        // Whoever can pay the cheaper of the two asks for bread.
        let least = self.making_price(town, Order::Bread).min(price);
        let keep = rules().good_hand.keep_bread_days;
        let mut makers: Vec<(usize, usize)> = self
            .good_hands(town)
            .iter()
            .map(|&id| (id, rules().good_hand.serves))
            .filter(|&(id, _)| self.has(self.lives[id].household, Thing::Oven))
            .collect();
        let bakes = |home: usize| {
            let hands = self.goods.neighbours.hands[town].iter();
            hands
                .into_iter()
                .any(|&id| self.lives[id].household == home)
        };
        let clients: Vec<usize> = (0..count)
            .map(|i| here[(i + start) % count])
            .filter(|&home| !bakes(home) && self.can_order(town, home, least, keep))
            .collect();
        for &home in &clients {
            self.goods.neighbours.asked[town] += self.homes[home].members.len() as u32;
        }
        // Which of those who bake are of the family of each.
        let ovens: Vec<usize> = makers
            .iter()
            .map(|&(id, _)| self.lives[id].household)
            .collect();
        let kin = self.kin_of(world, &ovens);
        // Relatives and friends of a neighbour who bakes go to them, the rest to the town's oven
        // while it has room, and then to whoever is left.
        let mut room = self.oven_room(town);
        for close in [true, false] {
            for &home in &clients {
                let people = self.homes[home].members.len();
                if self.goods.neighbours.orders.contains_key(&home) {
                    continue;
                }
                if !close && people <= room {
                    let coins = self.making_price(town, Order::Bread) * people as u64;
                    room -= people;
                    self.sell_making(town, WorkshopKind::Bakery, home, coins);
                    self.place_order(town, home, Order::Bread, coins, true);
                    continue;
                }
                let can_pay = self.can_order(town, home, price, keep);
                let found = makers.iter().position(|&(maker, room)| {
                    let feels = self.feeling(home, maker);
                    let near = kin
                        .binary_search(&(home, self.lives[maker].household))
                        .is_ok()
                        || feels.1 >= rules().good_hand.friend_from;
                    room >= people
                        && can_pay
                        && feels.0 > rules().good_hand.enemy_from
                        && (near || !close)
                });
                if let Some(found) = found {
                    makers[found].1 -= people;
                    let to = self.lives[makers[found].0].household;
                    transfer(&mut self.homes, home, to, price * people as u64);
                    self.place_order(town, home, Order::Bread, price * people as u64, false);
                }
            }
        }
        self.take_flour(town, &here);
    }

    /// Homes that bake for themselves can have the mill grind for them.
    fn take_flour(&mut self, town: usize, here: &[usize]) {
        if self.working(town, WorkshopKind::Mill).is_some() {
            let price = self.making_price(town, Order::Flour);
            let keep = rules().workshops.flour_keep_days();
            for &home in here {
                let people = self.homes[home].members.len() as u64;
                let free = self.order(home) == Order::None && self.bakes_in(home).is_some();
                if free && self.can_order(town, home, price, keep) {
                    self.sell_making(town, WorkshopKind::Mill, home, price * people);
                    self.place_order(town, home, Order::Flour, price * people, true);
                }
            }
        }
        self.pay_for_flour(town);
    }

    /// Whether a home that pays this keeps its bread money.
    fn can_order(&self, town: usize, home: usize, price: u64, days: u64) -> bool {
        let people = self.homes[home].members.len() as u64;
        let bread = u64::from(self.markets[town].price) * people;
        self.purse(home) >= price * people + bread * days
    }

    /// The worst and the best opinion that a home has of somebody.
    fn feeling(&self, home: usize, of: usize) -> (i8, i8) {
        let opinions = self.homes[home].members.iter().map(|&id| {
            let known = self.lives[id].opinions.iter().find(|one| one.0 == of);
            known.map_or(0, |one| one.1)
        });
        opinions.fold((0, 0), |(worst, best), value| {
            (worst.min(value), best.max(value))
        })
    }

    /// Notes a paid order and what it gives the home's table for the month.
    fn place_order(&mut self, town: usize, home: usize, order: Order, coins: u64, shop: bool) {
        let rule = &rules().good_hand;
        let people = self.homes[home].members.len() as u32;
        let table = &mut self.goods.homes.table[home];
        if order == Order::Flour {
            table.1 = rules().workshops.flour_energy().max(table.1);
        } else {
            *table = (rule.comfort, rule.energy);
            if self.bakes_in(home).is_none() {
                self.goods.homes.eaters[town] += people;
            }
        }
        let product = order as usize - 1;
        let totals = &mut self.goods.neighbours.totals;
        totals.people[town][product] += u64::from(people);
        totals.coins[town][product] += coins;
        self.goods
            .neighbours
            .orders
            .insert(home, Placed { order, town, shop });
    }
}

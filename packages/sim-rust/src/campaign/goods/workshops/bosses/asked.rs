//! What the followed life decides when it runs a workshop: its manner, what becomes of somebody who
//! is away, a bad month and a free place. Everybody else does at once what comes of their manner; so
//! does the followed life with what it has been asked lately or leaves to character. A month puts
//! these aside, and the evening shows them (`moments/shop.rs`).
use super::*;

/// What a card about a workshop is about. Stable order: that of `restDays`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShopMatter {
    Manner,
    Absence,
    Lean,
    Hire,
}

/// What somebody who runs a workshop is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super::super::super) struct ShopAsk {
    pub town: usize,
    pub kind: WorkshopKind,
    pub matter: ShopMatter,
    /// Whoever is away, would be sent home or was taken.
    pub other: Option<usize>,
    /// For a free place: whoever knows most, whoever costs least and whoever needs it most.
    pub picks: [usize; 3],
    /// What the month lacks, or what an absence was not paid.
    pub coins: u64,
}

/// Why a home puts no more coin in its workshop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super::super::super) enum HelpEnds {
    Coin,
    Months,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Asked {
    asks: Vec<ShopAsk>,
    /// The day each life was last asked about each matter.
    last: BTreeMap<(usize, ShopMatter), u32>,
    /// The manner somebody was given by the player, and since when.
    chosen: BTreeMap<usize, Style>,
}

impl Campaign {
    /// The manner the player chose for this life, while they hold its seat.
    pub(super) fn chosen_manner(&self, boss: usize) -> Option<Style> {
        let chosen = self.goods.shops.bosses.asked.chosen.get(&boss);
        chosen
            .copied()
            .filter(|_| self.is_asked(boss, MomentKind::Shop))
    }

    /// Whether somebody is to be asked about this now.
    fn asks_boss(&self, boss: usize, matter: ShopMatter) -> bool {
        let rest = bossing().rest_days[matter as usize];
        let last = self.goods.shops.bosses.asked.last.get(&(boss, matter));
        self.is_asked(boss, MomentKind::Shop) && last.is_none_or(|&day| self.day >= day + rest)
    }

    fn put_aside(&mut self, boss: usize, ask: ShopAsk) {
        let asked = &mut self.goods.shops.bosses.asked;
        asked.last.insert((boss, ask.matter), self.day);
        asked.asks.push(ask);
    }

    /// Asks whoever runs a workshop how they mean to, once in a while.
    pub(in super::super) fn ask_manner(&mut self, town: usize) {
        for index in 0..self.goods.shops.open[town].len() {
            let shop = &self.goods.shops.open[town][index];
            let kind = shop.kind;
            let Some(boss) = shop
                .boss
                .filter(|&id| self.asks_boss(id, ShopMatter::Manner))
            else {
                continue;
            };
            let ask = ShopAsk {
                town,
                kind,
                matter: ShopMatter::Manner,
                other: None,
                picks: [0; 3],
                coins: 0,
            };
            self.put_aside(boss, ask);
        }
    }

    pub(super) fn ask_absence(
        &mut self,
        world: &World,
        town: usize,
        index: usize,
        boss: usize,
        id: usize,
        missed: u32,
    ) -> bool {
        if !self.asks_boss(boss, ShopMatter::Absence) || world.people[id].died.is_some() {
            return false;
        }
        let shop = &self.goods.shops.open[town][index];
        let unpaid = 1_000 - bossing().absent_pay_permille[self.shop_manner(shop) as usize];
        let wage = self.goods.homes.day_wage[town] * u64::from(self.wage_permille(id)) / 1_000;
        let ask = ShopAsk {
            town,
            kind: shop.kind,
            matter: ShopMatter::Absence,
            other: Some(id),
            picks: [0; 3],
            coins: wage * u64::from(missed) * unpaid / 1_000,
        };
        self.put_aside(boss, ask);
        true
    }

    pub(super) fn ask_lean(
        &mut self,
        world: &World,
        town: usize,
        shop: &Workshop,
        boss: usize,
        coins: u64,
    ) -> bool {
        if !self.asks_boss(boss, ShopMatter::Lean) || world.people[boss].died.is_some() {
            return false;
        }
        let ask = ShopAsk {
            town,
            kind: shop.kind,
            matter: ShopMatter::Lean,
            other: self.last_come(world, town, shop),
            picks: [0; 3],
            coins,
        };
        self.put_aside(boss, ask);
        true
    }

    /// Somebody was taken as character would: whoever runs the workshop can say it should be another.
    pub(super) fn ask_hire(
        &mut self,
        world: &World,
        town: usize,
        shop: &Workshop,
        taken: usize,
        picks: [usize; 3],
    ) {
        let [best, cheap, poor] = picks;
        let Some(boss) = shop.boss.filter(|&id| world.people[id].died.is_none()) else {
            return;
        };
        let choice = best != cheap && cheap != poor && best != poor;
        if choice && self.asks_boss(boss, ShopMatter::Hire) {
            let ask = ShopAsk {
                town,
                kind: shop.kind,
                matter: ShopMatter::Hire,
                other: Some(taken),
                picks,
                coins: 0,
            };
            self.put_aside(boss, ask);
        }
    }

    /// What the month put aside, once.
    pub(in super::super::super::super) fn take_shop_asks(&mut self) -> Vec<ShopAsk> {
        std::mem::take(&mut self.goods.shops.bosses.asked.asks)
    }

    fn shop_index(&self, ask: &ShopAsk) -> Option<usize> {
        let mut shops = self.goods.shops.open[ask.town].iter();
        shops.position(|shop| shop.kind == ask.kind)
    }

    /// Whether this can still be decided by them.
    pub(in super::super::super::super) fn shop_ask_stands(
        &self,
        world: &World,
        person: usize,
        ask: &ShopAsk,
    ) -> bool {
        let Some(index) = self.shop_index(ask) else {
            return false;
        };
        let shop = &self.goods.shops.open[ask.town][index];
        let here = |id: usize| world.people[id].died.is_none() && world.people[id].town == ask.town;
        let works = |id: usize| here(id) && shop.workers.contains(&id);
        shop.boss == Some(person)
            && here(person)
            && match ask.matter {
                ShopMatter::Manner | ShopMatter::Lean => true,
                ShopMatter::Absence => ask
                    .other
                    .is_some_and(|id| works(id) && self.absence(id).is_some()),
                ShopMatter::Hire => {
                    ask.other.is_some_and(works)
                        && ask.picks.into_iter().all(|id| {
                            here(id) && (ask.other == Some(id) || self.workplace(id).is_none())
                        })
                }
            }
    }

    /// The option character takes: the kind, the even and the hard; for a place, the one taken.
    pub(in super::super::super::super) fn usual_shop(&self, person: usize, ask: &ShopAsk) -> usize {
        match (ask.matter, ask.other) {
            (ShopMatter::Hire, taken) => {
                let mut picks = ask.picks.iter();
                picks.position(|&id| Some(id) == taken).unwrap_or(0)
            }
            (ShopMatter::Absence, Some(id)) => 2 - self.manner_with(person, Some(id)) as usize,
            _ => 2 - self.manner_with(person, None) as usize,
        }
    }

    /// Why the home of whoever runs a workshop cannot put in what it lacks, if it cannot.
    pub(in super::super::super::super) fn help_ends(&self, ask: &ShopAsk) -> Option<HelpEnds> {
        let index = self.shop_index(ask)?;
        let shop = &self.goods.shops.open[ask.town][index];
        let home = self.shop_family(shop).filter(|_| self.runs_their_own(shop));
        if shop.covered >= bossing().cover_months {
            Some(HelpEnds::Months)
        } else if home.is_none_or(|home| self.spare_coins(home) < ask.coins) {
            Some(HelpEnds::Coin)
        } else {
            None
        }
    }

    /// By the evening, whoever a bad month would send home may be another.
    pub(in super::super::super::super) fn who_would_go(
        &self,
        world: &World,
        ask: &ShopAsk,
    ) -> Option<usize> {
        let shop = &self.goods.shops.open[ask.town][self.shop_index(ask)?];
        self.last_come(world, ask.town, shop)
    }

    /// Nobody can be asked about a bad month any more: it counts as one.
    pub(in super::super::super::super) fn count_bad_month(&mut self, ask: &ShopAsk) {
        if let Some(index) = self.shop_index(ask) {
            self.goods.shops.open[ask.town][index].bad_months += 1;
        }
    }

    /// Whether the till can pay what an absence was not paid.
    pub(in super::super::super::super) fn till_holds(&self, ask: &ShopAsk) -> bool {
        self.shop_index(ask)
            .is_some_and(|index| self.goods.shops.open[ask.town][index].till >= ask.coins)
    }

    /// Does what whoever runs a workshop decided.
    pub(in super::super::super::super) fn run_shop(
        &mut self,
        world: &World,
        person: usize,
        ask: &ShopAsk,
        option: usize,
        chosen: bool,
    ) {
        let Some(index) = self.shop_index(ask) else {
            return;
        };
        let town = ask.town;
        match (ask.matter, option, ask.other) {
            (ShopMatter::Manner, _, _) => {
                if chosen {
                    let manner = [Style::Kind, Style::Even, Style::Hard][option];
                    self.goods.shops.bosses.asked.chosen.insert(person, manner);
                    self.price_shops(town);
                }
            }
            (ShopMatter::Absence, 0, Some(id)) => {
                let shop = &mut self.goods.shops.open[town][index];
                let coins = ask.coins.min(shop.till);
                shop.till -= coins;
                let home = self.lives[id].household;
                self.homes[home].coins += coins;
                self.goods.shops.bosses.totals.kept += 1;
                self.thank_for_the_place(world, town, index, person, id);
            }
            (ShopMatter::Absence, 1, Some(id)) => {
                self.goods.shops.bosses.totals.kept += 1;
                self.move_opinion(id, person, bossing().kept / 2);
            }
            (ShopMatter::Absence, _, Some(id)) => {
                self.replace_absent(world, town, index, id);
                self.staff_shops(world, town);
            }
            (ShopMatter::Lean, 0, _) => {
                let mut shops = std::mem::take(&mut self.goods.shops.open[town]);
                let shop = &mut shops[index];
                shop.bad_months += u8::from(!self.cover(world, town, shop, ask.coins));
                self.goods.shops.open[town] = shops;
            }
            (ShopMatter::Lean, _, _) => {
                self.goods.shops.open[town][index].bad_months += 1;
                if option == 2 {
                    self.send_home(world, town, index);
                    self.staff_shops(world, town);
                }
            }
            (ShopMatter::Hire, _, Some(taken)) => {
                let id = ask.picks[option];
                if id != taken {
                    self.swap_worker(town, index, taken, id);
                }
            }
            _ => {}
        }
    }

    /// Another person gets the place, on the day it was given.
    fn swap_worker(&mut self, town: usize, index: usize, out: usize, id: usize) {
        let shops = &mut self.goods.shops;
        let shop = &mut shops.open[town][index];
        for worker in &mut shop.workers {
            if *worker == out {
                *worker = id;
            }
        }
        if let Some(place) = shops.staff.remove(&out) {
            shops.staff.insert(id, place);
        }
        self.leave_the_street(town, id);
    }
}

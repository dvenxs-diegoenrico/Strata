//! Workshops as things somebody owns (option `bosses`, `goods/workshops/bosses.rs`): the record that
//! says whose one is, and the coin that goes between its till and its owners.
use super::*;

impl Campaign {
    /// A workshop opens: the town's, until somebody buys it.
    pub(in super::super) fn own_shop(
        &mut self,
        town: usize,
        kind: WorkshopKind,
        event: usize,
    ) -> usize {
        let tile = self.terrain.towns[town].tile;
        let mut shop = Holding::new(HoldingKind::Workshop(kind), town, tile);
        shop.parts = vec![Part {
            owner: Owner::Town(town),
            permille: 1_000,
        }];
        shop.tell(event);
        self.holdings.all.push(shop);
        self.holdings.all.len() - 1
    }

    /// It closed for good: its record stays, for its history.
    pub(in super::super) fn lose_shop(&mut self, holding: usize, event: usize) {
        self.holdings.offers.remove(&holding);
        let thing = &mut self.holdings.all[holding];
        thing.gone = true;
        thing.tell(event);
    }

    /// Coin that a till can spare, to each owner by their part. Returns what families got.
    pub(in super::super) fn pay_shop_owners(&mut self, holding: usize, coins: u64) -> u64 {
        let month = (self.day / DAYS_PER_MONTH % 12) as usize;
        let thing = &self.holdings.all[holding];
        let (parts, town) = (thing.parts.clone(), thing.town);
        let (mut left, mut families) = (coins, 0);
        for (n, part) in parts.iter().enumerate() {
            let share = if n + 1 == parts.len() {
                left
            } else {
                coins * u64::from(part.permille) / 1_000
            };
            left -= share;
            match self.payee(part.owner) {
                Some(home) => {
                    self.homes[home].coins += share;
                    self.note_takings(home, month, share as i64);
                    families += share;
                }
                None => self.treasury[town] += share,
            }
        }
        let thing = &mut self.holdings.all[holding];
        thing.earned[month] += coins as u32;
        thing.paid[month] += coins as u32;
        families
    }

    /// Writes down what a household put into a workshop of theirs.
    pub(in super::super) fn note_shop_cost(&mut self, home: usize, coins: u64) {
        let month = (self.day / DAYS_PER_MONTH % 12) as usize;
        self.note_takings(home, month, -(coins as i64));
    }

    /// What a household could spend without going short of bread.
    pub(in super::super) fn spare_coins(&self, home: usize) -> u64 {
        self.beyond_bread_in(home, self.purse(home))
    }

    /// The living people who own a part of something, the largest first.
    pub(in super::super) fn owners_of(&self, holding: usize) -> Vec<usize> {
        let parts = self.holdings.all[holding].parts.iter();
        parts
            .filter_map(|part| match part.owner {
                Owner::Person(id) if self.lives[id].death.is_none() => Some(id),
                _ => None,
            })
            .collect()
    }

    /// The household of whoever decides about something, unless it is a town's.
    pub(in super::super) fn landlord_home(&self, holding: usize) -> Option<usize> {
        self.landlord(holding).map(|id| self.lives[id].household)
    }

    /// The place of something a town has open among the holdings.
    pub fn shop_holding(&self, town: usize, kind: WorkshopKind) -> Option<usize> {
        let mut shops = self.workshops(town).iter();
        shops.find(|shop| shop.kind == kind)?.holding
    }

    /// What a workshop left its owners each month of the last twelve, or since it opened.
    pub(super) fn shop_month(&self, holding: usize) -> u64 {
        let thing = &self.holdings.all[holding];
        let since = thing.history.first().map_or(0, |&e| self.events[e].day);
        let months = ((self.day - since) / DAYS_PER_MONTH).clamp(1, 12);
        thing.year() / u64::from(months)
    }

    /// Whether twelve months have gone by since it opened.
    pub(super) fn shop_has_a_year(&self, holding: usize) -> bool {
        let thing = &self.holdings.all[holding];
        let since = thing.history.first().map_or(0, |&e| self.events[e].day);
        self.day >= since + DAYS_PER_YEAR
    }
}

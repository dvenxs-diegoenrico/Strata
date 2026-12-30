//! Fish with an owner (`campaign/fish_trade`): whose each landing is, who bought of whom.
//!
//! The game says what each boat landed and every sale of the day: seller, buyer, amount, coins
//! and whether it was at the landing or at a stall. Here the hour is chosen, and who of a home
//! goes for it. A sale is shown only when both can be there; none is made up.
use super::build::{Day, Wish};
use super::facts::Who;
use super::goods::Errand;
use super::plan::{Door, Plan};
use super::rules::rules;
use super::{Because, Doing, Good, Place};
use crate::campaign::{Buyer, FishPlace};

impl Plan<'_> {
    /// What each home bought today, for whoever of it goes on its errands.
    pub(super) fn fish_errands(&mut self) {
        let town = self.town;
        for deal in town.campaign.fish_deals(town.town) {
            let Buyer::Home(home) = deal.buyer else {
                continue;
            };
            let stall = match deal.place {
                FishPlace::Stall(keeper) => Some(keeper),
                FishPlace::Landing => None,
            };
            let Some(who) = self.fetcher(home).map(|who| who.id) else {
                continue;
            };
            self.errands.entry(who).or_default().push(Errand::BuyFish {
                seller: deal.seller,
                stall,
                tenths: deal.tenths,
                coins: deal.coins,
            });
        }
    }

    /// Fish for coin, from one hand to the other and back.
    fn sale(
        &mut self,
        minute: u16,
        (seller, buyer): (usize, usize),
        place: Place,
        (tenths, coins): (u32, u64),
        source: Option<usize>,
    ) -> usize {
        let coins = Some(u32::try_from(coins).unwrap_or(u32::MAX));
        let fish = self.hand(
            minute,
            Good::Fish,
            (seller, buyer),
            place,
            Some(tenths),
            source,
        );
        self.hand(minute, Good::Coin, (buyer, seller), place, coins, None);
        fish
    }

    /// Goes for the fish their home bought: to the landing while the boats are in, or to the
    /// stall once its keeper is back from there with it. Says whether they carry it home.
    pub(super) fn buy_fish(
        &mut self,
        day: &mut Day,
        who: &Who,
        (by, done): (u16, bool),
        (seller, stall, tenths, coins): (usize, Option<usize>, u32, u64),
    ) -> bool {
        let rule = rules().hours;
        let Some(keeper) = stall else {
            if !self.goods.parts.contains_key(&seller) {
                return false;
            }
            let from = rule.landing + 25;
            let until = (rule.landing + rule.landed).min(by);
            if self.goods.parts.contains_key(&who.id) {
                // A boat themselves: at the landing anyway, they buy of the next boat along.
                self.sale(
                    from + 5,
                    (seller, who.id),
                    Place::Dock,
                    (tenths, coins),
                    None,
                );
                return false;
            }
            let wish = Wish::new(Place::Dock, from, until, Doing::Buy, Because::Meal).least(3);
            let Some((from, _)) = day.then(self.ground, wish) else {
                return false;
            };
            self.sale(
                from + 1,
                (seller, who.id),
                Place::Dock,
                (tenths, coins),
                None,
            );
            return true;
        };
        // Not before the stall has it.
        let Some(&(stock, back)) = self.goods.fish_stock.get(&keeper) else {
            return false;
        };
        let place = Place::Stall(keeper);
        // Whoever has the day to themselves waits for it past noon if they must.
        let by = if !done && !who.paid {
            by.max(back + 2 + rule.call)
        } else {
            by
        };
        let (from, _) = self.errand_hours(day, place, by, done);
        let from = from.max(back + 2);
        let wish = Wish::new(
            place,
            from,
            by.min(from + rule.call),
            Doing::Buy,
            Because::Meal,
        );
        let Door::In { from, keeper, .. } = self.enter(day, wish.least(rule.call / 2)) else {
            return false;
        };
        self.sale(
            from + 1,
            (keeper, who.id),
            place,
            (tenths, coins),
            Some(stock),
        );
        true
    }

    /// A stallholder goes down to the landing for the fish the game says they bought of the
    /// boats, and the stall is shut meanwhile.
    pub(super) fn fish_for_the_stall(&mut self, day: &mut Day, who: &Who) {
        let town = self.town;
        let rule = rules().hours;
        let bought: Vec<_> = town
            .campaign
            .fish_deals(town.town)
            .iter()
            .filter(|deal| deal.buyer == Buyer::Stall(who.id))
            .filter(|deal| self.goods.parts.contains_key(&deal.seller))
            .copied()
            .collect();
        if bought.is_empty() {
            return;
        }
        let stall = Place::Stall(who.id);
        let at = day.stops.len() - 1;
        let from = rule.landing + 8;
        let until = from + rule.call;
        let wish = Wish::new(Place::Dock, from, until, Doing::Buy, Because::Keeps(stall));
        let Some(at) = day.leave(self.ground, at, wish) else {
            return;
        };
        let Some(back) = day.stops.get(at + 1).map(|stop| stop.from) else {
            return;
        };
        for (turn, deal) in bought.iter().enumerate() {
            // Each stallholder in turn along the quay.
            let minute = (from + 1 + (who.id % 6) as u16 * 2 + turn as u16).min(until - 1);
            let ends = (deal.seller, who.id);
            let fish = self.sale(minute, ends, Place::Dock, (deal.tenths, deal.coins), None);
            self.goods.fish_stock.entry(who.id).or_insert((fish, back));
        }
    }
}

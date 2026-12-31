//! Fish with an owner (`campaign/fish_trade`): whose each landing is, who bought of whom.
//!
//! The game says what each boat landed and every sale of the day: seller, buyer, amount, coins
//! and whether it was at the landing or at a stall. Here the hour is chosen, and who of a home
//! goes for it, and that a boat carries up to the plaza what the stalls bought of it (the game
//! only says that they bought it of that boat). A sale is shown only when both can be there;
//! none is made up.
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
    /// stall once the boat has brought it up. Says whether they carry it home.
    pub(super) fn buy_fish(
        &mut self,
        day: &mut Day,
        who: &Who,
        (by, done): (u16, bool),
        (seller, stall, tenths, coins): (usize, Option<usize>, u32, u64),
    ) -> bool {
        let rule = rules().hours;
        let Some(keeper) = stall else {
            // A boat does not leave its own landing to buy of the next one: not shown.
            if !self.goods.parts.contains_key(&seller) || self.goods.parts.contains_key(&who.id) {
                return false;
            }
            let from = rule.landing + 25;
            let until = (rule.landing + rule.landed).min(by);
            let wish = Wish::new(Place::Dock, from, until, Doing::Buy, Because::Meal).least(3);
            let mut tried = day.clone();
            let Some((from, _)) = tried.then(self.ground, wish) else {
                return false;
            };
            // Only if the boat is at the landing then: it was picked in the morning, and the day
            // may have taken it elsewhere (ill by evening, a burial, another calling).
            let there = match self.days.get(&seller) {
                Some(boat) => boat.stops.iter().any(|stop| {
                    stop.place == Place::Dock && stop.from <= from + 1 && from + 1 < stop.until
                }),
                None => self.town.get(seller).is_some_and(|boat| self.at_sea(boat)),
            };
            if !there {
                return false;
            }
            *day = tried;
            let ends = (seller, who.id);
            self.sale(from + 1, ends, Place::Dock, (tenths, coins), None);
            return true;
        };
        // Not before the stall has it, nor more than has reached it: drawn from the deliveries
        // that still stand (a boat's day can be turned away after it was laid), earliest first.
        let place = Place::Stall(keeper);
        let stock = self
            .goods
            .fish_stock
            .get(&keeper)
            .cloned()
            .unwrap_or_default();
        let (mut need, mut back, mut most, mut source) = (tenths, 0, 0, None);
        let mut drawn = Vec::new();
        for (at, &(hand, minute, left)) in stock.iter().enumerate() {
            if need == 0 {
                break;
            }
            let delivery = self.handovers[hand];
            let stands = self.days.get(&delivery.from).is_some_and(|boat| {
                boat.stops.iter().any(|stop| {
                    stop.place == place
                        && stop.from <= delivery.minute
                        && delivery.minute < stop.until
                })
            });
            if left == 0 || !stands {
                continue;
            }
            let take = left.min(need);
            need -= take;
            back = back.max(minute);
            drawn.push((at, take));
            if take > most {
                (most, source) = (take, Some(hand));
            }
        }
        if need > 0 {
            return false;
        }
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
        if let Some(stock) = self.goods.fish_stock.get_mut(&keeper) {
            for (at, take) in drawn {
                stock[at].2 -= take;
            }
        }
        self.sale(from + 1, (keeper, who.id), place, (tenths, coins), source);
        true
    }

    /// A boat carries up to the plaza the fish the game says the stalls bought of it, once the
    /// landing is over: stall by stall, fish for coin. Says whether it went.
    pub(super) fn fish_to_the_stalls(&mut self, day: &mut Day, who: &Who, why: Because) -> bool {
        let town = self.town;
        if !self.goods.owned {
            return false;
        }
        let sold: Vec<_> = town
            .campaign
            .fish_deals(town.town)
            .iter()
            .filter(|deal| deal.seller == who.id)
            .filter_map(|deal| match deal.buyer {
                Buyer::Stall(keeper) => Some((keeper, deal.tenths, deal.coins)),
                // (Whoever came from another town for it carries it away themselves.)
                Buyer::Home(_) | Buyer::Visitor(_) => None,
            })
            .collect();
        let mut went = false;
        for (keeper, tenths, coins) in sold {
            let stall = Place::Stall(keeper);
            // Only to a stall that is set up and open when they get there.
            let at = day.after(self.ground, stall);
            let open = |hours: &super::Opening| hours.from <= at && at + 6 <= hours.until;
            if !self.hours(stall).iter().any(open) {
                continue;
            }
            let wish = Wish::new(stall, at, at + 6, Doing::Carry, why).carrying(Good::Fish);
            let Some((from, _)) = day.then(self.ground, wish.with(keeper).least(3)) else {
                continue;
            };
            let fish = self.sale(from + 1, (who.id, keeper), stall, (tenths, coins), None);
            let stock = self.goods.fish_stock.entry(keeper).or_default();
            stock.push((fish, from + 2, tenths));
            stock.sort_by_key(|&(_, minute, _)| minute);
            went = true;
        }
        went
    }
}

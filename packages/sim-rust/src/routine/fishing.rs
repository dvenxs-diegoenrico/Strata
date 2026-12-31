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
use super::{Because, Doing, Good, Place, DAY_MINUTES};
use crate::campaign::{Buyer, FishPlace, FishTrip};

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
            // (What the stallholder brought by road last night is there from the first hour.)
            let stands = hand.is_none_or(|hand| {
                let delivery = self.handovers[hand];
                self.days.get(&delivery.from).is_some_and(|boat| {
                    boat.stops.iter().any(|stop| {
                        let then = stop.from <= delivery.minute && delivery.minute < stop.until;
                        stop.place == place && then
                    })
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
                (most, source) = (take, hand);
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
            stock.push((Some(fish), from + 2, tenths));
            stock.sort_by_key(|&(_, minute, _)| minute);
            went = true;
        }
        went
    }

    /// The trip for fish the game says this stallholder of the town made today (`fish_road`).
    pub(super) fn road_trip(&self, who: usize) -> Option<FishTrip> {
        let trips = self.town.campaign.fish_trips(self.town.town);
        trips.iter().copied().find(|trip| trip.carrier == who)
    }

    /// A day on the road: out early for another town's landing, back by evening with what they
    /// bought there, which they sell tomorrow.
    pub(super) fn road_day(&mut self, who: &Who, trip: FishTrip) -> Day {
        let rule = rules().hours;
        let home = self.home(who);
        let [out, back] = rule.road;
        let road = Place::Road {
            from: trip.town,
            to: trip.to,
        };
        let why = Because::FishRoad {
            home: trip.town,
            landing: trip.to,
        };
        let walk = self.walk(home, road);
        let mut day = self.rise(who, out.saturating_sub(walk + rule.meal).max(120));
        day.then(
            self.ground,
            Wish::new(road, out, back, Doing::Carry, why).least(120),
        );
        // Home with it: it waits there for tomorrow's stall.
        let at = day.after(self.ground, home);
        let load = Wish::new(home, at, at + 15, Doing::Carry, why).least(5);
        let load = match trip.tenths {
            0 => load,
            _ => load.carrying(Good::Fish),
        };
        day.then(self.ground, load);
        self.retire(day, who, self.town.frame.bed)
    }

    /// Stallholders of other towns who came to this landing today (`fish_road`): each is seen
    /// coming off the road while the boats are in, buying of the boats the game names, and
    /// leaving with it. Laid last, when every boat's day is settled. Only whoever their own
    /// town's day has on the road: alive that evening, still living there, not ill nor mourning.
    pub(super) fn receive_visitors(&mut self) {
        let (world, campaign) = (self.town.world, self.town.campaign);
        let town = self.town.town;
        let rule = rules();
        let mut trips: Vec<FishTrip> = (0..world.town_count())
            .filter(|&other| other != town)
            .flat_map(|other| campaign.fish_trips(other).iter().copied())
            .filter(|trip| trip.to == town)
            .collect();
        trips.sort_unstable_by_key(|trip| trip.carrier);
        for trip in trips {
            let carrier = trip.carrier;
            let there = world
                .try_person(carrier)
                .is_some_and(|person| person.died.is_none() && person.town == trip.town);
            let well = campaign.life(carrier).is_some_and(|life| {
                let lives_there = campaign.household(life.household);
                life.condition.is_none() && lives_there.is_some_and(|home| home.town == trip.town)
            });
            let mourns = campaign
                .mourning(carrier)
                .and_then(|death| campaign.event(death))
                .is_some_and(|death| death.day + rule.limits.mourn_days > self.town.day);
            if !there || !well || mourns || self.town.get(carrier).is_some() {
                continue;
            }
            let why = Because::FishRoad {
                home: trip.town,
                landing: town,
            };
            // (The same road in and out: the one between their town and this one.)
            let road = Place::Road {
                from: trip.town,
                to: town,
            };
            let mut day = Day::at(road, Doing::Carry, why);
            let walk = self.walk(road, Place::Dock);
            let at = rule.hours.landing + 25;
            day.stops[0].until = at.saturating_sub(walk);
            let stay = Wish::new(Place::Dock, at, at + 20, Doing::Buy, why).least(10);
            let Some((from_minute, until)) = day.then(self.ground, stay) else {
                continue;
            };
            // Only of the boats that are at the landing then.
            let sales: Vec<(usize, u32, u64)> = campaign
                .fish_deals(town)
                .iter()
                .filter(|deal| deal.buyer == Buyer::Visitor(carrier))
                .map(|deal| (deal.seller, deal.tenths, deal.coins))
                .collect();
            let mut carried = false;
            for (nth, (boat, tenths, coins)) in sales.into_iter().enumerate() {
                let minute = (from_minute + 1 + nth as u16 * 2).min(until - 1);
                let there = self.days.get(&boat).is_some_and(|day| {
                    day.stops.iter().any(|stop| {
                        stop.place == Place::Dock && stop.from <= minute && minute < stop.until
                    })
                });
                if there {
                    self.sale(minute, (boat, carrier), Place::Dock, (tenths, coins), None);
                    carried = true;
                }
            }
            let leave = day.after(self.ground, road);
            let away = Wish::new(road, leave, DAY_MINUTES, Doing::Carry, why).least(1);
            let away = match carried {
                true => away.carrying(Good::Fish),
                false => away,
            };
            let day = day.night(self.ground, away);
            self.days.insert(carrier, day);
        }
    }
}

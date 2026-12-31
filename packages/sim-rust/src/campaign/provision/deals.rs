//! The deals: who sells, at what price, who pays for it, and what the two towns remember.
use super::super::shipping::SeaCargo;
use super::*;

/// What a town has put together to pay for grain, taken in this order.
#[derive(Default)]
struct Purse {
    treasury: u64,
    firm: u64,
    /// Coins of each of the rich who pay: by levy, or as alms.
    rich: Vec<(usize, u64)>,
    alms: bool,
}

/// One town's terms for another.
struct Offer {
    seller: usize,
    grain: u32,
    /// Price of a ration, per thousand, tariff and greed included.
    asks: u64,
}

impl Campaign {
    /// Every fortnight, before the week's prices: the towns short of grain look for it.
    pub(in super::super) fn provide(&mut self, world: &mut World) {
        if !self.provision.on {
            return;
        }
        for town in 0..self.town_count {
            if world.towns[town].population > 0 {
                self.buy_grain(world, town);
            }
        }
    }

    pub(in super::super) fn provision_day(&mut self, world: &mut World) {
        if self.day.is_multiple_of(rules().every_days) {
            self.provide(world);
        }
    }

    /// What `seller` asks `buyer` for a ration, per thousand of its market price.
    pub(super) fn asking_permille(&self, world: &World, seller: usize, buyer: usize) -> u64 {
        let policy = &rules().groups[self.ruling_group(world, seller)];
        let greed = self.seat(seller).map_or(0, |seat| {
            self.greed(seat.ruler).saturating_sub(50) * rules().greed_permille
        });
        let tariff = if self.has_pact(seller, buyer) {
            0
        } else {
            self.statute(seller, council::TARIFF).unwrap_or(0)
        };
        policy.sell_permille + greed + tariff
    }

    /// The towns with grain above what they keep, cheapest first. War closes the way.
    fn offers(&self, world: &World, buyer: usize) -> Vec<Offer> {
        let mut offers: Vec<Offer> = (0..self.town_count)
            .filter(|&seller| seller != buyer && !self.at_war(seller, buyer))
            .filter(|&seller| {
                self.town_island[seller] == self.town_island[buyer]
                    || self
                        .sea_days(seller, buyer)
                        .is_some_and(|days| self.day + days <= self.end_day)
            })
            .filter_map(|seller| {
                let policy = self.grain_policy(world, seller)?;
                let keep = world.towns[seller].population * GRAIN_PER_DAY * policy.keep_days;
                let grain = self.markets[seller].grain.saturating_sub(keep);
                let price = u64::from(self.markets[seller].price);
                (grain > 0).then(|| Offer {
                    seller,
                    grain,
                    asks: price * self.asking_permille(world, seller, buyer),
                })
            })
            .collect();
        offers.sort_by_key(|offer| (offer.asks, offer.seller));
        offers
    }

    /// What the town's policy lets it spend on grain now.
    fn town_purse(&self, group: usize, town: usize) -> Purse {
        let policy = &rules().groups[group];
        let share = policy.levy_permille + policy.gift_permille;
        let line = if share > 0 {
            self.rich_home_line(town)
        } else {
            u64::MAX
        };
        let alms = policy.levy_permille == 0;
        let pays = |&home: &usize| {
            self.homes[home].town == town
                && self.means(home) >= line
                && (!alms
                    || self
                        .head(home)
                        .is_some_and(|id| self.lives[id].values[FAITH] >= rules().faith_from))
        };
        let rich = self.active_homes.iter().copied().filter(pays);
        Purse {
            treasury: self.treasury[town] * policy.treasury_permille / 1_000,
            firm: self.markets[town].firm * policy.firm_permille / 1_000,
            rich: rich
                .map(|home| (home, self.purse(home) * share / 1_000))
                .collect(),
            alms,
        }
    }

    fn buy_grain(&mut self, world: &mut World, town: usize) {
        let Some(policy) = self.grain_policy(world, town) else {
            return;
        };
        let coming = self.grain_in_transit()[town];
        let days = self.days_of_grain(world, town, coming);
        if days >= policy.act_below {
            return;
        }
        let rule = rules();
        let daily = world.towns[town].population * GRAIN_PER_DAY;
        let room = self
            .granary_cap(&world.towns[town])
            .saturating_sub(self.markets[town].grain + coming);
        let mut need = (daily * policy.fill_to)
            .saturating_sub(self.markets[town].grain + coming)
            .min(room);
        let hungry = days < rule.hungry_days;
        if !hungry && self.purse_short(world, town) {
            return;
        }
        let mut purse: Option<Purse> = None;
        let offers = self.offers(world, town);
        let mut helped = false;
        for offer in &offers {
            if need == 0 {
                break;
            }
            let seller = offer.seller;
            let terms = &rule.groups[self.ruling_group(world, seller)];
            let mut free = 0;
            if hungry {
                free = (daily * terms.charity_days).min(need).min(offer.grain);
            }
            // What is not given is bought: with coin, and on trust among friends.
            let wanted = u64::from((need - free).min(offer.grain - free));
            let unit = UNITS_PER_PRICE * 1_000;
            let cost = (wanted * offer.asks).div_ceil(unit);
            let purse = purse.get_or_insert_with(|| self.town_purse(policy.group, town));
            let paid = self.collect(purse, town, cost);
            let trust = self.trusts(terms, seller, town, daily, offer.asks);
            let owed = trust.min(cost - paid);
            let bought = if paid + owed == cost {
                wanted
            } else {
                (paid + owed) * unit / offer.asks.max(1)
            } as u32;
            self.markets[seller].firm += paid;
            if owed > 0 {
                self.towns_owe(town, seller, owed);
            }
            if free + bought == 0 {
                continue;
            }
            helped = true;
            need -= free + bought;
            let totals = &mut self.provision.totals;
            totals.deals += 1;
            totals.bought += u64::from(bought);
            totals.given += u64::from(free);
            totals.on_trust += owed;
            if free > 0 {
                self.change_relation(town, seller, rule.gratitude);
            }
            self.deliver(world, seller, town, free, bought, paid, owed);
        }
        if hungry && !helped {
            // The hungry remember who had a full granary and closed it.
            for seller in 0..self.town_count {
                if seller != town
                    && !self.at_war(seller, town)
                    && self.days_of_grain(world, seller, 0) >= policy.fill_to
                {
                    self.provision.totals.refusals += 1;
                    self.change_relation(town, seller, -rule.refused);
                }
            }
        }
    }

    /// Takes up to `cost` coins out of the purse; returns how many.
    fn collect(&mut self, purse: &mut Purse, town: usize, cost: u64) -> u64 {
        let mut left = cost;
        let from = left.min(purse.treasury);
        self.treasury[town] -= from;
        purse.treasury -= from;
        left -= from;
        let business = left.min(purse.firm);
        self.markets[town].firm -= business;
        purse.firm -= business;
        left -= business;
        // Each of the rich pays the same part of their share.
        let whole: u64 = purse.rich.iter().map(|&(_, share)| share).sum();
        let part = left.min(whole);
        let mut given = 0;
        if part > 0 {
            for (home, share) in &mut purse.rich {
                let take = (*share * part).div_ceil(whole).min(part - given);
                let take = take.min(self.homes[*home].coins);
                self.homes[*home].coins -= take;
                *share -= take;
                given += take;
            }
        }
        let totals = &mut self.provision.totals;
        totals.from_treasury += from;
        totals.from_firm += business;
        *if purse.alms {
            &mut totals.alms
        } else {
            &mut totals.levied
        } += given;
        from + business + given
    }

    /// Coins `seller` would still let `buyer` owe.
    fn trusts(&self, terms: &Group, seller: usize, buyer: usize, daily: u32, asks: u64) -> u64 {
        if self.relation(seller, buyer) < terms.trust_from && !self.has_pact(seller, buyer) {
            return 0;
        }
        let limit = u64::from(daily * terms.trust_days) * asks / (UNITS_PER_PRICE * 1_000);
        let debts = self.provision.debts.iter();
        let owed: u64 = debts
            .filter(|debt| debt.debtor == buyer && debt.creditor == seller)
            .map(|debt| debt.owed)
            .sum();
        limit.saturating_sub(owed)
    }

    fn towns_owe(&mut self, debtor: usize, creditor: usize, owed: u64) {
        self.provision.debts.push(TownDebt {
            debtor,
            creditor,
            owed,
            due: self.day + rules().debt_months * DAYS_PER_MONTH,
        });
    }

    fn change_relation(&mut self, of: usize, with: usize, change: i32) {
        let relation = &mut self.relations[of][with];
        *relation = (*relation + change).clamp(-1_000, 1_000);
    }

    /// Moves the grain, by cart or by ship, and tells the deal.
    #[allow(clippy::too_many_arguments)]
    fn deliver(
        &mut self,
        world: &mut World,
        from: usize,
        to: usize,
        free: u32,
        bought: u32,
        paid: u64,
        owed: u64,
    ) {
        let grain = free + bought;
        self.markets[from].grain -= grain;
        self.markets[from].month.sent += grain;
        self.note_sailing(from, to);
        let mut terms = Vec::new();
        if free > 0 {
            terms.push(format!("{free} de limosna"));
        }
        if paid > 0 {
            terms.push(format!("{paid} monedas al contado"));
        }
        if owed > 0 {
            terms.push(format!("{owed} monedas a deber"));
        }
        let (a, b) = (TOWN_NAMES[from], TOWN_NAMES[to]);
        let terms = terms.join(" y ");
        let cause = self.shortage_causes[to].or(self.weather_causes[to]);
        if let Some(days) = self.sea_days(from, to) {
            let text = format!(
                "{b} escasea de grano: zarpa de {a} un barco con {grain} ({terms}). Llega en {days} días."
            );
            let cause = self.event_add(
                EventKind::SeaDeparture,
                Some(from),
                &[],
                cause,
                text.clone(),
            );
            world.log(text);
            self.sea_cargo.push(SeaCargo {
                from,
                to,
                grain,
                departure: self.day,
                arrival: self.day + days,
                cause,
                merchant: None,
                for_poor: free,
            });
        } else {
            self.markets[to].grain += grain;
            self.markets[to].month.received += grain;
            self.feed_the_poor(to, free);
            let text = format!("{b} escasea de grano y {a} le manda {grain} ({terms}).");
            self.event_add(EventKind::GrainTransfer, Some(to), &[], cause, text.clone());
            world.log(text);
        }
    }

    /// Sets `grain` that just came in aside in the pósito, open to the penniless for a month.
    pub(in super::super) fn feed_the_poor(&mut self, town: usize, grain: u32) {
        if grain > 0 && self.posito_on {
            self.posito[town] = self.posito_grain(town) + grain;
            self.posito_concede(town);
        }
    }

    /// Month's end: towns pay what they owe out of the town's business, and what nobody paid in time is given up, with the friendship.
    pub(in super::super) fn repay_towns(&mut self, world: &mut World) {
        if self.provision.debts.is_empty() {
            return;
        }
        let rule = rules();
        // Never out of the treasury: it is what pays the bread of the penniless every day.
        let mut free: [u64; MAX_TOWNS] =
            std::array::from_fn(|town| self.markets[town].firm * rule.repay_permille / 1_000);
        let mut debts = std::mem::take(&mut self.provision.debts);
        for debt in &mut debts {
            let business = debt.owed.min(free[debt.debtor]);
            free[debt.debtor] -= business;
            self.markets[debt.debtor].firm -= business;
            self.markets[debt.creditor].firm += business;
            debt.owed -= business;
            self.provision.totals.repaid += business;
            if debt.owed > 0 && self.day >= debt.due {
                let lost = std::mem::take(&mut debt.owed);
                self.provision.totals.unpaid += lost;
                self.change_relation(debt.creditor, debt.debtor, -rule.unpaid);
                let text = format!(
                    "{} no pagó a {} las {lost} monedas que le debía de grano.",
                    TOWN_NAMES[debt.debtor], TOWN_NAMES[debt.creditor]
                );
                let town = Some(debt.creditor);
                self.event_add(EventKind::Diplomacy, town, &[], None, text.clone());
                world.log(text);
            }
        }
        debts.retain(|debt| debt.owed > 0);
        self.provision.debts = debts;
    }
}

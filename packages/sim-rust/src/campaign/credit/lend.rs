//! Making loans: who may borrow, who lends, and the entry in the book.
use super::super::*;
use super::{rules, Lender, Loan, Order, Purpose};

impl Campaign {
    /// Once a week: the households that may lend in each town, richest first.
    pub(in super::super) fn rank_lenders(&mut self) {
        let week = self.day / DAYS_PER_WEEK;
        if self.lending.ranked == Some(week) {
            return;
        }
        if !self.lending.staged {
            self.refresh_stages(None);
        }
        self.lending.ranked = Some(week);
        let mut towns: [Vec<usize>; MAX_TOWNS] = Default::default();
        for &home in &self.active_homes {
            if !self.homes[home].members.is_empty() {
                towns[self.homes[home].town].push(home);
            }
        }
        for (town, mut homes) in towns.into_iter().enumerate() {
            homes.sort_by_key(|&home| (std::cmp::Reverse(self.homes[home].coins), home));
            homes.truncate((homes.len() * self.stage(town).top_permille).div_ceil(1_000));
            self.lending.ranking[town] = homes;
        }
    }

    /// Whether `home` is shut out of credit after a default.
    fn barred(&self, home: usize) -> bool {
        let pending = |&until: &u32| self.day < until;
        self.lending.barred.get(&home).is_some_and(pending)
    }

    /// The most `home` may still borrow with a limit of `permille` of a month's wages.
    fn room(&self, home: usize, permille: u64) -> (u64, u64) {
        let wages = self.lending.earned[home].max(self.lending.earned_last[home]);
        let limit = wages * permille / 1_000;
        (limit, limit.saturating_sub(self.lending.debt[home]))
    }

    /// Before a household buys its bread: if it is hungry, cannot pay and has wages to pledge,
    /// it borrows some days of bread.
    pub(in super::super) fn borrow_for_bread(&mut self, home: usize) {
        let rule = rules();
        let household = &self.homes[home];
        let town = household.town;
        let price = u64::from(self.markets[town].price);
        let day_cost = self.bread_cost(home);
        if day_cost == 0 || household.coins >= day_cost {
            return;
        }
        let hungrier = |than: u8| {
            let mut members = household.members.iter();
            members.any(|&id| self.lives[id].hunger >= than)
        };
        if !hungrier(rule.hunger_at) {
            return;
        }
        let proud = !hungrier(self.asks_at(home, rule.hunger_at));
        // No loan buys bread the market does not have, or that the town already hands out.
        let grain = self.markets[town].grain;
        let reserve = if self.posito_on {
            self.posito[town].min(grain)
        } else {
            0
        };
        let need: u32 = household.members.iter().map(|&id| self.rations[id]).sum();
        let alms = self.state && self.treasury[town] >= price;
        if grain - reserve < need
            || self.ration_orders[town].is_some()
            || rule.order == Order::AlmsFirst && alms
        {
            return;
        }
        self.lending.fit(self.homes.len());
        // Savings come before debt: a depositor draws on the bank first.
        if self.withdraw_savings(home, day_cost * rule.loan_days) >= day_cost {
            return;
        }
        if self.granary_guarded(town, grain - reserve) {
            self.lending.totals.guarded_days += 1;
            return;
        }
        if proud {
            self.lending.totals.proud_days += 1;
            return;
        }
        if self.barred(home) {
            self.lending.totals.barred_days += 1;
            return;
        }
        self.rank_lenders();
        let stage = self.stage(town);
        let (limit, room) = self.room(home, stage.limit_wage_permille);
        let wanted = (day_cost * self.asks_days(home, rule.loan_days)).min(room);
        if wanted < day_cost {
            if limit < day_cost {
                if self.give_bread(home, day_cost) {
                    return;
                }
                self.lending.totals.no_wage_days += 1;
            } else {
                self.lending.totals.at_limit_days += 1;
            }
            return;
        }
        if self.lend(home, wanted, day_cost, stage.term_months, Purpose::Bread) == 0 {
            self.lending.totals.no_lender_days += 1;
        }
    }

    /// A household waiting for its house lacks `short` coins of the down payment. Where debts
    /// are signed it may borrow them against its wages. True when it got them all.
    pub(in super::super) fn borrow_for_house(&mut self, home: usize, short: u64) -> bool {
        if !self.lending.on || short == 0 {
            return false;
        }
        self.lending.fit(self.homes.len());
        self.rank_lenders();
        let rule = rules();
        if !self.stage(self.homes[home].town).house_loans || self.barred(home) {
            return false;
        }
        let (_, room) = self.room(home, rule.house.limit_wage_permille);
        room >= short && self.lend(home, short, short, rule.house.term_months, Purpose::House) > 0
    }

    /// What a merchant with `own` coins to put into a cargo can borrow on top of them, where
    /// the town lends on cargoes: read-only, for planning the voyage.
    pub(in super::super) fn cargo_credit(&self, home: usize, own: u64) -> u64 {
        if !self.lending.on
            || !self.stage(self.homes[home].town).cargo_loans
            || self.lending.debt.len() <= home
            || self.barred(home)
        {
            return 0;
        }
        let cap =
            (own * rules().cargo.leverage_permille / 1_000).saturating_sub(self.lending.debt[home]);
        self.lenders_for(home, cap, 1, Purpose::Cargo)
            .iter()
            .map(|part| part.1)
            .sum()
    }

    /// The merchant sails: the part of the cargo their own coin does not cover is borrowed.
    pub(in super::super) fn borrow_for_cargo(&mut self, home: usize, short: u64) -> bool {
        self.lending.on
            && self.lend(
                home,
                short,
                short,
                rules().cargo.term_months,
                Purpose::Cargo,
            ) >= short
    }

    /// The cargo is sold: its loans are paid first, out of the proceeds.
    pub(in super::super) fn repay_cargo(&mut self, home: usize, mut proceeds: u64) {
        if !self.lending.on || self.lending.debt.get(home).is_none_or(|&debt| debt == 0) {
            return;
        }
        let mut loans = std::mem::take(&mut self.lending.loans);
        let cargo = |loan: &&mut Loan| loan.borrower == home && loan.purpose == Purpose::Cargo;
        for loan in loans.iter_mut().filter(cargo) {
            proceeds -= self.pay(loan, proceeds);
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
    }

    /// Who would lend `home` up to `wanted` coins, and at least `least` in all: (lender, coins,
    /// coins of them struck from the vault). Empty when nobody can.
    fn lenders_for(
        &self,
        home: usize,
        wanted: u64,
        least: u64,
        purpose: Purpose,
    ) -> Vec<(Lender, u64, u64)> {
        let rule = rules();
        let town = self.homes[home].town;
        let stage = self.stage(town);
        let spare = |campaign: &Self, lender: usize| {
            let rich = &campaign.homes[lender];
            if lender == home || rich.town != town || rich.members.is_empty() {
                return 0;
            }
            let keep = campaign.bread_cost(lender) * rule.keep_days;
            rich.coins.saturating_sub(keep) * rule.lend_permille / 1_000
        };
        // Where there is a bank it lends first, out of what it holds above its reserve.
        if self.bank_open(town) {
            let free = self.bank_free(town);
            if free >= least.max(1) {
                return vec![(Lender::Bank(town), wanted.min(free), 0)];
            }
        }
        // Up to `pool` lenders with something to spare; kin of the borrower first where a debt
        // is still a favour.
        let house = self.head(home).map(|id| self.lives[id].house);
        let kin = |campaign: &Self, lender: usize| {
            campaign.head(lender).map(|id| campaign.lives[id].house) == house
        };
        // Then the households that lend for a living, then anyone rich enough.
        let mut lenders: Vec<usize> = Vec::new();
        for pass in 0..3 {
            if pass == 0 && !stage.kin_first || pass == 1 && !stage.guild_first {
                continue;
            }
            for &lender in &self.lending.ranking[town] {
                if lenders.len() == stage.pool {
                    break;
                }
                let wants = match pass {
                    0 => kin(self, lender),
                    1 => self.moneylender(lender),
                    _ => true,
                };
                // Who lends bread also looks at who asks (`temper.rs`).
                let willing =
                    || purpose != Purpose::Bread || self.would_lend(lender, home, !stage.seizes);
                if wants && !lenders.contains(&lender) && spare(self, lender) > 0 && willing() {
                    lenders.push(lender);
                }
            }
        }
        // (lender, coins, coins of them struck from the vault)
        let mut parts: Vec<(Lender, u64, u64)> = Vec::new();
        let mut left = wanted;
        for (i, &lender) in lenders.iter().enumerate() {
            let part = (left / (lenders.len() - i) as u64).min(spare(self, lender));
            if part > 0 {
                parts.push((Lender::Home(lender), part, 0));
                left -= part;
            }
        }
        if wanted - left < least.max(1) {
            parts.clear();
            if stage.public && self.state {
                let keep = self.indexed(rule.treasury_keep_per_person)
                    * u64::from(self.lending.residents[town]);
                let public = self.treasury[town].saturating_sub(keep);
                if public >= least {
                    parts.push((Lender::Treasury(town), wanted.min(public), 0));
                } else if self.mint_on && self.mint_vault >= least {
                    let amount = wanted.min(self.mint_vault);
                    parts.push((Lender::Treasury(town), amount, amount));
                }
            }
        }
        parts
    }

    /// Finds who lends `home` up to `wanted` coins, and at least `least`; moves the coin and
    /// books the loans. Returns the coins lent: 0 when nobody could lend `least`.
    fn lend(&mut self, home: usize, wanted: u64, least: u64, term: u32, purpose: Purpose) -> u64 {
        let town = self.homes[home].town;
        let stage = self.stage(town);
        let parts = self.lenders_for(home, wanted, least, purpose);
        if parts.is_empty() {
            return 0;
        }
        let event = match self.lending.month_event[town] {
            Some(event) => event,
            None => {
                let cause = self.shortage_causes[town].or(self.weather_causes[town]);
                let text = format!("En {} se empieza a fiar.", TOWN_NAMES[town]);
                let event = self.event_add(EventKind::Credit, Some(town), &[], cause, text);
                self.lending.month_event[town] = Some(event);
                event
            }
        };
        let mut lent = 0;
        for (lender, amount, vault) in parts {
            match lender {
                Lender::Home(rich) => transfer(&mut self.homes, rich, home, amount),
                Lender::Bank(_) => {
                    self.lending.bank_vault[town] -= amount;
                    self.homes[home].coins += amount;
                }
                Lender::Treasury(_) => {
                    if vault > 0 {
                        self.mint_vault -= vault;
                    } else {
                        self.treasury[town] -= amount;
                    }
                    self.homes[home].coins += amount;
                }
            }
            let bread = purpose == Purpose::Bread;
            let rate = match lender {
                _ if !bread || rules().bread_interest => stage.rate_permille,
                Lender::Home(rich) => self.usury(rich, home, !stage.seizes),
                _ => 0,
            };
            let interest = amount * rate * u64::from(term) / (12 * 1_000);
            let owed = amount + interest;
            if let Lender::Home(rich) = lender {
                if bread {
                    self.remember_lender(home, rich, interest);
                }
            }
            self.lending.loans.push(Loan {
                borrower: home,
                lender,
                purpose,
                principal: amount,
                owed,
                opened: self.day,
                due: self.day + term * DAYS_PER_MONTH,
                defaulted: None,
                forborne: false,
                event,
                vault,
            });
            self.lending.debt[home] += owed;
            let totals = &mut self.lending.totals;
            totals.loans += 1;
            totals.public_loans += u32::from(matches!(lender, Lender::Treasury(_)));
            totals.lent += amount;
            totals.interest += interest;
            totals.from_vault += vault;
            match purpose {
                Purpose::Bread => {
                    totals.usury_loans += u32::from(interest > 0);
                    totals.usury_lent += if interest > 0 { amount } else { 0 };
                }
                Purpose::House => {
                    totals.house_loans += 1;
                    totals.house_lent += amount;
                }
                Purpose::Cargo => {
                    totals.cargo_loans += 1;
                    totals.cargo_lent += amount;
                }
            }
            lent += amount;
        }
        let month = match purpose {
            Purpose::Bread => &mut self.lending.month_loans[town],
            Purpose::House => &mut self.lending.month_houses[town],
            Purpose::Cargo => &mut self.lending.month_cargo[town],
        };
        month.0 += 1;
        month.1 += lent;
        lent
    }
}

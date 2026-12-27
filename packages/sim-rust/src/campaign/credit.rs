//! Credit and debt (`data/world/credit.json`). A household that lost its income had one way
//! through a dear season: hunger. Most hunger deaths happen beside grain on sale that the
//! household cannot pay for. With this layer a hungry household that earns wages borrows a month
//! of bread from the richest households of its town; if none can lend, from the treasury, and
//! where there is a mint, from its vault.
//!
//! A loan carries interest and a term. The lender takes a share of the debtor's wages as they
//! are paid, but only from what they exceed the day's bread by, and each month whatever the
//! debtor holds above a few weeks of bread. So a household pays when bread is cheap again, and
//! one that never earns its bread pays nothing and defaults. A loan that comes due unpaid is a default: the lender takes what the debtor holds
//! above some days of bread, then a larger share of its wages for some months, and gives the
//! rest up.
//! Households own nothing but coin, so the pledge is the wage, not a house or a field.
//!
//! Every loan is one record that is both the lender's claim and the borrower's debt, and the
//! debts are also kept per household (`Book::debt`): `credit_books` adds up each side. Coin only
//! moves between accounts, so `total_coins` never changes. A loan struck from the vault puts coin
//! into circulation and its repayment takes it out again: with a mint, credit makes money and
//! unmakes it.
//!
//! Around it: a default sours the lender on the debtor and costs the debtor their name in town;
//! households under garnishment push the town's unrest; a riot burns what the poor owe. Debts
//! are paid before heirs, and a claim passes to the heirs of the lender.
//!
//! No dice. Switched on per game (`CampaignOptions::credit`, layout-2 extra flag 29), so earlier
//! saves replay as they did.
use super::people::change_opinion;
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

mod book;
pub(super) use book::Book;
pub use book::{Claims, CreditTotals, Lender, Loan, TownCredit};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Order {
    /// A household borrows only when the town gives it no alms.
    AlmsFirst,
    /// A household with credit borrows before it asks for alms.
    LoansFirst,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    order: Order,
    hunger_at: u8,
    loan_days: u64,
    limit_wage_permille: u64,
    term_months: u32,
    rate_permille: u64,
    top_permille: usize,
    keep_days: u64,
    lend_permille: u64,
    treasury_keep_per_person: u64,
    installment_permille: u64,
    repay_keep_days: u64,
    protect_days: u64,
    garnish_months: u32,
    garnish_permille: u64,
    barred_months: u32,
    opinion_default: i8,
    standing_default: i8,
    opinion_repaid: i8,
    unrest_weight: i64,
    riot_forgives_permille: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/credit.json"))
            .expect("Strata credit data");
        assert!(
            rules.loan_days > 0
                && rules.term_months > 0
                && (1..=1_000).contains(&rules.top_permille)
                && rules.lend_permille <= 1_000
                && rules.garnish_permille <= 1_000
                && rules.installment_permille <= rules.garnish_permille
                && rules.riot_forgives_permille <= 1_000
                && rules.protect_days <= rules.repay_keep_days
                && rules.opinion_default >= 0
                && rules.standing_default >= 0,
            "credit data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

impl Book {
    /// Makes room for every household there is.
    fn fit(&mut self, homes: usize) {
        if self.debt.len() < homes {
            self.debt.resize(homes, 0);
            self.earned.resize(homes, 0);
            self.earned_last.resize(homes, 0);
            self.today.resize(homes, 0);
        }
    }
}

impl Campaign {
    pub(super) fn credit_turn_on(&mut self) {
        self.lending.on = true;
    }

    /// Wages paid to a household today: what its credit rests on.
    pub(super) fn credit_earned(&mut self, home: usize, wages: u64) {
        if self.lending.on {
            self.lending.fit(self.homes.len());
            self.lending.earned[home] += wages;
            self.lending.today[home] += wages;
        }
    }

    /// After wages and before bread: each debtor's oldest loan takes its share of the day's
    /// wages at the source, a larger one once in default, and only from what the household
    /// earns above its bread for the day.
    pub(super) fn withhold_wages(&mut self) {
        if !self.lending.on {
            return;
        }
        let rule = rules();
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in &mut loans {
            let wages = std::mem::take(&mut self.lending.today[loan.borrower]);
            if wages == 0 {
                continue;
            }
            let permille = if loan.defaulted.is_some() {
                rule.garnish_permille
            } else {
                rule.installment_permille
            };
            // Never the day's bread: only wages above what the household eats today.
            let surplus = wages.saturating_sub(self.bread_cost(loan.borrower));
            let paid = self.pay(loan, surplus.min(wages * permille / 1_000));
            if loan.defaulted.is_some() {
                self.lending.totals.seized += paid;
            } else if loan.owed == 0 {
                self.thank(loan);
            }
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
        self.lending.today.iter_mut().for_each(|wages| *wages = 0);
    }

    /// A day's bread for a household at its town's price.
    fn bread_cost(&self, home: usize) -> u64 {
        let household = &self.homes[home];
        u64::from(self.markets[household.town].price) * household.members.len() as u64
    }

    /// The first member, who signs for the household in the chronicle.
    fn head(&self, home: usize) -> Option<usize> {
        self.homes[home].members.first().copied()
    }

    /// Once a week: the households that may lend in each town, richest first.
    fn rank_lenders(&mut self) {
        let week = self.day / DAYS_PER_WEEK;
        if self.lending.ranked == Some(week) {
            return;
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
            homes.truncate((homes.len() * rules().top_permille).div_ceil(1_000));
            self.lending.ranking[town] = homes;
        }
    }

    /// Before a household buys its bread: if it is hungry, cannot pay and has wages to pledge,
    /// it borrows some weeks of bread.
    pub(super) fn borrow_for_bread(&mut self, world: &World, home: usize) {
        let rule = rules();
        let household = &self.homes[home];
        let town = household.town;
        let price = u64::from(self.markets[town].price);
        let day_cost = self.bread_cost(home);
        if day_cost == 0 || household.coins >= day_cost {
            return;
        }
        let hungry = |&id: &usize| self.lives[id].hunger >= rule.hunger_at;
        if !household.members.iter().any(hungry) {
            return;
        }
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
        let barred = |&until: &u32| self.day < until;
        if self.lending.barred.get(&home).is_some_and(barred) {
            self.lending.totals.barred_days += 1;
            return;
        }
        let wages = self.lending.earned[home].max(self.lending.earned_last[home]);
        let limit = wages * rule.limit_wage_permille / 1_000;
        let wanted = (day_cost * rule.loan_days).min(limit.saturating_sub(self.lending.debt[home]));
        if wanted < day_cost {
            if limit < day_cost {
                self.lending.totals.no_wage_days += 1;
            } else {
                self.lending.totals.at_limit_days += 1;
            }
            return;
        }
        self.rank_lenders();
        let private = self.lending.ranking[town].iter().find_map(|&lender| {
            let rich = &self.homes[lender];
            if lender == home || rich.town != town || rich.members.is_empty() {
                return None;
            }
            let keep = self.bread_cost(lender) * rule.keep_days;
            let spare = rich.coins.saturating_sub(keep) * rule.lend_permille / 1_000;
            (spare >= day_cost).then(|| (Lender::Home(lender), wanted.min(spare)))
        });
        // (lender, coins, coins of them struck from the vault)
        let (lender, amount, vault) = if let Some((lender, amount)) = private {
            (lender, amount, 0)
        } else if self.state {
            let keep = self.indexed(rule.treasury_keep_per_person)
                * u64::from(world.towns[town].population);
            let spare = self.treasury[town].saturating_sub(keep);
            if spare >= day_cost {
                (Lender::Treasury(town), wanted.min(spare), 0)
            } else if self.mint_on && self.mint_vault >= day_cost {
                let amount = wanted.min(self.mint_vault);
                (Lender::Treasury(town), amount, amount)
            } else {
                self.lending.totals.no_lender_days += 1;
                return;
            }
        } else {
            self.lending.totals.no_lender_days += 1;
            return;
        };
        match lender {
            Lender::Home(rich) => transfer(&mut self.homes, rich, home, amount),
            Lender::Treasury(_) => {
                if vault > 0 {
                    self.mint_vault -= vault;
                } else {
                    self.treasury[town] -= amount;
                }
                self.homes[home].coins += amount;
            }
        }
        let event = match self.lending.month_event[town] {
            Some(event) => event,
            None => {
                let cause = self.shortage_causes[town].or(self.weather_causes[town]);
                let text = format!("En {} se empieza a fiar el pan.", TOWN_NAMES[town]);
                let event = self.event_add(EventKind::Credit, Some(town), &[], cause, text);
                self.lending.month_event[town] = Some(event);
                event
            }
        };
        let interest = amount * rule.rate_permille * u64::from(rule.term_months) / (12 * 1_000);
        let owed = amount + interest;
        self.lending.loans.push(Loan {
            borrower: home,
            lender,
            principal: amount,
            owed,
            opened: self.day,
            due: self.day + rule.term_months * DAYS_PER_MONTH,
            defaulted: None,
            event,
            vault,
        });
        self.lending.debt[home] += owed;
        self.lending.month_loans[town].0 += 1;
        self.lending.month_loans[town].1 += amount;
        let totals = &mut self.lending.totals;
        totals.loans += 1;
        totals.public_loans += u32::from(matches!(lender, Lender::Treasury(_)));
        totals.lent += amount;
        totals.interest += interest;
        totals.from_vault += vault;
    }

    /// Moves up to `amount` coins from the borrower to the lender. A loan struck from the vault
    /// returns its principal there first; the treasury keeps the interest.
    fn pay(&mut self, loan: &mut Loan, amount: u64) -> u64 {
        let amount = amount.min(loan.owed).min(self.homes[loan.borrower].coins);
        if amount == 0 {
            return 0;
        }
        self.homes[loan.borrower].coins -= amount;
        match loan.lender {
            Lender::Home(lender) => self.homes[lender].coins += amount,
            Lender::Treasury(town) => {
                let back = amount.min(loan.vault);
                loan.vault -= back;
                self.mint_vault += back;
                self.lending.totals.retired += back;
                self.treasury[town] += amount - back;
            }
        }
        loan.owed -= amount;
        self.lending.debt[loan.borrower] -= amount;
        self.lending.totals.repaid += amount;
        amount
    }

    /// Strikes what is left of a loan off both sides of the books.
    fn cancel(&mut self, loan: &mut Loan) -> u64 {
        let left = std::mem::take(&mut loan.owed);
        self.lending.debt[loan.borrower] -= left;
        left
    }

    fn lender_name(&self, world: &World, lender: Lender) -> String {
        match lender {
            Lender::Treasury(town) => format!("la tesorería de {}", TOWN_NAMES[town]),
            Lender::Home(home) => self
                .head(home)
                .map_or_else(|| "su acreedor".into(), |id| world.people[id].name(id)),
        }
    }

    /// Paid in full and in time: the lender thinks better of the debtor.
    fn thank(&mut self, loan: &Loan) {
        let Lender::Home(lender) = loan.lender else {
            return;
        };
        if let (Some(debtor), Some(creditor)) = (self.head(loan.borrower), self.head(lender)) {
            change_opinion(
                &mut self.lives[creditor].opinions,
                debtor,
                rules().opinion_repaid,
            );
        }
    }

    /// A loan came due and the seizure did not cover it.
    fn default_on(&mut self, world: &World, loan: &mut Loan, seized: u64) {
        let rule = rules();
        let until = self.day + rule.garnish_months * DAYS_PER_MONTH;
        loan.defaulted = Some(until);
        let barred = self.lending.barred.entry(loan.borrower).or_insert(0);
        *barred = (*barred).max(until + rule.barred_months * DAYS_PER_MONTH);
        let town = self.homes[loan.borrower].town;
        self.lending.totals.defaults += 1;
        self.lending.totals.seized += seized;
        self.lending.defaults[town] += 1;
        let debtor = self.head(loan.borrower);
        let creditor = match loan.lender {
            Lender::Home(home) => self.head(home),
            Lender::Treasury(_) => None,
        };
        if let (Some(debtor), Some(creditor)) = (debtor, creditor) {
            change_opinion(
                &mut self.lives[creditor].opinions,
                debtor,
                -rule.opinion_default,
            );
        }
        if let Some(debtor) = debtor {
            self.shift_standing(debtor, [0, -rule.standing_default]);
        }
        let actors: Vec<usize> = debtor.into_iter().chain(creditor).collect();
        let name = debtor.map_or_else(|| "Un hogar".into(), |id| world.people[id].name(id));
        let text = format!(
            "{name} no pudo devolver lo que debía a {}: le embargan {seized} monedas y parte del jornal durante {} meses; aún debe {}.",
            self.lender_name(world, loan.lender),
            rule.garnish_months,
            loan.owed
        );
        self.event_add(
            EventKind::Default,
            Some(town),
            &actors,
            Some(loan.event),
            text,
        );
    }

    /// Month's end, before the mint and the coin index: debtors pay, loans come due, garnished
    /// wages are taken, and the chronicle tells the month's lending.
    pub(super) fn monthly_credit(&mut self, world: &mut World) {
        if !self.lending.on {
            return;
        }
        let rule = rules();
        self.lending.fit(self.homes.len());
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in &mut loans {
            let home = loan.borrower;
            let day_cost = self.bread_cost(home);
            let above = |campaign: &Self, days: u64| {
                campaign.homes[home].coins.saturating_sub(day_cost * days)
            };
            if let Some(until) = loan.defaulted {
                if loan.owed > 0 && self.day >= until {
                    let lost = self.cancel(loan);
                    self.lending.totals.written_off += lost;
                }
                continue;
            }
            // Beyond the daily instalment, a household with coin to spare pays it in.
            let spare = above(self, rule.repay_keep_days);
            self.pay(loan, spare);
            if loan.owed > 0 && self.day >= loan.due {
                let take = above(self, rule.protect_days);
                let seized = self.pay(loan, take);
                if loan.owed > 0 {
                    self.default_on(world, loan, seized);
                    continue;
                }
            }
            if loan.owed == 0 {
                self.thank(loan);
            }
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
        for town in 0..self.town_count {
            let (count, coins) = std::mem::take(&mut self.lending.month_loans[town]);
            if let Some(event) = self.lending.month_event[town].take() {
                let text = format!(
                    "En {}, {count} hogares sin con qué pagar el pan toman fiadas {coins} monedas.",
                    TOWN_NAMES[town]
                );
                self.events[event].text.clone_from(&text);
                world.log(text);
            }
        }
        self.lending.earned_last = std::mem::take(&mut self.lending.earned);
        self.lending.earned.resize(self.homes.len(), 0);
    }

    /// The last member of a household is dying: its debts are paid before any heir takes the
    /// estate, and what the estate cannot pay is lost.
    pub(super) fn credit_estate(&mut self, home: usize) {
        if !self.lending.on || self.lending.debt.get(home).is_none_or(|&debt| debt == 0) {
            return;
        }
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in loans.iter_mut().filter(|loan| loan.borrower == home) {
            let coins = self.homes[home].coins;
            self.pay(loan, coins);
            let lost = self.cancel(loan);
            self.lending.totals.written_off += lost;
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
    }

    /// A household died out: what it was owed passes to the household that inherits, or to the
    /// town's treasury when nobody does (lost where there is no treasury).
    pub(super) fn credit_heirs(&mut self, home: usize, town: usize, heir: Option<usize>) {
        if !self.lending.on {
            return;
        }
        self.lending.barred.remove(&home);
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in loans
            .iter_mut()
            .filter(|loan| loan.lender == Lender::Home(home))
        {
            match heir {
                Some(heir) if heir != loan.borrower => loan.lender = Lender::Home(heir),
                None if self.state => loan.lender = Lender::Treasury(town),
                // The debtor inherits its own debt, or there is nobody to collect it.
                _ => {
                    let lost = self.cancel(loan);
                    self.lending.totals.written_off += lost;
                }
            }
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
    }

    /// The last member of `from` moved into `to` (a marriage, a ward taken in): the household's
    /// debts and claims go with them.
    pub(super) fn credit_moved(&mut self, from: usize, to: usize) {
        if !self.lending.on {
            return;
        }
        self.lending.fit(self.homes.len());
        if let Some(until) = self.lending.barred.remove(&from) {
            let barred = self.lending.barred.entry(to).or_insert(0);
            *barred = (*barred).max(until);
        }
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in &mut loans {
            if loan.borrower == from {
                self.lending.debt[from] -= loan.owed;
                self.lending.debt[to] += loan.owed;
                loan.borrower = to;
            }
            if loan.lender == Lender::Home(from) {
                loan.lender = Lender::Home(to);
            }
            if loan.lender == Lender::Home(loan.borrower) {
                // Debtor and creditor are now one household.
                let lost = self.cancel(loan);
                self.lending.totals.written_off += lost;
            }
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
    }

    /// A riot: the poor who shared the loot also burn the papers of what they owe.
    pub(super) fn credit_riot(&mut self, town: usize, poor: &[usize], riot: usize) {
        if !self.lending.on || rules().riot_forgives_permille == 0 {
            return;
        }
        let (mut burned, mut freed) = (0, 0);
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in loans
            .iter_mut()
            .filter(|loan| poor.contains(&loan.borrower))
        {
            let cut = loan.owed * rules().riot_forgives_permille / 1_000;
            loan.owed -= cut;
            self.lending.debt[loan.borrower] -= cut;
            burned += cut;
            freed += u32::from(cut > 0);
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
        self.lending.totals.forgiven += burned;
        if burned > 0 {
            let text = format!(
                "En el motín de {} arden los papeles de los prestamistas: {freed} deudas, {burned} monedas que ya nadie debe.",
                TOWN_NAMES[town]
            );
            self.event_add(EventKind::Credit, Some(town), &[], Some(riot), text);
        }
    }

    /// Unrest from debt: the town's households under garnishment per thousand, times
    /// `unrestWeight` hundredths.
    pub(super) fn credit_pressure(&self, town: usize) -> i64 {
        if !self.lending.on {
            return 0;
        }
        let view = self.town_credit(town);
        let homes = self
            .active_homes
            .iter()
            .filter(|&&home| self.homes[home].town == town)
            .count() as i64;
        i64::from(view.in_default) * 1_000 / homes.max(1) * rules().unrest_weight / 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAYS_PER_YEAR: u32 = 336;

    fn settled() -> (World, Campaign) {
        let options = CampaignOptions {
            credit: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        for _ in 0..DAYS_PER_YEAR {
            world.advance_day();
        }
        let mut campaign = world.campaign.take().expect("daily campaign");
        campaign.lending.loans.clear();
        campaign.lending.debt.iter_mut().for_each(|debt| *debt = 0);
        campaign.lending.barred.clear();
        campaign.lending.totals = CreditTotals::default();
        campaign.lending.defaults = [0; MAX_TOWNS];
        campaign.lending.fit(campaign.homes.len());
        (world, campaign)
    }

    /// Two households of town 0 with members: (poor, rich).
    fn pair(campaign: &Campaign) -> (usize, usize) {
        let mut homes = campaign.active_homes.iter().copied().filter(|&home| {
            campaign.homes[home].town == 0 && campaign.homes[home].members.len() > 1
        });
        (homes.next().unwrap(), homes.next().unwrap())
    }

    /// Makes `home` hungry, penniless and with wages, in a town whose treasury gives no alms.
    fn needy(campaign: &mut Campaign, home: usize) {
        campaign.homes[home].coins = 0;
        campaign.treasury[0] = 0;
        campaign.lending.earned_last[home] = 100_000;
        for &id in &campaign.homes[home].members.clone() {
            campaign.lives[id].hunger = 30;
        }
        campaign.rations.resize(campaign.lives.len(), 8);
    }

    fn lend(campaign: &mut Campaign, borrower: usize, lender: Lender, owed: u64, term: u32) {
        let event = campaign.event_add(EventKind::Credit, Some(0), &[], None, String::new());
        campaign.lending.loans.push(Loan {
            borrower,
            lender,
            principal: owed,
            owed,
            opened: campaign.day,
            due: campaign.day + term,
            defaulted: None,
            event,
            vault: 0,
        });
        campaign.lending.debt[borrower] += owed;
    }

    #[test]
    fn a_hungry_household_with_wages_borrows_a_month_of_bread_from_the_rich() {
        let (world, mut campaign) = settled();
        let (poor, wealthy) = pair(&campaign);
        needy(&mut campaign, poor);
        campaign.homes[wealthy].coins = 5_000_000;
        campaign.lending.ranked = None;
        let total = campaign.total_coins();
        let day_cost = campaign.bread_cost(poor);
        campaign.borrow_for_bread(&world, poor);
        let loan = *campaign.loans().last().expect("a loan");
        assert_eq!(loan.borrower, poor);
        assert_eq!(loan.principal, day_cost * rules().loan_days);
        assert_eq!(campaign.homes[poor].coins, loan.principal);
        assert!(loan.owed > loan.principal, "no interest");
        assert_eq!(campaign.household_debt(poor), loan.owed);
        let Lender::Home(rich) = loan.lender else {
            panic!("the treasury lent with rich neighbours at hand")
        };
        assert_eq!(campaign.household_claims(rich), loan.owed);
        assert_eq!(rich, wealthy, "not the richest");
        assert_eq!(campaign.total_coins(), total);
        // With bread paid for a month it does not borrow again.
        campaign.borrow_for_bread(&world, poor);
        assert_eq!(campaign.loans().len(), 1);
    }

    #[test]
    fn nobody_borrows_without_hunger_without_wages_or_while_the_town_gives_alms() {
        let (world, mut campaign) = settled();
        let (poor, _) = pair(&campaign);
        needy(&mut campaign, poor);
        for &id in &campaign.homes[poor].members.clone() {
            campaign.lives[id].hunger = 0;
        }
        campaign.borrow_for_bread(&world, poor);
        assert!(campaign.loans().is_empty(), "borrowed without hunger");
        needy(&mut campaign, poor);
        campaign.lending.earned_last[poor] = 0;
        campaign.lending.earned[poor] = 0;
        campaign.borrow_for_bread(&world, poor);
        assert!(
            campaign.loans().is_empty(),
            "borrowed with nothing to pledge"
        );
        needy(&mut campaign, poor);
        campaign.treasury[0] = 1_000_000;
        campaign.borrow_for_bread(&world, poor);
        assert!(campaign.loans().is_empty(), "borrowed what alms would give");
        needy(&mut campaign, poor);
        campaign.lending.barred.insert(poor, campaign.day + 1);
        campaign.borrow_for_bread(&world, poor);
        assert!(campaign.loans().is_empty(), "a defaulter got credit");
    }

    #[test]
    fn the_treasury_lends_when_no_neighbour_can_and_the_vault_when_it_cannot() {
        let (world, mut campaign) = settled();
        let (poor, _) = pair(&campaign);
        needy(&mut campaign, poor);
        for &home in &campaign.active_homes.clone() {
            if home != poor && campaign.homes[home].town == 0 {
                let coins = std::mem::take(&mut campaign.homes[home].coins);
                campaign.markets[0].firm += coins;
            }
        }
        campaign.borrow_for_bread(&world, poor);
        assert!(campaign.loans().is_empty(), "lent out of nothing");
        campaign.mint_on = true;
        campaign.mint_vault = 1_000_000;
        let total = campaign.total_coins();
        campaign.borrow_for_bread(&world, poor);
        let loan = campaign.loans()[0];
        assert_eq!(loan.lender, Lender::Treasury(0));
        assert_eq!(campaign.mint_vault, 1_000_000 - loan.principal);
        assert_eq!(campaign.total_coins(), total);
        // Repaid: the principal goes back to the vault and the interest to the treasury.
        campaign.homes[poor].coins = 10_000_000;
        campaign.markets[0].firm -= 10_000_000 - loan.principal;
        campaign.monthly_credit(&mut { world });
        assert!(campaign.loans().is_empty());
        assert_eq!(campaign.mint_vault, 1_000_000);
        assert_eq!(campaign.treasury[0], loan.owed - loan.principal);
        assert_eq!(campaign.total_coins(), total);
    }

    #[test]
    fn a_debtor_pays_from_its_wages_and_each_month_what_it_holds_above_its_bread() {
        let (mut world, mut campaign) = settled();
        let (poor, rich) = pair(&campaign);
        let keep = campaign.bread_cost(poor) * rules().repay_keep_days;
        campaign.homes[poor].coins = keep + 40;
        let before = campaign.homes[rich].coins;
        lend(&mut campaign, poor, Lender::Home(rich), 11_000, 400);
        // Each day the lender takes its share of the wages before they are spent.
        campaign.lending.today[poor] = 5_000;
        campaign.homes[poor].coins += 5_000;
        campaign.markets[0].firm -= 5_000;
        campaign.withhold_wages();
        let share = 5_000 * rules().installment_permille / 1_000;
        assert!(share > 0);
        assert_eq!(campaign.homes[poor].coins, keep + 40 + 5_000 - share);
        assert_eq!(campaign.household_debt(poor), 11_000 - share);
        campaign.withhold_wages();
        assert_eq!(
            campaign.household_debt(poor),
            11_000 - share,
            "wages taken twice"
        );
        campaign.homes[poor].coins -= 5_000 - share;
        campaign.markets[0].firm += 5_000 - share;
        let owed = 11_000 - share;
        // At the month's end, what it holds above its bread.
        campaign.monthly_credit(&mut world);
        assert_eq!(campaign.homes[poor].coins, keep);
        assert_eq!(campaign.homes[rich].coins, before + share + 40);
        assert_eq!(campaign.household_debt(poor), owed - 40);
        assert_eq!(campaign.credit_books(), (owed - 40, owed - 40));
        campaign.homes[poor].coins += 15_000;
        campaign.homes[rich].coins -= 15_000;
        campaign.monthly_credit(&mut world);
        assert!(campaign.loans().is_empty());
        assert_eq!(campaign.homes[rich].coins, before + 11_000 - 15_000);
        assert_eq!(campaign.credit_totals().defaults, 0);
    }

    #[test]
    fn a_default_takes_only_what_exceeds_the_protected_bread_then_wages_then_gives_up() {
        let (mut world, mut campaign) = settled();
        let (poor, rich) = pair(&campaign);
        let rule = rules();
        let protect = campaign.bread_cost(poor) * rule.protect_days;
        campaign.homes[poor].coins = protect + 25;
        let total = campaign.total_coins();
        lend(&mut campaign, poor, Lender::Home(rich), 1_000_000, 0);
        campaign.monthly_credit(&mut world);
        assert_eq!(campaign.homes[poor].coins, protect, "bread was not spared");
        let loan = campaign.loans()[0];
        assert_eq!(loan.owed, 1_000_000 - 25);
        assert!(loan.defaulted.is_some());
        assert_eq!(campaign.credit_totals().defaults, 1);
        assert_eq!(campaign.town_credit(0).in_default, 1);
        assert_eq!(campaign.credit_pressure(0) > 0, rule.unrest_weight > 0);
        let told = campaign.events.last().unwrap();
        assert_eq!(told.kind, EventKind::Default);
        assert_eq!(told.cause, Some(loan.event));
        // The debtor's name suffers and the lender remembers.
        let (debtor, creditor) = (campaign.head(poor).unwrap(), campaign.head(rich).unwrap());
        assert!(campaign.standing(debtor)[1] < 0);
        assert!(campaign.lives[creditor]
            .opinions
            .iter()
            .any(|&(peer, opinion)| peer == debtor && opinion < 0));
        // No new credit while it lasts.
        needy(&mut campaign, poor);
        campaign.borrow_for_bread(&world, poor);
        assert_eq!(campaign.loans().len(), 1);
        // A larger share of each day's wages than a debtor in good standing gives up.
        campaign.homes[poor].coins = 100_000;
        campaign.lending.today[poor] = 40_000;
        campaign.withhold_wages();
        assert_eq!(
            campaign.homes[poor].coins,
            100_000 - 40_000 * rule.garnish_permille / 1_000
        );
        // And nothing out of wages that only cover the day's bread.
        campaign.lending.today[poor] = campaign.bread_cost(poor);
        campaign.withhold_wages();
        assert_eq!(
            campaign.homes[poor].coins,
            100_000 - 40_000 * rule.garnish_permille / 1_000
        );
        assert!(rule.garnish_permille > rule.installment_permille);
        // When the garnishment ends the rest is given up.
        campaign.day = loan.defaulted.unwrap();
        campaign.monthly_credit(&mut world);
        assert!(campaign.loans().is_empty());
        assert_eq!(campaign.household_debt(poor), 0);
        assert!(campaign.credit_totals().written_off > 0);
        assert_eq!(campaign.credit_books(), (0, 0));
        let _ = total;
    }

    #[test]
    fn debts_are_paid_before_heirs_and_claims_pass_to_them() {
        let (_world, mut campaign) = settled();
        let (poor, rich) = pair(&campaign);
        campaign.homes[poor].coins = 70;
        let before = campaign.homes[rich].coins;
        lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
        campaign.credit_estate(poor);
        assert_eq!(campaign.homes[poor].coins, 0);
        assert_eq!(campaign.homes[rich].coins, before + 70);
        assert!(campaign.loans().is_empty());
        assert_eq!(campaign.credit_totals().written_off, 30);
        assert_eq!(campaign.credit_books(), (0, 0));
        // The lender's household dies out: its heirs hold the claim, or the treasury does.
        let heir = campaign
            .active_homes
            .iter()
            .copied()
            .find(|&home| home != poor && home != rich)
            .unwrap();
        lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
        lend(&mut campaign, heir, Lender::Home(rich), 50, 400);
        campaign.credit_heirs(rich, 0, Some(heir));
        assert_eq!(campaign.household_claims(heir), 100);
        assert_eq!(campaign.household_debt(heir), 0, "the heir owed itself");
        campaign.credit_heirs(heir, 0, None);
        assert_eq!(campaign.loans()[0].lender, Lender::Treasury(0));
        assert_eq!(campaign.credit_books(), (100, 100));
    }

    #[test]
    fn a_household_that_joins_another_takes_its_debts_and_claims_along() {
        let (_world, mut campaign) = settled();
        let (poor, rich) = pair(&campaign);
        let third = campaign
            .active_homes
            .iter()
            .copied()
            .find(|&home| home != poor && home != rich)
            .unwrap();
        lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
        lend(&mut campaign, third, Lender::Home(poor), 40, 400);
        campaign.credit_moved(poor, third);
        assert_eq!(campaign.household_debt(poor), 0);
        assert_eq!(
            campaign.household_debt(third),
            100,
            "its own claim on itself is void"
        );
        assert_eq!(campaign.household_claims(rich), 100);
        assert_eq!(campaign.credit_books(), (100, 100));
    }

    #[test]
    fn a_riot_burns_what_the_poor_owe() {
        let (_world, mut campaign) = settled();
        let (poor, rich) = pair(&campaign);
        lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
        lend(&mut campaign, rich, Lender::Treasury(0), 60, 400);
        let riot = campaign.event_add(EventKind::Unrest, Some(0), &[], None, String::new());
        campaign.credit_riot(0, &[poor], riot);
        assert_eq!(campaign.household_debt(poor), 0);
        assert_eq!(
            campaign.household_debt(rich),
            60,
            "the rich keep their debts"
        );
        assert_eq!(campaign.credit_totals().forgiven, 100);
        assert_eq!(campaign.events.last().unwrap().cause, Some(riot));
        assert_eq!(campaign.credit_books(), (60, 60));
    }
}

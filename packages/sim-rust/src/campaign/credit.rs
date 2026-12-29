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
//! Credit was not always this. Each town lends the way its knowledge allows (`stages` in the
//! data, `credit/stages.rs`): first favours by word between kin and neighbours, with no interest
//! and nothing to seize; then tallied debts with interest and seizure; then contracts under
//! written law, which pledge the wage, let the treasury lend and pay for a house; then banking,
//! where several lenders share each loan at a lower rate. A town that loses the techniques falls
//! back.
//!
//! Around it: a default sours the lender on the debtor and costs the debtor their name in town;
//! households under garnishment push the town's unrest; a riot burns what the poor owe. Debts
//! are paid before heirs, and a claim passes to the heirs of the lender.
//!
//! No dice. Switched on per game (`CampaignOptions::credit`, layout-2 extra flag 29), so earlier
//! saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

mod bank;
mod book;
mod collect;
mod estate;
mod lend;
mod stages;
mod temper;
#[cfg(test)]
mod tests;
pub use bank::BankView;
pub(super) use book::Book;
pub use book::{Claims, CreditTotals, Lender, Loan, Purpose, TownCredit};
use stages::Stage;
pub use temper::Manner;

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
struct HouseRules {
    limit_wage_permille: u64,
    term_months: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CargoRules {
    /// What a merchant may borrow for a cargo, per thousand of the coin they put in themselves.
    leverage_permille: u64,
    term_months: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BankRules {
    /// Share of a lender's spare coin deposited each month.
    deposit_permille: u64,
    /// The bank takes no new deposits while its chest is above this share of them.
    idle_permille: u64,
    /// Share of the deposits the bank keeps in coin.
    reserve_permille: u64,
    /// Yearly interest credited to depositors while the bank earns it.
    deposit_rate_permille: u64,
    /// Savers run when the bank's chest and claims fall below this share of its deposits.
    solvency_permille: u64,
    closed_months: u32,
    run_unrest: u32,
    /// The wealth levy, riots and the town's sense of inequality count deposits as the
    /// household's, and take from them when the purse falls short.
    deposits_seen: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    order: Order,
    hunger_at: u8,
    loan_days: u64,
    /// Whether bread on credit bears the stage's interest; houses and cargoes always do.
    bread_interest: bool,
    keep_days: u64,
    lend_permille: u64,
    treasury_keep_per_person: u64,
    repay_keep_days: u64,
    protect_days: u64,
    garnish_permille: u64,
    opinion_repaid: i8,
    unrest_weight: i64,
    riot_forgives_permille: u64,
    /// The stage of a game without the discovery layer.
    without_discoveries: String,
    /// The career whose households lend for a living where `guildFirst` holds.
    guild_track: String,
    house: HouseRules,
    cargo: CargoRules,
    bank: BankRules,
    stages: Vec<Stage>,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/credit.json"))
            .expect("Strata credit data");
        assert!(
            rules.loan_days > 0
                && rules.lend_permille <= 1_000
                && rules.garnish_permille <= 1_000
                && rules.riot_forgives_permille <= 1_000
                && rules.protect_days <= rules.repay_keep_days
                && rules.house.term_months > 0
                && rules.cargo.term_months > 0
                && rules.bank.deposit_permille <= 1_000
                && rules.bank.reserve_permille <= 1_000
                && rules.bank.solvency_permille <= 1_000
                && !rules.stages.is_empty()
                && rules.stages[0].needs.is_empty()
                && rules.stages[0].needs_any.is_empty()
                && rules.stages.iter().all(Stage::valid)
                && rules
                    .stages
                    .iter()
                    .all(|s| s.installment_permille <= rules.garnish_permille)
                && rules
                    .stages
                    .iter()
                    .any(|s| s.id == rules.without_discoveries)
                && careers::track_by_id(&rules.guild_track).is_some(),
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
        self.note_income(home, wages);
        if self.lending.on {
            self.lending.fit(self.homes.len());
            self.lending.earned[home] += wages;
            self.lending.today[home] += wages;
        }
    }

    /// A day's bread for a household at its town's price.
    pub(super) fn bread_cost(&self, home: usize) -> u64 {
        let household = &self.homes[home];
        u64::from(self.markets[household.town].price) * household.members.len() as u64
    }

    /// The first member, who signs for the household in the chronicle.
    pub(super) fn head(&self, home: usize) -> Option<usize> {
        self.homes[home].members.first().copied()
    }
}

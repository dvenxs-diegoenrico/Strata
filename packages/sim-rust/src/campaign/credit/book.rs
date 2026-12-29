//! The loan book and its read-only views (`credit.rs` holds the rules).
use super::super::*;
use std::collections::BTreeSet;

/// Who holds a claim: a household, a town's treasury, or a town's bank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lender {
    Home(usize),
    Treasury(usize),
    Bank(usize),
}

/// What a loan was taken for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Bread,
    /// The down payment of the household's house (`building.rs`).
    House,
    /// Part of a merchant's cargo, repaid from its sale (`trade.rs`).
    Cargo,
}

/// One loan: the lender's claim and the borrower's debt are this same record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loan {
    /// The household that owes.
    pub borrower: usize,
    pub lender: Lender,
    pub purpose: Purpose,
    /// The coins handed over.
    pub principal: u64,
    /// What is still owed, interest included.
    pub owed: u64,
    /// Days of the game it was made and it comes due.
    pub opened: u32,
    pub due: u32,
    /// The day the garnishment ends and the rest is written off, once in default.
    pub defaulted: Option<u32>,
    /// A kind creditor already gave it more time (`temper.rs`).
    pub forborne: bool,
    /// The town's chronicle entry for the month it was made in.
    pub(in super::super) event: usize,
    /// Coin of this loan struck from the vault and not yet returned to it.
    pub(in super::super) vault: u64,
}

/// Totals over the game, in coins unless said otherwise.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CreditTotals {
    /// Loans made, and how many of them by a treasury or the mint.
    pub loans: u32,
    pub public_loans: u32,
    pub lent: u64,
    /// Of them, loans for a house and their coins.
    pub house_loans: u32,
    pub house_lent: u64,
    /// Loans for a merchant's cargo and their coins.
    pub cargo_loans: u32,
    pub cargo_lent: u64,
    /// Interest charged when the loans were made.
    pub interest: u64,
    /// Paid back, seizures and garnished wages included.
    pub repaid: u64,
    /// Households that could not pay what came due in a month, and what was then taken by force.
    pub defaults: u32,
    pub seized: u64,
    /// Given up for lost: after the garnishment, or with a household that died out.
    pub written_off: u64,
    /// Burned by riots.
    pub forgiven: u64,
    /// Lent out of the mint's vault, and returned to it.
    pub from_vault: u64,
    pub retired: u64,
    /// Days a hungry household that could not pay found no credit: it was barred after a
    /// default, earned no wages to pledge, already owed all it may, or nobody could lend.
    /// The banks: coin deposited and withdrawn, interest credited to depositors, runs, and
    /// the deposits lost in them.
    pub deposited: u64,
    pub withdrawn: u64,
    pub deposit_interest: u64,
    pub bank_runs: u32,
    pub deposits_lost: u64,
    pub barred_days: u64,
    pub no_wage_days: u64,
    /// With `temper`: days a loan was not made to spare a low granary, days a hungry household
    /// was too proud to ask, and bread lent at interest by the greedy, in loans and coins.
    pub guarded_days: u64,
    pub proud_days: u64,
    pub usury_loans: u32,
    pub usury_lent: u64,
    /// Loans given more time, and bread given to who had no wage to pledge, in gifts and coins.
    pub forborne: u32,
    pub gifts: u32,
    pub given: u64,
    pub at_limit_days: u64,
    pub no_lender_days: u64,
}

/// A town's debt today.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TownCredit {
    /// Owed by the town's households.
    pub outstanding: u64,
    /// Of it, owed to a treasury, and to the town's bank.
    pub public: u64,
    pub bank: u64,
    pub debtors: u32,
    /// Households that hold a claim on a household of the town.
    pub lenders: u32,
    /// Households under garnishment.
    pub in_default: u32,
    /// Defaults since the start of the game.
    pub defaults: u32,
}

/// What one lender is owed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Claims {
    pub lender: Lender,
    pub owed: u64,
    pub debtors: u32,
}

#[derive(Debug, Clone, Default)]
pub(in super::super) struct Book {
    pub on: bool,
    /// People lend and ask by their character (`temper.rs`).
    pub temper: bool,
    /// What life taught each person, in points of greed, and the times each household failed to
    /// repay and has not made good since.
    pub lessons: BTreeMap<usize, i32>,
    pub failures: BTreeMap<usize, u8>,
    pub loans: Vec<Loan>,
    /// What each household owes: the liabilities side, kept apart from the loans.
    pub debt: Vec<u64>,
    /// Wages each household earned this month and the month before.
    pub earned: Vec<u64>,
    pub earned_last: Vec<u64>,
    /// Wages each household was paid today, not yet seen by its creditors.
    pub today: Vec<u64>,
    /// Day until which a household gets no credit.
    pub barred: BTreeMap<usize, u32>,
    /// The households that may lend in each town, richest first, and the week they were ranked.
    pub ranking: [Vec<usize>; MAX_TOWNS],
    pub ranked: Option<u32>,
    /// This month's chronicle entry per town, with the loans and coins it will tell.
    pub month_event: [Option<usize>; MAX_TOWNS],
    pub month_loans: [(u32, u64); MAX_TOWNS],
    pub month_houses: [(u32, u64); MAX_TOWNS],
    pub month_cargo: [(u32, u64); MAX_TOWNS],
    /// The way each town lends (an index into the data's stages), whether it has been read yet,
    /// and whether a test holds it fixed.
    pub stage: [usize; MAX_TOWNS],
    pub staged: bool,
    pub pinned: bool,
    /// Residents of each town at the last month's end.
    pub residents: [u32; MAX_TOWNS],
    /// The banks (`bank.rs`): each one's coin, each household's deposit and the town whose bank
    /// holds it, the day a failed bank reopens, and whether a withdrawal went unpaid this month.
    pub bank_vault: [u64; MAX_TOWNS],
    pub deposits: BTreeMap<usize, (usize, u64)>,
    pub bank_closed: [u32; MAX_TOWNS],
    pub bank_short: [bool; MAX_TOWNS],
    pub bank_runs: [u32; MAX_TOWNS],
    pub defaults: [u32; MAX_TOWNS],
    pub totals: CreditTotals,
}

impl Campaign {
    pub fn credit_enabled(&self) -> bool {
        self.lending.on
    }

    pub fn credit_totals(&self) -> CreditTotals {
        self.lending.totals
    }

    /// Every open loan, oldest first: who owes whom.
    pub fn loans(&self) -> &[Loan] {
        &self.lending.loans
    }

    /// The two sides of the books, each added up from its own record: what lenders are owed
    /// and what households owe. They are always equal.
    pub fn credit_books(&self) -> (u64, u64) {
        (
            self.lending.loans.iter().map(|loan| loan.owed).sum(),
            self.lending.debt.iter().sum(),
        )
    }

    /// Whether a household lends for a living: its head works in the lending trade.
    pub fn moneylender(&self, home: usize) -> bool {
        let track = careers::track_by_id(&super::rules().guild_track);
        self.homes[home]
            .members
            .first()
            .and_then(|&head| self.jobs.get(&head))
            .is_some_and(|job| Some(usize::from(job.track)) == track)
    }

    /// Of what households are owed on the island, the part owed to those who lend for a
    /// living: (owed to moneylenders, owed to all households).
    pub fn guild_claims(&self) -> (u64, u64) {
        let (mut guild, mut all) = (0, 0);
        for loan in &self.lending.loans {
            if let Lender::Home(home) = loan.lender {
                all += loan.owed;
                if self.moneylender(home) {
                    guild += loan.owed;
                }
            }
        }
        (guild, all)
    }

    /// What a household owes.
    pub fn household_debt(&self, home: usize) -> u64 {
        self.lending.debt.get(home).copied().unwrap_or(0)
    }

    /// What a household is owed.
    pub fn household_claims(&self, home: usize) -> u64 {
        let mine = |loan: &&Loan| loan.lender == Lender::Home(home);
        self.lending.loans.iter().filter(mine).map(|l| l.owed).sum()
    }

    pub fn town_credit(&self, town: usize) -> TownCredit {
        let mut view = TownCredit {
            defaults: self.lending.defaults[town],
            ..Default::default()
        };
        let (mut debtors, mut lenders, mut failed) =
            (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for loan in &self.lending.loans {
            if self.homes[loan.borrower].town != town {
                continue;
            }
            view.outstanding += loan.owed;
            debtors.insert(loan.borrower);
            match loan.lender {
                Lender::Home(home) => {
                    lenders.insert(home);
                }
                Lender::Treasury(_) => view.public += loan.owed,
                Lender::Bank(_) => view.bank += loan.owed,
            }
            if loan.defaulted.is_some() {
                failed.insert(loan.borrower);
            }
        }
        view.debtors = debtors.len() as u32;
        view.lenders = lenders.len() as u32;
        view.in_default = failed.len() as u32;
        view
    }

    /// The lenders of the island, the most owed first (ties: treasuries, then lowest number).
    pub fn creditors(&self) -> Vec<Claims> {
        let mut by_lender: BTreeMap<(u8, usize), (u64, BTreeSet<usize>)> = BTreeMap::new();
        for loan in &self.lending.loans {
            let key = match loan.lender {
                Lender::Treasury(town) => (0, town),
                Lender::Bank(town) => (2, town),
                Lender::Home(home) => (1, home),
            };
            let entry = by_lender.entry(key).or_default();
            entry.0 += loan.owed;
            entry.1.insert(loan.borrower);
        }
        let mut list: Vec<_> = by_lender
            .into_iter()
            .map(|((kind, id), (owed, debtors))| Claims {
                lender: match kind {
                    0 => Lender::Treasury(id),
                    1 => Lender::Home(id),
                    _ => Lender::Bank(id),
                },
                owed,
                debtors: debtors.len() as u32,
            })
            .collect();
        list.sort_by_key(|claims| std::cmp::Reverse(claims.owed));
        list
    }
}

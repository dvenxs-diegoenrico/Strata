//! The bank a town keeps once it knows banking: deposits, loans out of them, and runs.
//!
//! The households that could lend put part of their spare coin in the bank each month. The bank
//! lends it, keeping a reserve, and credits its depositors a share of what the loans earn. A
//! deposit is a claim on the bank, not coin: the coin is in the bank's chest or out on loan, so
//! the town holds more money than there is coin. A depositor who cannot pay for bread draws on
//! the deposit before borrowing.
//!
//! A run comes when a withdrawal cannot be paid, or when losses have eaten a good part of what
//! savers entrusted to it. Depositors are paid from the chest in proportion and lose the rest, the bank's loans
//! pass to the treasury, the town's unrest rises and the bank stays shut for some years.
//!
//! The chest is one of the island's coin accounts (`total_coins` counts it). No dice.
use super::super::*;
use super::{rules, Lender};

/// A town's bank today.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BankView {
    /// Whether the town keeps a bank that is open.
    pub open: bool,
    /// Coin in the chest.
    pub vault: u64,
    /// What it owes its depositors, and how many they are.
    pub deposits: u64,
    pub depositors: u32,
    /// What borrowers owe it.
    pub loans: u64,
    /// Times it has failed.
    pub runs: u32,
}

impl Campaign {
    /// Coin in the chests of all banks.
    pub(in super::super) fn bank_coin(&self) -> u64 {
        self.lending.bank_vault.iter().sum()
    }

    pub fn bank(&self, town: usize) -> BankView {
        let (deposits, depositors) = self.bank_deposits(town);
        BankView {
            open: self.bank_open(town),
            vault: self.lending.bank_vault[town],
            deposits,
            depositors,
            loans: self.bank_claims(town),
            runs: self.lending.bank_runs[town],
        }
    }

    /// What a household has in the bank.
    pub fn household_deposit(&self, home: usize) -> u64 {
        self.lending
            .deposits
            .get(&home)
            .map_or(0, |&(_, coins)| coins)
    }

    /// Money the island's households count as theirs: coin in circulation outside the banks'
    /// chests, plus their deposits.
    pub fn money_supply(&self) -> u64 {
        let deposits: u64 = self
            .lending
            .deposits
            .values()
            .map(|&(_, coins)| coins)
            .sum();
        self.circulating_coins() - self.bank_coin() + deposits
    }

    /// What a household has for the levy, a riot and the town's sense of who is rich: its
    /// purse, and its savings where the rules see them. The purse alone without banks.
    pub(in super::super) fn means(&self, home: usize) -> u64 {
        let coins = self.homes[home].coins;
        if self.lending.deposits.is_empty() || !rules().bank.deposits_seen {
            return coins;
        }
        coins + self.household_deposit(home)
    }

    /// Takes `amount` coins from a household for the levy or a riot, drawing on its savings
    /// when the purse falls short; the caller moves them on. Returns what was taken: all of it
    /// unless a bank could not pay (which marks it for a run).
    pub(in super::super) fn charge(&mut self, home: usize, amount: u64) -> u64 {
        if self.lending.deposits.is_empty() || !rules().bank.deposits_seen {
            self.homes[home].coins -= amount;
            return amount;
        }
        let short = amount.saturating_sub(self.homes[home].coins);
        if short > 0 {
            self.withdraw_savings(home, short);
        }
        let taken = amount.min(self.homes[home].coins);
        self.homes[home].coins -= taken;
        taken
    }

    pub(super) fn bank_open(&self, town: usize) -> bool {
        self.lending.on && self.stage(town).bank && self.day >= self.lending.bank_closed[town]
    }

    fn bank_deposits(&self, town: usize) -> (u64, u32) {
        let here = |&&(at, _): &&(usize, u64)| at == town;
        let held = self.lending.deposits.values().filter(here);
        held.fold((0, 0), |(coins, count), &(_, deposit)| {
            (coins + deposit, count + 1)
        })
    }

    fn bank_claims(&self, town: usize) -> u64 {
        let mine = |loan: &&super::Loan| loan.lender == Lender::Bank(town);
        self.lending.loans.iter().filter(mine).map(|l| l.owed).sum()
    }

    /// What the bank may lend: its chest above the reserve it keeps against its deposits.
    pub(super) fn bank_free(&self, town: usize) -> u64 {
        let reserve = self.bank_deposits(town).0 * rules().bank.reserve_permille / 1_000;
        self.lending.bank_vault[town].saturating_sub(reserve)
    }

    /// A household short of bread draws up to `wanted` coins from its deposit. An unpaid
    /// withdrawal marks the bank for a run. Returns the coins drawn.
    pub(super) fn withdraw_savings(&mut self, home: usize, wanted: u64) -> u64 {
        let Some(&(town, deposit)) = self.lending.deposits.get(&home) else {
            return 0;
        };
        let asked = wanted.min(deposit);
        let paid = asked.min(self.lending.bank_vault[town]);
        if paid < asked {
            self.lending.bank_short[town] = true;
        }
        if paid == 0 {
            return 0;
        }
        self.lending.bank_vault[town] -= paid;
        self.homes[home].coins += paid;
        self.lending.totals.withdrawn += paid;
        if paid == deposit {
            self.lending.deposits.remove(&home);
        } else {
            self.lending.deposits.insert(home, (town, deposit - paid));
        }
        paid
    }

    /// A household ended or joined another: its deposit goes with its heirs; with none, the
    /// bank keeps it.
    pub(super) fn deposit_inherited(&mut self, home: usize, heir: Option<usize>) {
        let Some((town, coins)) = self.lending.deposits.remove(&home) else {
            return;
        };
        let Some(heir) = heir else {
            return;
        };
        match self.lending.deposits.get_mut(&heir) {
            // The heir banks in another town: paid out in coin if the chest allows.
            Some(&mut (other, _)) if other != town => {
                let paid = coins.min(self.lending.bank_vault[town]);
                self.lending.bank_vault[town] -= paid;
                self.homes[heir].coins += paid;
                self.lending.totals.withdrawn += paid;
                self.lending.totals.deposits_lost += coins - paid;
            }
            Some(entry) => entry.1 += coins,
            None => {
                self.lending.deposits.insert(heir, (town, coins));
            }
        }
    }

    /// Month's end: deposits come in, depositors are credited what the bank earned, and a bank
    /// that cannot pay fails.
    pub(super) fn monthly_bank(&mut self, world: &mut World) {
        let rule = &rules().bank;
        for town in 0..self.town_count {
            let (deposits, _) = self.bank_deposits(town);
            if !self.bank_open(town) {
                // A town that lost banking, or whose bank is shut, winds up what is left.
                if deposits > 0 {
                    self.bank_fails(world, town, "el pueblo ya no sabe llevar un banco");
                }
                continue;
            }
            let short = std::mem::take(&mut self.lending.bank_short[town]);
            let worth = self.lending.bank_vault[town] + self.bank_claims(town);
            let sound = worth * 1_000 >= deposits * rule.solvency_permille;
            if deposits > 0 && (short || !sound) {
                let why = if short {
                    "no pudo atender un retiro"
                } else {
                    "había perdido demasiado de lo que le confiaron"
                };
                self.bank_fails(world, town, why);
                continue;
            }
            // Interest, only out of what the bank is worth above what it owes.
            let mut surplus = worth.saturating_sub(deposits);
            let homes: Vec<usize> = self.lending.deposits.keys().copied().collect();
            for home in homes {
                let (at, coins) = self.lending.deposits[&home];
                if at != town {
                    continue;
                }
                let interest = (coins * rule.deposit_rate_permille / 12_000).min(surplus);
                surplus -= interest;
                self.lending.deposits.insert(home, (town, coins + interest));
                self.lending.totals.deposit_interest += interest;
            }
            // New deposits from those who could lend, while the bank has use for them.
            for lender in self.lending.ranking[town].clone() {
                let (held, _) = self.bank_deposits(town);
                if held > 0 && self.lending.bank_vault[town] * 1_000 > held * rule.idle_permille {
                    break;
                }
                let home = &self.homes[lender];
                let elsewhere = |&(at, _): &(usize, u64)| at != town;
                if home.town != town
                    || home.members.is_empty()
                    || self.lending.deposits.get(&lender).is_some_and(elsewhere)
                {
                    continue;
                }
                let keep = self.bread_cost(lender) * rules().keep_days;
                let coins = home.coins.saturating_sub(keep) * rule.deposit_permille / 1_000;
                if coins == 0 {
                    continue;
                }
                self.homes[lender].coins -= coins;
                self.lending.bank_vault[town] += coins;
                self.lending.deposits.entry(lender).or_insert((town, 0)).1 += coins;
                self.lending.totals.deposited += coins;
            }
        }
    }

    /// The run: depositors share the chest in proportion and lose the rest; the bank's loans
    /// pass to the treasury (lost where there is none); the town is angry and the bank shuts.
    fn bank_fails(&mut self, world: &mut World, town: usize, why: &str) {
        let rule = &rules().bank;
        let (deposits, depositors) = self.bank_deposits(town);
        let vault = self.lending.bank_vault[town];
        let homes: Vec<usize> = self.lending.deposits.keys().copied().collect();
        let (mut paid_out, mut lost) = (0, 0);
        let mut savers = Vec::new();
        for home in homes {
            let (at, coins) = self.lending.deposits[&home];
            if at != town {
                continue;
            }
            self.lending.deposits.remove(&home);
            savers.extend(self.head(home));
            let paid = if deposits <= vault {
                coins
            } else {
                coins * vault / deposits
            };
            self.homes[home].coins += paid;
            paid_out += paid;
            lost += coins - paid;
        }
        self.lending.bank_vault[town] -= paid_out;
        // What is left in the chest, and what the bank was owed, go to the town.
        let left = std::mem::take(&mut self.lending.bank_vault[town]);
        self.treasury[town] += left;
        let mut loans = std::mem::take(&mut self.lending.loans);
        for loan in loans
            .iter_mut()
            .filter(|loan| loan.lender == Lender::Bank(town))
        {
            if self.state {
                loan.lender = Lender::Treasury(town);
            } else {
                let gone = self.cancel(loan);
                self.lending.totals.written_off += gone;
            }
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
        self.lending.bank_closed[town] = self.day + rule.closed_months * DAYS_PER_MONTH;
        self.lending.bank_short[town] = false;
        self.lending.bank_runs[town] += 1;
        self.lending.totals.bank_runs += 1;
        self.lending.totals.withdrawn += paid_out;
        self.lending.totals.deposits_lost += lost;
        if self.unrest_on {
            self.unrest[town] = (self.unrest[town] + rule.run_unrest).min(1_000);
        }
        let text = format!(
            "Corrida en el banco de {}, que {why}: {depositors} depositantes reclaman {deposits} monedas, cobran {paid_out} y pierden {lost}. El banco cierra.",
            TOWN_NAMES[town]
        );
        // "Why?" walks to the last default in town, or to the dearth that emptied the chest.
        let cause = self
            .events
            .iter()
            .rev()
            .take(2_000)
            .find(|e| e.kind == EventKind::Default && e.town == Some(town))
            .map(|e| e.id)
            .or(self.shortage_causes[town]);
        let told = self.event_add(EventKind::BankRun, Some(town), &[], cause, text.clone());
        self.psyche_befell(told, savers);
        world.log(text);
    }
}

//! What happens to debts and claims when households end or join, and when a town riots.
use super::super::*;
use super::{rules, Lender};

impl Campaign {
    /// The last member of a household is dying: its debts are paid before any heir takes the
    /// estate, and what the estate cannot pay is lost.
    pub(in super::super) fn credit_estate(&mut self, home: usize) {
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
    pub(in super::super) fn credit_heirs(&mut self, home: usize, town: usize, heir: Option<usize>) {
        if !self.lending.on {
            return;
        }
        self.lending.barred.remove(&home);
        self.deposit_inherited(home, heir);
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
    pub(in super::super) fn credit_moved(&mut self, from: usize, to: usize) {
        if !self.lending.on {
            return;
        }
        self.lending.fit(self.homes.len());
        self.deposit_inherited(from, Some(to));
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
    pub(in super::super) fn credit_riot(&mut self, town: usize, poor: &[usize], riot: usize) {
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
    pub(in super::super) fn credit_pressure(&self, town: usize) -> i64 {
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

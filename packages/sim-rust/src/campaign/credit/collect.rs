//! Collecting: instalments out of wages, the month's payments, defaults and write-offs.
use super::super::moments::coins;
use super::super::*;
use super::{rules, Lender, Loan};

/// What a household failed to pay this month, over all the loans that came due.
struct Failure {
    /// The first lender, by name; the chronicle counts the others.
    lender: String,
    cause: usize,
    creditors: Vec<usize>,
    loans: usize,
    seized: u64,
    owed: u64,
}

type Failures = BTreeMap<usize, Failure>;

impl Campaign {
    /// After wages and before bread: each debtor's oldest loan takes its share of the day's
    /// wages at the source, a larger one once in default, and only from what the household
    /// earns above its bread for the day.
    pub(in super::super) fn withhold_wages(&mut self) {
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
                self.stage(self.homes[loan.borrower].town)
                    .installment_permille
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

    /// Moves up to `amount` coins from the borrower to the lender. A loan struck from the vault
    /// returns its principal there first; the treasury keeps the interest.
    pub(super) fn pay(&mut self, loan: &mut Loan, amount: u64) -> u64 {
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
            Lender::Bank(town) => self.lending.bank_vault[town] += amount,
        }
        loan.owed -= amount;
        self.lending.debt[loan.borrower] -= amount;
        self.lending.totals.repaid += amount;
        amount
    }

    /// Strikes what is left of a loan off both sides of the books.
    pub(super) fn cancel(&mut self, loan: &mut Loan) -> u64 {
        let left = std::mem::take(&mut loan.owed);
        self.lending.debt[loan.borrower] -= left;
        left
    }

    fn lender_name(&self, world: &World, lender: Lender) -> String {
        match lender {
            Lender::Treasury(town) => format!("la tesorería de {}", TOWN_NAMES[town]),
            Lender::Bank(town) => format!("el banco de {}", TOWN_NAMES[town]),
            Lender::Home(home) => self
                .head(home)
                .map_or_else(|| "su acreedor".into(), |id| world.people[id].name(id)),
        }
    }

    /// Paid in full and in time: the lender thinks better of the debtor.
    fn thank(&mut self, loan: &Loan) {
        self.note_repaid(loan.borrower);
        let Lender::Home(lender) = loan.lender else {
            return;
        };
        if let (Some(debtor), Some(creditor)) = (self.head(loan.borrower), self.head(lender)) {
            self.move_opinion(creditor, debtor, rules().opinion_repaid);
        }
    }

    /// A loan came due and what could be taken did not cover it. What follows depends on how
    /// the debtor's town lends: a favour is simply lost, a tallied debt is lost after the
    /// seizure, a signed one is collected from the wage for some months. The household's
    /// failure of the month is one, however many lenders shared its loans (`tell_failures`).
    fn default_on(&mut self, world: &World, loan: &mut Loan, seized: u64, failed: &mut Failures) {
        let stage = self.stage(self.homes[loan.borrower].town);
        let until = self.day + stage.garnish_months * DAYS_PER_MONTH;
        let barred = self.lending.barred.entry(loan.borrower).or_insert(0);
        *barred = (*barred).max(until + stage.barred_months * DAYS_PER_MONTH);
        self.lending.totals.seized += seized;
        let creditor = match loan.lender {
            Lender::Home(home) => self.head(home),
            Lender::Treasury(_) | Lender::Bank(_) => None,
        };
        if let (Some(debtor), Some(creditor)) = (self.head(loan.borrower), creditor) {
            self.move_opinion(creditor, debtor, -stage.opinion_default);
            self.harden(creditor);
        }
        let lender = self.lender_name(world, loan.lender);
        let failure = failed.entry(loan.borrower).or_insert_with(|| Failure {
            lender,
            cause: loan.event,
            creditors: Vec::new(),
            loans: 0,
            seized: 0,
            owed: 0,
        });
        failure.loans += 1;
        failure.seized += seized;
        failure.owed += loan.owed;
        if let Some(id) = creditor.filter(|id| !failure.creditors.contains(id)) {
            failure.creditors.push(id);
        }
        if stage.garnish_months > 0 {
            loan.defaulted = Some(until);
        } else {
            let lost = self.cancel(loan);
            self.lending.totals.written_off += lost;
        }
    }

    /// One default per household that failed this month: its name in town suffers once, and the
    /// chronicle tells it once, with everyone it owed.
    fn tell_failures(&mut self, world: &World, failed: Failures) {
        for (home, failure) in failed {
            let town = self.homes[home].town;
            let stage = self.stage(town);
            self.lending.totals.defaults += 1;
            self.lending.defaults[town] += 1;
            self.note_failure(home);
            let debtor = self.head(home);
            if let Some(debtor) = debtor {
                self.shift_standing(debtor, [0, -stage.standing_default]);
            }
            let name = debtor.map_or_else(|| "Un hogar".into(), |id| world.people[id].name(id));
            let Failure { seized, owed, .. } = failure;
            let lender = match failure.loans {
                1 => failure.lender,
                2 => format!("{} y a otro acreedor", failure.lender),
                n => format!("{} y a otros {} acreedores", failure.lender, n - 1),
            };
            let taken = match seized {
                0 => "no hay monedas que embargar, y pierde".to_owned(),
                _ => format!("le embargan {} y", coins(seized)),
            };
            let text = if stage.garnish_months > 0 {
                format!(
                    "{name} no pudo devolver lo que debía a {lender}: {taken} parte del jornal durante {} meses; aún debe {owed}.",
                    stage.garnish_months
                )
            } else if stage.seizes {
                format!(
                    "{name} no pudo devolver lo que debía a {lender}: {}; lo que falta, {}, se da por perdido.",
                    if seized == 0 {
                        "no hay monedas que embargar".to_owned()
                    } else {
                        format!("le embargan {}", coins(seized))
                    },
                    coins(owed)
                )
            } else {
                format!(
                    "{name} no devolvió el favor que debía a {lender}: {owed} monedas que ya nadie espera, y un nombre peor en el pueblo."
                )
            };
            let actors: Vec<usize> = debtor.into_iter().chain(failure.creditors).collect();
            let told = self.event_add(
                EventKind::Default,
                Some(town),
                &actors,
                Some(failure.cause),
                text,
            );
            // With nobody left in the debtor's home, the first it names is a creditor.
            if debtor.is_some() {
                self.psyche_tone(told, -1);
            }
        }
    }

    /// Month's end, before the mint and the coin index: debtors pay, loans come due, garnished
    /// wages are taken, and the chronicle tells the month's lending.
    pub(in super::super) fn monthly_credit(&mut self, world: &mut World) {
        if !self.lending.on {
            return;
        }
        let rule = rules();
        self.lending.fit(self.homes.len());
        self.refresh_stages(Some(world));
        for town in 0..self.town_count {
            self.lending.residents[town] = world.towns[town].population;
        }
        let mut loans = std::mem::take(&mut self.lending.loans);
        let mut failed = Failures::new();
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
            if loan.owed > 0 && self.day >= loan.due && !self.forbears(loan) {
                let seized = if self.stage(self.homes[home].town).seizes {
                    let take = above(self, self.leaves_days(loan.lender, rule.protect_days));
                    self.pay(loan, take)
                } else {
                    0
                };
                if loan.owed > 0 {
                    self.default_on(world, loan, seized, &mut failed);
                    continue;
                }
            }
            if loan.owed == 0 {
                self.thank(loan);
            }
        }
        loans.retain(|loan| loan.owed > 0);
        self.lending.loans = loans;
        self.tell_failures(world, failed);
        for town in 0..self.town_count {
            let (bread, coins) = std::mem::take(&mut self.lending.month_loans[town]);
            let (houses, down) = std::mem::take(&mut self.lending.month_houses[town]);
            let (cargoes, stake) = std::mem::take(&mut self.lending.month_cargo[town]);
            let Some(event) = self.lending.month_event[town].take() else {
                continue;
            };
            let name = TOWN_NAMES[town];
            let mut parts = Vec::new();
            if bread > 0 {
                parts.push(format!(
                    "{bread} hogares sin con qué pagar el pan toman fiadas {coins} monedas"
                ));
            }
            if houses > 0 {
                parts.push(format!(
                    "{houses} hogares toman fiadas {down} monedas para levantar su casa"
                ));
            }
            if cargoes > 0 {
                parts.push(format!(
                    "{cargoes} mercaderes toman fiadas {stake} monedas para cargar grano"
                ));
            }
            let text = format!("En {name}, {}.", parts.join(" y "));
            self.events[event].text.clone_from(&text);
            world.log(text);
        }
        self.temper_month();
        self.monthly_bank(world);
        self.lending.earned_last = std::mem::take(&mut self.lending.earned);
        self.lending.earned.resize(self.homes.len(), 0);
    }
}

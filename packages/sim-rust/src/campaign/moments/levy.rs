//! The moment of the levy: a month when the home could hide its savings from it. Whoever hides
//! and whoever lets the chance pass throw today's dice (`justice.rs`); the followed home is asked
//! once, and its answer stands for a year: to pay, to hide, or to do as character does each month.
//!
//! It is asked only when what is owed and the fine together are worth a day of its bread
//! (`askFromBreadDays`). For less, character decides in silence, as it does for any resident; that
//! gives no answer, so the next chance that is worth it is asked about. An answer already given
//! covers every chance of its year, however small, as the card says.
use super::super::justice::Filing;
use super::*;

#[cfg(test)]
mod tests;

/// Answers to the levy, in the order of the card.
pub(super) const PAY: usize = 0;
pub(super) const HIDE: usize = 1;

/// What a home owes this month.
#[derive(Clone, PartialEq, Eq)]
pub(in super::super) struct Levy {
    pub home: usize,
    /// The town it is owed to, wherever the home goes before it is paid.
    pub town: usize,
    pub due: u64,
    /// Not one of the richest fifth: with the treasury rules the town resents only these levies.
    pub street: bool,
    pub day: u32,
    /// Whether hiding it is found out: decided already, and told to nobody.
    pub noticed: bool,
}

/// What the followed life answered about the levy of the home it lives in.
#[derive(Clone, Debug)]
pub(super) struct Word {
    /// The day it is asked again.
    until: u32,
    /// Whether to hide it; `None` when it was left to character, which chooses month by month.
    hide: Option<bool>,
}

impl Campaign {
    /// A home had the chance to hide its levy, and character hides it or not (`hides`). What the
    /// followed home does instead, or `None` when character decides.
    pub(in super::super) fn levy_chance(
        &mut self,
        world: &mut World,
        levy: &mut Levy,
        hides: bool,
    ) -> Option<Filing> {
        let kind = MomentKind::Levy;
        let person = self
            .seat_in(world, levy.home)
            .filter(|_| self.surprises_on)?;
        let word = self.moments.levy_word.as_ref();
        let word = word.filter(|word| self.day < word.until);
        if word.is_none() && !self.levy_matters(world, levy) {
            return None;
        }
        if self.delegated(kind) {
            self.moments.totals.asked[kind as usize] += 1;
            return None;
        }
        let hide = match word.map(|word| word.hide) {
            Some(None) => return None,
            Some(Some(false)) => return Some(Filing::Honest),
            Some(Some(true)) => true,
            None => false,
        };
        // Character threw the dice of the watch only if it hides.
        if !hides {
            let seat = world.rng.stream("campaign.seat").expect("seat stream");
            levy.noticed = u64::from(roll(seat, 1_000)) < self.evader_catch(levy.town);
        }
        if hide {
            let filing = self.hide_levy(levy);
            if let Filing::Caught { fine } = filing {
                self.tell_evader(world, person, levy.due, fine);
            }
            return Some(filing);
        }
        let moment = Moment {
            person,
            usual: if hides { HIDE } else { PAY },
            about: About::Levy(levy.clone()),
        };
        self.arise(world, moment);
        Some(Filing::Asked)
    }

    /// Whether this levy is worth asking about.
    fn levy_matters(&self, world: &World, levy: &Levy) -> bool {
        let days = self.surprise_rules().levy.ask_from_bread_days;
        levy.due + self.evasion_fine(levy) >= days * self.day_cost(levy.home, world)
    }

    pub(super) fn levy_stands(&self, person: usize, levy: &Levy) -> bool {
        self.lives[person].household == levy.home
    }

    /// The answer acts on the levy it was asked about and, while the same life is followed in the
    /// same home, on those of a year; character's (not `chosen`) leaves each month to character.
    pub(super) fn act_levy(
        &mut self,
        world: &World,
        person: usize,
        levy: &Levy,
        option: usize,
        chosen: bool,
    ) {
        let hide = option == HIDE;
        let caught = self.late_filing(levy, hide);
        if self.has_seat(person) {
            self.moments.levy_word = Some(Word {
                until: levy.day + self.surprise_rules().levy.answer_days,
                hide: chosen.then_some(hide),
            });
            if let Some((paid, fine)) = caught {
                self.tell_evader(world, person, paid, fine);
            }
        }
    }

    /// Whoever was asked is gone: those left at home do what character would have done, and
    /// nothing is owed by a home where nobody is left.
    pub(super) fn withdraw_levy(&mut self, levy: &Levy, usual: usize) {
        if !self.homes[levy.home].members.is_empty() {
            self.late_filing(levy, usual == HIDE);
        }
    }

    /// The levy of a home that was asked, a day late and up to the coin that is left. The town
    /// feels it with next month's. Returns what was paid and the fine of a home found out.
    fn late_filing(&mut self, levy: &Levy, hide: bool) -> Option<(u64, u64)> {
        let filing = if hide {
            self.hide_levy(levy)
        } else {
            Filing::Honest
        };
        let (paid, fine) = filing.takes(levy.due);
        // Savings in the bank answer for it as well as the purse (credit rules).
        let owed = (paid + fine).min(self.means(levy.home));
        let taken = self.charge(levy.home, owed);
        let paid = paid.min(taken);
        let fine = taken - paid;
        self.treasury[levy.town] += paid + fine;
        self.state_totals.wealth_levy += paid;
        if levy.street || !self.treasury_rules {
            self.late_levy[levy.town] += paid;
        }
        matches!(filing, Filing::Caught { .. }).then_some((paid, fine))
    }

    /// Tells the followed home, which hid its levy, that it was found out; what nobody noticed is
    /// not told.
    fn tell_evader(&mut self, world: &World, person: usize, paid: u64, fine: u64) {
        let taken = if paid + fine == 0 {
            "en casa no quedaban monedas".to_owned()
        } else {
            format!("pagó {} y {fine} de multa", coins(paid))
        };
        let text = format!(
            "{} escondió parte de sus ahorros al gravamen y se descubrió: {taken}.",
            world.people[person].name(person)
        );
        self.told(world, &[person], None, text);
    }

    pub(super) fn levy_face(&self, world: &World, person: usize, levy: &Levy) -> Face {
        let texts = &self.surprise_rules().levy;
        let paid = levy.due.min(self.means(levy.home));
        let fine = self.evasion_fine(levy);
        let fill = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{due}", &coins(levy.due))
                .replace("{paid}", &coins(paid))
                .replace("{fine}", &fine.to_string())
        };
        Face {
            choices: &texts.options,
            situation: fill(&texts.situation),
            costs: texts.options.iter().map(|o| fill(&o.cost)).collect(),
            blocked: vec![None; texts.options.len()],
            risk: vec![(HIDE, rules().risk(self.evader_catch(levy.town)))],
        }
    }
}

//! The moment of the levy: a month when the home could hide its savings from it. Whoever hides
//! and whoever lets the chance pass throw today's dice (`justice.rs`); the followed home says it
//! once, and its word stands for a year.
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

/// What the followed life said about the levy of its home.
#[derive(Clone, Debug)]
pub(super) struct Word {
    home: usize,
    /// The day it is asked again.
    until: u32,
    hide: bool,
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
        if self.delegated(kind) {
            self.moments.totals.asked[kind as usize] += 1;
            return None;
        }
        let word = self.moments.levy_word.as_ref();
        let word = word
            .filter(|word| word.home == levy.home && self.day < word.until)
            .map(|word| word.hide);
        if word == Some(false) {
            return Some(Filing::Honest);
        }
        // Character threw the dice of the watch only if it hides.
        if !hides {
            let seat = world.rng.stream("campaign.seat").expect("seat stream");
            levy.noticed = u64::from(roll(seat, 1_000)) < self.evader_catch(levy.town);
        }
        if word == Some(true) {
            let filing = self.hide_levy(levy);
            self.tell_evader(world, person, filing.takes(levy.due));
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

    pub(super) fn levy_stands(&self, person: usize, levy: &Levy) -> bool {
        self.lives[person].household == levy.home
    }

    /// The answer acts on the levy it was asked about and, while the same life is followed, on
    /// those of a year.
    pub(super) fn act_levy(&mut self, world: &World, person: usize, levy: &Levy, option: usize) {
        let hide = option == HIDE;
        let taken = self.late_filing(levy, hide);
        if self.has_seat(person) {
            self.moments.levy_word = Some(Word {
                home: levy.home,
                until: levy.day + rules::surprises().levy.answer_days,
                hide,
            });
            if hide {
                self.tell_evader(world, person, taken);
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
    /// feels it with next month's. Returns what was paid and the fine.
    fn late_filing(&mut self, levy: &Levy, hide: bool) -> (u64, u64) {
        let filing = if hide {
            self.hide_levy(levy)
        } else {
            Filing::Honest
        };
        let (paid, fine) = filing.takes(levy.due);
        let home = &mut self.homes[levy.home];
        let paid = paid.min(home.coins);
        home.coins -= paid + fine;
        self.treasury[levy.town] += paid + fine;
        self.state_totals.wealth_levy += paid;
        if levy.street || !self.treasury_rules {
            self.late_levy[levy.town] += paid;
        }
        (paid, fine)
    }

    /// Tells the followed home, which hid its levy, that it was found out; what nobody noticed is
    /// not told.
    fn tell_evader(&mut self, world: &World, person: usize, (paid, fine): (u64, u64)) {
        if paid + fine == 0 {
            return;
        }
        let text = format!(
            "{} escondió el gravamen y se descubrió: pagó {paid} monedas y {fine} de multa.",
            world.people[person].name(person)
        );
        self.told(world, &[person], None, text);
    }

    pub(super) fn levy_face(&self, world: &World, person: usize, levy: &Levy) -> Face {
        let texts = &rules::surprises().levy;
        let due = levy.due.min(self.homes[levy.home].coins);
        let fine = self.evasion_fine(levy);
        let fill = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{due}", &due.to_string())
                .replace("{fine}", &fine.to_string())
        };
        Face {
            choices: &texts.options,
            situation: fill(&texts.situation),
            costs: texts.options.iter().map(|o| fill(&o.cost)).collect(),
            blocked: vec![None; texts.options.len()],
            risk: (HIDE, rules().risk(self.evader_catch(levy.town))),
        }
    }
}

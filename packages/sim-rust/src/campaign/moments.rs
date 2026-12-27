//! Moments (`data/people/moments.json`, option `choices`): decisions the world takes for everyone
//! and asks the followed life about. A moment is put aside with what character would do, and is
//! shown between two days; the answer acts at once. If a day begins with it unanswered, or the
//! player leaves that kind to character, the usual answer is taken, so the player is asked neither
//! more nor less often than anyone else is tried.
//!
//! What residents do needs the dice of `campaign.choices`; what only a card needs (whose house it
//! was that nobody robbed) those of `campaign.seat`, so holding a seat moves no other stream.
use super::people::change_opinion;
use super::rumors::Offence;
use super::*;
use std::collections::BTreeSet;

mod rules;
#[cfg(test)]
mod tests;
use self::rules::{rules, Choice};

/// Answers to a temptation, in the order of the card.
pub(super) const STEAL: usize = 0;
const LEAVE: usize = 1;
const WARN: usize = 2;

/// Saved by position: add new kinds at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MomentKind {
    Temptation,
    Match,
}

impl MomentKind {
    pub const ALL: [Self; 2] = [Self::Temptation, Self::Match];
}

/// Decisions of the followed life, and how many owners were warned by anyone.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceTotals {
    pub temptations: u32,
    pub matches: u32,
    pub warned: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum About {
    /// The home, and whether the watch will notice: decided already, and told to nobody.
    Theft { victim: usize, noticed: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Moment {
    person: usize,
    /// The option character takes.
    usual: usize,
    about: About,
}

impl Moment {
    fn kind(&self) -> MomentKind {
        match self.about {
            About::Theft { .. } => MomentKind::Temptation,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Moments {
    /// Oldest first.
    waiting: Vec<Moment>,
    /// Kinds this seat leaves to character.
    delegated: [bool; 2],
    totals: ChoiceTotals,
    /// Thefts of an answer, for the next day's gossip.
    pub(super) offences: Vec<Offence>,
    /// Choice events nobody could blame a later fall on.
    harmless: BTreeSet<usize>,
}

impl Moments {
    /// Another life is asked about everything again.
    pub(super) fn new_seat(&mut self) {
        self.delegated = [false; 2];
    }

    pub(super) fn harmless(&self, event: usize) -> bool {
        self.harmless.contains(&event)
    }
}

impl Campaign {
    pub fn choice_totals(&self) -> ChoiceTotals {
        self.moments.totals
    }

    /// Whether the player leaves this kind of moment to character.
    pub fn delegated(&self, kind: MomentKind) -> bool {
        self.moments.delegated[kind as usize]
    }

    fn has_seat(&self, person: usize) -> bool {
        self.choices_on && self.followed == Some(person)
    }

    /// Whether the player is asked about this: the followed life, and not left to character.
    fn is_asked(&self, person: usize, kind: MomentKind) -> bool {
        self.has_seat(person) && !self.delegated(kind)
    }

    /// Counts a temptation of the followed life; `true` when it is put aside for the player.
    pub(super) fn tempted(
        &mut self,
        person: usize,
        victim: usize,
        noticed: bool,
        usual: usize,
    ) -> bool {
        if !self.has_seat(person) {
            return false;
        }
        self.moments.totals.temptations += 1;
        let asked = self.is_asked(person, MomentKind::Temptation);
        if asked {
            self.moments.waiting.push(Moment {
                person,
                usual,
                about: About::Theft { victim, noticed },
            });
        }
        asked
    }

    /// Someone was tempted and character held: they pass by, or warn the owner.
    pub(super) fn resist(&mut self, world: &mut World, person: usize, pool: &[usize]) {
        let home = self.lives[person].household;
        let own = world.rng.stream("campaign.choices").expect("choice stream");
        let warns = roll(own, 1_000) < rules().warn_permille;
        let mut victim = None;
        if warns {
            victim = self.easy_home(pool, home, own);
        } else if self.has_seat(person) {
            let seat = world.rng.stream("campaign.seat").expect("seat stream");
            victim = self.easy_home(pool, home, seat);
        }
        let Some(victim) = victim else { return };
        if self.has_seat(person) {
            let seat = world.rng.stream("campaign.seat").expect("seat stream");
            let noticed = u64::from(roll(seat, 1_000)) < self.watch[world.people[person].town];
            let usual = if warns { WARN } else { LEAVE };
            if self.tempted(person, victim, noticed, usual) {
                return;
            }
        }
        if warns {
            self.warn(world, person, victim);
        }
    }

    fn warn(&mut self, world: &World, person: usize, victim: usize) {
        let owner = self.homes[victim].members[0];
        let points = &rules().warn_opinion;
        change_opinion(&mut self.lives[owner].opinions, person, points.owner);
        change_opinion(&mut self.lives[person].opinions, owner, points.own);
        self.moments.totals.warned += 1;
        let text = format!(
            "{} avisó a {} de que su casa estaba sin guardar.",
            world.people[person].name(person),
            world.people[owner].name(owner)
        );
        self.told(world, &[person, owner], text);
    }

    /// Records a choice that harmed nobody.
    fn told(&mut self, world: &World, who: &[usize], text: String) {
        let (person, town) = (who[0], world.people[who[0]].town);
        let cause = self.lives[person].hunger_cause;
        let event = self.event_add(EventKind::Choice, Some(town), who, cause, text);
        self.moments.harmless.insert(event);
    }

    /// Whether what the moment is about can still happen.
    fn stands(&self, world: &World, moment: &Moment) -> bool {
        world.people[moment.person].died.is_none()
            && match moment.about {
                About::Theft { victim, .. } => {
                    !self.homes[victim].members.is_empty()
                        && self.homes[victim].town == world.people[moment.person].town
                        && self.lives[moment.person].household != victim
                        && self.theft_terms(victim).0 > 0
                }
            }
    }

    /// The oldest moment waiting for `person`, if they are the followed one.
    fn waiting_for(&self, world: &World, person: usize) -> Option<usize> {
        self.moments
            .waiting
            .iter()
            .position(|moment| moment.person == person && self.stands(world, moment))
            .filter(|_| self.has_seat(person))
    }

    /// Does what was decided. `chosen` when the player said so, not character.
    fn act(&mut self, world: &World, moment: &Moment, option: usize, chosen: bool) {
        let person = moment.person;
        let name = world.people[person].name(person);
        match moment.about {
            About::Theft { victim, noticed } => {
                let owner = self.homes[victim].members[0];
                let other = world.people[owner].name(owner);
                match option {
                    STEAL => {
                        let cause = chosen.then(|| {
                            self.event_add(
                                EventKind::Choice,
                                Some(world.people[person].town),
                                &[person],
                                self.lives[person].hunger_cause,
                                format!("{name} decidió entrar en la casa de {other}."),
                            )
                        });
                        let offence = self.steal(world, person, victim, noticed, cause);
                        self.moments.offences.extend(offence);
                    }
                    WARN => self.warn(world, person, victim),
                    _ if chosen => {
                        let text = format!("{name} pudo robar en la casa de {other} y lo dejó.");
                        self.told(world, &[person], text);
                    }
                    _ => {}
                }
            }
        }
    }

    /// The start of a day: what still waits is decided by character.
    pub(super) fn settle_moments(&mut self, world: &World) {
        let waiting = std::mem::take(&mut self.moments.waiting);
        self.decide_alone(world, waiting);
    }

    fn decide_alone(&mut self, world: &World, moments: Vec<Moment>) {
        for moment in moments {
            if self.stands(world, &moment) {
                self.act(world, &moment, moment.usual, false);
            }
        }
    }

    fn moment(&self, world: &World, person: usize) -> Option<Card> {
        let moment = &self.moments.waiting[self.waiting_for(world, person)?];
        let life = &self.lives[person];
        let (choices, situation, other, first): (&'static [Choice; 3], _, _, _) = match moment.about
        {
            About::Theft { victim, .. } => {
                let texts = &rules().temptation;
                let situation = if self.desperate(person) {
                    &texts.desperate
                } else {
                    &texts.situation
                };
                let (take, fine) = self.theft_terms(victim);
                let fine = fine.min(self.homes[life.household].coins);
                let first = format!("+{take} monedas; si te ven, −{fine} y mala fama");
                let other = self.homes[victim].members[0];
                (&texts.options, situation, other, first)
            }
        };
        let names = |text: &str| {
            text.replace("{name}", &world.people[person].name(person))
                .replace("{other}", &world.people[other].name(other))
        };
        let watch = self.watch[world.people[person].town];
        let options = choices
            .iter()
            .enumerate()
            .map(|(index, choice)| CardOption {
                label: &choice.label,
                cost: if index == 0 {
                    first.clone()
                } else {
                    names(&choice.cost)
                },
                risk: if index != STEAL || watch < rules().medium_risk_from {
                    Risk::Low
                } else if watch < rules().high_risk_from {
                    Risk::Medium
                } else {
                    Risk::High
                },
                value: cards::VALUE_NAMES[choice.value()],
                blocked: None,
            })
            .collect();
        // The hunch follows temperament, not the usual answer: the card gives nothing away.
        let gut = choices
            .iter()
            .enumerate()
            .max_by_key(|(index, choice)| {
                (life.traits[choice.gut.index], std::cmp::Reverse(*index))
            })
            .map_or_else(String::new, |(_, choice)| choice.gut.text.clone());
        let advice = self.advice(
            world,
            person,
            choices
                .iter()
                .map(|choice| (&*choice.label, choice.value())),
        );
        Some(Card {
            person,
            situation: names(situation),
            options,
            gut,
            advice,
        })
    }

    fn answer(
        &mut self,
        world: &World,
        person: usize,
        option: Option<usize>,
    ) -> Result<(), &'static str> {
        self.room_for_order()?;
        let index = self
            .waiting_for(world, person)
            .ok_or("Esta persona no tiene una decisión pendiente.")?;
        if option.is_some_and(|option| option > 2) {
            return Err("Opción desconocida.");
        }
        let moment = self.moments.waiting.remove(index);
        self.act(
            world,
            &moment,
            option.unwrap_or(moment.usual),
            option.is_some(),
        );
        self.inputs.push(Input::Answer {
            tick: self.day * HOURS_PER_DAY,
            person,
            option: option.map(|option| option as u8),
        });
        Ok(())
    }

    fn delegate(
        &mut self,
        world: &World,
        person: usize,
        kind: MomentKind,
        on: bool,
    ) -> Result<(), &'static str> {
        self.room_for_order()?;
        if !self.has_seat(person) || world.people[person].died.is_some() {
            return Err("No llevas la vida de esta persona.");
        }
        if self.delegated(kind) == on {
            return Err("Ya se decide así.");
        }
        self.moments.delegated[kind as usize] = on;
        if on {
            let (now, rest) = std::mem::take(&mut self.moments.waiting)
                .into_iter()
                .partition(|moment| moment.person == person && moment.kind() == kind);
            self.moments.waiting = rest;
            self.decide_alone(world, now);
        }
        self.inputs.push(Input::Delegate {
            tick: self.day * HOURS_PER_DAY,
            person,
            kind,
            on,
        });
        Ok(())
    }
}

impl World {
    /// The decision waiting for the followed person, as a card. It says nothing of how it would
    /// end.
    pub fn moment(&self, person: usize) -> Option<Card> {
        if self.finished() {
            return None;
        }
        self.campaign.as_ref()?.moment(self, person)
    }

    /// Answers the moment `moment` shows; `None` lets the character decide. A command, so it is
    /// replayed.
    pub fn answer(&mut self, person: usize, option: Option<usize>) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.answer(world, person, option))
    }

    /// Leaves a kind of moment to the character from now on, or takes it back. A command, so it is
    /// replayed.
    pub fn delegate(
        &mut self,
        person: usize,
        kind: MomentKind,
        on: bool,
    ) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.delegate(world, person, kind, on))
    }

    /// Whether the followed person has something to decide: a moment, or a year to begin.
    pub fn waiting(&self) -> bool {
        self.campaign()
            .and_then(Campaign::followed)
            .is_some_and(|id| self.year_due(id) || self.moment(id).is_some())
    }
}

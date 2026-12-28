//! Moments (`data/people/moments.json`, option `choices`): decisions the world takes for everyone
//! and asks the followed life about. A moment is put aside with what character would do, and is
//! shown between two days; the answer acts at once. If a day begins with it unanswered, or the
//! player leaves that kind to character, the usual answer is taken, so the player is asked neither
//! more nor less often than anyone else is tried.
//!
//! What residents do needs the dice of `campaign.choices`; what only a card needs (whose house it
//! was that nobody robbed) those of `campaign.seat`, so holding a seat moves no other stream.
use super::careers::Seat;
use super::people::change_opinion;
use super::rumors::Offence;
use super::*;
use std::collections::BTreeSet;

mod matches;
mod promotion;
mod rules;
#[cfg(test)]
mod tests;
mod theft;
mod trade;
use self::rules::{rules, Choice};

pub(super) use theft::STEAL;

/// Saved by position: add new kinds at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MomentKind {
    Temptation,
    Match,
    /// A free seat of a trade (option `promotions`): to give, or to take.
    Promotion,
    /// The first trade of someone who comes of age (option `childhood`). It happens once in a life,
    /// so it is never left to character for good, and it stays last: no save keeps its position.
    FirstTrade,
}

impl MomentKind {
    /// Every kind that can be left to character, by position.
    pub const ALL: [Self; 3] = [Self::Temptation, Self::Match, Self::Promotion];
}

/// Decisions of the followed life, and how many owners were warned by anyone.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceTotals {
    pub temptations: u32,
    pub matches: u32,
    pub promotions: u32,
    pub trades: u32,
    pub warned: u32,
    /// Weeks given to a leaning in the years closed so far, and those nothing came of.
    pub planned_weeks: u32,
    pub lost_weeks: u32,
}

#[derive(Clone, PartialEq, Eq)]
enum About {
    /// The home, and whether the watch will notice: decided already, and told to nobody.
    Theft { victim: usize, noticed: bool },
    /// Who would marry them.
    Match { other: usize },
    /// A seat they give: who has most merit, and who else could have it.
    Seat {
        seat: Seat,
        best: usize,
        other: Option<usize>,
    },
    /// A seat they are offered, who comes next, and who had more merit.
    Offer {
        seat: Seat,
        next: Option<usize>,
        passed: Option<usize>,
    },
    /// The trades beside the usual one, and the skill anybody would begin with.
    Trade {
        taken: usize,
        home: Option<usize>,
        other: Option<usize>,
        skill: u16,
    },
}

/// Printing a game must not tell the player what no card does: whether the watch will notice.
impl std::fmt::Debug for About {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Theft { victim, .. } => f
                .debug_struct("Theft")
                .field("victim", victim)
                .finish_non_exhaustive(),
            Self::Match { other } => f.debug_struct("Match").field("other", other).finish(),
            Self::Seat { seat, best, other } => f
                .debug_struct("Seat")
                .field("seat", seat)
                .field("best", best)
                .field("other", other)
                .finish(),
            Self::Offer { seat, next, passed } => f
                .debug_struct("Offer")
                .field("seat", seat)
                .field("next", next)
                .field("passed", passed)
                .finish(),
            Self::Trade {
                taken,
                home,
                other,
                skill,
            } => f
                .debug_struct("Trade")
                .field("taken", taken)
                .field("home", home)
                .field("other", other)
                .field("skill", skill)
                .finish(),
        }
    }
}

/// What a card shows of a moment, beside the gut and the spouse's word.
struct Face {
    choices: &'static [Choice],
    situation: String,
    costs: Vec<String>,
    risk: Risk,
    /// An option that cannot be taken, and why.
    blocked: Option<(usize, &'static str)>,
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
            About::Match { .. } => MomentKind::Match,
            About::Seat { .. } | About::Offer { .. } => MomentKind::Promotion,
            About::Trade { .. } => MomentKind::FirstTrade,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Moments {
    /// Oldest first.
    waiting: Vec<Moment>,
    /// Kinds this seat leaves to character.
    delegated: [bool; MomentKind::ALL.len()],
    pub(super) totals: ChoiceTotals,
    /// Thefts of an answer, for the next day's gossip.
    pub(super) offences: Vec<Offence>,
    /// Choice events nobody could blame a later fall on.
    harmless: BTreeSet<usize>,
    /// The day each person who put a marriage off can be matched again.
    waits: BTreeMap<usize, u32>,
    /// Couples one of whom said no, the lower id first.
    refused: BTreeSet<[usize; 2]>,
}

impl Moments {
    /// Another life is asked about everything again.
    pub(super) fn new_seat(&mut self) {
        self.delegated = Default::default();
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
        self.moments.delegated.get(kind as usize) == Some(&true)
    }

    fn has_seat(&self, person: usize) -> bool {
        self.choices_on && self.followed == Some(person)
    }

    /// Whether the player is asked about this: the followed life, and not left to character.
    fn is_asked(&self, person: usize, kind: MomentKind) -> bool {
        self.has_seat(person) && !self.delegated(kind)
    }

    /// The hunger this person goes through now; the last one stays noted after they eat again.
    fn present_hunger(&self, person: usize) -> Option<usize> {
        let life = &self.lives[person];
        life.hunger_cause.filter(|_| life.hunger > 0)
    }

    /// Records a choice that harmed nobody.
    fn told(&mut self, world: &World, who: &[usize], cause: Option<usize>, text: String) -> usize {
        let town = world.people[who[0]].town;
        let event = self.event_add(EventKind::Choice, Some(town), who, cause, text);
        self.moments.harmless.insert(event);
        event
    }

    /// Whether what the moment is about can still happen.
    fn stands(&self, world: &World, moment: &Moment) -> bool {
        world.people[moment.person].died.is_none()
            && match moment.about {
                About::Theft { victim, .. } => self.theft_stands(world, moment.person, victim),
                About::Match { other } => self.match_stands(world, moment.person, other),
                About::Seat { seat, best, other } => self.seat_waits(world, seat, best, other),
                About::Offer { seat, next, .. } => {
                    self.seat_waits(world, seat, moment.person, next)
                }
                About::Trade { taken, .. } => self.trade_waits(moment.person, taken),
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
    fn act(&mut self, world: &mut World, moment: &Moment, option: usize, chosen: bool) {
        match moment.about {
            About::Theft { victim, noticed } => {
                self.act_theft(world, moment.person, victim, noticed, option, chosen);
            }
            About::Match { other } => {
                self.act_match(world, moment.person, other, option, chosen);
            }
            About::Seat { seat, best, other } => {
                self.act_seat(world, seat, best, other, option);
            }
            About::Offer { seat, next, passed } => {
                self.act_offer(world, moment.person, seat, [next, passed], option);
            }
            About::Trade {
                home, other, skill, ..
            } => {
                let track = [None, home, other][option];
                self.act_trade(world, moment.person, track, skill, chosen);
            }
        }
    }

    /// The start of a day: what still waits is decided by character.
    pub(super) fn settle_moments(&mut self, world: &mut World) {
        let waiting = std::mem::take(&mut self.moments.waiting);
        self.decide_alone(world, waiting);
    }

    fn decide_alone(&mut self, world: &mut World, moments: Vec<Moment>) {
        for moment in moments {
            if self.stands(world, &moment) {
                self.act(world, &moment, moment.usual, false);
            } else {
                if moment.kind() == MomentKind::FirstTrade {
                    self.end_childhood(moment.person);
                }
                self.withdraw(world, &moment);
            }
        }
    }

    fn face(&self, world: &World, moment: &Moment) -> Face {
        let person = moment.person;
        match moment.about {
            About::Theft { victim, .. } => self.theft_face(world, person, victim),
            About::Match { other } => self.match_face(world, person, other),
            About::Seat { seat, best, other } => self.seat_face(world, person, seat, best, other),
            About::Offer { seat, next, .. } => self.offer_face(world, person, seat, next),
            About::Trade {
                home, other, skill, ..
            } => self.trade_face(world, person, home, other, skill),
        }
    }

    fn moment(&self, world: &World, person: usize) -> Option<Card> {
        let moment = &self.moments.waiting[self.waiting_for(world, person)?];
        let life = &self.lives[person];
        let face = self.face(world, moment);
        let choices = face.choices;
        let options = choices
            .iter()
            .zip(face.costs)
            .enumerate()
            .map(|(index, (choice, cost))| CardOption {
                label: &choice.label,
                cost,
                risk: if index == 0 { face.risk } else { Risk::Low },
                value: cards::VALUE_NAMES[choice.value()],
                blocked: face
                    .blocked
                    .filter(|(at, _)| *at == index)
                    .map(|(_, why)| why),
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
            situation: face.situation,
            options,
            gut,
            advice,
        })
    }

    fn answer(
        &mut self,
        world: &mut World,
        person: usize,
        option: Option<usize>,
    ) -> Result<(), &'static str> {
        self.room_for_order()?;
        let index = self
            .waiting_for(world, person)
            .ok_or_else(|| self.nothing_to_answer(person))?;
        if let Some(option) = option {
            let face = self.face(world, &self.moments.waiting[index]);
            if option >= face.choices.len() {
                return Err("Opción desconocida.");
            }
            if let Some((_, why)) = face.blocked.filter(|(at, _)| *at == option) {
                return Err(why);
            }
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

    /// Why `person` cannot answer: nothing waits, or what waited is no longer possible.
    fn nothing_to_answer(&self, person: usize) -> &'static str {
        let mut waiting = self.moments.waiting.iter();
        match waiting.find(|moment| moment.person == person && self.has_seat(person)) {
            Some(moment) if moment.kind() == MomentKind::Match => "Esa boda ya no puede ser.",
            Some(moment) if moment.kind() == MomentKind::Promotion => "Esa plaza ya no se da.",
            Some(_) => "La ocasión ya pasó.",
            None => "Esta persona no tiene una decisión pendiente.",
        }
    }

    fn delegate(
        &mut self,
        world: &mut World,
        person: usize,
        kind: MomentKind,
        on: bool,
    ) -> Result<(), &'static str> {
        self.room_for_order()?;
        if !self.has_seat(person) || world.people[person].died.is_some() {
            return Err("No llevas la vida de esta persona.");
        }
        if kind == MomentKind::FirstTrade {
            return Err("Eso solo se elige una vez.");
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

    /// What the moment `moment` shows is about.
    pub fn moment_kind(&self, person: usize) -> Option<MomentKind> {
        let campaign = self.campaign.as_ref().filter(|_| !self.finished())?;
        let index = campaign.waiting_for(self, person)?;
        Some(campaign.moments.waiting[index].kind())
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

//! Moments (`data/people/moments.json`, option `choices`): decisions the world takes for everyone
//! and asks the followed life about. A moment is put aside with what character would do, and is
//! shown between two days; the answer acts at once. If a day begins with it unanswered, or the
//! player leaves that kind to character, the usual answer is taken, so the player is asked neither
//! more nor less often than anyone else is tried.
//!
//! Option `promotions` adds `Promotion`, a free seat of a trade (`careers/promotions.rs`), and
//! option `surprises` five kinds from `Accusation` on (`data/people/surprises.json`). Option
//! `childhood_surprises` adds the five of `young.rs`, which only come to children.
//!
//! Option `ties` adds `Visit` (`data/people/visits.json`), with the dice of `campaign.ties`.
//!
//! Option `deals` adds `Deal` and `Rent` (`data/people/deals.json`), which throw none.
//!
//! Option `bosses` adds `Shop` (`data/people/shop_cards.json`), which throws none.
//!
//! Option `customs` adds `Custom` (`data/people/tables.json`), without dice either.
//!
//! What residents do needs the dice of `campaign.choices` (`campaign.surprises` for the kinds of
//! that option; a promotion throws none); what only a card needs (whose house it was that nobody
//! robbed) those of `campaign.seat`, so holding a seat moves no other stream.
use super::careers::Seat;
use super::rumors::Offence;
use super::*;
use std::collections::BTreeSet;

mod about;
mod accusation;
mod asking;
mod card;
mod concern;
mod custom;
pub(super) use card::coins as amount;
mod leaving;
mod levy;
mod matches;
mod plea;
mod promotion;
mod property;
mod rising;
mod rules;
mod shop;
mod stakes;
#[cfg(test)]
mod tests;
mod theft;
mod trade;
mod visit;
mod young;
use self::about::{About, Moment};
pub(super) use self::card::coins;
use self::card::Face;
use self::leaving::Leaving;
use self::rules::rules;

pub use concern::{Concern, TableCard};
pub(super) use levy::Levy;
pub(super) use rising::Stance;
pub(super) use rules::REAL_BREAD;
pub use rules::SURPRISE_LEVEL;
pub use stakes::{Answers, Stakes};
pub(super) use theft::STEAL;

/// What each answer is to whoever it is news for (`Campaign::psyche_tone`): done for the other one,
/// a friend seen off, something dared, the other one let down, the truth told of them, and a
/// wedding they would not have.
const KINDNESS: i8 = 1;
const GOODBYE: i8 = 2;
const DARED: i8 = 3;
pub(super) const FAILED: i8 = -3;
const TOLD_ON: i8 = -4;
const REJECTED: i8 = -5;
pub use young::YoungTotals;

/// Saved by position: add new kinds at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MomentKind {
    Temptation,
    Match,
    /// A free seat of a trade (option `promotions`): to give, or to take.
    Promotion,
    /// From here on, those of option `surprises`.
    Accusation,
    Levy,
    Plea,
    Leaving,
    Rising,
    /// Someone at the door (option `ties`).
    Visit,
    /// An offer for something of theirs, or something on sale (option `deals`).
    Deal,
    /// Rent they are owed, or owe (option `deals`).
    Rent,
    /// What whoever runs a workshop has to decide (option `bosses`).
    Shop,
    /// A table to begin, or to take on (option `customs`).
    Custom,
    /// From here on, those of childhood (option `childhood_surprises`): a parent falls ill.
    SickParent,
    /// A parent thinks they did what a sibling did.
    Blamed,
    Dare,
    Bully,
    /// A friend's family leaves the town.
    Goodbye,
    /// The first trade of someone who comes of age (option `childhood`). It happens once in a life,
    /// so it is never left to character for good, and it stays last: no save keeps its position.
    FirstTrade,
}

impl MomentKind {
    /// Every kind of a grown life that can be left to character, by position.
    pub const ALL: [Self; 13] = [
        Self::Temptation,
        Self::Match,
        Self::Promotion,
        Self::Accusation,
        Self::Levy,
        Self::Plea,
        Self::Leaving,
        Self::Rising,
        Self::Visit,
        Self::Deal,
        Self::Rent,
        Self::Shop,
        Self::Custom,
    ];

    /// Those that only come to children, by position after [`Self::ALL`].
    pub const YOUNG: [Self; 5] = [
        Self::SickParent,
        Self::Blamed,
        Self::Dare,
        Self::Bully,
        Self::Goodbye,
    ];

    /// How many kinds can be left to character.
    pub const COUNT: usize = Self::ALL.len() + Self::YOUNG.len();
}

/// Decisions of the followed life, and how many owners were warned by anyone.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceTotals {
    pub temptations: u32,
    pub matches: u32,
    /// Only those the player was asked about.
    pub promotions: u32,
    pub trades: u32,
    pub warned: u32,
    /// Moments of the followed life by `MomentKind`, asked or left to character.
    pub asked: [u32; MomentKind::COUNT],
    /// Weeks given to a leaning in the years closed so far, and those nothing came of.
    pub planned_weeks: u32,
    pub lost_weeks: u32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Moments {
    /// Oldest first.
    waiting: Vec<Moment>,
    /// Kinds this seat leaves to character.
    delegated: [bool; MomentKind::COUNT],
    pub(super) totals: ChoiceTotals,
    /// Thefts of an answer, for the next day's gossip.
    pub(super) offences: Vec<Offence>,
    /// Choice events nobody could blame a later fall on.
    harmless: BTreeSet<usize>,
    /// The day each person who put a marriage off can be matched again.
    waits: BTreeMap<usize, u32>,
    /// Couples one of whom said no, the lower id first.
    refused: BTreeSet<[usize; 2]>,
    /// What this seat said about the levy of its home.
    levy_word: Option<levy::Word>,
    /// The day each home a neighbour turned to can be asked again.
    asked_until: BTreeMap<usize, u32>,
    /// The month each home that chose to stay in a crisis may think of leaving again.
    stays: BTreeMap<usize, u32>,
    /// What was wrong in each town when its crisis was last counted (`Campaign::troubles`).
    crises: [[bool; 5]; MAX_TOWNS],
    /// Homes that leave at dawn.
    bound: leaving::Bound,
    /// Who took a side in the rising of each town.
    stances: rising::Stances,
    /// What the day brought to children.
    young: young::YoungDays,
    /// What residents answered, for whoever measures.
    residents: Answers,
}

impl Moments {
    /// Another life is asked about everything again.
    pub(super) fn new_seat(&mut self) {
        self.delegated = Default::default();
        self.levy_word = None;
    }

    /// The followed life lives elsewhere now, and is asked about that home.
    pub(super) fn new_home(&mut self) {
        self.levy_word = None;
    }

    fn harmless(&self, event: usize) -> bool {
        self.harmless.contains(&event)
    }
}

/// One throw of `campaign.surprises`, of a thousand.
fn throw(world: &mut World) -> u32 {
    let own = world.rng.stream("campaign.surprises");
    roll(own.expect("surprise stream"), 1_000)
}

impl Campaign {
    /// Switches `surprises` on; its data is checked here, before the first day.
    pub(super) fn surprises_turn_on(&mut self) {
        rules::surprises();
        self.surprises_on = true;
        self.surprise_level = SURPRISE_LEVEL;
    }

    /// Which rules of surprises this game plays by.
    pub fn surprise_level(&self) -> u8 {
        self.surprise_level
    }

    /// Only for replays: the rules of surprises a save was played under, before its first day.
    pub(crate) fn set_surprise_level(&mut self, level: u8) -> Result<(), &'static str> {
        if level > SURPRISE_LEVEL {
            return Err("La partida usa reglas de sorpresas más nuevas que este programa.");
        }
        if self.day > 0 || level > 0 && !self.surprises_on {
            return Err("Archivo de partida inválido.");
        }
        self.surprise_level = level;
        Ok(())
    }

    fn surprise_rules(&self) -> &'static rules::Surprises {
        rules::surprises_at(self.surprise_level)
    }

    /// Whether the followed life is also asked about surprises (`CampaignOptions::surprises`).
    pub fn surprises_enabled(&self) -> bool {
        self.surprises_on
    }

    pub fn choice_totals(&self) -> ChoiceTotals {
        self.moments.totals
    }

    /// The kinds of a grown life that this game asks about.
    pub fn moment_kinds(&self) -> Vec<MomentKind> {
        let mut kinds = MomentKind::ALL.to_vec();
        kinds.retain(|&kind| self.has_kind(kind));
        kinds
    }

    /// Whether this game has a kind. Promotions and visits can be left to character even where
    /// nobody will ask about them: saves made so must load.
    fn has_kind(&self, kind: MomentKind) -> bool {
        use MomentKind::{Custom, Deal, Match, Promotion, Rent, Shop, Temptation, Visit};
        match kind {
            Temptation | Match | Promotion | Visit => true,
            Deal | Rent => self.deals_enabled(),
            Shop => self.bosses_enabled(),
            Custom => self.customs_enabled(),
            kind if MomentKind::YOUNG.contains(&kind) => self.childhood_surprises_enabled(),
            _ => self.surprises_on,
        }
    }

    /// Whether the player leaves this kind of moment to character.
    pub fn delegated(&self, kind: MomentKind) -> bool {
        self.moments.delegated.get(kind as usize) == Some(&true)
    }

    fn has_seat(&self, person: usize) -> bool {
        self.choices_on && self.followed == Some(person)
    }

    /// The followed person, when they can speak for this home: 16 or older, and its first member
    /// or that member's partner living in it.
    pub(super) fn seat_in(&self, world: &World, home: usize) -> Option<usize> {
        let id = self.followed.filter(|&id| self.has_seat(id))?;
        let first = *self.homes[home].members.first()?;
        let person = &world.people[id];
        let partner = world.people[first].partner == Some(id) && self.lives[id].household == home;
        (person.died.is_none() && person.age(world.month) >= 16 && (id == first || partner))
            .then_some(id)
    }

    /// Whether the player is asked about this: the followed life, and not left to character.
    pub(super) fn is_asked(&self, person: usize, kind: MomentKind) -> bool {
        self.has_seat(person) && !self.delegated(kind)
    }

    /// The hunger this person goes through now; the last one stays noted after they eat again.
    pub(super) fn present_hunger(&self, person: usize) -> Option<usize> {
        let life = &self.lives[person];
        life.hunger_cause.filter(|_| life.hunger > 0)
    }

    /// What someone thinks of another, 0 when they have no opinion.
    pub(super) fn opinion_of(&self, of: usize, about: usize) -> i8 {
        let mut opinions = self.lives[of].opinions.iter();
        let known = opinions.find(|(peer, _)| *peer == about);
        known.map_or(0, |(_, opinion)| *opinion)
    }

    /// Records a choice that no later loss of rank is blamed on.
    fn told(&mut self, world: &World, who: &[usize], cause: Option<usize>, text: String) -> usize {
        let town = world.people[who[0]].town;
        let event = self.event_add(EventKind::Choice, Some(town), who, cause, text);
        self.moments.harmless.insert(event);
        event
    }

    /// Whether this choice can explain why `person` lost their rank: with `surprises`, only one of
    /// their own, never what someone else did to them.
    pub(super) fn may_blame(&self, person: usize, event: usize) -> bool {
        !self.moments.harmless(event)
            && (!self.surprises_on || self.events[event].actors.first() == Some(&person))
    }

    /// With `surprises`, no later loss of rank is blamed on this choice either.
    pub(super) fn blame_nobody(&mut self, event: usize) {
        if self.surprises_on {
            self.moments.harmless.insert(event);
        }
    }

    /// The dice brought a moment: put aside when the player is asked, and done at once by anyone
    /// else.
    fn arise(&mut self, world: &mut World, moment: Moment) {
        if self.has_seat(moment.person) {
            let kind = moment.kind();
            self.moments.totals.asked[kind as usize] += 1;
            if self.is_asked(moment.person, kind) {
                self.moments.waiting.push(moment);
                return;
            }
        } else {
            self.moments.residents[moment.kind() as usize][moment.usual] += 1;
        }
        self.act(world, &moment, moment.usual, false);
    }

    /// The oldest moment waiting for `person`, if they are the followed one.
    fn waiting_for(&self, world: &World, person: usize) -> Option<usize> {
        self.moments
            .waiting
            .iter()
            .position(|moment| moment.person == person && self.stands(world, moment))
            .filter(|_| self.has_seat(person))
    }

    /// Whether something waits for this person's answer.
    pub(super) fn has_card(&self, world: &World, person: usize) -> bool {
        self.waiting_for(world, person).is_some()
    }

    /// The start of a day: what still waits is decided by character.
    pub(super) fn settle_moments(&mut self, world: &mut World) {
        let waiting = std::mem::take(&mut self.moments.waiting);
        self.decide_alone(world, waiting);
        self.leave_at_dawn(world);
    }

    fn decide_alone(&mut self, world: &mut World, moments: Vec<Moment>) {
        for moment in moments {
            if self.stands(world, &moment) {
                self.act(world, &moment, moment.usual, false);
            } else {
                self.withdraw(world, &moment);
            }
        }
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
            if let Some(reason) = face.blocked[option] {
                return Err(reason);
            }
        }
        let moment = self.moments.waiting.remove(index);
        self.act(
            world,
            &moment,
            option.unwrap_or(moment.usual),
            option.is_some(),
        );
        self.psyche_answered(world);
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
        if !self.has_kind(kind) {
            return Err("Esta partida no tiene esa decisión.");
        }
        if self.delegated(kind) == on {
            return Err("Ya se decide así.");
        }
        self.moments.delegated[kind as usize] = on;
        // An order of theirs no longer keeps character from their property.
        if on && kind == MomentKind::Deal {
            self.leave_property_to_character(person);
        }
        if on {
            let (now, rest) = std::mem::take(&mut self.moments.waiting)
                .into_iter()
                .partition(|moment| moment.person == person && moment.kind() == kind);
            self.moments.waiting = rest;
            self.decide_alone(world, now);
            self.psyche_answered(world);
        }
        // Whatever was answered about the levy ends here, the answer character just gave included:
        // taken back, the next chance is the player's.
        if kind == MomentKind::Levy {
            self.moments.levy_word = None;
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
        self.campaign.as_ref()?.moment_card(self, person)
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

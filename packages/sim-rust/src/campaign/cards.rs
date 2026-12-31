//! Decision cards (DESIGN §11.2 and §11.6): the world asks the player about one person,
//! each option shows a cost, a risk band and the value it serves, and delayed
//! consequences link back to the choice through event causes.
//!
//! Cards are a pure function of the state. A choice is one replay command; it moves money
//! only through the ledger helpers, so `total_coins` never changes except for wages the
//! firm pays out of its own account. Reputation is kept per audience (family, town):
//! what helps with one can hurt with the other.
use super::{
    rules::{life, VALUES},
    *,
};
use serde::Deserialize;
use std::sync::OnceLock;

pub(super) const VALUE_NAMES: [&str; 10] = [
    "riqueza", "estatus", "familia", "fe", "libertad", "orden", "justicia", "lealtad", "saber",
    "placer",
];
/// A value with its article, as a sentence says it.
fn the_value(name: &str) -> String {
    match name {
        "estatus" | "orden" | "saber" | "placer" => format!("el {name}"),
        _ => format!("la {name}"),
    }
}
pub const AUDIENCES: [&str; 2] = ["familia", "pueblo"];
const MAX_CARD_OPTIONS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Low,
    Medium,
    High,
    Unknown,
}

impl Risk {
    pub fn name(self) -> &'static str {
        ["bajo", "medio", "alto", "desconocido"][self as usize]
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCards {
    cooldown_days: u32,
    min_age: u32,
    cards: Vec<RawCard>,
}

#[derive(Deserialize)]
struct RawCard {
    trigger: Trigger,
    situation: String,
    options: Vec<RawOption>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Trigger {
    #[serde(rename_all = "camelCase")]
    Hunger {
        min_hunger: u8,
    },
    Illness,
    Fall,
}

#[derive(Deserialize)]
struct RawGut {
    #[serde(rename = "trait")]
    index: usize,
    text: String,
}

#[derive(Deserialize)]
struct RawOption {
    label: String,
    value: String,
    risk: String,
    #[serde(default)]
    standing: [i8; 2],
    #[serde(default = "yes")]
    advisable: bool,
    gut: RawGut,
    effect: Effect,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone, Copy)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Effect {
    #[serde(rename_all = "camelCase")]
    Wage {
        days: u64,
        mood: u8,
        relief: u8,
    },
    Loan(Favour),
    Endure {
        mood: u8,
    },
    Heal {
        days: u64,
        shorten: u32,
    },
    Rest {
        shorten: u32,
        mood: u8,
    },
    Push {
        extend: u32,
        days: u64,
    },
    Humble {
        skill: u16,
        mood: u8,
    },
    Switch,
    Appeal {
        base: u32,
        failed: i8,
    },
}

/// A loan between people: how it is asked for, its terms, and what comes of it.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub(super) struct Favour {
    source: Source,
    days: u64,
    pub(super) due_days: u32,
    interest_percent: u64,
    accept_base: u32,
    refused: i8,
    owed: i8,
    repaid: i8,
    defaulted: i8,
    repaid_standing: [i8; 2],
    defaulted_standing: [i8; 2],
    relief: u8,
}

impl Favour {
    /// What is owed for `amount` coins, interest included.
    pub(super) fn back(&self, amount: u64) -> u64 {
        amount + amount * self.interest_percent / 100
    }
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Source {
    Kin,
    Neighbour,
}

struct Rule {
    label: &'static str,
    value: usize,
    risk: Risk,
    standing: [i8; 2],
    advisable: bool,
    gut_trait: usize,
    gut: &'static str,
    effect: Effect,
}

struct CardRule {
    trigger: Trigger,
    situation: String,
    options: Vec<Rule>,
}

struct Cards {
    cooldown_days: u32,
    min_age: u32,
    cards: Vec<CardRule>,
}

fn leak(text: String) -> &'static str {
    // Rules tables live for the whole run, like every other data table.
    Box::leak(text.into_boxed_str())
}

fn cards() -> &'static Cards {
    static CARDS: OnceLock<Cards> = OnceLock::new();
    CARDS.get_or_init(|| {
        let raw: RawCards =
            serde_json::from_str(include_str!("../../../../data/people/cards.json"))
                .expect("Strata card data");
        let cards = raw
            .cards
            .into_iter()
            .map(|card| {
                assert!(
                    (2..=MAX_CARD_OPTIONS).contains(&card.options.len()),
                    "a card has 2 to {MAX_CARD_OPTIONS} options"
                );
                let options = card
                    .options
                    .into_iter()
                    .map(|option| Rule {
                        label: leak(option.label),
                        value: VALUES
                            .iter()
                            .position(|name| *name == option.value)
                            .expect("card value is one of the ten values"),
                        risk: match option.risk.as_str() {
                            "low" => Risk::Low,
                            "medium" => Risk::Medium,
                            "high" => Risk::High,
                            "unknown" => Risk::Unknown,
                            _ => panic!("card risk band"),
                        },
                        standing: option.standing,
                        advisable: option.advisable,
                        gut_trait: option.gut.index.min(6),
                        gut: leak(option.gut.text),
                        effect: option.effect,
                    })
                    .collect();
                CardRule {
                    trigger: card.trigger,
                    situation: card.situation,
                    options,
                }
            })
            .collect();
        Cards {
            cooldown_days: raw.cooldown_days,
            min_age: raw.min_age,
            cards,
        }
    })
}

/// The loan a neighbour makes, whoever asks for it.
pub(super) fn neighbour_loan() -> &'static Favour {
    let options = cards().cards.iter().flat_map(|card| &card.options);
    options
        .filter_map(|rule| match &rule.effect {
            Effect::Loan(favour) => Some(favour),
            _ => None,
        })
        .find(|favour| favour.source == Source::Neighbour)
        .expect("a card asks a neighbour for a loan")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardOption {
    pub label: &'static str,
    pub cost: String,
    pub risk: Risk,
    pub value: &'static str,
    /// Why the option cannot be taken right now.
    pub blocked: Option<&'static str>,
}

impl CardOption {
    /// What it is good for: "a la familia", "al orden".
    pub fn serves(&self) -> String {
        format!("a {}", the_value(self.value)).replacen("a el ", "al ", 1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub person: usize,
    pub situation: String,
    pub options: Vec<CardOption>,
    /// The character's own hunch. It follows their temperament, not the truth.
    pub gut: String,
    /// A spouse's opinion, coloured by what the spouse values.
    pub advice: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Obligation {
    pub creditor: usize,
    pub(super) creditor_home: usize,
    /// What is owed now, interest and late fees included.
    pub amount: u64,
    pub due: u32,
    pub(super) event: usize,
    pub(super) opinion_repaid: i8,
    pub(super) opinion_defaulted: i8,
    pub(super) standing_repaid: [i8; 2],
    pub(super) standing_defaulted: [i8; 2],
    pub(super) extended: bool,
}

/// A debt that cannot be paid is renegotiated once, with a late fee, then written off.
const LATE_FEE_PERCENT: u64 = 20;
const EXTENSION_DAYS: u32 = 14;
/// What the chronicle says of whoever keeps what they were lent.
const NEVER_PAID: &str = " nunca pagó a ";

fn standing_text(change: [i8; 2]) -> String {
    let parts: Vec<_> = change
        .iter()
        .zip(AUDIENCES)
        .filter(|(change, _)| **change != 0)
        .map(|(change, name)| format!("{name} {change:+}").replace('-', "−"))
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(", reputación {}", parts.join(" y "))
    }
}

impl Campaign {
    pub fn obligation(&self, person: usize) -> Option<Obligation> {
        self.obligations.get(&person).copied()
    }

    /// Standing with each audience: family and town, from -100 to 100.
    pub fn standing(&self, person: usize) -> [i8; 2] {
        self.standing.get(&person).copied().unwrap_or_default()
    }

    pub(super) fn shift_standing(&mut self, person: usize, change: [i8; 2]) {
        let entry = self.standing.entry(person).or_default();
        for (value, change) in entry.iter_mut().zip(change) {
            *value = value.saturating_add(change).clamp(-100, 100);
        }
    }

    /// A day's bread for this home, as cards and moments count it: what the market charges, which is
    /// one price a head whatever their age. Up to level 1 of the surprises it was counted by tenths
    /// of a ration, some nine times as much, and games of then still replay so.
    pub(super) fn day_cost(&self, home: usize, world: &World) -> u64 {
        if self.surprise_level() >= moments::REAL_BREAD {
            return self.bread_cost(home);
        }
        let price = u64::from(self.markets[self.homes[home].town].price);
        self.homes[home]
            .members
            .iter()
            .map(|&id| {
                let age = world.people[id].age(world.month);
                let ration = (life().stages[life().stage(age)].ration_permille / 100).max(1);
                u64::from(ration) * price
            })
            .sum()
    }

    /// The richest relative or neighbour outside the household who can lend, ties to lowest id.
    fn lender(&self, world: &World, person: usize, source: Source, amount: u64) -> Option<usize> {
        let mine = &self.lives[person];
        let mut best: Option<(u64, usize)> = None;
        for &id in &world.living {
            let other = &self.lives[id];
            let kin = other.house == mine.house;
            if other.household == mine.household
                || world.people[id].town != world.people[person].town
                || kin != (source == Source::Kin)
                || self.homes[other.household].coins < amount * 2
            {
                continue;
            }
            let coins = self.homes[other.household].coins;
            if best.is_none_or(|(top, _)| coins > top) {
                best = Some((coins, id));
            }
        }
        best.map(|(_, id)| id)
    }

    /// The first card whose trigger holds for this person, if they may be asked now.
    fn active_card(&self, world: &World, person: usize) -> Option<&'static CardRule> {
        let rules = cards();
        let resident = world.people.get(person)?;
        let life = self.lives.get(person)?;
        if resident.died.is_some()
            || resident.age(world.month) < rules.min_age
            || self
                .card_cooldown
                .get(&person)
                .is_some_and(|&until| self.day < until)
        {
            return None;
        }
        rules.cards.iter().find(|card| match card.trigger {
            Trigger::Hunger { min_hunger } => life.hunger >= min_hunger,
            Trigger::Illness => life.condition.is_some(),
            Trigger::Fall => self.fall_of(person).is_some(),
        })
    }

    fn option_amount(&self, world: &World, person: usize, rule: &Rule) -> (u64, Option<usize>) {
        let home = self.lives[person].household;
        let day_cost = self.day_cost(home, world);
        match rule.effect {
            Effect::Wage { days, .. } | Effect::Push { days, .. } => {
                let firm = self.markets[world.people[person].town].firm / 10;
                ((day_cost * days).min(firm), None)
            }
            Effect::Loan(Favour { source, days, .. }) => {
                let amount = day_cost * days;
                (amount, self.lender(world, person, source, amount))
            }
            Effect::Heal { days, .. } => (day_cost * days, None),
            Effect::Endure { .. }
            | Effect::Rest { .. }
            | Effect::Humble { .. }
            | Effect::Switch
            | Effect::Appeal { .. } => (0, None),
        }
    }

    fn blocked(&self, world: &World, person: usize, rule: &Rule) -> Option<&'static str> {
        let (amount, lender) = self.option_amount(world, person, rule);
        let home = self.lives[person].household;
        match rule.effect {
            Effect::Wage { .. } | Effect::Push { .. } if amount == 0 => {
                Some("El mercado no puede pagar más horas.")
            }
            Effect::Loan(_) if self.obligations.contains_key(&person) => {
                Some("Ya debe un favor y no puede pedir otro.")
            }
            Effect::Loan(Favour { source, .. }) if lender.is_none() => Some(match source {
                Source::Kin => "Ningún pariente del pueblo puede prestar.",
                Source::Neighbour => "Ningún vecino puede prestar.",
            }),
            Effect::Appeal { .. }
                if self
                    .fall_of(person)
                    .is_none_or(|fall| !self.has_sponsor(world, person, fall.rank)) =>
            {
                Some("Nadie de su gremio puede avalarlo.")
            }
            Effect::Heal { .. } if self.practitioners[world.people[person].town] == 0 => {
                Some("No hay curandero en el pueblo.")
            }
            Effect::Heal { .. } if self.homes[home].coins < amount => {
                Some("En casa no alcanza el dinero.")
            }
            _ => None,
        }
    }

    /// What the card of this person is about, with who could lend what it asks for.
    pub(super) fn card_concern(&self, world: &World, person: usize) -> Option<Concern> {
        let card = self.active_card(world, person)?;
        let lender = |wanted: Source| {
            let mut rules = card.options.iter();
            rules.find_map(|rule| match rule.effect {
                Effect::Loan(favour) if favour.source == wanted => {
                    self.option_amount(world, person, rule).1
                }
                _ => None,
            })
        };
        Some(match card.trigger {
            Trigger::Hunger { .. } => Concern::Hunger {
                kin: lender(Source::Kin),
                neighbour: lender(Source::Neighbour),
            },
            Trigger::Illness => Concern::Illness,
            Trigger::Fall => Concern::Fall {
                track: usize::from(self.fall_of(person)?.track),
            },
        })
    }

    pub fn card(&self, world: &World, person: usize) -> Option<Card> {
        let card = self.active_card(world, person)?;
        let life = &self.lives[person];
        let options: Vec<_> = card
            .options
            .iter()
            .map(|rule| {
                let (amount, _) = self.option_amount(world, person, rule);
                let effect = match rule.effect {
                    Effect::Wage { mood, .. } => format!("+{amount} monedas, ánimo −{mood}"),
                    Effect::Loan(favour) => format!(
                        "+{amount} monedas, devuelves {} en {} días",
                        favour.back(amount),
                        favour.due_days
                    ),
                    Effect::Endure { .. } => "Sin coste, el hambre sigue".to_owned(),
                    Effect::Heal { shorten, .. } => {
                        format!("−{amount} monedas, la enfermedad dura {shorten} días menos")
                    }
                    Effect::Rest { shorten, .. } => {
                        format!("Sin coste, dura {shorten} días menos, sin jornal")
                    }
                    Effect::Push { extend, .. } => {
                        format!("+{amount} monedas, la enfermedad dura {extend} días más")
                    }
                    Effect::Humble { skill, mood } => {
                        format!("Habilidad +{skill}, ánimo −{mood}, conserva el oficio")
                    }
                    Effect::Switch => {
                        "Empieza de cero en otro oficio con la mitad de su habilidad".to_owned()
                    }
                    Effect::Appeal { base, .. } => {
                        format!("Si el aval llega recupera el rango ({base} % base)")
                    }
                };
                CardOption {
                    label: rule.label,
                    cost: format!("{effect}{}", standing_text(rule.standing)),
                    risk: rule.risk,
                    value: VALUE_NAMES[rule.value],
                    blocked: self.blocked(world, person, rule),
                }
            })
            .collect();
        // Gut feeling: the strongest temperament points at its own kind of option.
        let gut = card
            .options
            .iter()
            .enumerate()
            .max_by_key(|(index, rule)| (life.traits[rule.gut_trait], std::cmp::Reverse(*index)))
            .map_or_else(String::new, |(_, rule)| rule.gut.to_owned());
        let advice = self.advice(
            world,
            person,
            card.options
                .iter()
                .zip(&options)
                .filter(|(rule, option)| rule.advisable && option.blocked.is_none())
                .map(|(rule, _)| (rule.label, rule.value)),
        );
        let labels: Vec<_> = card.options.iter().map(|rule| rule.label).collect();
        let before = self.chosen_before(person, &labels);
        // Days since this illness began, when they were asked about it already.
        let days = (life.illness_event().zip(before.last))
            .filter(|(illness, (_, chosen))| illness < chosen)
            .map(|(illness, _)| self.day - self.events[illness].day);
        let ways = wording::wordings();
        let (way, situation) = match card.trigger {
            Trigger::Illness if days.is_some() => {
                (Some(&ways.illness), ways.illness.pick_still(person, before))
            }
            Trigger::Illness => (
                Some(&ways.illness),
                ways.illness.pick(&card.situation, person, before),
            ),
            Trigger::Hunger { .. } => (
                Some(&ways.hunger),
                ways.hunger.pick(&card.situation, person, before),
            ),
            Trigger::Fall => (None, card.situation.as_str()),
        };
        let last = way
            .zip(before.last)
            .map_or_else(String::new, |(way, last)| {
                way.last[0].replace("{choice}", &labels[last.0].to_lowercase())
            });
        let condition = life.condition.map_or("", |condition| condition.told());
        let (title, track) = self.fall_of(person).map_or(("", ""), |fall| {
            (
                super::rank_title(usize::from(fall.track), usize::from(fall.rank)),
                super::track_name(usize::from(fall.track)),
            )
        });
        Some(Card {
            person,
            situation: wording::fill(
                situation,
                &[
                    ("{name}", world.people[person].name(person)),
                    ("{condition}", condition.to_owned()),
                    ("{title}", title.to_lowercase()),
                    ("{track}", track.to_lowercase()),
                    ("{days}", days.unwrap_or(0).to_string()),
                    ("{times}", wording::times(before)),
                    ("{last}", last),
                ],
            ),
            options,
            gut,
            advice,
        })
    }

    /// What the spouse says: the option, given as its label and value, they care most about.
    pub(super) fn advice(
        &self,
        world: &World,
        person: usize,
        options: impl Iterator<Item = (&'static str, usize)>,
    ) -> Option<String> {
        let peer = world.people[person]
            .partner
            .filter(|&peer| world.people[peer].died.is_none())?;
        let (_, (label, value)) = options.enumerate().max_by_key(|(index, (_, value))| {
            (self.lives[peer].values[*value], std::cmp::Reverse(*index))
        })?;
        Some(format!(
            "{} aconseja «{}»: para {} importa mucho {}.",
            world.people[peer].name(peer),
            label.to_lowercase(),
            if world.people[peer].female {
                "ella"
            } else {
                "él"
            },
            the_value(VALUE_NAMES[value]),
        ))
    }

    pub(super) fn choose_card(
        &mut self,
        world: &mut World,
        person: usize,
        option: usize,
    ) -> Result<(), &'static str> {
        if self.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        let card = self
            .active_card(world, person)
            .ok_or("Esta persona no tiene una decisión pendiente.")?;
        let rule = card.options.get(option).ok_or("Opción desconocida.")?;
        if let Some(reason) = self.blocked(world, person, rule) {
            return Err(reason);
        }
        let (amount, lender) = self.option_amount(world, person, rule);
        let town = world.people[person].town;
        let home = self.lives[person].household;
        let name = world.people[person].name(person);
        let choice = self.event_add(
            EventKind::Choice,
            Some(town),
            &[person],
            None,
            format!("{name}{}{}».", wording::DECIDED, rule.label),
        );
        self.inputs.push(Input::Choice {
            tick: self.day * HOURS_PER_DAY,
            person,
            option: option as u8,
        });
        self.card_cooldown
            .insert(person, self.day + cards().cooldown_days);
        self.shift_standing(person, rule.standing);
        match rule.effect {
            Effect::Wage { mood, relief, .. } => {
                pay_wages(home, town, amount, &mut self.homes, &mut self.markets);
                let life = &mut self.lives[person];
                life.mood = life.mood.saturating_sub(mood);
                life.hunger = life.hunger.saturating_sub(relief);
            }
            Effect::Endure { mood } => {
                let life = &mut self.lives[person];
                life.mood = life.mood.saturating_sub(mood);
                life.hunger_cause = Some(choice);
            }
            Effect::Heal { shorten, .. } => {
                self.homes[home].coins -= amount;
                self.markets[town].firm += amount;
                self.shorten_illness(person, shorten);
            }
            Effect::Rest { shorten, mood } => {
                self.shorten_illness(person, shorten);
                let life = &mut self.lives[person];
                life.mood = life.mood.saturating_sub(mood);
            }
            Effect::Push { extend, .. } => {
                pay_wages(home, town, amount, &mut self.homes, &mut self.markets);
                self.lives[person].illness_until += extend;
                self.strained.insert(person);
            }
            Effect::Humble { skill, mood } => {
                self.boost_skill(person, skill);
                let life = &mut self.lives[person];
                life.mood = life.mood.saturating_sub(mood);
            }
            Effect::Switch => {
                let track = self.best_other_track(world, person);
                self.switch_track(world, person, track);
            }
            Effect::Appeal { base, failed } => {
                let chance =
                    (base as i32 + i32::from(self.standing(person)[1]) / 2).clamp(10, 90) as u64;
                let draw = {
                    let rng = world.rng.stream("campaign.cards").expect("card stream");
                    roll(rng, 100)
                };
                if u64::from(draw) < chance {
                    self.restore_rank(world, person);
                } else {
                    self.falls.remove(&person);
                    self.shift_standing(person, [0, -failed]);
                    self.event_add(
                        EventKind::Choice,
                        Some(town),
                        &[person],
                        Some(choice),
                        format!("Nadie quiso avalar a {name}."),
                    );
                }
            }
            Effect::Loan(favour) => {
                let lender = lender.expect("checked by blocked");
                let lender_name = world.people[lender].name(lender);
                let goodwill = self.lives[lender]
                    .opinions
                    .iter()
                    .find(|(peer, _)| *peer == person)
                    .map_or(0, |(_, value)| i32::from(*value));
                let chance = (favour.accept_base as i32
                    + goodwill / 2
                    + i32::from(self.lives[lender].traits[3]) / 10)
                    .clamp(10, 95) as u64;
                let draw = {
                    let rng = world.rng.stream("campaign.cards").expect("card stream");
                    roll(rng, 100)
                };
                if u64::from(draw) < chance {
                    transfer(&mut self.homes, self.lives[lender].household, home, amount);
                    self.move_opinion(lender, person, -favour.owed);
                    self.lives[person].hunger =
                        self.lives[person].hunger.saturating_sub(favour.relief);
                    let (back, due) = self.owe(person, lender, amount, choice, &favour);
                    self.event_add(
                        EventKind::Choice,
                        Some(town),
                        &[person, lender],
                        Some(choice),
                        format!(
                            "{lender_name} prestó {amount} monedas a {name}; debe devolver {back} el día {due}."
                        ),
                    );
                } else {
                    self.move_opinion(lender, person, -favour.refused);
                    self.event_add(
                        EventKind::Choice,
                        Some(town),
                        &[person, lender],
                        Some(choice),
                        format!("{lender_name} negó el favor a {name}."),
                    );
                }
            }
        }
        Ok(())
    }

    /// `debtor` got `amount` coins from `creditor`, as `event` tells, and owes them on these
    /// terms. Returns what is owed and the day it is due.
    pub(super) fn owe(
        &mut self,
        debtor: usize,
        creditor: usize,
        amount: u64,
        event: usize,
        terms: &Favour,
    ) -> (u64, u32) {
        let (back, due) = (terms.back(amount), self.day + terms.due_days);
        self.obligations.insert(
            debtor,
            Obligation {
                creditor,
                creditor_home: self.lives[creditor].household,
                amount: back,
                due,
                event,
                opinion_repaid: terms.repaid,
                opinion_defaulted: terms.defaulted,
                standing_repaid: terms.repaid_standing,
                standing_defaulted: terms.defaulted_standing,
                extended: false,
            },
        );
        (back, due)
    }

    fn shorten_illness(&mut self, person: usize, days: u32) {
        let life = &mut self.lives[person];
        life.illness_until = life.illness_until.saturating_sub(days).max(self.day + 1);
    }

    /// Debts come due at a fixed point of the daily order, after wages and purchases.
    /// An unpaid debt is renegotiated once with a late fee; the second default writes it off.
    pub(super) fn settle_debts(&mut self, world: &World) {
        let due: Vec<_> = self
            .obligations
            .iter()
            .filter(|(_, debt)| debt.due <= self.day)
            .map(|(&person, &debt)| (person, debt))
            .collect();
        for (person, debt) in due {
            let town = world.people[person].town;
            let name = world.people[person].name(person);
            let creditor = world.people[debt.creditor].name(debt.creditor);
            let origin = self.events[debt.event].day;
            let home = self.lives[person].household;
            let creditor_lives = !self.homes[debt.creditor_home].members.is_empty();
            let mut outcome = None;
            let text = if world.people[person].died.is_some() {
                self.obligations.remove(&person);
                format!("La deuda de {name} con {creditor} se perdió con su muerte.")
            } else if !creditor_lives {
                self.obligations.remove(&person);
                format!("{name} ya no tiene a quién devolver el favor.")
            } else if self.homes[home].coins >= debt.amount {
                self.obligations.remove(&person);
                transfer(&mut self.homes, home, debt.creditor_home, debt.amount);
                outcome = Some((debt.opinion_repaid, debt.standing_repaid));
                format!("{name} devolvió {} monedas a {creditor}.", debt.amount)
            } else if !debt.extended {
                let late = debt.amount + debt.amount * LATE_FEE_PERCENT / 100;
                if let Some(entry) = self.obligations.get_mut(&person) {
                    entry.amount = late;
                    entry.due = self.day + EXTENSION_DAYS;
                    entry.extended = true;
                }
                let half = |change: i8| change / 2;
                outcome = Some((
                    -half(debt.opinion_defaulted),
                    debt.standing_defaulted.map(half),
                ));
                format!(
                    "{name} no pudo pagar a {creditor}: la deuda sube a {late} monedas y vence el día {}.",
                    self.day + EXTENSION_DAYS
                )
            } else {
                self.obligations.remove(&person);
                outcome = Some((-debt.opinion_defaulted, debt.standing_defaulted));
                format!("{name}{NEVER_PAID}{creditor}: la deuda se dio por perdida.")
            };
            // A favour returned, or lost with a life, shames nobody.
            let blameless = outcome.is_none_or(|(opinion, _)| opinion > 0);
            if let Some((opinion, standing)) = outcome {
                if world.people[debt.creditor].died.is_none() {
                    self.move_opinion(debt.creditor, person, opinion);
                }
                self.shift_standing(person, standing);
            }
            let event = self.event_add(
                EventKind::Choice,
                Some(town),
                &[person, debt.creditor],
                Some(debt.event),
                format!("{text} Esto viene de la decisión del día {}.", origin + 1),
            );
            if text.contains(NEVER_PAID) {
                // Whoever trusted them was let down.
                self.psyche_tone(event, moments::FAILED);
            }
            if blameless {
                self.blame_nobody(event);
            }
        }
    }
}

impl World {
    pub fn card(&self, person: usize) -> Option<Card> {
        if self.finished() {
            return None;
        }
        self.campaign.as_ref()?.card(self, person)
    }

    pub fn choose_card(&mut self, person: usize, option: usize) -> Result<(), &'static str> {
        if self.finished() {
            return Err("La partida terminó.");
        }
        let mut campaign = self
            .campaign
            .take()
            .ok_or("Esta partida usa las reglas mensuales.")?;
        let result = campaign.choose_card(self, person, option);
        self.campaign = Some(campaign);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::Difficulty;

    #[test]
    fn a_value_is_named_with_its_article() {
        let said = VALUE_NAMES.map(the_value).join(", ");
        assert_eq!(
            said,
            "la riqueza, el estatus, la familia, la fe, la libertad, el orden, la justicia, \
             la lealtad, el saber, el placer"
        );
    }

    /// A hungry adult in a seeded world, with the household's earnings frozen in place.
    fn scenario(seed: u32) -> (World, usize) {
        let mut world = World::new_campaign(seed, 1_100, Difficulty::Gentle);
        world.advance_day();
        let person = world
            .living
            .iter()
            .copied()
            .find(|&id| world.people[id].age(world.month) >= 20)
            .expect("an adult");
        world.campaign.as_mut().unwrap().lives[person].hunger = 60;
        (world, person)
    }

    /// A day of bread is what the market takes from a home that eats a whole day: the same as credit
    /// counts. Games of the first two levels of surprises go on counting by tenths of a ration.
    #[test]
    fn a_day_of_bread_costs_what_the_market_charges() {
        let options = CampaignOptions {
            fish_trade: false,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        let mut campaign = world.campaign.take().unwrap();
        let child = |&id: &usize| world.people[id].age(world.month) < 12;
        let homes = campaign.active_homes.iter().copied();
        // The largest with a child: it eats less, and its bread is charged the same.
        let home = homes
            .filter(|&home| campaign.homes[home].members.iter().any(child))
            .max_by_key(|&home| campaign.homes[home].members.len())
            .unwrap();
        let town = campaign.homes[home].town;
        let heads = campaign.homes[home].members.len() as u64;
        let price = u64::from(campaign.markets[town].price);
        assert_eq!(campaign.day_cost(home, &world), price * heads);
        assert_eq!(campaign.day_cost(home, &world), campaign.bread_cost(home));
        for level in 0..=1 {
            campaign.set_surprise_level(level).unwrap();
            assert!(campaign.day_cost(home, &world) > 5 * price * heads);
        }
    }

    fn option(world: &World, person: usize, id: &str) -> usize {
        let wanted = match id {
            "extra" => "Trabajar horas extra",
            "kin" => "Pedir ayuda a un pariente",
            "neighbour" => "Pedir un favor a un vecino",
            _ => "Aguantar y esperar un reparto",
        };
        world
            .card(person)
            .unwrap()
            .options
            .iter()
            .position(|option| option.label == wanted)
            .unwrap()
    }

    fn make_kin(world: &mut World, person: usize) -> usize {
        let campaign = world.campaign.as_mut().unwrap();
        let town = world.people[person].town;
        let kin = world
            .living
            .iter()
            .copied()
            .find(|&id| {
                world.people[id].town == town
                    && campaign.lives[id].household != campaign.lives[person].household
            })
            .unwrap();
        campaign.lives[kin].house = campaign.lives[person].house;
        kin
    }

    #[test]
    fn a_card_needs_a_hungry_adult_and_shows_every_option_honestly() {
        let (mut world, person) = scenario(42);
        let card = world.card(person).expect("a hungry adult gets a card");
        assert_eq!(card.person, person);
        assert!((2..=6).contains(&card.options.len()));
        assert!(card.options.iter().all(|option| !option.cost.is_empty()
            && !option.risk.name().is_empty()
            && !option.value.is_empty()));
        assert!(card.options.iter().any(|option| option.risk == Risk::High));
        assert!(!card.gut.is_empty());
        world.campaign.as_mut().unwrap().lives[person].hunger = 10;
        assert!(world.card(person).is_none(), "fed people are not asked");
        let child = world
            .living
            .iter()
            .copied()
            .find(|&id| world.people[id].age(world.month) < 12)
            .unwrap();
        world.campaign.as_mut().unwrap().lives[child].hunger = 90;
        assert!(world.card(child).is_none(), "children do not decide");
    }

    #[test]
    fn every_option_keeps_the_money_total_and_marks_the_person() {
        for id in ["extra", "kin", "neighbour", "endure"] {
            let (mut world, person) = scenario(42);
            let kin = make_kin(&mut world, person);
            world.campaign.as_mut().unwrap().lives[kin].opinions.clear();
            let index = option(&world, person, id);
            let before = world.campaign().unwrap().total_coins();
            let home = world.campaign().unwrap().life(person).unwrap().household;
            let coins = world.campaign().unwrap().household(home).unwrap().coins;
            let events = world.campaign().unwrap().events().count();
            let mood = world.campaign().unwrap().life(person).unwrap().mood;
            world.choose_card(person, index).unwrap();
            let campaign = world.campaign().unwrap();
            assert_eq!(campaign.total_coins(), before, "{id} breaks the ledger");
            assert!(campaign.events().count() > events, "{id} leaves no record");
            let life = campaign.life(person).unwrap();
            let last = *life.history.last().unwrap();
            assert_eq!(campaign.event(last).unwrap().kind, EventKind::Choice);
            assert!(world.card(person).is_none(), "{id} can be answered twice");
            let now = campaign.household(home).unwrap().coins;
            match id {
                "extra" => assert!(
                    now > coins && life.mood < mood && life.hunger < 60,
                    "coins {coins}->{now} mood {mood}->{} hunger {}",
                    life.mood,
                    life.hunger
                ),
                "endure" => assert!(life.mood < mood && life.hunger_cause == Some(last)),
                _ => assert!(
                    campaign.obligation(person).is_some() == (now > coins),
                    "a loan either arrives with a debt or is refused"
                ),
            }
        }
    }

    #[test]
    fn a_refused_or_blocked_choice_is_rejected_cleanly() {
        let (mut world, person) = scenario(42);
        assert!(world.choose_card(person, 99).is_err());
        let kin = option(&world, person, "kin");
        assert!(world.card(person).unwrap().options[kin].blocked.is_some());
        assert!(world.choose_card(person, kin).is_err());
        assert!(world.campaign().unwrap().decisions().count() == 0);
        let fed = world.living[0];
        world.campaign.as_mut().unwrap().lives[fed].hunger = 0;
        assert!(world.choose_card(fed, 0).is_err());
    }

    /// Finds the first seed where the lender says yes so the delayed path can be followed.
    fn accepted_loan() -> (World, usize, usize, usize) {
        for seed in 1..60 {
            let (mut world, person) = scenario(seed);
            let kin = make_kin(&mut world, person);
            let index = option(&world, person, "kin");
            if world.choose_card(person, index).is_ok() {
                if let Some(debt) = world.campaign().unwrap().obligation(person) {
                    return (world, person, debt.creditor, kin);
                }
            }
        }
        panic!("no seed accepted the loan");
    }

    #[test]
    fn a_repaid_loan_lands_in_the_chronicle_with_its_cause() {
        let (mut world, person, creditor, _) = accepted_loan();
        let debt = world.campaign().unwrap().obligation(person).unwrap();
        let choice = world.campaign().unwrap().life(person).unwrap().history[0..]
            .iter()
            .copied()
            .find(|&id| world.campaign().unwrap().event(id).unwrap().kind == EventKind::Choice)
            .unwrap();
        let home = world.campaign().unwrap().life(person).unwrap().household;
        // The household can pay: park coins in the home from the market firm.
        {
            let campaign = world.campaign.as_mut().unwrap();
            let town = campaign.homes[home].town;
            let extra = campaign.markets[town].firm / 2;
            campaign.markets[town].firm -= extra;
            campaign.homes[home].coins += extra;
        }
        let goodwill = |world: &World| {
            world
                .campaign()
                .unwrap()
                .life(creditor)
                .unwrap()
                .opinions
                .iter()
                .find(|(peer, _)| *peer == person)
                .map_or(0, |(_, value)| i32::from(*value))
        };
        let owed = goodwill(&world);
        assert!(owed < 0, "owing a favour weighs on the lender's opinion");
        while world.campaign().unwrap().day() < debt.due {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        assert!(campaign.obligation(person).is_none());
        let landed = campaign
            .events()
            .find(|event| event.cause == Some(choice) && event.text.contains("devolvió"))
            .expect("the repayment is a chronicle event");
        assert!(landed.text.contains("Esto viene de la decisión del día"));
        assert!(landed.actors.contains(&creditor));
        assert!(goodwill(&world) > owed, "repaying earns the goodwill back");
    }

    /// Empties the borrower's home into the firm and stops wages so the next due day defaults.
    fn bankrupt(world: &mut World, person: usize) {
        let campaign = world.campaign.as_mut().unwrap();
        let home = campaign.lives[person].household;
        let town = campaign.homes[home].town;
        let all = std::mem::take(&mut campaign.homes[home].coins);
        campaign.markets[town].firm += all;
        campaign.markets[town].firm = 0;
    }

    #[test]
    fn an_unpaid_loan_is_renegotiated_once_then_written_off() {
        let (mut world, person, creditor, _) = accepted_loan();
        let debt = world.campaign().unwrap().obligation(person).unwrap();
        let standing = world.campaign().unwrap().standing(person);
        while world.campaign().unwrap().day() + 1 < debt.due {
            world.advance_day();
        }
        bankrupt(&mut world, person);
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let again = campaign
            .obligation(person)
            .expect("the debt is extended once");
        assert!(again.amount > debt.amount, "a late fee is added");
        assert_eq!(again.due, debt.due + 14);
        assert!(
            campaign.standing(person)[0] < standing[0],
            "family standing falls"
        );
        assert!(campaign
            .events()
            .any(|event| event.text.contains("la deuda sube")));
        while world.campaign().unwrap().day() + 1 < again.due {
            world.advance_day();
        }
        bankrupt(&mut world, person);
        world.advance_day();
        let campaign = world.campaign().unwrap();
        assert!(campaign.obligation(person).is_none());
        assert!(campaign
            .events()
            .any(|event| event.text.contains("se dio por perdida")));
        let opinion = campaign
            .life(creditor)
            .unwrap()
            .opinions
            .iter()
            .find(|(peer, _)| *peer == person)
            .map_or(0, |(_, value)| *value);
        assert!(
            opinion <= -20,
            "a broken promise is remembered, got {opinion}"
        );
    }

    #[test]
    fn standing_is_kept_per_audience() {
        // Asking a neighbour shames the family a little and builds ties in town;
        // asking a relative does the opposite.
        let (mut world, person) = scenario(42);
        make_kin(&mut world, person);
        let neighbour = option(&world, person, "neighbour");
        world.choose_card(person, neighbour).unwrap();
        let [family, town] = world.campaign().unwrap().standing(person);
        assert!(family < 0 && town > 0, "got {family}, {town}");
        let (mut world, person) = scenario(42);
        make_kin(&mut world, person);
        let kin = option(&world, person, "kin");
        world.choose_card(person, kin).unwrap();
        let [family, town] = world.campaign().unwrap().standing(person);
        assert!(family < 0 && town == 0, "got {family}, {town}");
    }

    #[test]
    fn interest_applies_to_neighbours_but_not_to_family() {
        let owed = |id: &str| {
            for seed in 1..80 {
                let (mut world, person) = scenario(seed);
                make_kin(&mut world, person);
                let index = option(&world, person, id);
                let before = world
                    .campaign()
                    .unwrap()
                    .household(world.campaign().unwrap().life(person).unwrap().household)
                    .unwrap()
                    .coins;
                if world.choose_card(person, index).is_ok() {
                    if let Some(debt) = world.campaign().unwrap().obligation(person) {
                        let home = world.campaign().unwrap().life(person).unwrap().household;
                        let lent =
                            world.campaign().unwrap().household(home).unwrap().coins - before;
                        return (lent, debt.amount);
                    }
                }
            }
            panic!("no loan accepted");
        };
        let (lent, back) = owed("kin");
        assert_eq!(back, lent, "the family charges nothing");
        let (lent, back) = owed("neighbour");
        assert_eq!(back, lent + lent / 10, "a neighbour charges ten percent");
    }

    fn sick_scenario(healer: bool) -> (World, usize) {
        sick_with_seed(42, healer)
    }

    fn sick_with_seed(seed: u32, healer: bool) -> (World, usize) {
        let (mut world, person) = scenario(seed);
        let campaign = world.campaign.as_mut().unwrap();
        campaign.lives[person].hunger = 0;
        campaign.lives[person].condition = Some(Condition::Fever);
        campaign.lives[person].illness_until = campaign.day + 20;
        let town = world.people[person].town;
        campaign.practitioners[town] = u32::from(healer);
        (world, person)
    }

    #[test]
    fn an_illness_card_trades_money_time_and_danger() {
        let labels = [
            "Buscar al curandero",
            "Guardar cama en casa",
            "Seguir trabajando",
        ];
        let until = |world: &World, person: usize| {
            world
                .campaign()
                .unwrap()
                .life(person)
                .unwrap()
                .illness_until
        };
        for (index, label) in labels.iter().enumerate() {
            let (mut world, person) = sick_scenario(true);
            let card = world.card(person).expect("the sick are asked");
            assert_eq!(card.options[index].label, *label);
            assert!(card.situation.contains("fiebre"));
            let total = world.campaign().unwrap().total_coins();
            let before = until(&world, person);
            world.choose_card(person, index).unwrap();
            assert_eq!(world.campaign().unwrap().total_coins(), total);
            match index {
                0 => assert_eq!(until(&world, person), before - 7),
                1 => assert_eq!(until(&world, person), before - 3),
                _ => {
                    assert_eq!(until(&world, person), before + 5);
                    assert!(world.campaign().unwrap().strained.contains(&person));
                }
            }
        }
        let (world, person) = sick_scenario(false);
        let card = world.card(person).unwrap();
        assert_eq!(
            card.options[0].blocked,
            Some("No hay curandero en el pueblo.")
        );
    }

    #[test]
    fn working_through_an_illness_raises_the_final_risk() {
        let deaths = |push: bool| {
            let mut dead = 0;
            for seed in 1..400 {
                let (mut world, person) = sick_with_seed(seed, false);
                {
                    // Pox with no medicine has a clearly visible base risk.
                    let campaign = world.campaign.as_mut().unwrap();
                    campaign.lives[person].condition = Some(Condition::Pox);
                    campaign.lives[person].illness_until = campaign.day + 1;
                }
                if push {
                    let last = world.card(person).unwrap().options.len() - 1;
                    world.choose_card(person, last).unwrap();
                    let campaign = world.campaign.as_mut().unwrap();
                    campaign.lives[person].illness_until = campaign.day + 1;
                }
                world.advance_day();
                dead += u32::from(world.person(person).died.is_some());
            }
            dead
        };
        let (resting, pushing) = (deaths(false), deaths(true));
        assert!(pushing > resting, "{pushing} should exceed {resting}");
    }

    #[test]
    fn enduring_hunger_chains_a_starvation_death_back_to_the_choice() {
        let (mut world, person) = scenario(42);
        let index = option(&world, person, "endure");
        world.choose_card(person, index).unwrap();
        let choice = *world
            .campaign()
            .unwrap()
            .life(person)
            .unwrap()
            .history
            .last()
            .unwrap();
        {
            let campaign = world.campaign.as_mut().unwrap();
            let home = campaign.lives[person].household;
            let town = campaign.homes[home].town;
            // A famine: no coins at home, nothing in the firm to pay wages, no grain to buy.
            campaign.homes[home].coins = 0;
            campaign.markets[town].firm = 0;
            campaign.markets[town].grain = 0;
            campaign.lives[person].hunger = 99;
        }
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let death = campaign
            .events()
            .find(|event| event.kind == EventKind::Death && event.actors == [person])
            .expect("starved");
        assert_eq!(death.cause, Some(choice));
    }
}

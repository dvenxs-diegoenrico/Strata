//! Decision cards (DESIGN §11.2 and §11.6): the world asks the player about one person,
//! each option shows a cost, a risk band and the value it serves, and delayed
//! consequences link back to the choice through event causes.
//!
//! Cards are a pure function of the state. A choice is one replay command; it moves money
//! only through the ledger helpers, so `total_coins` never changes except for wages the
//! firm pays out of its own account.
use super::{
    people::change_opinion,
    rules::{life, VALUES},
    *,
};
use serde::Deserialize;
use std::sync::OnceLock;

const VALUE_NAMES: [&str; 10] = [
    "riqueza", "estatus", "familia", "fe", "libertad", "orden", "justicia", "lealtad", "saber",
    "placer",
];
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
    hunger: RawCard,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCard {
    min_hunger: u8,
    min_age: u32,
    cooldown_days: u32,
    options: Vec<RawOption>,
}

#[derive(Deserialize)]
struct RawOption {
    label: String,
    value: String,
    risk: String,
    effect: Effect,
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
    #[serde(rename_all = "camelCase")]
    Loan {
        source: Source,
        days: u64,
        due_days: u32,
        accept_base: u32,
        refused: i8,
        owed: i8,
        repaid: i8,
        defaulted: i8,
        relief: u8,
    },
    Endure {
        mood: u8,
    },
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
    effect: Effect,
}

struct Cards {
    min_hunger: u8,
    min_age: u32,
    cooldown_days: u32,
    options: Vec<Rule>,
}

fn cards() -> &'static Cards {
    static CARDS: OnceLock<Cards> = OnceLock::new();
    CARDS.get_or_init(|| {
        let raw: RawCards =
            serde_json::from_str(include_str!("../../../../data/people/cards.json"))
                .expect("Strata card data");
        let hunger = raw.hunger;
        assert!(
            (2..=MAX_CARD_OPTIONS).contains(&hunger.options.len()),
            "a card has 2 to {MAX_CARD_OPTIONS} options"
        );
        let options = hunger
            .options
            .into_iter()
            .map(|option| Rule {
                // Labels live for the whole run, like every other rules table.
                label: Box::leak(option.label.into_boxed_str()),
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
                effect: option.effect,
            })
            .collect();
        Cards {
            min_hunger: hunger.min_hunger,
            min_age: hunger.min_age,
            cooldown_days: hunger.cooldown_days,
            options,
        }
    })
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
    pub amount: u64,
    pub due: u32,
    pub(super) event: usize,
    pub(super) repaid: i8,
    pub(super) defaulted: i8,
}

impl Campaign {
    pub fn obligation(&self, person: usize) -> Option<Obligation> {
        self.obligations.get(&person).copied()
    }

    fn day_cost(&self, home: usize, world: &World) -> u64 {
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

    fn card_ready(&self, world: &World, person: usize) -> bool {
        let rules = cards();
        world
            .people
            .get(person)
            .is_some_and(|resident| resident.died.is_none())
            && self.lives.get(person).is_some_and(|life| {
                life.hunger >= rules.min_hunger
                    && world.people[person].age(world.month) >= rules.min_age
            })
            && !self.obligations.contains_key(&person)
            && self
                .card_cooldown
                .get(&person)
                .is_none_or(|&until| self.day >= until)
    }

    fn option_amount(&self, world: &World, person: usize, rule: &Rule) -> (u64, Option<usize>) {
        let home = self.lives[person].household;
        match rule.effect {
            Effect::Wage { days, .. } => {
                let firm = self.markets[world.people[person].town].firm / 10;
                ((self.day_cost(home, world) * days).min(firm), None)
            }
            Effect::Loan { source, days, .. } => {
                let amount = self.day_cost(home, world) * days;
                (amount, self.lender(world, person, source, amount))
            }
            Effect::Endure { .. } => (0, None),
        }
    }

    fn blocked(&self, world: &World, person: usize, rule: &Rule) -> Option<&'static str> {
        let (amount, lender) = self.option_amount(world, person, rule);
        match rule.effect {
            Effect::Wage { .. } if amount == 0 => Some("El mercado no puede pagar más horas."),
            Effect::Loan { source, .. } if lender.is_none() => Some(match source {
                Source::Kin => "Ningún pariente del pueblo puede prestar.",
                Source::Neighbour => "Ningún vecino puede prestar.",
            }),
            _ => None,
        }
    }

    pub fn card(&self, world: &World, person: usize) -> Option<Card> {
        if !self.card_ready(world, person) {
            return None;
        }
        let rules = cards();
        let life = &self.lives[person];
        let options: Vec<_> = rules
            .options
            .iter()
            .map(|rule| {
                let (amount, _) = self.option_amount(world, person, rule);
                let cost = match rule.effect {
                    Effect::Wage { mood, .. } => {
                        format!("+{amount} monedas, ánimo −{mood}")
                    }
                    Effect::Loan { due_days, .. } => {
                        format!("+{amount} monedas, se devuelven en {due_days} días")
                    }
                    Effect::Endure { .. } => "Sin coste, el hambre sigue".to_owned(),
                };
                CardOption {
                    label: rule.label,
                    cost,
                    risk: rule.risk,
                    value: VALUE_NAMES[rule.value],
                    blocked: self.blocked(world, person, rule),
                }
            })
            .collect();
        // Gut feeling: the stronger temperament points at its own kind of option.
        let traits = life.traits;
        let hunches = [
            (
                traits[1],
                0usize,
                "Siempre has salido adelante a fuerza de trabajo.",
            ),
            (traits[3], 1, "Los tuyos no te dejarían pasar hambre."),
            (
                traits[2],
                2,
                "Un vecino siempre sabe cuándo hace falta una mano.",
            ),
            (traits[5], 3, "Seguro que esto se arregla solo."),
        ];
        let gut = hunches
            .iter()
            .max_by_key(|(strength, index, _)| (*strength, std::cmp::Reverse(*index)))
            .map_or_else(String::new, |(_, _, text)| (*text).to_owned());
        let advice = world.people[person]
            .partner
            .filter(|&peer| world.people[peer].died.is_none())
            .and_then(|peer| {
                let best = rules
                    .options
                    .iter()
                    .enumerate()
                    .filter(|(index, rule)| {
                        !matches!(rule.effect, Effect::Endure { .. })
                            && options[*index].blocked.is_none()
                    })
                    .max_by_key(|(index, rule)| {
                        (
                            self.lives[peer].values[rule.value],
                            std::cmp::Reverse(*index),
                        )
                    })?;
                Some(format!(
                    "{} aconseja «{}»: para {} importa mucho {}.",
                    world.people[peer].name(peer),
                    best.1.label.to_lowercase(),
                    if world.people[peer].female {
                        "ella"
                    } else {
                        "él"
                    },
                    VALUE_NAMES[best.1.value],
                ))
            });
        Some(Card {
            person,
            situation: format!(
                "{} pasa hambre y en casa no alcanza para comer. ¿Qué hace?",
                world.people[person].name(person)
            ),
            options,
            gut,
            advice,
        })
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
        if !self.card_ready(world, person) {
            return Err("Esta persona no tiene una decisión pendiente.");
        }
        let rules = cards();
        let rule = rules.options.get(option).ok_or("Opción desconocida.")?;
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
            format!("{name} decidió: «{}».", rule.label),
        );
        self.inputs.push(Input::Choice {
            tick: self.day * HOURS_PER_DAY,
            person,
            option: option as u8,
        });
        self.card_cooldown
            .insert(person, self.day + rules.cooldown_days);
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
            Effect::Loan {
                due_days,
                accept_base,
                refused,
                owed,
                repaid,
                defaulted,
                relief,
                ..
            } => {
                let lender = lender.expect("checked by blocked");
                let lender_name = world.people[lender].name(lender);
                let goodwill = self.lives[lender]
                    .opinions
                    .iter()
                    .find(|(peer, _)| *peer == person)
                    .map_or(0, |(_, value)| i32::from(*value));
                let chance = (accept_base as i32
                    + goodwill / 2
                    + i32::from(self.lives[lender].traits[3]) / 10)
                    .clamp(10, 95) as u64;
                let draw = {
                    let rng = world.rng.stream("campaign.cards").expect("card stream");
                    roll(rng, 100)
                };
                if u64::from(draw) < chance {
                    transfer(&mut self.homes, self.lives[lender].household, home, amount);
                    change_opinion(&mut self.lives[lender].opinions, person, -owed);
                    self.lives[person].hunger = self.lives[person].hunger.saturating_sub(relief);
                    let due = self.day + due_days;
                    self.obligations.insert(
                        person,
                        Obligation {
                            creditor: lender,
                            creditor_home: self.lives[lender].household,
                            amount,
                            due,
                            event: choice,
                            repaid,
                            defaulted,
                        },
                    );
                    self.event_add(
                        EventKind::Choice,
                        Some(town),
                        &[person, lender],
                        Some(choice),
                        format!(
                            "{lender_name} prestó {amount} monedas a {name}, a devolver el día {due}."
                        ),
                    );
                } else {
                    change_opinion(&mut self.lives[lender].opinions, person, -refused);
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

    /// Debts come due at a fixed point of the daily order, after wages and purchases.
    pub(super) fn settle_debts(&mut self, world: &World) {
        let due: Vec<_> = self
            .obligations
            .iter()
            .filter(|(_, debt)| debt.due <= self.day)
            .map(|(&person, &debt)| (person, debt))
            .collect();
        for (person, debt) in due {
            self.obligations.remove(&person);
            let town = world.people[person].town;
            let name = world.people[person].name(person);
            let creditor = world.people[debt.creditor].name(debt.creditor);
            let origin = self.events[debt.event].day;
            let home = self.lives[person].household;
            let creditor_lives = !self.homes[debt.creditor_home].members.is_empty();
            let (change, text) = if world.people[person].died.is_some() {
                (
                    0,
                    format!("La deuda de {name} con {creditor} se perdió con su muerte."),
                )
            } else if !creditor_lives {
                (0, format!("{name} ya no tiene a quién devolver el favor."))
            } else if self.homes[home].coins >= debt.amount {
                transfer(&mut self.homes, home, debt.creditor_home, debt.amount);
                (
                    debt.repaid,
                    format!("{name} devolvió {} monedas a {creditor}.", debt.amount),
                )
            } else {
                (
                    -debt.defaulted,
                    format!("{name} no pudo devolver el favor a {creditor}."),
                )
            };
            if change != 0 && world.people[debt.creditor].died.is_none() {
                change_opinion(&mut self.lives[debt.creditor].opinions, person, change);
            }
            self.event_add(
                EventKind::Choice,
                Some(town),
                &[person, debt.creditor],
                Some(debt.event),
                format!("{text} Esto viene de la decisión del día {}.", origin + 1),
            );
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

    #[test]
    fn an_unpaid_loan_costs_the_borrower_standing() {
        let (mut world, person, creditor, _) = accepted_loan();
        let debt = world.campaign().unwrap().obligation(person).unwrap();
        let home = world.campaign().unwrap().life(person).unwrap().household;
        while world.campaign().unwrap().day() + 1 < debt.due {
            world.advance_day();
        }
        {
            let campaign = world.campaign.as_mut().unwrap();
            let town = campaign.homes[home].town;
            let all = std::mem::take(&mut campaign.homes[home].coins);
            campaign.markets[town].firm += all;
            // No wages arrive on the due day either.
            campaign.markets[town].firm = 0;
        }
        world.advance_day();
        let campaign = world.campaign().unwrap();
        assert!(campaign.obligation(person).is_none());
        assert!(campaign
            .events()
            .any(|event| event.text.contains("no pudo devolver")));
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

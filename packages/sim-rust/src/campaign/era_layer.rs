//! The era-rules layer: applies an era rule bundle (`era_rules.rs`) to the towns.
//!
//! Once a month, after the political layers: world modifiers,
//! laws (each town's council considers one a year, a month after its statute review) and
//! faction events. What a metric effect means in the sim:
//! - `town.unrest`: a law or modifier moves the level unrest settles at by `delta` (it adds
//!   `delta × (100 − fade)%` of pressure a month); an event adds `delta` once.
//! - `seat.legitimacy`: changed once, when the law passes, the modifier starts or the event fires.
//! - `town.treasury_per_person`: `delta` coins per person move once, when the law passes, the
//!   modifier starts (or an additive one renews) or the event fires: a step in the stock, not a
//!   yearly flow (a flow of a quarter of the usual stock a year emptied every treasury and left
//!   no coin for unrest relief). Between the homes (by wealth) and the treasury, or from the
//!   treasury to the works payroll, so coins are conserved.
//! - harvest, watch and theft (per mille) and sanitation: a law or modifier shifts them while it
//!   stands; an event for twelve months.
//!
//! Faction effects move a council group's favor (0..1000, settles at 500): groups below 400 add
//! unrest pressure by their clout, and favor weighs their stance when laws are proposed. Career
//! gates close or reopen a rank for promotion in every town. Ending weights are kept for
//! reports only: the sim has no endings yet. Modifiers with `world` or `faction` scope start in
//! every town at once, when their requirements hold in some town; `town` ones town by town.
use super::era_rules::{Condition, Effect, EraRules, Metric, Scope, Stacking};
use super::*;
use std::sync::Arc;

const METRICS: usize = 7;
pub(super) const FAVOR_BASE: i64 = 500;
const AGGRIEVED_BELOW: i64 = 400;
const EVENT_MONTHS: u32 = 12;
/// A rejected law waits this long before the same town's council sees it again.
pub(super) const RETRY_MONTHS: u32 = 72;

fn slot(metric: Metric) -> usize {
    metric as usize
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EraTotals {
    pub laws_enacted: u32,
    pub laws_rejected: u32,
    pub events_fired: u32,
    pub modifiers_started: u32,
    pub gates_closed: u32,
    pub gates_opened: u32,
    pub ending_weight: i64,
    pub laws_repealed: u32,
    /// Repeals put to the vote that failed.
    pub repeals_rejected: u32,
    pub coins_to_treasury: u64,
    pub coins_from_treasury: u64,
}

#[derive(Clone, Debug)]
pub(super) struct EraState {
    pub(super) rules: Arc<EraRules>,
    pub(super) enacted: [u32; MAX_TOWNS],
    /// Month each law in force was enacted, per town (for the repeal wait, `era_repeal.rs`).
    pub(super) since: [[u32; era_rules::MAX_LAWS]; MAX_TOWNS],
    /// Month from which a rejected law may be proposed again, per town.
    pub(super) retry: [[u32; era_rules::MAX_LAWS]; MAX_TOWNS],
    pub(super) favor: [[i64; 3]; MAX_TOWNS],
    standing: [[i64; METRICS]; MAX_TOWNS],
    /// Event shifts to undo: (month, town, metric, delta).
    expiring: Vec<(u32, usize, Metric, i64)>,
    last_fire: Vec<[Option<u32>; MAX_TOWNS]>,
    /// Times each event has fired, all towns together.
    fires: Vec<u32>,
    /// Start month of each modifier, per town (world-scoped ones start in every town at once).
    started: Vec<[Option<u32>; MAX_TOWNS]>,
    spent: Vec<[bool; MAX_TOWNS]>,
    /// Closed promotion ranks per career track (index = rank).
    closed: Vec<[bool; 11]>,
    pub(super) totals: EraTotals,
}

impl EraState {
    pub(super) fn new(rules: Arc<EraRules>) -> Self {
        Self {
            enacted: [0; MAX_TOWNS],
            since: [[0; era_rules::MAX_LAWS]; MAX_TOWNS],
            retry: [[0; era_rules::MAX_LAWS]; MAX_TOWNS],
            favor: [[FAVOR_BASE; 3]; MAX_TOWNS],
            standing: [[0; METRICS]; MAX_TOWNS],
            expiring: Vec::new(),
            last_fire: vec![[None; MAX_TOWNS]; rules.events.len()],
            fires: vec![0; rules.events.len()],
            started: vec![[None; MAX_TOWNS]; rules.modifiers.len()],
            spent: vec![[false; MAX_TOWNS]; rules.modifiers.len()],
            closed: vec![[false; 11]; careers::all_track_count()],
            totals: EraTotals::default(),
            rules,
        }
    }
}

impl Campaign {
    pub fn era_rules_enabled(&self) -> bool {
        self.era.is_some()
    }

    pub fn era_totals(&self) -> Option<EraTotals> {
        self.era.as_ref().map(|e| e.totals)
    }

    /// The bundle in use: its era id and fingerprint.
    pub fn era_bundle(&self) -> Option<(&str, u32)> {
        self.era
            .as_ref()
            .map(|e| (e.rules.era_id.as_str(), e.rules.fingerprint))
    }

    /// Names of the era laws in force in a town, in bundle order.
    pub fn era_laws(&self, town: usize) -> Vec<&str> {
        self.era.as_ref().map_or_else(Vec::new, |e| {
            (0..e.rules.laws.len())
                .filter(|&i| e.enacted[town] & 1 << i != 0)
                .map(|i| e.rules.laws[i].name.as_str())
                .collect()
        })
    }

    /// Ids of the era laws in force in a town, in bundle order.
    pub fn era_law_ids(&self, town: usize) -> Vec<&str> {
        self.era.as_ref().map_or_else(Vec::new, |e| {
            (0..e.rules.laws.len())
                .filter(|&i| e.enacted[town] & 1 << i != 0)
                .map(|i| e.rules.laws[i].id.as_str())
                .collect()
        })
    }

    /// Each faction event's id and how many times it has fired, in bundle order.
    pub fn era_event_fires(&self) -> Vec<(&str, u32)> {
        self.era.as_ref().map_or_else(Vec::new, |e| {
            e.rules
                .events
                .iter()
                .zip(&e.fires)
                .map(|(ev, &n)| (ev.id.as_str(), n))
                .collect()
        })
    }

    /// Favor of each council group (owners, people, faithful) in a town.
    pub fn era_favor(&self, town: usize) -> Option<[i64; 3]> {
        self.era.as_ref().map(|e| e.favor[town])
    }

    /// Replay a save under the era rules it was played with: today's set, or the archived first
    /// bundle whose fingerprint the save recorded. Only before the first day.
    pub(crate) fn use_era_fingerprint(&mut self, fingerprint: u32) -> Result<(), &'static str> {
        let Some(era) = self.era.as_ref() else {
            return Ok(());
        };
        if era.rules.fingerprint == fingerprint {
            return Ok(());
        }
        if self.day > 0 {
            return Err("La partida usa otras reglas de era.");
        }
        let rules =
            super::era_set::set_for(fingerprint).ok_or("La partida usa otras reglas de era.")?;
        self.era = Some(Box::new(EraState::new(Arc::new(rules))));
        Ok(())
    }

    /// Use another bundle (a candidate under test). Only before the first day, and such a game
    /// cannot be restored from a save: the save keeps the fingerprint of the embedded bundle.
    pub fn use_era_bundle(&mut self, json: &str) -> Result<(), String> {
        if self.day > 0 || self.era.is_none() {
            return Err("era bundle: only at the start of a game with the era-rules layer".into());
        }
        let rules = super::era_set::compile_with(json)?;
        self.era = Some(Box::new(EraState::new(Arc::new(rules))));
        Ok(())
    }

    fn era_shift(&self, town: usize, metric: Metric) -> i64 {
        self.era
            .as_ref()
            .map_or(0, |e| e.standing[town][slot(metric)])
    }

    /// Monthly unrest pressure from standing rules and aggrieved groups.
    pub(super) fn era_unrest_pressure(&self, town: usize) -> i64 {
        let Some(era) = self.era.as_ref() else {
            return 0;
        };
        let rule_pressure =
            era.standing[town][slot(Metric::Unrest)] * (100 - unrest::fade_percent()) / 100;
        let clout = self.clouts[town].clout;
        let grievance: i64 = (0..3)
            .map(|g| {
                (AGGRIEVED_BELOW - era.favor[town][g]).max(0) * i64::from(clout[g]) / 1_000 / 8
            })
            .sum();
        rule_pressure + grievance
    }

    // The hooks below return their input untouched while the layer is off, so games without it
    // keep every roll (a clamp here once moved the -100 sanitation of a medicine tier to 0).

    pub(super) fn era_harvest(&self, town: usize, permille: u64) -> u64 {
        let permille = if self.era.is_none() {
            permille
        } else {
            (permille as i64 * (1_000 + self.era_shift(town, Metric::Harvest)) / 1_000).max(0)
                as u64
        };
        self.discovery_harvest(town, permille)
    }

    pub(super) fn era_watch(&self, town: usize, permille: u64) -> u64 {
        let permille = if self.era.is_none() {
            permille
        } else {
            (permille as i64 + self.era_shift(town, Metric::Watch)).clamp(0, 1_000) as u64
        };
        self.discovery_watch(town, permille)
    }

    pub(super) fn era_theft(&self, town: usize, permille: u64) -> u64 {
        let permille = if self.era.is_none() {
            permille
        } else {
            (permille as i64 + self.era_shift(town, Metric::Theft)).max(0) as u64
        };
        self.discovery_theft(town, permille)
    }

    /// Sanitation may be negative (a tier that spreads disease): only the upper end is capped.
    pub(super) fn era_sanitation(&self, town: usize, sanitation: i32) -> i32 {
        if self.era.is_none() {
            return sanitation;
        }
        (i64::from(sanitation) + self.era_shift(town, Metric::Sanitation)).clamp(-1_000, 1_000)
            as i32
    }

    /// Closed by the era bundle (island-wide) or by a technique the town does not hold yet.
    pub(super) fn rank_closed(&self, town: usize, track: usize, rank: usize) -> bool {
        self.era_rank_closed(track, rank) || self.discovery_rank_closed(town, track, rank)
    }

    pub(super) fn era_rank_closed(&self, track: usize, rank: usize) -> bool {
        self.era
            .as_ref()
            .is_some_and(|e| e.closed.get(track).is_some_and(|c| c[rank.min(10)]))
    }

    fn metric_value(&self, world: &World, town: usize, metric: Metric) -> i64 {
        let people = u64::from(world.towns[town].population).max(1);
        match metric {
            Metric::Unrest => i64::from(self.unrest[town]),
            Metric::Legitimacy => self.seat(town).map_or(0, |s| i64::from(s.legitimacy)),
            Metric::Treasury => (self.treasury[town] / people) as i64,
            // This season's yield: the standing multiplier times the weather (100 = normal).
            Metric::Harvest => {
                (self.era_harvest(town, self.trait_harvest(town, 1_000))
                    * u64::from(world.towns[town].weather)
                    / 100) as i64
            }
            Metric::Watch => self.watch[town] as i64,
            Metric::Theft => {
                self.era_theft(town, justice::base_theft() + self.crime_bonus(town)) as i64
            }
            Metric::Sanitation => i64::from(
                self.era_sanitation(town, medicine().tiers[self.medicine_tier].sanitation),
            ),
        }
    }

    pub(super) fn era_holds(
        &self,
        era: &EraState,
        world: &World,
        town: usize,
        c: &Condition,
    ) -> bool {
        match *c {
            Condition::Metric(m, op, v) => op.holds(self.metric_value(world, town, m), v),
            Condition::Discovery(need, known) => self.holds(town, need) == known,
            Condition::Law(law, enacted) => (era.enacted[town] & 1 << law != 0) == enacted,
            Condition::Favor(g, op, v) => op.holds(era.favor[town][g], v),
        }
    }

    /// Move coins between a town's homes (by wealth) and its treasury; the treasury pays out
    /// through the works payroll. Returns the coins moved.
    fn era_transfer(&mut self, era: &mut EraState, town: usize, coins: i64) {
        if coins > 0 {
            let homes: Vec<usize> = self
                .active_homes
                .iter()
                .copied()
                .filter(|&id| self.homes[id].town == town)
                .collect();
            let wealth: u64 = homes.iter().map(|&id| self.homes[id].coins).sum();
            let want = (coins as u64).min(wealth);
            let mut moved = 0;
            for id in homes {
                let due = (u128::from(self.homes[id].coins) * u128::from(want)
                    / u128::from(wealth.max(1))) as u64;
                self.homes[id].coins -= due;
                moved += due;
            }
            self.treasury[town] += moved;
            era.totals.coins_to_treasury += moved;
        } else if coins < 0 {
            let paid = self.treasury[town].min(coins.unsigned_abs());
            self.treasury[town] -= paid;
            self.markets[town].firm += paid;
            era.totals.coins_from_treasury += paid;
        }
    }

    /// Apply effects in one town. `standing` for laws and modifiers (`sign` −1 undoes them),
    /// otherwise an event's one-off effects.
    pub(super) fn era_apply(
        &mut self,
        era: &mut EraState,
        world: &World,
        town: usize,
        effects: &[Effect],
        standing: bool,
        sign: i64,
    ) {
        let month = self.day / DAYS_PER_MONTH;
        let people = i64::from(world.towns[town].population);
        for &effect in effects {
            match effect {
                Effect::Metric(Metric::Legitimacy, d) if sign > 0 => {
                    if let Some(seat) = self.seats[town].as_mut() {
                        seat.legitimacy = (i64::from(seat.legitimacy) + d).clamp(0, 1_000) as u32;
                    }
                }
                Effect::Metric(Metric::Legitimacy, _) => {}
                Effect::Metric(Metric::Unrest, d) if !standing => {
                    self.unrest[town] = (i64::from(self.unrest[town]) + d).clamp(0, 1_000) as u32;
                }
                Effect::Metric(Metric::Treasury, d) if sign > 0 => {
                    self.era_transfer(era, town, d * people)
                }
                Effect::Metric(Metric::Treasury, _) => {}
                Effect::Metric(m, d) if standing => era.standing[town][slot(m)] += d * sign,
                Effect::Metric(m, d) => {
                    era.standing[town][slot(m)] += d;
                    era.expiring.push((month + EVENT_MONTHS, town, m, -d));
                }
                Effect::Favor(g, d) if sign > 0 => {
                    era.favor[town][g] = (era.favor[town][g] + d * 4).clamp(0, 1_000);
                }
                Effect::Gate(track, rank, open)
                    if sign > 0 && (2..=careers::RANKS).contains(&rank) =>
                {
                    if let Some(c) = era.closed.get_mut(track) {
                        if c[rank] == open {
                            c[rank] = !open;
                            if open {
                                era.totals.gates_opened += 1;
                            } else {
                                era.totals.gates_closed += 1;
                            }
                        }
                    }
                }
                Effect::Ending(d) if sign > 0 => era.totals.ending_weight += d,
                Effect::Statute(which, level) if sign > 0 => {
                    let level = if which == council::LEVY {
                        level.min(self.trait_max_levy(town))
                    } else {
                        level
                    };
                    self.set_statute(town, which, level);
                }
                _ => {}
            }
        }
    }

    pub(super) fn monthly_era_rules(&mut self, world: &mut World) {
        let Some(mut era) = self.era.take() else {
            return;
        };
        let month = self.day / DAYS_PER_MONTH;
        let rules = era.rules.clone();
        // Event shifts that have run their course.
        era.expiring.retain(|&(until, town, m, d)| {
            if until <= month {
                era.standing[town][slot(m)] += d;
            }
            until > month
        });
        for town in 0..self.town_count {
            for g in 0..3 {
                let f = era.favor[town][g];
                era.favor[town][g] = f + (FAVOR_BASE - f) / 24;
            }
        }
        self.era_modifiers(&mut era, world, &rules, month);
        for town in 0..self.town_count {
            // One law per town and year: a repeal, if the council now opposes a law in force,
            // otherwise a new law.
            if month % 12 == (town as u32 * 2 + 1) % 12
                && !self.era_repeal(&mut era, world, &rules, town)
            {
                self.era_propose(&mut era, world, &rules, town);
            }
        }
        self.era_events(&mut era, world, &rules, month);
        self.era = Some(era);
    }

    fn era_modifiers(&mut self, era: &mut EraState, world: &World, rules: &EraRules, month: u32) {
        let reached = self.era_index();
        for (i, m) in rules.modifiers.iter().enumerate() {
            let shared = m.scope != Scope::Town;
            let any_holds = (0..self.town_count)
                .any(|t| m.requires.iter().all(|c| self.era_holds(era, world, t, c)));
            for town in 0..self.town_count {
                match era.started[i][town] {
                    Some(start) if m.duration_months > 0 && month >= start + m.duration_months => {
                        self.era_apply(era, world, town, &m.effects, true, -1);
                        era.started[i][town] = None;
                        era.spent[i][town] = m.stacking == Stacking::Unique;
                    }
                    Some(start)
                        if m.duration_months == 0
                            && m.stacking == Stacking::Additive
                            && month > start
                            && (month - start).is_multiple_of(12) =>
                    {
                        self.era_apply(era, world, town, &m.effects, true, 1);
                    }
                    Some(_) => {}
                    None => {
                        let holds = if shared {
                            any_holds
                        } else {
                            m.requires
                                .iter()
                                .all(|c| self.era_holds(era, world, town, c))
                        };
                        if holds && !era.spent[i][town] && reached >= m.era {
                            self.era_apply(era, world, town, &m.effects, true, 1);
                            era.started[i][town] = Some(month);
                            if !shared || town == 0 {
                                era.totals.modifiers_started += 1;
                                let place = if shared {
                                    "todo el mundo".to_string()
                                } else {
                                    TOWN_NAMES[town].to_string()
                                };
                                self.event_add(
                                    EventKind::EraRule,
                                    (!shared).then_some(town),
                                    &[],
                                    None,
                                    format!("Empieza «{}» en {place}.", m.name),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// A town's ruler brings the era law its council favors most; the vote follows the
    /// statute path (decree, council vote or referendum by legitimacy).
    fn era_propose(&mut self, era: &mut EraState, world: &World, rules: &EraRules, town: usize) {
        let Some(seat) = self.seat(town) else {
            return;
        };
        if !self.council {
            return;
        }
        let clout = self.clouts[town];
        let mut best: Option<(i64, usize)> = None;
        let reached = self.era_index();
        for (i, law) in rules.laws.iter().enumerate() {
            let enacted = era.enacted[town];
            if law.era > reached
                || enacted & 1 << i != 0
                || enacted & law.excludes != 0
                || self.day / DAYS_PER_MONTH < era.retry[town][i]
            {
                continue;
            }
            if !law
                .conditions
                .iter()
                .all(|c| self.era_holds(era, world, town, c))
            {
                continue;
            }
            let score: i64 = (0..3)
                .map(|g| {
                    law.stance[g] * i64::from(clout.clout[g]) * era.favor[town][g] / FAVOR_BASE
                })
                .sum();
            if score > 0 && best.is_none_or(|(s, _)| score > s) {
                best = Some((score, i));
            }
        }
        let Some((_, i)) = best else {
            return;
        };
        let law = &rules.laws[i];
        let (mut yes, mut no, mut adults_yes) = (0, 0, 0);
        for g in 0..3 {
            if law.stance[g] > 0 {
                yes += clout.clout[g];
                adults_yes += clout.adults[g];
            } else if law.stance[g] < 0 {
                no += clout.clout[g];
            }
        }
        let (path, passed, change) = council::ballot(seat.legitimacy, yes, no, adults_yes);
        let name = world.people[seat.ruler].name(seat.ruler);
        let path_name = ["decreto", "votación del consejo", "referéndum"][path];
        let verdict = if passed { "aprobada" } else { "rechazada" };
        self.event_add(
            EventKind::Law,
            Some(town),
            &[seat.ruler],
            self.last_unrest[town],
            format!(
                "{name} propone en {} la ley «{}», por {path_name}: {verdict}.",
                TOWN_NAMES[town], law.name
            ),
        );
        if let Some(s) = self.seats[town].as_mut() {
            s.legitimacy = (i64::from(s.legitimacy) + change).clamp(0, 1_000) as u32;
        }
        if passed {
            era.enacted[town] |= 1 << i;
            era.since[town][i] = self.day / DAYS_PER_MONTH;
            era.totals.laws_enacted += 1;
            for g in 0..3 {
                era.favor[town][g] = (era.favor[town][g] + law.stance[g] * 30).clamp(0, 1_000);
            }
            self.era_apply(era, world, town, &law.effects, true, 1);
        } else {
            era.totals.laws_rejected += 1;
            era.retry[town][i] = self.day / DAYS_PER_MONTH + RETRY_MONTHS;
        }
    }

    fn era_events(&mut self, era: &mut EraState, world: &mut World, rules: &EraRules, month: u32) {
        for town in 0..self.town_count {
            for (i, ev) in rules.events.iter().enumerate() {
                if ev.era > self.era_index()
                    || era.last_fire[i][town].is_some_and(|last| month < last + ev.cooldown_months)
                {
                    continue;
                }
                if !ev
                    .trigger
                    .iter()
                    .all(|c| self.era_holds(era, world, town, c))
                {
                    continue;
                }
                let rng = world
                    .rng
                    .stream("campaign.era_rules")
                    .expect("era rules stream");
                if u64::from(roll(rng, 1_000)) >= ev.chance_permille {
                    continue;
                }
                let choice = roll(rng, ev.choices.len() as u64) as usize;
                era.last_fire[i][town] = Some(month);
                era.totals.events_fired += 1;
                era.fires[i] += 1;
                let (label, effects) = &ev.choices[choice];
                self.event_add(
                    EventKind::EraRule,
                    Some(town),
                    &[],
                    self.last_unrest[town],
                    format!(
                        "{} en {} ({}): {label}.",
                        ev.name,
                        TOWN_NAMES[town],
                        council::GROUPS[ev.faction]
                    ),
                );
                self.era_apply(era, world, town, effects, false, 1);
            }
        }
    }
}

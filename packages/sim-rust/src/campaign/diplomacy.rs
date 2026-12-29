//! Diplomacy and war between towns (DESIGN §8.4 and §8.5), first slice. Every pair of towns has
//! a relation from -1000 to 1000, seen from each side. Sea trade between them warms it, it
//! fades back toward zero, a town short of grain covets a cheaper neighbour, and a restless
//! town blames the one it trades with least. Two warm towns sign a **trade pact** that waives
//! the merchant tariff between them; a pact lapses when either relation turns cold.
//!
//! War follows the pipeline in the design, shortened: **grievance** (a cold relation and a
//! restless home), a **hawkish ruler** (risk-taking and not agreeable) who then declares it with
//! a stated reason, **mobilization** (a share of adults paid from the treasury, which flows to the
//! wage pool), monthly **campaign rounds** in which strength and morale move a momentum counter
//! and both sides lose adults, and **peace**: a decisive victory ends in reparations from the
//! loser's treasury, a long war ends from exhaustion with none. No coins are made or lost.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    fade_percent: i32,
    per_sailing: i32,
    covet_divisor: i32,
    scapegoat_divisor: i32,
    pact: Pact,
    war: WarRules,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pact {
    relation_at_least: i32,
    break_below: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WarRules {
    relation_at_most: i32,
    hawk_at_least: i32,
    unrest_at_least: u32,
    cooldown_months: u32,
    mobilize_permille: u64,
    cost_per_soldier: u64,
    treasury_per_power: u64,
    momentum_to_win: i64,
    momentum_divisor: i64,
    casualty_divisor: usize,
    exhaustion_limit: u32,
    reparations_permille: u64,
    resentment: i32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/diplomacy.json"))
                .expect("Strata diplomacy data");
        assert!((0..=100).contains(&rules.fade_percent));
        assert!(rules.pact.break_below < rules.pact.relation_at_least);
        assert!(rules.war.momentum_divisor > 0 && rules.war.casualty_divisor > 0);
        assert!(rules.war.reparations_permille <= 1_000);
        rules
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct War {
    pub attacker: usize,
    pub defender: usize,
    pub since_day: u32,
    pub rounds: u32,
    pub momentum: i64,
    pub exhaustion: u32,
    pub(super) event: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DiplomacyTotals {
    pub pacts_signed: u32,
    pub pacts_broken: u32,
    pub wars: u32,
    pub attacker_wins: u32,
    pub defender_wins: u32,
    pub white_peaces: u32,
    pub dead: u32,
    pub reparations: u64,
}

impl Campaign {
    pub fn diplomacy_enabled(&self) -> bool {
        self.diplomacy_on
    }

    /// How town `a` regards town `b`, from -1000 to 1000.
    pub fn relation(&self, a: usize, b: usize) -> i32 {
        self.relations
            .get(a)
            .and_then(|row| row.get(b))
            .copied()
            .unwrap_or(0)
    }

    pub fn has_pact(&self, a: usize, b: usize) -> bool {
        self.pacts
            .get(a)
            .and_then(|row| row.get(b))
            .copied()
            .unwrap_or(false)
    }

    pub fn wars(&self) -> &[War] {
        &self.wars
    }

    pub fn at_war(&self, a: usize, b: usize) -> bool {
        self.wars
            .iter()
            .any(|w| (w.attacker, w.defender) == (a, b) || (w.attacker, w.defender) == (b, a))
    }

    fn in_war(&self, town: usize) -> bool {
        self.wars
            .iter()
            .any(|w| w.attacker == town || w.defender == town)
    }

    pub fn diplomacy_totals(&self) -> DiplomacyTotals {
        self.diplomacy_totals
    }

    /// A sea sailing counts toward the warmth between two towns.
    pub(super) fn note_sailing(&mut self, from: usize, to: usize) {
        self.traffic[from][to] += 1;
    }

    /// The merchant tariff on a sale, waived between towns with a pact.
    pub(super) fn route_tariff(&mut self, from: usize, to: usize, paid: u64) -> u64 {
        if self.diplomacy_on && self.has_pact(from, to) {
            0
        } else {
            self.tariff(to, paid)
        }
    }

    fn hawk(&self, ruler: usize) -> i32 {
        i32::from(self.lives[ruler].traits[5]) - i32::from(self.lives[ruler].traits[3])
    }

    fn mobilized(&self, world: &World, town: usize) -> u64 {
        let adults = u64::from(world.towns[town].population) * 6 / 10;
        adults * rules().war.mobilize_permille / 1_000
    }

    /// Month's end: relations drift, pacts form and lapse, wars are declared and fought.
    pub(super) fn monthly_diplomacy(&mut self, world: &mut World) {
        if !self.diplomacy_on {
            return;
        }
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        for a in 0..self.town_count {
            for b in 0..self.town_count {
                if a == b {
                    continue;
                }
                let trade = (self.traffic[a][b] + self.traffic[b][a]) as i32 * rule.per_sailing;
                let price_gap = self.markets[a].price as i32 - self.markets[b].price as i32;
                let covet = price_gap.max(0) * 10 / rule.covet_divisor;
                let scapegoat = if self.traffic[a][b] + self.traffic[b][a] == 0 {
                    (self.unrest[a] as i32) / rule.scapegoat_divisor
                } else {
                    0
                };
                let held = self.relations[a][b] * (100 - rule.fade_percent) / 100;
                self.relations[a][b] = (held + trade - covet - scapegoat).clamp(-1_000, 1_000);
            }
        }
        self.traffic = [[0; MAX_TOWNS]; MAX_TOWNS];
        for a in 0..self.town_count {
            for b in a + 1..self.town_count {
                let (ab, ba) = (self.relations[a][b], self.relations[b][a]);
                let signed = self.pacts[a][b];
                if !signed && ab.min(ba) >= rule.pact.relation_at_least && !self.at_war(a, b) {
                    self.pacts[a][b] = true;
                    self.pacts[b][a] = true;
                    self.diplomacy_totals.pacts_signed += 1;
                    self.event_add(
                        EventKind::Diplomacy,
                        Some(a),
                        &[],
                        None,
                        format!(
                            "{} y {} firman un pacto de comercio sin aranceles.",
                            TOWN_NAMES[a], TOWN_NAMES[b]
                        ),
                    );
                } else if signed && ab.min(ba) < rule.pact.break_below {
                    self.pacts[a][b] = false;
                    self.pacts[b][a] = false;
                    self.diplomacy_totals.pacts_broken += 1;
                    self.event_add(
                        EventKind::Diplomacy,
                        Some(a),
                        &[],
                        None,
                        format!(
                            "El pacto entre {} y {} se rompe: la relación se enfrió.",
                            TOWN_NAMES[a], TOWN_NAMES[b]
                        ),
                    );
                }
            }
        }
        self.declare_wars(world, month);
        let mut index = 0;
        while index < self.wars.len() {
            if self.fight(world, index) {
                self.wars.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn declare_wars(&mut self, world: &World, month: u32) {
        let rule = &rules().war;
        for a in 0..self.town_count {
            let Some(seat) = self.seat(a) else { continue };
            if !self.may_declare_war(a) {
                continue;
            }
            if self.in_war(a)
                || self.rebellion(a).is_some()
                || self.unrest[a] < rule.unrest_at_least
                || self.hawk(seat.ruler) < rule.hawk_at_least
                || self.war_ended[a].is_some_and(|m| month < m + rule.cooldown_months)
            {
                continue;
            }
            let target = (0..self.town_count)
                .filter(|&b| b != a && !self.in_war(b) && !self.has_pact(a, b))
                .filter(|&b| !self.district_peace(a, b))
                .filter(|&b| self.relations[a][b] <= rule.relation_at_most)
                .min_by_key(|&b| (self.relations[a][b], b));
            let Some(b) = target else { continue };
            let ruler = world.people[seat.ruler].name(seat.ruler);
            let why = if self.markets[a].price > self.markets[b].price {
                format!("el grano de {} es más barato que el de casa", TOWN_NAMES[b])
            } else {
                format!("los agravios contra {}", TOWN_NAMES[b])
            };
            let event = self.event_add(
                EventKind::Diplomacy,
                Some(a),
                &[seat.ruler],
                self.last_unrest[a],
                format!(
                    "{ruler} declara la guerra de {} a {}: {why}.",
                    TOWN_NAMES[a], TOWN_NAMES[b]
                ),
            );
            self.wars.push(War {
                attacker: a,
                defender: b,
                since_day: self.day,
                rounds: 0,
                momentum: 0,
                exhaustion: 0,
                event,
            });
            self.diplomacy_totals.wars += 1;
        }
    }

    /// One month of campaign. Returns true when the war has ended.
    fn fight(&mut self, world: &mut World, index: usize) -> bool {
        let rule = &rules().war;
        let mut war = self.wars[index];
        war.rounds += 1;
        let mut power = [0i64; 2];
        let mut dead = 0;
        for (side, town) in [war.attacker, war.defender].into_iter().enumerate() {
            let wanted = self.mobilized(world, town);
            let affordable = wanted.min(self.treasury[town] / rule.cost_per_soldier.max(1));
            let pay = affordable * rule.cost_per_soldier;
            self.treasury[town] -= pay;
            self.markets[town].firm += pay;
            let morale = 500
                + self
                    .seat(town)
                    .map_or(500, |seat| i64::from(seat.legitimacy));
            power[side] = affordable as i64 * morale / 1_000
                + (self.treasury[town] / rule.treasury_per_power.max(1)) as i64;
            let adults: Vec<usize> = self.grouping(world, town).into_iter().flatten().collect();
            let count = 1 + affordable as usize / rule.casualty_divisor;
            dead += self.fall(world, &adults, usize::MAX, count, war.event);
        }
        self.diplomacy_totals.dead += dead;
        war.momentum +=
            (power[0] - power[1]) * 1_000 / (power[0] + power[1] + 1) / rule.momentum_divisor;
        war.exhaustion += war.rounds + dead;
        let (a, d) = (TOWN_NAMES[war.attacker], TOWN_NAMES[war.defender]);
        self.event_add(
            EventKind::Diplomacy,
            Some(war.attacker),
            &[],
            Some(war.event),
            format!(
                "Campaña entre {a} y {d}, mes {}: {dead} muertos; la ventaja es de {}.",
                war.rounds,
                if war.momentum >= 0 { a } else { d }
            ),
        );
        self.wars[index] = war;
        let month = self.day / DAYS_PER_MONTH;
        let decisive = war.momentum.abs() >= rule.momentum_to_win;
        if !decisive && war.exhaustion < rule.exhaustion_limit {
            return false;
        }
        let (winner, loser) = if war.momentum >= 0 {
            (war.attacker, war.defender)
        } else {
            (war.defender, war.attacker)
        };
        let text = if decisive {
            let tribute = self.treasury[loser] * rule.reparations_permille / 1_000;
            self.treasury[loser] -= tribute;
            self.treasury[winner] += tribute;
            self.diplomacy_totals.reparations += tribute;
            if winner == war.attacker {
                self.diplomacy_totals.attacker_wins += 1;
            } else {
                self.diplomacy_totals.defender_wins += 1;
            }
            self.relations[loser][winner] = rule.resentment;
            self.war_lost[loser] += 1;
            format!(
                "{} vence a {} y cobra {tribute} monedas de reparaciones.",
                TOWN_NAMES[winner], TOWN_NAMES[loser]
            )
        } else {
            self.diplomacy_totals.white_peaces += 1;
            format!("Paz entre {a} y {d}: ambos están exhaustos y nadie paga.")
        };
        self.war_ended[war.attacker] = Some(month);
        self.war_ended[war.defender] = Some(month);
        self.event_add(
            EventKind::Diplomacy,
            Some(winner),
            &[],
            Some(war.event),
            text,
        );
        true
    }
}

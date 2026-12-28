//! Volcano (DESIGN §3.5). Months before an eruption the island gives **signs**: tremors, smoke,
//! warm wells. The signs are a possibility, not a promise: some mountains settle again. Only an
//! eruption that is really coming raises an **urgent** warning three days ahead. The eruption
//! buries part of the town's grain, kills a share of whoever is still inside, and covers the
//! fields in ash: the yield falls by a large percentage and recovers year by year (the
//! neighbouring towns get a half-sized dusting). Twenty years later the same ash is very fertile
//! soil and the yield rises above normal for a long time. The player may order an
//! **evacuation** while the eruption is expected: the town pays its people (coins move to
//! households, none vanish) and nearly everyone gets out alive.
//!
//! Its own stream (`campaign.volcano`) is drawn only when the rule set is on, and the order is a
//! timestamped command in the replay log, so earlier games replay exactly as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    chance_permille: u64,
    earliest_day: u64,
    latest_day: u64,
    warning_days: u32,
    urgent_days: u32,
    hit_permille: u64,
    death_permille: u64,
    grain_buried_percent: u64,
    ash_percent: i32,
    neighbour_percent: i32,
    ash_recovery_per_year: i32,
    fertile_after_years: u32,
    fertile_bonus: i32,
    fertile_decay_per_year: i32,
    evacuation_cost_per_resident: u64,
    evacuation_cut_percent: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/volcano.json"))
                .expect("Strata volcano data");
        assert!(rules.earliest_day < rules.latest_day && rules.ash_recovery_per_year > 0);
        assert!(rules.evacuation_cut_percent <= 100 && rules.fertile_decay_per_year > 0);
        rules
    })
}

/// An eruption on its way, as the town can know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolcanoWatch {
    pub town: usize,
    pub day: u32,
    /// True once the signs have become an urgent warning (the eruption is certain).
    pub urgent: bool,
    pub evacuated: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Eruption {
    town: usize,
    day: u32,
    hits: bool,
    urgent: bool,
    evacuated: bool,
    signs: Option<usize>,
    warning: Option<usize>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VolcanoTotals {
    pub signs: u32,
    pub false_alarms: u32,
    pub eruptions: u32,
    pub evacuations: u32,
    pub dead: u32,
    pub saved: u32,
    pub grain_buried: u64,
}

impl Campaign {
    pub fn volcano_enabled(&self) -> bool {
        self.volcano_on
    }

    pub fn volcano_totals(&self) -> VolcanoTotals {
        self.volcano_totals
    }

    /// Yield change in percent from past eruptions (negative: ash; positive: fertile soil).
    pub fn soil(&self, town: usize) -> i32 {
        self.soil[town]
    }

    pub fn volcano_watch(&self, town: usize) -> Option<VolcanoWatch> {
        let rule = rules();
        self.eruptions
            .iter()
            .find(|e| e.town == town && self.day + rule.warning_days >= e.day)
            .map(|e| VolcanoWatch {
                town,
                day: e.day,
                urgent: e.urgent,
                evacuated: e.evacuated,
            })
    }

    pub(super) fn daily_volcano(&mut self, world: &mut World) {
        if !self.volcano_on {
            return;
        }
        let rule = rules();
        if self.day.is_multiple_of(DAYS_PER_YEAR) {
            for town in 0..self.town_count {
                let soil = self.soil[town];
                if soil != 0 {
                    let weather = &mut world.towns[town].weather;
                    *weather = (*weather as i32 + soil).max(20) as u32;
                }
                if self.fertile_day[town] != 0 && self.day >= self.fertile_day[town] {
                    self.fertile_day[town] = 0;
                    self.soil[town] = rule.fertile_bonus;
                } else if soil < 0 {
                    self.soil[town] = (soil + rule.ash_recovery_per_year).min(0);
                } else if soil > 0 {
                    self.soil[town] = (soil - rule.fertile_decay_per_year).max(0);
                }
            }
            let rng = world
                .rng
                .stream("campaign.volcano")
                .expect("volcano stream");
            if u64::from(roll(rng, 1_000)) < rule.chance_permille {
                let town = roll(rng, TOWN_COUNT as u64) as usize;
                let span = rule.latest_day - rule.earliest_day;
                let day = self.day + (rule.earliest_day + u64::from(roll(rng, span))) as u32;
                let hits = u64::from(roll(rng, 1_000)) < rule.hit_permille;
                self.eruptions.push(Eruption {
                    town,
                    day,
                    hits,
                    urgent: false,
                    evacuated: false,
                    signs: None,
                    warning: None,
                });
            }
        }
        let mut index = 0;
        while index < self.eruptions.len() {
            let mut eruption = self.eruptions[index];
            let town = eruption.town;
            if eruption.signs.is_none() && self.day + rule.warning_days >= eruption.day {
                eruption.signs = Some(self.event_add(
                    EventKind::Volcano,
                    Some(town),
                    &[],
                    None,
                    format!(
                        "Temblores, humo y pozos tibios cerca de {}: el volcán podría despertar hacia el día {} (no es seguro).",
                        TOWN_NAMES[town],
                        eruption.day % DAYS_PER_YEAR + 1
                    ),
                ));
                self.volcano_totals.signs += 1;
            }
            if eruption.hits && !eruption.urgent && self.day + rule.urgent_days >= eruption.day {
                eruption.urgent = true;
                eruption.warning = Some(self.event_add(
                    EventKind::Volcano,
                    Some(town),
                    &[],
                    eruption.signs,
                    format!(
                        "URGENTE: el volcán entrará en erupción sobre {} en {} días.",
                        TOWN_NAMES[town], rule.urgent_days
                    ),
                ));
            }
            if self.day < eruption.day {
                self.eruptions[index] = eruption;
                index += 1;
                continue;
            }
            self.eruptions.remove(index);
            if !eruption.hits {
                self.volcano_totals.false_alarms += 1;
                self.event_add(
                    EventKind::Volcano,
                    Some(town),
                    &[],
                    eruption.signs,
                    format!(
                        "La montaña se calmó: no hubo erupción sobre {}.",
                        TOWN_NAMES[town]
                    ),
                );
                continue;
            }
            self.erupt(world, eruption);
        }
    }

    fn erupt(&mut self, world: &mut World, eruption: Eruption) {
        let rule = rules();
        let town = eruption.town;
        let cause = eruption.warning.or(eruption.signs);
        let buried = u64::from(self.markets[town].grain) * rule.grain_buried_percent / 100;
        self.markets[town].grain -= buried as u32;
        self.volcano_totals.grain_buried += buried;
        self.volcano_totals.eruptions += 1;
        self.soil[town] = -rule.ash_percent;
        self.fertile_day[town] = self.day + rule.fertile_after_years * DAYS_PER_YEAR;
        for near in [
            (town + 1) % TOWN_COUNT,
            (town + TOWN_COUNT - 1) % TOWN_COUNT,
        ] {
            let dusting = -rule.ash_percent * rule.neighbour_percent / 100;
            self.soil[near] = self.soil[near].min(dusting);
        }
        let permille = if eruption.evacuated {
            rule.death_permille * (100 - rule.evacuation_cut_percent) / 100
        } else {
            rule.death_permille
        };
        let residents: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == town)
            .collect();
        let rng = world
            .rng
            .stream("campaign.volcano")
            .expect("volcano stream");
        let victims: Vec<usize> = residents
            .iter()
            .copied()
            .filter(|_| u64::from(roll(rng, 1_000)) < permille)
            .collect();
        let full = (residents.len() as u64 * rule.death_permille / 1_000) as u32;
        self.volcano_totals.dead += victims.len() as u32;
        if eruption.evacuated {
            self.volcano_totals.saved += full.saturating_sub(victims.len() as u32);
        }
        let text = format!(
            "El volcán entra en erupción sobre {}: {} muertos, {buried} de grano sepultado y los campos cubiertos de ceniza{}.",
            TOWN_NAMES[town],
            victims.len(),
            if eruption.evacuated { "; la evacuación salvó muchas vidas" } else { "" }
        );
        let event = self.event_add(EventKind::Volcano, Some(town), &[], cause, text.clone());
        self.psyche_tone(event, -1);
        world.log(text);
        let (homes, fields) =
            self.apply_damage(world, town, damage::Blow::Eruption, false, Some(event));
        self.register_disaster(
            town,
            aftermath::Harm {
                deaths: victims.len() as u32,
                homes,
                fields_percent: fields,
                grain_days: 0,
            },
            eruption.evacuated,
            Some(event),
        );
        for id in victims {
            if world.people[id].died.is_none() {
                self.die(world, id, DeathCause::Accident, Some(event));
            }
        }
        self.wound_survivors(world, town, permille, event, "la erupción");
    }
}

impl World {
    pub fn can_evacuate(&self, town: usize) -> Result<(), &'static str> {
        let campaign = self
            .campaign()
            .ok_or("La evacuación requiere una campaña diaria.")?;
        if !campaign.volcano_enabled() {
            return Err("Esta partida no tiene volcán.");
        }
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        let watch = campaign
            .volcano_watch(town)
            .ok_or("No hay señales del volcán.")?;
        if watch.evacuated {
            return Err("El pueblo ya se evacúa.");
        }
        if self.finished() || place.population == 0 {
            return Err("El pueblo no puede evacuar.");
        }
        if campaign.markets[town].firm < campaign.indexed(evacuation_cost(place.population)) {
            return Err("La hacienda del pueblo no alcanza para la evacuación.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(())
    }

    pub fn evacuate(&mut self, town: usize) -> Result<(), &'static str> {
        self.can_evacuate(town)?;
        let tick = self.tick();
        let cost = evacuation_cost(self.towns[town].population);
        let campaign = self.campaign.as_mut().expect("validated evacuation");
        let cost = campaign.indexed(cost);
        let eruption = campaign
            .eruptions
            .iter_mut()
            .find(|e| e.town == town)
            .expect("watched eruption");
        eruption.evacuated = true;
        let cause = eruption.warning.or(eruption.signs);
        campaign.markets[town].firm -= cost;
        let homes: Vec<usize> = campaign
            .active_homes
            .iter()
            .copied()
            .filter(|&h| campaign.homes[h].town == town)
            .collect();
        let each = cost / homes.len().max(1) as u64;
        let mut paid = 0;
        for &home in &homes {
            campaign.homes[home].coins += each;
            paid += each;
        }
        campaign.markets[town].firm += cost - paid;
        campaign.volcano_totals.evacuations += 1;
        campaign.inputs.push(Input::Evacuate { tick, town });
        let text = format!(
            "{} se prepara para evacuar ante el volcán: {cost} monedas en jornales y carretas.",
            TOWN_NAMES[town]
        );
        campaign.event_add(EventKind::Volcano, Some(town), &[], cause, text.clone());
        self.log(text);
        Ok(())
    }
}

fn evacuation_cost(population: u32) -> u64 {
    u64::from(population) * rules().evacuation_cost_per_resident
}

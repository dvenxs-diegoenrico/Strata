//! Wildfire (DESIGN §3.5). In the dry months a town may be threatened by fire, and dry **years**
//! (a poor harvest) make it three times more likely. Dry wind and smoke give a **warning** two
//! weeks ahead (a possibility: some fires never reach the town); only a fire that is really
//! coming raises an **urgent** warning two days before. A fire burns a share of the stored grain
//! and kills a few people, both by its severity. The fire consumes the brush, so the same town is
//! safe for a few years. The player can order a **firebreak** while a fire is expected: the town
//! pays its labourers (coins move to households, none vanish) and the damage drops sharply.
//!
//! Its own stream (`campaign.fire`) is drawn only when the rule set is on, and the order is a
//! timestamped command in the replay log, so earlier games replay exactly as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    chance_permille: u64,
    dry_chance_factor: u64,
    dry_below: u32,
    earliest_day: u64,
    latest_day: u64,
    warning_days: u32,
    urgent_days: u32,
    hit_permille: u64,
    severity_max: u64,
    grain_loss_percent_per_severity: u64,
    death_permille_per_severity: u64,
    fuel_years: u32,
    firebreak_cost_per_resident: u64,
    firebreak_grain_cut_percent: u64,
    firebreak_death_cut_percent: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/fire.json"))
            .expect("Strata fire data");
        assert!(rules.earliest_day < rules.latest_day && rules.severity_max > 0);
        assert!(
            rules.firebreak_grain_cut_percent <= 100 && rules.firebreak_death_cut_percent <= 100
        );
        rules
    })
}

/// A fire on its way, as the town can know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireWatch {
    pub town: usize,
    pub day: u32,
    pub urgent: bool,
    pub firebreak: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Blaze {
    town: usize,
    day: u32,
    severity: u32,
    hits: bool,
    urgent: bool,
    firebreak: bool,
    warning: Option<usize>,
    alarm: Option<usize>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FireTotals {
    pub warnings: u32,
    pub false_alarms: u32,
    pub fires: u32,
    pub firebreaks: u32,
    pub dead: u32,
    pub grain_lost: u64,
    pub grain_saved: u64,
}

impl Campaign {
    pub fn fire_enabled(&self) -> bool {
        self.fire_on
    }

    pub fn fire_totals(&self) -> FireTotals {
        self.fire_totals
    }

    pub fn fire_watch(&self, town: usize) -> Option<FireWatch> {
        let rule = rules();
        self.blazes
            .iter()
            .find(|b| b.town == town && self.day + rule.warning_days >= b.day)
            .map(|b| FireWatch {
                town,
                day: b.day,
                urgent: b.urgent,
                firebreak: b.firebreak,
            })
    }

    pub(super) fn daily_fire(&mut self, world: &mut World) {
        if !self.fire_on {
            return;
        }
        let rule = rules();
        if self.day.is_multiple_of(DAYS_PER_YEAR) {
            let shares = self.hazard_shares(world);
            let rng = world.rng.stream("campaign.fire").expect("fire stream");
            for town in 0..self.town_count {
                let dry = world.towns[town].weather < rule.dry_below;
                let chance = rule.chance_permille * if dry { rule.dry_chance_factor } else { 1 };
                // Draw in a fixed order whatever the outcome, so streams never shift.
                let chance = chance * self.fire_chance_percent(town) / 100 * shares[town] / 1_000;
                let lucky = u64::from(roll(rng, 1_000)) < chance;
                let span = rule.latest_day - rule.earliest_day;
                let day = self.day + (rule.earliest_day + u64::from(roll(rng, span))) as u32;
                let severity = 1 + roll(rng, rule.severity_max);
                let hits = u64::from(roll(rng, 1_000)) < rule.hit_permille;
                if !lucky || day < self.safe_until[town] {
                    continue;
                }
                self.blazes.push(Blaze {
                    town,
                    day,
                    severity,
                    hits,
                    urgent: false,
                    firebreak: false,
                    warning: None,
                    alarm: None,
                });
            }
        }
        let mut index = 0;
        while index < self.blazes.len() {
            let mut blaze = self.blazes[index];
            let town = blaze.town;
            if blaze.warning.is_none() && self.day + rule.warning_days >= blaze.day {
                blaze.warning = Some(self.event_add(
                    EventKind::Fire,
                    Some(town),
                    &[],
                    None,
                    format!(
                        "Viento seco y humo en los montes de {}: puede haber un incendio hacia el día {} (no es seguro).",
                        TOWN_NAMES[town],
                        blaze.day % DAYS_PER_YEAR + 1
                    ),
                ));
                self.fire_totals.warnings += 1;
            }
            if blaze.hits && !blaze.urgent && self.day + rule.urgent_days >= blaze.day {
                blaze.urgent = true;
                blaze.alarm = Some(self.event_add(
                    EventKind::Fire,
                    Some(town),
                    &[],
                    blaze.warning,
                    format!(
                        "URGENTE: el fuego llegará a {} en {} días.",
                        TOWN_NAMES[town], rule.urgent_days
                    ),
                ));
            }
            if self.day < blaze.day {
                self.blazes[index] = blaze;
                index += 1;
                continue;
            }
            self.blazes.remove(index);
            if !blaze.hits {
                self.fire_totals.false_alarms += 1;
                self.event_add(
                    EventKind::Fire,
                    Some(town),
                    &[],
                    blaze.warning,
                    format!(
                        "El viento cambió: el fuego no llegó a {}.",
                        TOWN_NAMES[town]
                    ),
                );
                continue;
            }
            self.burn(world, blaze);
        }
    }

    fn burn(&mut self, world: &mut World, blaze: Blaze) {
        let rule = rules();
        let town = blaze.town;
        let full = u64::from(self.markets[town].grain)
            * (rule.grain_loss_percent_per_severity * u64::from(blaze.severity)).min(100)
            / 100;
        let lost = if blaze.firebreak {
            full * (100 - rule.firebreak_grain_cut_percent) / 100
        } else {
            full
        };
        self.markets[town].grain -= lost as u32;
        self.safe_until[town] = self.day + rule.fuel_years * DAYS_PER_YEAR;
        self.forest_burn(town, blaze.severity);
        let permille = rule.death_permille_per_severity * u64::from(blaze.severity);
        let permille = if blaze.firebreak {
            permille * (100 - rule.firebreak_death_cut_percent) / 100
        } else {
            permille
        };
        let residents: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == town)
            .collect();
        let rng = world.rng.stream("campaign.fire").expect("fire stream");
        let victims: Vec<usize> = residents
            .iter()
            .copied()
            .filter(|_| u64::from(roll(rng, 1_000)) < permille)
            .collect();
        self.fire_totals.fires += 1;
        self.fire_totals.dead += victims.len() as u32;
        self.fire_totals.grain_lost += lost;
        self.fire_totals.grain_saved += full - lost;
        let text = format!(
            "El incendio golpea {} (gravedad {}): {} muertos y {lost} de grano quemado{}.",
            TOWN_NAMES[town],
            blaze.severity,
            victims.len(),
            if blaze.firebreak {
                "; el cortafuegos frenó el golpe"
            } else {
                ""
            }
        );
        let event = self.event_add(
            EventKind::Fire,
            Some(town),
            &[],
            blaze.alarm.or(blaze.warning),
            text.clone(),
        );
        self.psyche_tone(event, -1);
        world.log(text);
        self.burn_records(world, town, event);
        self.shut_shops(town, event);
        let (homes, fields) = self.apply_damage(
            world,
            town,
            damage::Blow::Fire {
                severity: blaze.severity,
            },
            blaze.firebreak,
            Some(event),
        );
        self.register_disaster(
            town,
            aftermath::Harm {
                deaths: victims.len() as u32,
                homes,
                fields_percent: fields,
                grain_days: 0,
            },
            blaze.firebreak,
            Some(event),
        );
        for id in victims {
            if world.people[id].died.is_none() {
                self.die(world, id, DeathCause::Accident, Some(event));
            }
        }
        self.wound_survivors(world, town, permille, event, "el incendio");
    }
}

impl World {
    pub fn can_cut_firebreak(&self, town: usize) -> Result<(), &'static str> {
        let campaign = self
            .campaign()
            .ok_or("El cortafuegos requiere una campaña diaria.")?;
        if !campaign.fire_enabled() {
            return Err("Esta partida no tiene incendios.");
        }
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        let watch = campaign
            .fire_watch(town)
            .ok_or("No hay un incendio anunciado.")?;
        if watch.firebreak {
            return Err("El cortafuegos ya está abierto.");
        }
        if self.finished() || place.population == 0 {
            return Err("El pueblo no puede abrir un cortafuegos.");
        }
        if campaign.markets[town].firm < campaign.indexed(firebreak_cost(place.population)) {
            return Err("La hacienda del pueblo no alcanza para el cortafuegos.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(())
    }

    pub fn cut_firebreak(&mut self, town: usize) -> Result<(), &'static str> {
        self.can_cut_firebreak(town)?;
        let tick = self.tick();
        let cost = firebreak_cost(self.towns[town].population);
        let campaign = self.campaign.as_mut().expect("validated firebreak");
        let cost = campaign.indexed(cost);
        let blaze = campaign
            .blazes
            .iter_mut()
            .find(|b| b.town == town)
            .expect("watched fire");
        blaze.firebreak = true;
        let cause = blaze.alarm.or(blaze.warning);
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
        campaign.fire_totals.firebreaks += 1;
        campaign.inputs.push(Input::Firebreak { tick, town });
        let text = format!(
            "{} abre un cortafuegos ante el incendio: {cost} monedas en jornales para sus vecinos.",
            TOWN_NAMES[town]
        );
        campaign.event_add(EventKind::Fire, Some(town), &[], cause, text.clone());
        self.log(text);
        Ok(())
    }
}

fn firebreak_cost(population: u32) -> u64 {
    u64::from(population) * rules().firebreak_cost_per_resident
}

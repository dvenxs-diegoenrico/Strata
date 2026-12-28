//! Floods (DESIGN §3.5), the second disaster after drought. Heavy rain upstream is seen about a
//! month ahead as a **forecast**: a possibility, not a promise, so some forecasts come to
//! nothing. Only a flood that is really coming also raises an **urgent** warning three days
//! before. A flood spoils a share of the town's stored grain by its severity. The player can
//! order **dikes** while a flood is expected: the town pays its labourers from the town firm
//! (coins move to households, none vanish) and the damage drops sharply. After the water goes
//! the silt makes the next year's yield a little better, the long tail of the table.
//!
//! Its own stream (`campaign.flood`) is drawn only when the rule set is on, and the order is a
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
    forecast_days: u32,
    urgent_days: u32,
    hit_permille: u64,
    severity_max: u64,
    loss_days_per_severity: u32,
    dike_cost_per_resident: u64,
    dike_cut_percent: u32,
    silt_percent_per_severity: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/floods.json"))
            .expect("Strata flood data");
        assert!(rules.earliest_day < rules.latest_day && rules.severity_max > 0);
        assert!(rules.dike_cut_percent <= 100);
        rules
    })
}

/// A flood on its way, as the town can know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloodWatch {
    pub town: usize,
    pub day: u32,
    pub severity: u32,
    /// True once the forecast has become an urgent warning (the flood is certain).
    pub urgent: bool,
    pub dikes: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Flood {
    town: usize,
    day: u32,
    severity: u32,
    hits: bool,
    urgent: bool,
    dikes: bool,
    forecast: Option<usize>,
    warning: Option<usize>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FloodTotals {
    pub forecasts: u32,
    pub false_alarms: u32,
    pub floods: u32,
    pub dikes_built: u32,
    pub grain_lost: u64,
    pub grain_saved: u64,
}

impl Campaign {
    pub fn floods_enabled(&self) -> bool {
        self.floods_on
    }

    pub fn flood_totals(&self) -> FloodTotals {
        self.flood_totals
    }

    /// The flood a town is expecting, once the forecast has gone out. A forecast may still be
    /// a false alarm; `urgent` means it is not.
    pub fn flood_watch(&self, town: usize) -> Option<FloodWatch> {
        let rule = rules();
        self.floods
            .iter()
            .find(|f| f.town == town && self.day + rule.forecast_days >= f.day)
            .map(|f| FloodWatch {
                town,
                day: f.day,
                severity: f.severity,
                urgent: f.urgent,
                dikes: f.dikes,
            })
    }

    /// Silt left by past floods, in percent of next year's yield.
    pub fn silt(&self, town: usize) -> u32 {
        self.silt[town]
    }

    pub(super) fn daily_floods(&mut self, world: &mut World) {
        if !self.floods_on {
            return;
        }
        let rule = rules();
        let day_of_year = self.day % DAYS_PER_YEAR;
        if day_of_year == 0 {
            for town in 0..self.town_count {
                world.towns[town].weather += std::mem::take(&mut self.silt[town]);
            }
            let shares = self.hazard_shares(world);
            let rng = world.rng.stream("campaign.flood").expect("flood stream");
            for town in 0..self.town_count {
                if u64::from(roll(rng, 1_000))
                    >= self.climate_flood_chance(self.ecology_flood_chance(
                        town,
                        self.trait_flood_chance(town, rule.chance_permille),
                    )) * shares[town]
                        / 1_000
                {
                    continue;
                }
                let span = rule.latest_day - rule.earliest_day;
                let day = self.day + (rule.earliest_day + u64::from(roll(rng, span))) as u32;
                let severity = 1 + roll(rng, rule.severity_max);
                let hits = u64::from(roll(rng, 1_000)) < rule.hit_permille;
                self.floods.push(Flood {
                    town,
                    day,
                    severity,
                    hits,
                    urgent: false,
                    dikes: false,
                    forecast: None,
                    warning: None,
                });
            }
        }
        let mut index = 0;
        while index < self.floods.len() {
            let mut flood = self.floods[index];
            let town = flood.town;
            if flood.forecast.is_none() && self.day + rule.forecast_days >= flood.day {
                flood.forecast = Some(self.event_add(
                    EventKind::WeatherWarning,
                    Some(town),
                    &[],
                    None,
                    format!(
                        "Pronóstico: lluvias intensas aguas arriba de {}; puede haber una crecida hacia el día {} (no es seguro).",
                        TOWN_NAMES[town],
                        flood.day % DAYS_PER_YEAR + 1
                    ),
                ));
                self.flood_totals.forecasts += 1;
            }
            if !flood.dikes
                && flood.forecast.is_some()
                && world.towns[town].population > 0
                && self.ai_wants_dikes(town)
            {
                let cost = self.indexed(dike_cost(world.towns[town].population));
                if self.markets[town].firm >= cost {
                    flood.dikes = true;
                    self.fund_dikes(town, cost);
                    self.event_add(
                        EventKind::Flood,
                        Some(town),
                        &[],
                        flood.forecast,
                        format!(
                            "{} recuerda las crecidas anteriores y levanta diques por su cuenta: {cost} monedas en jornales.",
                            TOWN_NAMES[town]
                        ),
                    );
                }
            }
            if flood.hits && !flood.urgent && self.day + rule.urgent_days >= flood.day {
                flood.urgent = true;
                flood.warning = Some(self.event_add(
                    EventKind::WeatherWarning,
                    Some(town),
                    &[],
                    flood.forecast,
                    format!(
                        "URGENTE: la crecida llegará a {} en {} días.",
                        TOWN_NAMES[town], rule.urgent_days
                    ),
                ));
            }
            if self.day < flood.day {
                self.floods[index] = flood;
                index += 1;
                continue;
            }
            self.floods.remove(index);
            if !flood.hits {
                self.flood_totals.false_alarms += 1;
                self.event_add(
                    EventKind::Flood,
                    Some(town),
                    &[],
                    flood.forecast,
                    format!(
                        "La alarma pasó: el río no desbordó en {}.",
                        TOWN_NAMES[town]
                    ),
                );
                continue;
            }
            let daily_need = u64::from(self.markets[town].daily.demand.max(1));
            let grain = u64::from(self.markets[town].grain);
            let full =
                (daily_need * u64::from(rule.loss_days_per_severity * flood.severity)).min(grain);
            let lost = if flood.dikes {
                full * u64::from(100 - rule.dike_cut_percent) / 100
            } else {
                full
            };
            self.markets[town].grain -= lost as u32;
            self.silt[town] += rule.silt_percent_per_severity * flood.severity;
            self.flood_totals.floods += 1;
            self.flood_hits[town].push(self.day);
            self.flood_totals.grain_lost += lost;
            self.flood_totals.grain_saved += full - lost;
            let text = format!(
                "La crecida golpea {} (gravedad {}): se pierden {lost} de grano, {} días de consumo{}.",
                TOWN_NAMES[town],
                flood.severity,
                lost / daily_need,
                if flood.dikes { "; los diques frenaron el golpe" } else { "" }
            );
            let event = self.event_add(
                EventKind::Flood,
                Some(town),
                &[],
                flood.warning.or(flood.forecast),
                text.clone(),
            );
            self.psyche_tone(event, -1);
            let (homes, fields) = self.apply_damage(
                world,
                town,
                damage::Blow::Flood {
                    severity: flood.severity,
                },
                flood.dikes,
                Some(event),
            );
            self.flooded_on[town] = Some(self.day);
            self.register_disaster(
                town,
                aftermath::Harm {
                    deaths: 0,
                    homes,
                    fields_percent: fields,
                    grain_days: (lost / daily_need) as u32,
                },
                flood.dikes,
                Some(event),
            );
            world.log(text);
        }
    }
}

impl Campaign {
    /// Pays the dike labourers from the town firm into the homes of the town.
    pub(super) fn fund_dikes(&mut self, town: usize, cost: u64) {
        self.markets[town].firm -= cost;
        let homes: Vec<usize> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&h| self.homes[h].town == town)
            .collect();
        let each = cost / homes.len().max(1) as u64;
        let mut paid = 0;
        for &home in &homes {
            self.homes[home].coins += each;
            paid += each;
        }
        // The remainder (or the whole fee in a town without homes) returns to the firm.
        self.markets[town].firm += cost - paid;
        self.flood_totals.dikes_built += 1;
    }
}

impl World {
    pub fn can_build_dikes(&self, town: usize) -> Result<(), &'static str> {
        let campaign = self
            .campaign()
            .ok_or("Los diques requieren una campaña diaria.")?;
        if !campaign.floods_enabled() {
            return Err("Esta partida no tiene crecidas.");
        }
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        let watch = campaign
            .flood_watch(town)
            .ok_or("No hay una crecida anunciada.")?;
        if watch.dikes {
            return Err("Los diques ya están en obra.");
        }
        if self.finished() || place.population == 0 {
            return Err("El pueblo no puede levantar diques.");
        }
        if campaign.markets[town].firm < campaign.indexed(dike_cost(place.population)) {
            return Err("La hacienda del pueblo no alcanza para los diques.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(())
    }

    pub fn build_dikes(&mut self, town: usize) -> Result<(), &'static str> {
        self.can_build_dikes(town)?;
        let tick = self.tick();
        let cost = dike_cost(self.towns[town].population);
        let campaign = self.campaign.as_mut().expect("validated dikes");
        let cost = campaign.indexed(cost);
        let flood = campaign
            .floods
            .iter_mut()
            .find(|f| f.town == town)
            .expect("watched flood");
        flood.dikes = true;
        let cause = flood.warning.or(flood.forecast);
        campaign.fund_dikes(town, cost);
        campaign.inputs.push(Input::Dikes { tick, town });
        let text = format!(
            "{} levanta diques ante la crecida: {cost} monedas en jornales para sus vecinos.",
            TOWN_NAMES[town]
        );
        campaign.event_add(EventKind::Flood, Some(town), &[], cause, text.clone());
        self.log(text);
        Ok(())
    }
}

fn dike_cost(population: u32) -> u64 {
    u64::from(population) * rules().dike_cost_per_resident
}

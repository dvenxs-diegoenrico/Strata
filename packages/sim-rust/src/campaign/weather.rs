use super::{
    Campaign, EventKind, Input, World, DAYS_PER_YEAR, MAX_INPUTS, MAX_TOWNS, TOWN_COUNT, TOWN_NAMES,
};
use crate::{
    calendar::DAYS_PER_WEEK,
    demo_world::DRY_CLIMATE,
    rng::{Rng, RngStreams},
    terrain::{MapRules, Terrain, WaterAccess},
};

pub const IRRIGATION_COST: u8 = 20;
const WARNING_DAYS: u32 = DAYS_PER_YEAR / 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DroughtWatch {
    pub starts_on: u32,
    pub yield_percent: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DroughtProtection {
    None,
    Lake,
    River,
}

impl DroughtProtection {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "Sin protección",
            Self::Lake => "Lago cercano",
            Self::River => "Río adyacente",
        }
    }

    fn effective_yield(self, rain: u32) -> u32 {
        if rain >= DRY_CLIMATE {
            return rain;
        }
        match self {
            Self::River => 100,
            Self::Lake => (rain + 12).min(DRY_CLIMATE - 1),
            Self::None => rain,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherStatus {
    pub water: WaterAccess,
    pub protection: DroughtProtection,
    pub rainfall_yield: u32,
    pub next_day: u32,
    pub next_rainfall_yield: u32,
    pub next_effective_yield: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WellStatus {
    pub water: u8,
    pub remaining: u32,
}

#[derive(Debug, Clone, Copy)]
struct Well {
    water: u8,
    irrigate_until: u32,
}

#[derive(Clone, Debug)]
pub(super) struct Weather {
    next_day: u32,
    next_yield: [u32; MAX_TOWNS],
    rainfall_yield: [u32; MAX_TOWNS],
    waterways: [WaterAccess; MAX_TOWNS],
    warnings: [Option<usize>; MAX_TOWNS],
    wells: [Well; MAX_TOWNS],
}

impl Weather {
    /// A promoted town starts with its parent's rain and well, and its own water access.
    pub(super) fn found_town(&mut self, parent: usize, town: usize, water: WaterAccess) {
        self.next_yield[town] = self.next_yield[parent];
        self.rainfall_yield[town] = self.rainfall_yield[parent];
        self.wells[town] = self.wells[parent];
        self.waterways[town] = water;
        self.warnings[town] = None;
    }

    pub fn new(seed: u32, terrain: &Terrain) -> Self {
        let mut streams = RngStreams::new(seed.into()).expect("campaign seed");
        let rng = streams.stream("campaign.weather").expect("weather stream");
        Self {
            next_day: 1,
            next_yield: annual_yield(rng, seed, 0, false),
            rainfall_yield: [100; MAX_TOWNS],
            waterways: std::array::from_fn(|town| {
                terrain
                    .towns
                    .get(town)
                    .and_then(|site| terrain.water_access(site.tile))
                    .unwrap_or_default()
            }),
            warnings: [None; MAX_TOWNS],
            wells: [Well {
                water: 100,
                irrigate_until: 0,
            }; MAX_TOWNS],
        }
    }
}

fn annual_yield(rng: &mut Rng, seed: u32, year: u32, climate: bool) -> [u32; MAX_TOWNS] {
    let phase = year % (4 + seed % 4);
    // With the climate cycle the island's phase sets the rain and the drought chance; the first
    // year is drawn before a game's options are known and keeps the old rule.
    let cycle = (climate && year > 0).then(|| super::climate_year(seed, year));
    // Only the founding towns draw their rain: a promoted town shares its parent's sky, so the
    // stream gives every game the same rolls however many towns it has.
    std::array::from_fn(|town| {
        if town >= TOWN_COUNT {
            return 100;
        }
        let noise = super::roll(rng, 17);
        let rain = match cycle {
            Some(year) => (87 + noise as i32 + year.anomaly).max(1) as u32,
            None => 95 + phase * 2 + noise - 8,
        };
        if super::roll(rng, 1_000) < cycle.map_or(30, |year| year.drought_permille) {
            rain * 6 / 10
        } else {
            rain
        }
    })
}

impl Campaign {
    pub fn drought_protection(&self, town: usize) -> DroughtProtection {
        if !matches!(
            self.map_rules,
            MapRules::RiverClimate | MapRules::Settlement
        ) {
            return DroughtProtection::None;
        }
        let water = self
            .weather
            .waterways
            .get(town)
            .copied()
            .unwrap_or_default();
        if water.river.is_some_and(|distance| distance <= 1) {
            DroughtProtection::River
        } else if water.lake.is_some_and(|distance| distance <= 1) {
            DroughtProtection::Lake
        } else {
            DroughtProtection::None
        }
    }

    pub fn drought_decree_yield(&self, town: usize) -> u32 {
        match self.drought_protection(town) {
            DroughtProtection::None => 50,
            DroughtProtection::Lake => 65,
            DroughtProtection::River => 100,
        }
    }

    pub fn weather_status(&self, town: usize) -> Option<WeatherStatus> {
        let &water = self.weather.waterways.get(town)?;
        let protection = self.drought_protection(town);
        let next_rainfall_yield = self.weather.next_yield[town];
        Some(WeatherStatus {
            water,
            protection,
            rainfall_yield: self.weather.rainfall_yield[town],
            next_day: self.weather.next_day,
            next_rainfall_yield,
            next_effective_yield: protection.effective_yield(next_rainfall_yield),
        })
    }

    pub fn drought_watch(&self, town: usize) -> Option<DroughtWatch> {
        let yield_percent = self.weather_status(town)?.next_effective_yield;
        (yield_percent < DRY_CLIMATE
            && self.weather.next_day <= self.end_day
            && self.weather.next_day.saturating_sub(self.day) <= WARNING_DAYS)
            .then_some(DroughtWatch {
                starts_on: self.weather.next_day,
                yield_percent,
            })
    }

    pub fn well(&self, town: usize) -> Option<WellStatus> {
        let well = self.weather.wells.get(town)?;
        Some(WellStatus {
            water: well.water,
            remaining: well.irrigate_until.saturating_sub(self.day),
        })
    }

    pub(super) fn irrigated_today(&self, town: usize) -> bool {
        self.day <= self.weather.wells[town].irrigate_until
    }

    /// The forecast drawn again: after a change of luck the old one would announce a year that
    /// will not come.
    pub(crate) fn forecast_again(&mut self, world: &mut World) {
        let rng = world
            .rng
            .stream("campaign.weather")
            .expect("weather stream");
        let year = self.weather.next_day / DAYS_PER_YEAR;
        self.weather.next_yield = annual_yield(&mut rng.clone(), world.seed, year, self.climate_on);
        self.share_the_parents_forecast();
    }

    /// A promoted town has its parent's rain, in the forecast too.
    fn share_the_parents_forecast(&mut self) {
        for town in TOWN_COUNT..self.town_count {
            if let Some(parent) = self.town_parent[town] {
                self.weather.next_yield[town] = self.weather.next_yield[parent];
            }
        }
    }

    pub(super) fn update_weather(&mut self, world: &mut World) {
        if self.day == self.weather.next_day {
            let rng = world
                .rng
                .stream("campaign.weather")
                .expect("weather stream");
            let year = self.day / DAYS_PER_YEAR;
            let mut yields = annual_yield(rng, world.seed, year, self.climate_on);
            let forecast = self.weather.next_yield;
            self.weather.next_day += DAYS_PER_YEAR;
            self.weather.next_yield =
                annual_yield(&mut rng.clone(), world.seed, year + 1, self.climate_on);
            self.climate_turns(world);
            for town in TOWN_COUNT..self.town_count {
                if let Some(parent) = self.town_parent[town] {
                    yields[town] = yields[parent];
                }
            }
            self.share_the_parents_forecast();
            debug_assert_eq!(yields, forecast, "the year is as it was forecast");
            self.weather.rainfall_yield = yields;
            for (i, town) in world.towns.iter_mut().enumerate().take(self.town_count) {
                let protection = self.drought_protection(i);
                town.weather = protection.effective_yield(yields[i]);
                let warning = self.weather.warnings[i].take();
                let text = if town.weather != yields[i] {
                    let source = if protection == DroughtProtection::River {
                        "El río"
                    } else {
                        "El lago"
                    };
                    format!("{source} sostuvo el rendimiento climático de {} al {} % pese a las lluvias bajas ({} %).",
                        TOWN_NAMES[i], town.weather, yields[i])
                } else {
                    format!(
                        "{} empezó el año con un rendimiento climático del {} %.",
                        TOWN_NAMES[i], town.weather
                    )
                };
                self.weather_causes[i] =
                    Some(self.event_add(EventKind::Weather, Some(i), &[], warning, text));
            }
        }
        if self.weather.next_day == self.day + WARNING_DAYS {
            for town in 0..self.town_count {
                if self.drought_watch(town).is_some() {
                    let text = format!(
                        "Se esperan lluvias bajas en {} al comenzar el próximo año.",
                        TOWN_NAMES[town]
                    );
                    self.weather.warnings[town] = Some(self.event_add(
                        EventKind::WeatherWarning,
                        Some(town),
                        &[],
                        None,
                        text.clone(),
                    ));
                    world.log(text);
                }
            }
        }
        if self.day.is_multiple_of(DAYS_PER_WEEK) {
            let drains: [u8; MAX_TOWNS] = std::array::from_fn(|town| {
                if self.drought_protection(town) == DroughtProtection::Lake {
                    2
                } else {
                    5
                }
            });
            for ((town, well), drain) in world
                .towns
                .iter()
                .take(self.town_count)
                .zip(&mut self.weather.wells)
                .zip(drains)
            {
                well.water = if town.drought() {
                    well.water.saturating_sub(drain)
                } else {
                    (well.water + 7).min(100)
                };
            }
        }
    }
}

impl World {
    pub fn can_irrigate(&self, town: usize) -> Result<(), &'static str> {
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        let campaign = self
            .campaign()
            .ok_or("El riego requiere una campaña diaria.")?;
        let well = campaign.well(town).expect("town well");
        if self.finished() || place.population == 0 {
            return Err("El pueblo no puede regar.");
        }
        if !place.drought() {
            return Err("El riego de emergencia se habilita durante una sequía.");
        }
        if well.remaining > 0 {
            return Err("Ya hay un riego activo.");
        }
        if well.water < IRRIGATION_COST {
            return Err("Falta agua en el pozo.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(())
    }

    pub fn irrigate(&mut self, town: usize) -> Result<(), &'static str> {
        self.can_irrigate(town)?;
        let tick = self.tick();
        let campaign = self.campaign.as_mut().expect("validated riego");
        let well = &mut campaign.weather.wells[town];
        well.water -= IRRIGATION_COST;
        well.irrigate_until = campaign.day + DAYS_PER_WEEK;
        campaign.inputs.push(Input::Irrigate { tick, town });
        let cause = campaign.decree_causes[town].or(campaign.weather_causes[town]);
        let text = format!(
            "{} abrió el pozo para regar los cultivos durante siete días.",
            TOWN_NAMES[town]
        );
        campaign.event_add(EventKind::Irrigation, Some(town), &[], cause, text.clone());
        self.log(text);
        Ok(())
    }
}

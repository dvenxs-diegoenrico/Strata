use super::{
    Campaign, EventKind, Input, World, DAYS_PER_YEAR, END_DAY, MAX_INPUTS, TOWN_COUNT, TOWN_NAMES,
};
use crate::{
    calendar::DAYS_PER_WEEK,
    demo_world::DRY_CLIMATE,
    rng::{Rng, RngStreams},
};

pub const IRRIGATION_COST: u8 = 20;
const WARNING_DAYS: u32 = DAYS_PER_YEAR / 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DroughtWatch {
    pub starts_on: u32,
    pub yield_percent: u32,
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

#[derive(Debug)]
pub(super) struct Weather {
    next_day: u32,
    next_yield: [u32; TOWN_COUNT],
    warnings: [Option<usize>; TOWN_COUNT],
    wells: [Well; TOWN_COUNT],
}

impl Weather {
    pub fn new(seed: u32) -> Self {
        let mut streams = RngStreams::new(seed.into()).expect("campaign seed");
        let rng = streams.stream("campaign.weather").expect("weather stream");
        Self {
            next_day: 1,
            next_yield: annual_yield(rng, seed, 0),
            warnings: [None; TOWN_COUNT],
            wells: [Well {
                water: 100,
                irrigate_until: 0,
            }; TOWN_COUNT],
        }
    }
}

fn annual_yield(rng: &mut Rng, seed: u32, year: u32) -> [u32; TOWN_COUNT] {
    let phase = year % (4 + seed % 4);
    std::array::from_fn(|_| {
        let rain = 95 + phase * 2 + super::roll(rng, 17) - 8;
        if super::roll(rng, 1_000) < 30 {
            rain * 6 / 10
        } else {
            rain
        }
    })
}

impl Campaign {
    pub fn drought_watch(&self, town: usize) -> Option<DroughtWatch> {
        let &yield_percent = self.weather.next_yield.get(town)?;
        (yield_percent < DRY_CLIMATE
            && self.weather.next_day <= END_DAY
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

    pub(super) fn update_weather(&mut self, world: &mut World) {
        if self.day == self.weather.next_day {
            let rng = world
                .rng
                .stream("campaign.weather")
                .expect("weather stream");
            let year = self.day / DAYS_PER_YEAR;
            let yields = annual_yield(rng, world.seed, year);
            debug_assert_eq!(yields, self.weather.next_yield);
            self.weather.next_day += DAYS_PER_YEAR;
            self.weather.next_yield = annual_yield(&mut rng.clone(), world.seed, year + 1);
            for (i, town) in world.towns.iter_mut().enumerate() {
                town.weather = yields[i];
                let warning = self.weather.warnings[i].take();
                self.weather_causes[i] = Some(self.event_add(
                    EventKind::Weather,
                    Some(i),
                    &[],
                    warning,
                    format!(
                        "{} empezó el año con un rendimiento climático del {} %.",
                        TOWN_NAMES[i], town.weather
                    ),
                ));
            }
        }
        if self.weather.next_day == self.day + WARNING_DAYS {
            for town in 0..TOWN_COUNT {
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
            for (town, well) in world.towns.iter().zip(&mut self.weather.wells) {
                well.water = if town.drought() {
                    well.water.saturating_sub(5)
                } else {
                    (well.water + 7).min(100)
                };
            }
        }
    }
}

impl World {
    pub fn can_irrigate(&self, town: usize) -> Result<(), &'static str> {
        let place = self.towns.get(town).ok_or("Pueblo inválido.")?;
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

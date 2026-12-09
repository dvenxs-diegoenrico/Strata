use macroquad::prelude::*;
use strata_sim::{
    campaign::{sea_travel_days, FoodReport, RATIONS_COST},
    demo_world::{World, TOWN_NAMES},
};

use super::{
    alerts::SHORTAGE, button, label, BACK, EDGE, GOLD, GREEN, HEIGHT, MAP, MUTED, PANEL, RED, TEXT,
    WIDTH,
};

pub const OPEN: Rect = Rect::new(996.0, 355.0, 102.0, 34.0);
pub const DAY: Rect = Rect::new(663.0, 669.0, 160.0, 36.0);
pub const CLOSE: Rect = Rect::new(834.0, 669.0, 134.0, 36.0);
pub const RATIONS: Rect = Rect::new(739.0, 532.0, 229.0, 39.0);
const BLESSINGS: Rect = Rect::new(311.0, 669.0, 145.0, 36.0);
const ALERTS: Rect = Rect::new(469.0, 669.0, 181.0, 36.0);
const SHIPMENT_DURATION: f32 = 4.5;

/// Why the day's rations fell short: grain missing from the stores, or households that could not
/// pay for grain that was there. `None` when nothing was missed.
pub fn hunger_cause(report: FoodReport) -> Option<&'static str> {
    match (report.missing_grain, report.unaffordable) {
        (0, 0) => None,
        (grain, coins) if coins >= grain => Some("falta de monedas"),
        _ => Some("falta de grano"),
    }
}

pub enum Action {
    Stay,
    Close,
    NextDay,
    Blessings,
    ToggleAlerts,
    Shipped(Shipment),
    Sailed,
}

pub struct Supply {
    alert: bool,
    before: Option<FoodReport>,
    message: Option<(String, Color)>,
}

impl Supply {
    pub fn new(alert: bool) -> Self {
        Self {
            alert,
            before: None,
            message: None,
        }
    }

    pub fn step(&mut self, world: &World, town: usize) {
        if let Some(report) = world
            .campaign()
            .and_then(|campaign| campaign.food_report(town))
        {
            self.before = Some(report);
        }
    }

    pub fn click(&mut self, world: &mut World, town: usize, cursor: Vec2) -> Action {
        if CLOSE.contains(cursor) {
            return Action::Close;
        }
        if DAY.contains(cursor) && !world.finished() {
            self.step(world, town);
            return Action::NextDay;
        }
        if BLESSINGS.contains(cursor) && !world.finished() {
            return Action::Blessings;
        }
        if ALERTS.contains(cursor) {
            return Action::ToggleAlerts;
        }
        if RATIONS.contains(cursor) && !world.finished() {
            self.message = Some(match world.open_rations(town) {
                Ok(()) => (
                    "Reparto aprobado para los próximos siete días.".into(),
                    GREEN,
                ),
                Err(error) => (error.into(), RED),
            });
        }
        for (index, from) in donors(town).enumerate() {
            if donor_rect(index).contains(cursor) && world.grain_offer(from, town) > 0 {
                if sea_travel_days(from, town).is_some() {
                    match world.send_sea_grain(from, town) {
                        Ok(_) => return Action::Sailed,
                        Err(error) => self.message = Some((error.into(), RED)),
                    }
                    return Action::Stay;
                }
                match world.send_grain(from, town) {
                    Ok(amount) => {
                        self.message = Some((
                            format!(
                                "+{amount} de grano en {} · −{amount} en {}",
                                TOWN_NAMES[town], TOWN_NAMES[from]
                            ),
                            GREEN,
                        ));
                        return Action::Shipped(Shipment {
                            from,
                            to: town,
                            amount,
                            elapsed: 0.0,
                        });
                    }
                    Err(error) => self.message = Some((error.into(), RED)),
                }
            }
        }
        Action::Stay
    }

    pub fn draw(&self, world: &World, town: usize, auto_pause: bool, cursor: Vec2) {
        let campaign = world.campaign().expect("daily supply");
        let report = campaign.food_report(town);
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 164));
        draw_rectangle(282.0, 126.0, 716.0, 603.0, PANEL);
        draw_rectangle_lines(282.0, 126.0, 716.0, 603.0, 2.0, EDGE);
        let urgent = self.alert && report.is_some_and(|data| data.shortage_percent() >= SHORTAGE);
        let title = if urgent { "Escasez en" } else { "Abasto de" };
        label(
            &format!("{title} {}", TOWN_NAMES[town]),
            311.0,
            180.0,
            31.0,
            if urgent { RED } else { TEXT },
        );
        if let Some(site) = campaign.terrain().towns.get(town) {
            let adjustment = campaign.grain_percent(town) as i32 - 100;
            let potential = site.yields;
            let water = campaign.freshwater_bonus(town);
            let terrain = if campaign.terrain().climate.is_some() {
                format!("Cosecha {adjustment:+}% · Agua dulce +{water} pts")
            } else {
                format!("Terreno · {adjustment:+}% a la cosecha")
            };
            label(&terrain, 666.0, 174.0, 17.0, GOLD);
            let mut resources = format!(
                "Potencial · Madera {} · Piedra {} · Metal {}",
                potential.wood, potential.stone, potential.metal
            );
            if campaign.terrain().climate.is_some() && potential.salt > 0 {
                resources.push_str(&format!(" · Sal {}", potential.salt));
            }
            label(&resources, 564.0, 193.0, 15.0, MUTED);
        }
        label(
            &format!(
                "{} de grano en almacén · Precio {} monedas",
                world.towns()[town].grain,
                world.towns()[town].market.price()
            ),
            311.0,
            213.0,
            19.0,
            TEXT,
        );
        if let Some(data) = report {
            let shortage = data.shortage_percent();
            let mut harvest = if world.towns()[town].drought() && data.drought_loss == 0 {
                format!("Cosecha de ayer: {} · Sequía activa", data.harvest)
            } else if data.drought_loss > 0 {
                format!(
                    "Cosecha de ayer: {} · {} menos por sequía",
                    data.harvest, data.drought_loss
                )
            } else {
                format!("Cosecha de ayer: {} de grano", data.harvest)
            };
            if campaign.terrain().climate.is_some() {
                harvest.push_str(&format!(
                    " · Pesca servida: {}/{}",
                    data.fish_served, data.fish_caught
                ));
            }
            label(
                &harvest,
                311.0,
                241.0,
                17.0,
                if world.towns()[town].drought() {
                    GOLD
                } else {
                    MUTED
                },
            );
            label(
                &format!(
                    "Último día · {}/{} de alimento cubierto · {shortage} % sin cubrir",
                    data.covered(),
                    data.demand
                ),
                311.0,
                274.0,
                18.0,
                if shortage >= SHORTAGE { RED } else { GREEN },
            );
            label(
                &format!(
                    "Por falta de grano: {}     Por falta de monedas: {}     Repartido: {}",
                    data.missing_grain, data.unaffordable, data.distributed
                ),
                311.0,
                302.0,
                17.0,
                MUTED,
            );
            if let Some(deaths) = world.campaign().map(|campaign| campaign.hunger_deaths()) {
                label(
                    &format!(
                        "Muertes por hambre en la isla · sin grano: {} · sin monedas: {}",
                        deaths.no_grain, deaths.unaffordable
                    ),
                    311.0,
                    349.0,
                    16.0,
                    MUTED,
                );
            }
            if let Some(before) = self.before {
                label(
                    &format!(
                        "Sin cubrir · De {} % a {shortage} % en un día",
                        before.shortage_percent()
                    ),
                    311.0,
                    328.0,
                    16.0,
                    MUTED,
                );
            } else if urgent {
                let response = if data.unaffordable >= data.missing_grain {
                    "La mayoría de las raciones faltaron porque los hogares no pudieron pagar."
                } else if donors(town).any(|from| world.grain_offer(from, town) > 0) {
                    "Falta grano. Hay pueblos que pueden enviar parte de su reserva."
                } else {
                    "Falta grano. Una bendición de cosecha puede aumentar la producción."
                };
                label(response, 311.0, 328.0, 16.0, GOLD);
            }
        } else {
            label(
                "Avanza un día para ver qué hogares pudieron comer.",
                311.0,
                279.0,
                18.0,
                MUTED,
            );
        }
        draw_line(311.0, 343.0, 968.0, 343.0, 1.0, EDGE);
        label("Traer grano de otro pueblo", 311.0, 373.0, 23.0, TEXT);
        label(
            "Cada origen guarda una semana de reserva. El grano por mar tarda los días indicados.",
            311.0,
            397.0,
            16.0,
            MUTED,
        );
        for (index, from) in donors(town).enumerate() {
            let r = donor_rect(index);
            let amount = world.grain_offer(from, town);
            let caption = if amount == 0 {
                if campaign.shipped_today(from) {
                    "Ya envió hoy"
                } else {
                    "Sin excedente"
                }
                .into()
            } else if let Some(days) = sea_travel_days(from, town) {
                format!("Barco {amount} · {days} d")
            } else {
                format!("Enviar {amount}")
            };
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if amount > 0 && r.contains(cursor) {
                    EDGE
                } else {
                    BACK
                },
            );
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, EDGE);
            label(TOWN_NAMES[from], r.x + 10.0, r.y + 24.0, 17.0, TEXT);
            label(
                &caption,
                r.x + 170.0,
                r.y + 24.0,
                17.0,
                if amount > 0 { GOLD } else { MUTED },
            );
        }
        draw_line(311.0, 509.0, 968.0, 509.0, 1.0, EDGE);
        label("Reparto de emergencia", 311.0, 543.0, 23.0, TEXT);
        label(
            "Usa el almacén para alimentar a quien no puede pagar.",
            311.0,
            570.0,
            16.0,
            MUTED,
        );
        let remaining = campaign.ration_days(town);
        let caption = if remaining > 0 {
            format!("Reparto activo · {remaining} d")
        } else {
            format!("Abrir reparto · {RATIONS_COST} pt")
        };
        if remaining == 0 && world.providence() >= RATIONS_COST && !world.finished() {
            button(&caption, RATIONS, cursor, true);
        } else {
            draw_rectangle_lines(RATIONS.x, RATIONS.y, RATIONS.w, RATIONS.h, 1.0, EDGE);
            label(&caption, RATIONS.x + 14.0, RATIONS.y + 25.0, 17.0, MUTED);
        }
        label(
            "Dura hasta siete días · Consume el grano entregado",
            311.0,
            599.0,
            16.0,
            MUTED,
        );
        let deaths = campaign.town_deaths(town);
        let hungry = report.map_or(0, |data| data.severe_hunger);
        label(
            &format!(
                "Hambre grave: {hungry} personas · Fallecidos: {} en total, {} por hambre",
                deaths.total, deaths.hunger
            ),
            311.0,
            625.0,
            16.0,
            if hungry > 0 { RED } else { MUTED },
        );
        if let Some((message, color)) = &self.message {
            label(message, 311.0, 650.0, 16.0, *color);
        } else if let Some(cargo) = campaign
            .sea_cargo()
            .iter()
            .filter(|cargo| cargo.to == town)
            .min_by_key(|cargo| cargo.arrival)
        {
            label(
                &format!(
                    "Próximo barco · {} de grano desde {} · llega en {} d",
                    cargo.grain,
                    TOWN_NAMES[cargo.from],
                    cargo.arrival - campaign.day()
                ),
                311.0,
                650.0,
                16.0,
                GOLD,
            );
        }
        if !world.finished() {
            button("Bendiciones", BLESSINGS, cursor, false);
            button("Avanzar 1 día", DAY, cursor, false);
        }
        button(
            if auto_pause {
                "Alertas: pausas"
            } else {
                "Alertas: solo avisos"
            },
            ALERTS,
            cursor,
            false,
        );
        button("Volver al mapa", CLOSE, cursor, false);
    }
}

pub fn donors(town: usize) -> impl Iterator<Item = usize> {
    (0..TOWN_NAMES.len()).filter(move |&from| from != town)
}

pub fn donor_rect(index: usize) -> Rect {
    Rect::new(
        311.0 + (index % 2) as f32 * 337.0,
        410.0 + (index / 2) as f32 * 44.0,
        320.0,
        37.0,
    )
}

pub struct Shipment {
    pub from: usize,
    pub to: usize,
    pub amount: u32,
    elapsed: f32,
}

impl Shipment {
    pub fn advance(&mut self, dt: f32) -> bool {
        self.elapsed += dt;
        self.elapsed >= SHIPMENT_DURATION
    }

    pub fn draw(&self, from: Vec2, to: Vec2) {
        let progress = (self.elapsed / 1.4).min(1.0);
        for index in 0..16 {
            let point = from.lerp(to, index as f32 / 15.0);
            if MAP.contains(point) {
                draw_rectangle(point.x.round(), point.y.round(), 4.0, 3.0, GOLD);
            }
        }
        let point = from.lerp(to, progress);
        if !MAP.contains(point) {
            return;
        }
        let x = point.x.clamp(MAP.x + 64.0, MAP.x + MAP.w - 64.0).round();
        let y = point.y.clamp(MAP.y + 27.0, MAP.y + MAP.h - 29.0).round();
        draw_rectangle(x - 9.0, y - 8.0, 18.0, 16.0, BACK);
        draw_rectangle(x - 7.0, y - 6.0, 14.0, 12.0, color_u8!(136, 83, 43, 255));
        draw_rectangle(x - 5.0, y - 4.0, 10.0, 3.0, GOLD);
        draw_rectangle(x - 3.0, y - 2.0, 2.0, 8.0, GOLD);
        let caption = if progress < 1.0 {
            "Envío de grano".into()
        } else {
            format!("+{} grano", self.amount)
        };
        draw_rectangle(x - 62.0, y + 9.0, 124.0, 21.0, BACK);
        label(&caption, x - 55.0, y + 25.0, 16.0, GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(missing_grain: u32, unaffordable: u32) -> FoodReport {
        FoodReport {
            demand: 100,
            missing_grain,
            unaffordable,
            ..FoodReport::default()
        }
    }

    #[test]
    fn the_dominant_cause_of_a_shortfall_is_named() {
        assert_eq!(hunger_cause(report(0, 0)), None);
        assert_eq!(hunger_cause(report(0, 7)), Some("falta de monedas"));
        assert_eq!(hunger_cause(report(9, 2)), Some("falta de grano"));
        assert_eq!(hunger_cause(report(5, 5)), Some("falta de monedas"));
    }
}

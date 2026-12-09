use macroquad::prelude::*;
use strata_sim::{
    campaign::{DroughtProtection, IRRIGATION_COST},
    demo_world::{World, TOWN_NAMES},
};

use super::{button, label, BACK, EDGE, GOLD, HEIGHT, MUTED, PANEL, RED, TEXT, WIDTH};

pub const OPEN: Rect = Rect::new(956.0, 120.0, 107.0, 28.0);
pub const CLOSE: Rect = Rect::new(836.0, 615.0, 131.0, 37.0);
pub const STEP: Rect = Rect::new(660.0, 615.0, 162.0, 37.0);
pub const IRRIGATE: Rect = Rect::new(703.0, 459.0, 264.0, 41.0);

pub fn draw(world: &World, town: usize, notice: Option<&str>, cursor: Vec2) {
    let campaign = world.campaign().expect("daily weather");
    let place = &world.towns()[town];
    let well = campaign.well(town).expect("town well");
    let weather = campaign.weather_status(town).expect("town weather");
    let drought = place.drought();
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
    draw_rectangle(282.0, 195.0, 716.0, 480.0, PANEL);
    draw_rectangle_lines(282.0, 195.0, 716.0, 480.0, 2.0, EDGE);
    label(
        &format!("Clima de {}", TOWN_NAMES[town]),
        311.0,
        242.0,
        31.0,
        TEXT,
    );
    label(
        if weather.protection == DroughtProtection::River {
            "Protección del río activa"
        } else if drought {
            "Sequía activa"
        } else {
            "Lluvias regulares"
        },
        311.0,
        279.0,
        21.0,
        if drought { RED } else { TEXT },
    );
    if weather.protection == DroughtProtection::River {
        label(
            if weather.rainfall_yield < place.weather {
                "Las lluvias son bajas y el río sostiene la cosecha."
            } else {
                "El río abastece al pueblo incluso si dejan de llegar las lluvias."
            },
            311.0,
            310.0,
            16.0,
            MUTED,
        );
    } else if let Some(watch) = campaign.drought_watch(town) {
        let days = watch.starts_on - campaign.day();
        label(
            &format!(
                "Aviso · Lluvias bajas en {days} días. Rendimiento climático previsto: {} %.",
                watch.yield_percent
            ),
            311.0,
            310.0,
            16.0,
            GOLD,
        );
        label(
            "Puedes traer grano de otros pueblos antes de que comience la sequía.",
            311.0,
            337.0,
            16.0,
            MUTED,
        );
    } else {
        label(
            if weather.protection == DroughtProtection::Lake {
                "El lago reduce la pérdida de cosecha y ralentiza el vaciado del pozo."
            } else {
                "El pronóstico emite avisos hasta dos estaciones antes de una sequía natural."
            },
            311.0,
            310.0,
            16.0,
            MUTED,
        );
    }
    draw_line(311.0, 356.0, 967.0, 356.0, 1.0, EDGE);
    label(
        &format!("Agua del pozo · {} / 100", well.water),
        311.0,
        390.0,
        23.0,
        TEXT,
    );
    draw_rectangle(311.0, 406.0, 656.0, 15.0, BACK);
    draw_rectangle(
        311.0,
        406.0,
        6.56 * f32::from(well.water),
        15.0,
        color_u8!(104, 183, 188, 255),
    );
    label(
        "La sequía vacía el pozo y las lluvias lo recargan.",
        311.0,
        446.0,
        16.0,
        MUTED,
    );
    label("Riego de emergencia", 311.0, 479.0, 21.0, TEXT);
    label(
        "Durante siete días recupera parte de la cosecha.",
        311.0,
        507.0,
        16.0,
        MUTED,
    );
    if well.remaining > 0 {
        label(
            &format!("Riego activo · {} días", well.remaining),
            721.0,
            484.0,
            19.0,
            GOLD,
        );
    } else if world.can_irrigate(town).is_ok() {
        button(
            &format!("Regar · {IRRIGATION_COST} de agua"),
            IRRIGATE,
            cursor,
            true,
        );
    } else if let Err(reason) = world.can_irrigate(town) {
        label(reason, 311.0, 537.0, 16.0, MUTED);
    }
    if let Some(data) = campaign.food_report(town) {
        if data.irrigation_gain > 0 {
            label(
                &format!(
                    "El riego recuperó {} unidades de grano ayer.",
                    data.irrigation_gain
                ),
                311.0,
                565.0,
                17.0,
                GOLD,
            );
        }
    }
    if let Some(notice) = notice {
        label(notice, 311.0, 593.0, 16.0, GOLD);
    }
    if !world.finished() {
        if drought && place.population > 0 {
            button("Trasladar hogar", super::relocation_ui::OPEN, cursor, false);
        }
        button("Avanzar 1 día", STEP, cursor, false);
    }
    button("Cerrar", CLOSE, cursor, false);
}

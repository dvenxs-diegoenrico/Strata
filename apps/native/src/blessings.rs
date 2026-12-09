use macroquad::prelude::*;
use strata_sim::demo_world::{Decree, World, TOWN_NAMES};

use super::{button, label, BACK, EDGE, GOLD, MUTED, PANEL, TEXT};

pub const CLOSE: Rect = Rect::new(760.0, 628.0, 118.0, 36.0);
pub const CHOICES: [Decree; 3] = [Decree::Bless, Decree::Shelter, Decree::Families];
pub const DRY_CANCEL: Rect = Rect::new(454.0, 529.0, 142.0, 40.0);
pub const DRY_CONFIRM: Rect = Rect::new(617.0, 529.0, 209.0, 40.0);

pub struct Burst {
    pub town: usize,
    pub decree: Decree,
    pub started: f64,
}

pub fn choice(index: usize) -> Rect {
    Rect::new(408.0, 382.0 + index as f32 * 76.0, 470.0, 59.0)
}

pub fn dialog(world: &World, town: usize, cursor: Vec2) {
    draw_rectangle(0.0, 0.0, 1280.0, 864.0, color_u8!(0, 0, 0, 180));
    draw_rectangle(382.0, 272.0, 522.0, 414.0, PANEL);
    draw_rectangle_lines(382.0, 272.0, 522.0, 414.0, 2.0, EDGE);
    label(
        &format!("Bendecir {}", TOWN_NAMES[town]),
        408.0,
        322.0,
        30.0,
        TEXT,
    );
    label(
        &format!("Disponibles: {} puntos de providencia", world.providence()),
        408.0,
        350.0,
        18.0,
        MUTED,
    );
    let effects = [
        "+45 % de producción de grano",
        "Menor riesgo de muerte natural",
        if world.campaign().is_some() {
            "+55 % a la probabilidad de concepción elegible"
        } else {
            "+12 puntos a la probabilidad de nacimiento elegible"
        },
    ];
    for (index, decree) in CHOICES.iter().copied().enumerate() {
        let r = choice(index);
        let available = decree.cost() <= world.providence()
            && world.towns()[town].order.is_none()
            && !world.finished();
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if available && r.contains(cursor) {
                EDGE
            } else {
                BACK
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            1.0,
            if available { color(decree, 255) } else { EDGE },
        );
        label(
            decree.name(),
            r.x + 12.0,
            r.y + 23.0,
            18.0,
            if available { TEXT } else { MUTED },
        );
        label(effects[index], r.x + 12.0, r.y + 46.0, 16.0, MUTED);
        label(
            &format!("{} pt · {} meses", decree.cost(), decree.duration()),
            r.x + 350.0,
            r.y + 23.0,
            15.0,
            GOLD,
        );
    }
    if world.towns()[town].order.is_some() {
        label(
            "Ya hay un decreto activo en este pueblo.",
            408.0,
            651.0,
            16.0,
            MUTED,
        );
    }
    button("Cerrar", CLOSE, cursor, false);
}

pub fn drought_dialog(world: &World, town: usize, cursor: Vec2) {
    draw_rectangle(0.0, 0.0, 1280.0, 864.0, color_u8!(0, 0, 0, 180));
    draw_rectangle(429.0, 319.0, 422.0, 278.0, PANEL);
    draw_rectangle_lines(429.0, 319.0, 422.0, 278.0, 2.0, EDGE);
    label(
        &format!("Retener lluvias en {}", TOWN_NAMES[town]),
        454.0,
        363.0,
        26.0,
        TEXT,
    );
    let yield_percent = world
        .campaign()
        .map_or(50, |campaign| campaign.drought_decree_yield(town));
    label(
        &format!("El pueblo conservará el {yield_percent} % de su cosecha"),
        454.0,
        410.0,
        20.0,
        super::RED,
    );
    label(
        "durante 12 meses. Su abasto puede empeorar.",
        454.0,
        438.0,
        17.0,
        MUTED,
    );
    let gain = 2.min(9 - world.providence());
    label(
        &format!("Recibes {gain} puntos de providencia."),
        454.0,
        479.0,
        18.0,
        GOLD,
    );
    if world.towns()[town].order.is_some() || world.finished() {
        label(
            "El pueblo no puede aceptar el decreto.",
            454.0,
            508.0,
            16.0,
            MUTED,
        );
    } else {
        button("Confirmar sequía", DRY_CONFIRM, cursor, true);
    }
    button("Volver", DRY_CANCEL, cursor, false);
}

pub fn draw_effects(
    world: &World,
    time: f32,
    burst: Option<&Burst>,
    town_anchor: impl Fn(usize) -> Vec2,
) {
    for (town, place) in world.towns().iter().enumerate() {
        if let Some((decree, _)) = place.order {
            let center = town_anchor(town);
            particles(center, decree, time + town as f32 * 1.39, 13, 76);
        }
    }
    if let Some(burst) = burst {
        draw_at(burst, town_anchor(burst.town));
    }
}

pub fn draw_at(burst: &Burst, center: Vec2) {
    let progress = ((get_time() - burst.started) / 2.1).clamp(0.0, 1.0) as f32;
    if progress < 1.0 {
        let alpha = (210.0 * (1.0 - progress)) as u8;
        let size = 15.0 + progress.sqrt() * 61.0;
        draw_ellipse_lines(
            center.x,
            center.y,
            size,
            size * 0.46,
            2.0,
            0.0,
            color(burst.decree, alpha),
        );
        particles(center, burst.decree, progress * 5.0, 26, alpha);
    }
}

fn color(decree: Decree, alpha: u8) -> Color {
    let (r, g, b) = match decree {
        Decree::Bless => (255, 209, 91),
        Decree::Shelter => (123, 221, 249),
        Decree::Families => (255, 154, 195),
        Decree::Drought => (239, 155, 99),
    };
    color_u8!(r, g, b, alpha)
}

fn particles(center: Vec2, decree: Decree, time: f32, count: usize, alpha: u8) {
    for i in 0..count {
        let slot = i as f32;
        let t = (time * (0.39 + slot % 3.0 * 0.08) + slot * 0.219).fract();
        let phase = slot * 2.399;
        let tint = color(decree, (f32::from(alpha) * (1.0 - t)) as u8);
        let offset = vec2(phase.cos() * (16.0 + slot % 5.0 * 8.0), phase.sin() * 15.0);
        let p = center + offset + vec2(0.0, -43.0 * t);
        match decree {
            Decree::Bless => {
                draw_line(p.x - 2.0, p.y, p.x + 2.0, p.y, 1.0, tint);
                draw_line(p.x, p.y - 3.0, p.x, p.y + 3.0, 1.0, tint);
            }
            Decree::Shelter => draw_circle_lines(p.x, p.y, 1.5 + t * 4.0, 1.0, tint),
            Decree::Families => {
                for x in [-1.4, 1.4] {
                    draw_circle(p.x + x, p.y, 1.7, tint);
                }
                draw_triangle(
                    p + vec2(-3.0, 0.0),
                    p + vec2(3.0, 0.0),
                    p + vec2(0.0, 3.5),
                    tint,
                );
            }
            Decree::Drought => draw_rectangle(p.x + 22.0 * t, p.y + 31.0 * t, 4.0, 1.0, tint),
        }
    }
}

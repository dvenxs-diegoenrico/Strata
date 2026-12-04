use macroquad::prelude::*;

use super::{button, label, Demo, BACK, GOLD, MUTED, TEXT};

pub const NEW: Rect = Rect::new(64.0, 376.0, 340.0, 56.0);
pub const CONTINUE: Rect = Rect::new(64.0, 444.0, 340.0, 52.0);
pub const BACK_TO_WORLD: Rect = Rect::new(64.0, 509.0, 340.0, 52.0);
pub const SEED: Rect = Rect::new(64.0, 632.0, 150.0, 40.0);
pub const DIFFICULTY: Rect = Rect::new(222.0, 632.0, 182.0, 40.0);

pub fn draw(demo: &Demo, cover: &Texture2D, time: f32, cursor: Vec2) {
    clear_background(BACK);
    // White art fades to the background at the edge of the menu.
    let height = 864.0;
    let width = cover.width() * height / cover.height();
    draw_texture_ex(
        cover,
        1280.0 - width,
        0.0,
        color_u8!(204, 215, 205, 255),
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            ..Default::default()
        },
    );
    draw_rectangle(0.0, 0.0, 420.0, height, BACK);
    for i in 0..100 {
        let opacity = ((99 - i) * 255 / 100) as u8;
        draw_rectangle(
            420.0 + 4.0 * i as f32,
            0.0,
            4.0,
            height,
            color_u8!(16, 24, 24, opacity),
        );
    }
    for index in 0..24 {
        let x = 572.0 + ((index as f32 * 61.7 + time * 14.0) % 696.0);
        let y = 204.0 + ((index as f32 * 53.4 - time * 7.0).rem_euclid(570.0));
        let alpha = (0.16 + (time * 2.0 + index as f32).sin().abs() * 0.32).min(1.0);
        draw_rectangle(
            x.floor(),
            y.floor(),
            3.0,
            3.0,
            Color::new(1.0, 0.80, 0.42, alpha),
        );
    }
    label(
        "C R Ó N I C A   D E   L A   I S L A",
        66.0,
        118.0,
        18.0,
        GOLD,
    );
    label("STRATA", 60.0, 206.0, 69.0, TEXT);
    draw_line(66.0, 237.0, 404.0, 237.0, 1.0, GOLD);
    label(
        "Guía cinco pueblos durante cien años.",
        66.0,
        279.0,
        23.0,
        TEXT,
    );
    label(
        "Sigue una vida y descubre qué deja atrás.",
        66.0,
        313.0,
        19.0,
        MUTED,
    );
    button("Nueva partida", NEW, cursor, true);
    button("Cargar partida", CONTINUE, cursor, false);
    if demo.started {
        button("Volver a la isla", BACK_TO_WORLD, cursor, false);
    }
    if let Some((notice, _)) = demo.notice.filter(|(_, until)| get_time() < *until) {
        label(notice, 66.0, 610.0, 18.0, GOLD);
    }
    label("SEMILLA", 64.0, 623.0, 15.0, GOLD);
    label("DIFICULTAD", 222.0, 623.0, 15.0, GOLD);
    button(&demo.seed_text, SEED, cursor, demo.editing_seed);
    button(demo.difficulty.name(), DIFFICULTY, cursor, false);
    label(
        "Clic en un habitante para seguirlo",
        66.0,
        728.0,
        18.0,
        MUTED,
    );
    label(
        "Espacio para pausar · Esc para volver al menú",
        66.0,
        754.0,
        17.0,
        MUTED,
    );
}

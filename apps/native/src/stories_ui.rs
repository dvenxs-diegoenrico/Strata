//! Historias panel: the stories the sifter finds in the world's events, best first. Read-only.

use macroquad::prelude::*;
use strata_sim::stories::{self, Story};

use super::campaign_ui::{date, shorten, wrap};
use super::{button, label, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const OPEN: Rect = Rect::new(932.0, 787.0, 100.0, 37.0);
const CLOSE: Rect = Rect::new(859.0, 658.0, 120.0, 35.0);
const BACK: Rect = Rect::new(301.0, 658.0, 135.0, 35.0);
const NEXT: Rect = Rect::new(445.0, 658.0, 135.0, 35.0);
const ROWS: usize = 5;

pub struct Stories {
    items: Vec<Story>,
    page: usize,
}

impl Stories {
    pub fn new(demo: &Demo) -> Self {
        Self {
            items: stories::sift(&demo.world, 40),
            page: 0,
        }
    }

    /// Returns false when the panel should close.
    pub fn click(&mut self, cursor: Vec2) -> bool {
        if CLOSE.contains(cursor) {
            return false;
        }
        if BACK.contains(cursor) {
            self.page = self.page.saturating_sub(1);
        } else if NEXT.contains(cursor) && (self.page + 1) * ROWS < self.items.len() {
            self.page += 1;
        }
        true
    }

    pub fn draw(&self, cursor: Vec2) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
        draw_rectangle(274.0, 202.0, 732.0, 518.0, PANEL);
        draw_rectangle_lines(274.0, 202.0, 732.0, 518.0, 2.0, EDGE);
        label("Historias de la isla", 301.0, 244.0, 24.0, GOLD);
        if self.items.is_empty() {
            label(
                "Aún no ha pasado nada digno de contarse.",
                301.0,
                300.0,
                17.0,
                MUTED,
            );
        }
        for (slot, story) in self
            .items
            .iter()
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
        {
            let y = 280.0 + slot as f32 * 70.0;
            label(&shorten(&story.title, 62), 301.0, y, 18.0, TEXT);
            label(
                &format!(
                    "{} · {} · drama {}",
                    story.pattern,
                    date(story.day),
                    story.drama
                ),
                301.0,
                y + 20.0,
                14.0,
                GOLD,
            );
            for (line, text) in wrap(&story.summary, 96).into_iter().take(2).enumerate() {
                label(&text, 301.0, y + 38.0 + line as f32 * 16.0, 14.0, MUTED);
            }
        }
        button("Anterior", BACK, cursor, false);
        button("Siguiente", NEXT, cursor, false);
        button("Cerrar", CLOSE, cursor, false);
    }
}

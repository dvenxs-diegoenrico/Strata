//! Decision card (DESIGN §11.2): the game pauses and asks about the followed person.
//! Every option shows its known cost, a risk band and the value it serves, followed by
//! the character's gut feeling and a spouse's opinion. The simulation owns the content;
//! this panel only draws it and forwards the choice as a command.

use macroquad::prelude::*;
use strata_sim::campaign::{Card, Risk};

use super::{button, campaign_ui::wrap, label, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

const FRAME: Rect = Rect::new(274.0, 202.0, 732.0, 518.0);
pub const LATER: Rect = Rect::new(829.0, 676.0, 150.0, 35.0);
const OPTION_TOP: f32 = 316.0;
const OPTION_HEIGHT: f32 = 70.0;
const OPTION_GAP: f32 = 6.0;

pub fn option_rect(index: usize) -> Rect {
    Rect::new(
        301.0,
        OPTION_TOP + index as f32 * (OPTION_HEIGHT + OPTION_GAP),
        678.0,
        OPTION_HEIGHT,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Pick(usize),
    Later,
    None,
}

pub struct CardPanel {
    card: Card,
}

impl CardPanel {
    pub fn new(card: Card) -> Self {
        Self { card }
    }

    pub fn person(&self) -> usize {
        self.card.person
    }

    pub fn click(&self, cursor: Vec2) -> Answer {
        if LATER.contains(cursor) {
            return Answer::Later;
        }
        (0..self.card.options.len())
            .find(|&index| option_rect(index).contains(cursor))
            .map_or(Answer::None, Answer::Pick)
    }

    pub fn draw(&self, cursor: Vec2) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
        draw_rectangle(FRAME.x, FRAME.y, FRAME.w, FRAME.h, PANEL);
        draw_rectangle_lines(FRAME.x, FRAME.y, FRAME.w, FRAME.h, 2.0, EDGE);
        label("DECISIÓN", 301.0, 238.0, 17.0, GOLD);
        for (i, line) in wrap(&self.card.situation, 62).iter().take(2).enumerate() {
            label(line, 301.0, 270.0 + i as f32 * 28.0, 24.0, TEXT);
        }
        for (index, option) in self.card.options.iter().enumerate() {
            let rect = option_rect(index);
            let hovered = rect.contains(cursor) && option.blocked.is_none();
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if hovered {
                    EDGE
                } else {
                    color_u8!(16, 25, 25, 255)
                },
            );
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.5,
                if hovered { GOLD } else { EDGE },
            );
            let ink = if option.blocked.is_some() {
                MUTED
            } else {
                TEXT
            };
            label(option.label, rect.x + 14.0, rect.y + 25.0, 20.0, ink);
            let (cost, terms) = match option.blocked {
                Some(reason) => (reason.to_owned(), String::new()),
                None => (
                    option.cost.clone(),
                    format!("Riesgo {} · Sirve a: {}", option.risk.name(), option.value),
                ),
            };
            let tone = match (option.blocked, option.risk) {
                (Some(_), _) => MUTED,
                (None, Risk::High) => color_u8!(226, 120, 96, 255),
                (None, _) => GOLD,
            };
            label(&cost, rect.x + 14.0, rect.y + 46.0, 15.0, TEXT);
            label(&terms, rect.x + 14.0, rect.y + 63.0, 15.0, tone);
        }
        let bottom = option_rect(self.card.options.len()).y + 12.0;
        label(
            &format!("Intuición: «{}»", self.card.gut),
            301.0,
            bottom,
            16.0,
            MUTED,
        );
        if let Some(advice) = &self.card.advice {
            label(advice, 301.0, bottom + 24.0, 16.0, MUTED);
        }
        button("Decidir luego", LATER, cursor, false);
    }
}

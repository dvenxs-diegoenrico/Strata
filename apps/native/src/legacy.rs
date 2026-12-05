use macroquad::prelude::*;
use std::collections::BTreeSet;
use strata_sim::{
    campaign::EventKind,
    demo_world::{World, TOWN_NAMES},
};

use super::{button, campaign_ui, label, BACK, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const CLOSE: Rect = Rect::new(799.0, 665.0, 180.0, 38.0);
pub const CHRONICLE: Rect = Rect::new(301.0, 350.0, 167.0, 34.0);
const BACK_PAGE: Rect = Rect::new(301.0, 665.0, 125.0, 38.0);
const NEXT_PAGE: Rect = Rect::new(438.0, 665.0, 125.0, 38.0);
const ROWS: usize = 4;

pub enum Action {
    Stay,
    Close,
    Chronicle(usize),
    Follow(usize),
}

pub struct Legacy {
    pub deceased: usize,
    death_event: Option<usize>,
    heirs: Vec<usize>,
    page: usize,
}

impl Legacy {
    pub fn new(world: &World, deceased: usize) -> Option<Self> {
        let campaign = world.campaign()?;
        let life = campaign.life(deceased)?;
        life.death?;
        let death_event = life.history.iter().rev().copied().find(|&id| {
            campaign
                .event(id)
                .is_some_and(|event| event.kind == EventKind::Death)
        });

        let mut seen = BTreeSet::from([deceased]);
        let mut generation = vec![deceased];
        let heirs = loop {
            let children: Vec<_> = generation
                .iter()
                .filter_map(|&id| campaign.life(id))
                .flat_map(|life| life.children.iter().copied())
                .filter(|id| seen.insert(*id))
                .collect();
            let living: Vec<_> = children
                .iter()
                .copied()
                .filter(|&id| world.person(id).died.is_none())
                .collect();
            if children.is_empty() || !living.is_empty() {
                break living;
            }
            generation = children;
        };
        Some(Self {
            deceased,
            death_event,
            heirs,
            page: 0,
        })
    }

    pub fn click(&mut self, cursor: Vec2) -> Action {
        if CLOSE.contains(cursor) {
            return Action::Close;
        }
        if CHRONICLE.contains(cursor) {
            return self.death_event.map_or(Action::Stay, Action::Chronicle);
        }
        if BACK_PAGE.contains(cursor) {
            self.page = self.page.saturating_sub(1);
        } else if NEXT_PAGE.contains(cursor) && (self.page + 1) * ROWS < self.heirs.len() {
            self.page += 1;
        } else if let Some((_, &id)) = self
            .heirs
            .iter()
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
            .find(|(i, _)| heir_row(*i).contains(cursor))
        {
            return Action::Follow(id);
        }
        Action::Stay
    }

    pub fn draw(&self, world: &World, cursor: Vec2) {
        let person = world.person(self.deceased);
        let life = world.campaign().unwrap().life(self.deceased).unwrap();
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 165));
        draw_rectangle(274.0, 147.0, 732.0, 581.0, PANEL);
        draw_rectangle_lines(274.0, 147.0, 732.0, 581.0, 2.0, EDGE);
        label("DESPEDIDA", 301.0, 187.0, 16.0, GOLD);
        label(&person.name(self.deceased), 301.0, 237.0, 35.0, TEXT);
        label(
            &format!(
                "{} años · {} · Generación {}",
                person.age(world.month()),
                TOWN_NAMES[person.town],
                person.generation
            ),
            301.0,
            265.0,
            18.0,
            MUTED,
        );
        if let Some(cause) = life.death {
            label(
                &format!(
                    "Falleció por {} · {}",
                    cause.name(),
                    campaign_ui::date(life.died_day.unwrap_or_default())
                ),
                301.0,
                295.0,
                19.0,
                GOLD,
            );
        }
        let children = match life.children.len() {
            1 => "1 hijo".into(),
            n => format!("{n} hijos"),
        };
        label(
            &format!("Casa {} · {children}", life.house + 1),
            301.0,
            327.0,
            17.0,
            MUTED,
        );
        if self.death_event.is_some() {
            button("Ver en Crónica", CHRONICLE, cursor, false);
        }
        draw_line(301.0, 404.0, 979.0, 404.0, 1.0, EDGE);
        label("Continuar el linaje", 301.0, 437.0, 23.0, TEXT);
        if self.heirs.is_empty() {
            label(
                "No quedan descendientes vivos en este linaje.",
                301.0,
                474.0,
                18.0,
                MUTED,
            );
            label(
                "Puedes volver al mapa y elegir otra vida desde el Padrón.",
                301.0,
                502.0,
                17.0,
                MUTED,
            );
        } else {
            for (i, &id) in self
                .heirs
                .iter()
                .skip(self.page * ROWS)
                .take(ROWS)
                .enumerate()
            {
                let row = heir_row(i);
                let heir = world.person(id);
                let relation = if life.children.contains(&id) {
                    if heir.female {
                        "Hija"
                    } else {
                        "Hijo"
                    }
                } else {
                    "Descendiente"
                };
                draw_rectangle(
                    row.x,
                    row.y,
                    row.w,
                    row.h,
                    if row.contains(cursor) { EDGE } else { BACK },
                );
                draw_rectangle_lines(row.x, row.y, row.w, row.h, 1.0, EDGE);
                label(
                    &format!("{} · {}", heir.name(id), relation),
                    314.0,
                    row.y + 24.0,
                    18.0,
                    TEXT,
                );
                let age = match heir.age(world.month()) {
                    0 => "Menor de 1 año".into(),
                    1 => "1 año".into(),
                    n => format!("{n} años"),
                };
                label(
                    &format!("{age} · {}", TOWN_NAMES[heir.town]),
                    618.0,
                    row.y + 24.0,
                    16.0,
                    MUTED,
                );
                label("Seguir", 914.0, row.y + 24.0, 16.0, GOLD);
            }
        }
        if self.page > 0 {
            button("Anterior", BACK_PAGE, cursor, false);
        }
        if (self.page + 1) * ROWS < self.heirs.len() {
            button("Siguiente", NEXT_PAGE, cursor, false);
        }
        button("Volver al mapa", CLOSE, cursor, false);
    }
}

pub fn heir_row(index: usize) -> Rect {
    Rect::new(301.0, 455.0 + index as f32 * 47.0, 678.0, 39.0)
}

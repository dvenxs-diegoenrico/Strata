use macroquad::prelude::*;
use strata_sim::{
    campaign::{Candidate, EventKind, Relation},
    demo_world::{World, TOWN_NAMES},
};

use super::{button, campaign_ui, label, BACK, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const CLOSE: Rect = Rect::new(799.0, 665.0, 180.0, 38.0);
pub const CHRONICLE: Rect = Rect::new(301.0, 350.0, 167.0, 34.0);
pub const CENSUS: Rect = Rect::new(301.0, 665.0, 250.0, 38.0);

pub enum Action {
    Stay,
    Close,
    Chronicle(usize),
    Follow(usize),
    Census,
}

pub struct Legacy {
    pub deceased: usize,
    death_event: Option<usize>,
    candidates: Vec<Candidate>,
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

        let candidates = world.lineage_candidates(deceased);
        Some(Self {
            deceased,
            death_event,
            candidates,
        })
    }

    pub fn click(&mut self, cursor: Vec2) -> Action {
        if CLOSE.contains(cursor) {
            return Action::Close;
        }
        if CHRONICLE.contains(cursor) {
            return self.death_event.map_or(Action::Stay, Action::Chronicle);
        }
        if CENSUS.contains(cursor) {
            return Action::Census;
        }
        match self
            .candidates
            .iter()
            .enumerate()
            .find(|(i, _)| heir_row(*i).contains(cursor))
        {
            Some((_, candidate)) => Action::Follow(candidate.id),
            None => Action::Stay,
        }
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
        if self.candidates.is_empty() {
            label("No queda nadie vivo en la isla.", 301.0, 474.0, 18.0, MUTED);
        } else {
            if self.candidates[0].relation == Relation::Stranger {
                label(
                    "No quedan parientes vivos: toma una vida al azar del pueblo o elige en el Padrón.",
                    301.0,
                    430.0 + 22.0,
                    15.0,
                    MUTED,
                );
            }
            for (i, candidate) in self.candidates.iter().enumerate() {
                let row = heir_row(i);
                let heir = world.person(candidate.id);
                draw_rectangle(
                    row.x,
                    row.y,
                    row.w,
                    row.h,
                    if row.contains(cursor) { EDGE } else { BACK },
                );
                draw_rectangle_lines(row.x, row.y, row.w, row.h, 1.0, EDGE);
                label(
                    &format!(
                        "{} · {}",
                        heir.name(candidate.id),
                        candidate.relation.label(heir.female)
                    ),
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
        button("Elegir en el Padrón", CENSUS, cursor, false);
        button("Volver al mapa", CLOSE, cursor, false);
    }
}

pub fn heir_row(index: usize) -> Rect {
    Rect::new(301.0, 455.0 + index as f32 * 47.0, 678.0, 39.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::Difficulty;

    fn farewell() -> (World, Legacy) {
        let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
        let dead = loop {
            world.advance_day();
            if let Some((id, _)) = world.people().find(|(_, person)| person.died.is_some()) {
                break id;
            }
        };
        let legacy = Legacy::new(&world, dead).expect("a farewell for the dead");
        (world, legacy)
    }

    #[test]
    fn the_farewell_always_offers_three_lives_and_the_census() {
        let (_, mut legacy) = farewell();
        assert_eq!(legacy.candidates.len(), 3);
        let first = legacy.candidates[0].id;
        assert!(matches!(legacy.click(CENSUS.center()), Action::Census));
        assert!(matches!(
            legacy.click(heir_row(0).center()),
            Action::Follow(id) if id == first
        ));
        assert!(matches!(legacy.click(heir_row(3).center()), Action::Stay));
    }
}

use macroquad::prelude::*;
use strata_sim::demo_world::{World, TOWN_NAMES};

use super::{button, label, BACK, EDGE, GOLD, HEIGHT, MUTED, PANEL, RED, TEXT, WIDTH};

pub const OPEN: Rect = Rect::new(311.0, 615.0, 188.0, 37.0);
pub const CANCEL: Rect = Rect::new(836.0, 620.0, 131.0, 37.0);
pub const CONFIRM: Rect = Rect::new(617.0, 620.0, 201.0, 37.0);

pub struct Relocation {
    pub resident: usize,
    selected: Option<usize>,
    error: Option<&'static str>,
}

pub enum Action {
    Stay,
    Close,
    Moved(usize),
}

impl Relocation {
    pub fn new(resident: usize) -> Self {
        Self {
            resident,
            selected: None,
            error: None,
        }
    }

    pub fn click(&mut self, world: &mut World, cursor: Vec2) -> Action {
        if CANCEL.contains(cursor) {
            return Action::Close;
        }
        if CONFIRM.contains(cursor) {
            if let Some(town) = self.selected {
                match world.relocate_household(self.resident, town) {
                    Ok(_) => return Action::Moved(town),
                    Err(error) => self.error = Some(error),
                }
            }
        } else if let Some((_, town)) = destinations(world.person(self.resident).town)
            .enumerate()
            .find(|(i, _)| destination_row(*i).contains(cursor))
        {
            match world.relocation_plan(self.resident, town) {
                Ok(_) => {
                    self.selected = Some(town);
                    self.error = None;
                }
                Err(error) => {
                    self.selected = None;
                    self.error = Some(error);
                }
            }
        }
        Action::Stay
    }

    pub fn draw(&self, world: &World, cursor: Vec2) {
        let origin = world.person(self.resident).town;
        let campaign = world.campaign().expect("daily relocation");
        let person = world.person(self.resident);
        let home = campaign
            .household(campaign.life(self.resident).unwrap().household)
            .unwrap();
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
        draw_rectangle(282.0, 175.0, 716.0, 505.0, PANEL);
        draw_rectangle_lines(282.0, 175.0, 716.0, 505.0, 2.0, EDGE);
        label("Trasladar un hogar", 311.0, 226.0, 31.0, TEXT);
        label(
            &format!(
                "Hogar de {} en {} · {} personas",
                person.name(self.resident),
                TOWN_NAMES[origin],
                home.members.len()
            ),
            311.0,
            265.0,
            19.0,
            TEXT,
        );
        label(
            "Todos se mudan con sus monedas. El cupo indica cuántas personas más caben.",
            311.0,
            294.0,
            16.0,
            MUTED,
        );
        label(
            "El pueblo de origen pierde los trabajadores que se trasladan.",
            311.0,
            317.0,
            16.0,
            MUTED,
        );
        for (row, town) in destinations(origin).enumerate() {
            let rect = destination_row(row);
            let selected = self.selected == Some(town);
            let valid = world.relocation_plan(self.resident, town).is_ok();
            let place = &world.towns()[town];
            let water = campaign.well(town).unwrap().water;
            let missing = campaign
                .food_report(town)
                .map_or(0, |data| data.shortage_percent());
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if selected || (valid && rect.contains(cursor)) {
                    EDGE
                } else {
                    BACK
                },
            );
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.0,
                if selected { GOLD } else { EDGE },
            );
            label(
                TOWN_NAMES[town],
                rect.x + 12.0,
                rect.y + 23.0,
                18.0,
                if valid { TEXT } else { MUTED },
            );
            label(
                &format!(
                    "Cupo {} · Agua {water} · {missing} % sin ración",
                    place.available_capacity()
                ),
                rect.x + 174.0,
                rect.y + 23.0,
                16.0,
                MUTED,
            );
            label(
                if valid { "Disponible" } else { "No disponible" },
                rect.x + 534.0,
                rect.y + 23.0,
                16.0,
                if valid { GOLD } else { MUTED },
            );
        }
        if let Some(error) = self.error {
            label(error, 311.0, 596.0, 16.0, RED);
        } else if let Some(town) = self.selected {
            label(
                &format!("Destino seleccionado · {}", TOWN_NAMES[town]),
                311.0,
                596.0,
                17.0,
                GOLD,
            );
            button("Confirmar traslado", CONFIRM, cursor, true);
        } else {
            label(
                "Elige un destino para revisar el traslado.",
                311.0,
                596.0,
                16.0,
                MUTED,
            );
        }
        button("Volver", CANCEL, cursor, false);
    }
}

fn destinations(origin: usize) -> impl Iterator<Item = usize> {
    (0..TOWN_NAMES.len()).filter(move |&town| town != origin)
}

pub fn destination_row(index: usize) -> Rect {
    Rect::new(311.0, 343.0 + index as f32 * 56.0, 656.0, 44.0)
}

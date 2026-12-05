use macroquad::prelude::*;

use super::{button, label, supply, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const START: Rect = Rect::new(382.0, 579.0, 247.0, 43.0);
pub const FREE: Rect = Rect::new(645.0, 579.0, 225.0, 43.0);
pub const NEXT: Rect = Rect::new(861.0, 780.0, 209.0, 41.0);
pub const SKIP: Rect = Rect::new(1081.0, 780.0, 124.0, 41.0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Welcome,
    Supply,
    Report,
    Activity,
    Scheduled,
    Result,
}

impl Stage {
    pub fn click(self, demo: &mut Demo, cursor: Vec2) -> bool {
        if self == Self::Welcome {
            if START.contains(cursor) {
                demo.supply = Some(supply::Supply::new(false));
                demo.tutorial = Some(Self::Supply);
            } else if FREE.contains(cursor) {
                demo.tutorial = None;
            }
            return true;
        }
        if SKIP.contains(cursor) {
            demo.close_tutorial();
            return true;
        }
        if !NEXT.contains(cursor) {
            return false;
        }
        match self {
            Self::Supply | Self::Report if demo.supply.is_none() => {
                demo.choose_blessing = false;
                demo.confirm_drought = false;
                demo.supply = Some(supply::Supply::new(false));
            }
            Self::Supply => {}
            Self::Report => {
                demo.supply = None;
                demo.open_life();
                demo.tutorial = Some(Self::Activity);
            }
            Self::Activity | Self::Scheduled if !demo.choose_life => {
                demo.journal = None;
                demo.lineage = None;
                demo.open_life();
            }
            Self::Result => demo.close_tutorial(),
            _ => {}
        }
        true
    }

    pub fn draw(self, demo: &Demo, cursor: Vec2) {
        if self == Self::Welcome {
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 168));
            plate(Rect::new(349.0, 215.0, 582.0, 447.0));
            label("PRIMERA PARTIDA", 382.0, 256.0, 17.0, GOLD);
            label("Guía a los cinco pueblos", 382.0, 303.0, 34.0, TEXT);
            label(
                "La gente trabaja, forma familias y envejece.",
                382.0,
                346.0,
                20.0,
                TEXT,
            );
            label(
                "Tú decides cómo ayudar a un pueblo o a un habitante.",
                382.0,
                373.0,
                19.0,
                TEXT,
            );
            draw_line(382.0, 402.0, 899.0, 402.0, 1.0, EDGE);
            label("Tu meta al cabo de 100 años", 382.0, 435.0, 22.0, TEXT);
            label(
                "500 habitantes vivos · 7 generaciones",
                382.0,
                465.0,
                18.0,
                MUTED,
            );
            label(
                "25 años seguidos sin hambruna · Medicina T3",
                382.0,
                492.0,
                18.0,
                MUTED,
            );
            label(
                "Primero, prueba el abasto y toma una decisión personal.",
                382.0,
                541.0,
                18.0,
                GOLD,
            );
            button("Hacer primera jugada", START, cursor, true);
            button("Jugar libre", FREE, cursor, false);
            return;
        }
        plate(Rect::new(74.0, 745.0, 1152.0, 98.0));
        let (heading, first, second, next) = match self {
            Self::Supply => (
                "1 DE 3 · REVISA EL ALMACÉN",
                "Cada pueblo tiene su propia reserva de comida.",
                "Avanza un día para ver cuántas raciones quedaron cubiertas.",
                if demo.supply.is_some() {
                    ""
                } else {
                    "Volver a abasto"
                },
            ),
            Self::Report => (
                "1 DE 3 · LEE EL ABASTO",
                "Si falta grano, puedes traerlo de otro pueblo.",
                "Si el problema es el precio, puedes repartir grano del almacén.",
                if demo.supply.is_some() {
                    "Conocer a un habitante"
                } else {
                    "Volver a abasto"
                },
            ),
            Self::Activity => (
                "2 DE 3 · ELIGE UNA ACTIVIDAD",
                "Cada opción explica su efecto antes de que la confirmes.",
                "Prueba Descansar para recuperar energía o elige otra actividad.",
                if !demo.choose_life {
                    "Volver a la ficha"
                } else {
                    ""
                },
            ),
            Self::Scheduled => (
                "3 DE 3 · VE EL RESULTADO",
                "La actividad se hará en la próxima jornada de esta persona.",
                "Avanza hasta ese día y lee qué cambió en su ficha.",
                if demo.choose_life {
                    ""
                } else {
                    "Volver a la ficha"
                },
            ),
            Self::Result => (
                "PRIMERA JUGADA COMPLETA",
                "Ya puedes intervenir en un pueblo o seguir otra vida.",
                "Pulsa Continuar para dejar correr el reloj, o avanza día por día.",
                "Jugar",
            ),
            Self::Welcome => unreachable!(),
        };
        label(heading, 94.0, 771.0, 15.0, GOLD);
        label(first, 94.0, 798.0, 18.0, TEXT);
        label(second, 94.0, 823.0, 17.0, MUTED);
        if !next.is_empty() {
            button(next, NEXT, cursor, true);
        }
        if self != Self::Result {
            button("Saltar guía", SKIP, cursor, false);
        }
    }
}

fn plate(rect: Rect) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, PANEL);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, EDGE);
}

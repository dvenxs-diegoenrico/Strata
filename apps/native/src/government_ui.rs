//! Gobierno panel: who rules a town, how legitimate they are, the statutes in force, the
//! interest groups, any rising, and the town's wars, pacts and relations. Every number is read
//! from the campaign; nothing here changes the simulation.

use macroquad::prelude::*;
use strata_sim::calendar::{DAYS_PER_MONTH, MONTHS_PER_YEAR};
use strata_sim::campaign::{Campaign, GROUPS, STATUTE_COUNT};
use strata_sim::demo_world::{TOWN_COUNT, TOWN_NAMES};

use super::{button, label, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const OPEN: Rect = Rect::new(816.0, 787.0, 110.0, 37.0);
pub const CLOSE: Rect = Rect::new(859.0, 658.0, 120.0, 35.0);
const DIKES: Rect = Rect::new(620.0, 600.0, 200.0, 34.0);
const QUARANTINE: Rect = Rect::new(301.0, 684.0, 130.0, 28.0);
const EVACUATE: Rect = Rect::new(441.0, 684.0, 130.0, 28.0);
const FIREBREAK: Rect = Rect::new(581.0, 684.0, 130.0, 28.0);
const TAB_W: f32 = 132.0;

fn tab(town: usize) -> Rect {
    Rect::new(301.0 + town as f32 * (TAB_W + 6.0), 214.0, TAB_W, 32.0)
}

pub struct Government {
    town: usize,
}

impl Government {
    pub fn new(demo: &Demo) -> Self {
        Self { town: demo.town }
    }

    /// Returns false when the panel should close.
    pub fn click(&mut self, demo: &mut Demo, cursor: Vec2) -> bool {
        if CLOSE.contains(cursor) {
            return false;
        }
        if DIKES.contains(cursor) {
            let text = match demo.world.build_dikes(self.town) {
                Ok(()) => "Diques en obra: la crecida golpeará menos.",
                Err(reason) => reason,
            };
            demo.notify(text);
            return true;
        }
        if FIREBREAK.contains(cursor) {
            let text = match demo.world.cut_firebreak(self.town) {
                Ok(()) => "Cortafuegos abierto: el incendio golpeará menos.",
                Err(reason) => reason,
            };
            demo.notify(text);
            return true;
        }
        if EVACUATE.contains(cursor) {
            let text = match demo.world.evacuate(self.town) {
                Ok(()) => "Evacuación en marcha: se salvarán muchas vidas.",
                Err(reason) => reason,
            };
            demo.notify(text);
            return true;
        }
        if QUARANTINE.contains(cursor) {
            let text = match demo.world.quarantine(self.town) {
                Ok(()) => "Cuarentena declarada: el contagio se frena.",
                Err(reason) => reason,
            };
            demo.notify(text);
            return true;
        }
        if let Some(town) = (0..TOWN_COUNT).find(|&t| tab(t).contains(cursor)) {
            self.town = town;
        }
        true
    }

    pub fn draw(&self, demo: &Demo, cursor: Vec2) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
        draw_rectangle(274.0, 202.0, 732.0, 518.0, PANEL);
        draw_rectangle_lines(274.0, 202.0, 732.0, 518.0, 2.0, EDGE);
        for town in 0..TOWN_COUNT {
            button(TOWN_NAMES[town], tab(town), cursor, town == self.town);
        }
        button("Cerrar", CLOSE, cursor, false);
        let Some(campaign) = demo.world.campaign() else {
            return;
        };
        let town = self.town;
        let Some(seat) = campaign.seat(town) else {
            label(
                "Este pueblo no tiene gobernante.",
                301.0,
                290.0,
                18.0,
                MUTED,
            );
            return;
        };
        let ruler = demo.world.person(seat.ruler).name(seat.ruler);
        label(&format!("Gobierna {ruler}"), 301.0, 282.0, 22.0, GOLD);
        label(
            &format!(
                "desde el año {}",
                seat.since_day / (DAYS_PER_MONTH * MONTHS_PER_YEAR) + 1
            ),
            301.0,
            304.0,
            15.0,
            MUTED,
        );
        meter("Legitimidad", seat.legitimacy, 330.0);
        if campaign.unrest_enabled() {
            meter("Descontento", campaign.unrest(town), 358.0);
        }
        label(
            &format!("Tesoro del pueblo: {} monedas", campaign.treasury(town)),
            301.0,
            400.0,
            16.0,
            TEXT,
        );
        label("Leyes vigentes", 301.0, 432.0, 17.0, GOLD);
        for which in 0..STATUTE_COUNT {
            label(
                &Campaign::statute_text(which, seat.laws[which]),
                301.0,
                456.0 + which as f32 * 20.0,
                15.0,
                TEXT,
            );
        }
        self.flood(campaign, demo, cursor);
        self.epidemic(campaign, demo, cursor);
        self.volcano(campaign, demo, cursor);
        self.fire(campaign, demo, cursor);
        self.groups(campaign);
        self.foreign(campaign, demo);
    }

    fn flood(&self, campaign: &Campaign, demo: &Demo, cursor: Vec2) {
        let Some(watch) = campaign.flood_watch(self.town) else {
            return;
        };
        let (text, color) = if watch.urgent {
            (
                format!("URGENTE: crecida segura el día {}", watch.day % 336 + 1),
                color_u8!(220, 90, 70, 255),
            )
        } else {
            (
                format!("Pronóstico: posible crecida el día {}", watch.day % 336 + 1),
                GOLD,
            )
        };
        label(&text, 620.0, 584.0, 15.0, color);
        if watch.dikes {
            label("Diques en obra.", 620.0, 624.0, 15.0, MUTED);
        } else if demo.world.can_build_dikes(self.town).is_ok() {
            button("Levantar diques", DIKES, cursor, false);
        }
    }

    fn epidemic(&self, campaign: &Campaign, demo: &Demo, cursor: Vec2) {
        let Some(watch) = campaign.epidemic_watch(self.town) else {
            return;
        };
        let (text, color) = if watch.started {
            (
                format!("BROTE: {} enfermos", watch.sick),
                color_u8!(220, 90, 70, 255),
            )
        } else {
            (
                format!("Aviso: posible brote hacia el día {}", watch.day % 336 + 1),
                GOLD,
            )
        };
        let text = if watch.quarantine {
            format!("{text} (en cuarentena)")
        } else {
            text
        };
        label(&text, 620.0, 646.0, 14.0, color);
        if !watch.quarantine && demo.world.can_quarantine(self.town).is_ok() {
            button("Cuarentena", QUARANTINE, cursor, false);
        }
    }

    fn volcano(&self, campaign: &Campaign, demo: &Demo, cursor: Vec2) {
        let Some(watch) = campaign.volcano_watch(self.town) else {
            return;
        };
        let (text, color) = if watch.urgent {
            (
                format!("URGENTE: erupción segura el día {}", watch.day % 336 + 1),
                color_u8!(220, 90, 70, 255),
            )
        } else {
            (
                format!("Señales: posible erupción el día {}", watch.day % 336 + 1),
                GOLD,
            )
        };
        let text = if watch.evacuated {
            format!("{text} (evacuando)")
        } else {
            text
        };
        label(&text, 620.0, 662.0, 14.0, color);
        if !watch.evacuated && demo.world.can_evacuate(self.town).is_ok() {
            button("Evacuar", EVACUATE, cursor, false);
        }
    }

    fn fire(&self, campaign: &Campaign, demo: &Demo, cursor: Vec2) {
        let Some(watch) = campaign.fire_watch(self.town) else {
            return;
        };
        let (text, color) = if watch.urgent {
            (
                format!("URGENTE: incendio seguro el día {}", watch.day % 336 + 1),
                color_u8!(220, 90, 70, 255),
            )
        } else {
            (
                format!("Aviso: posible incendio el día {}", watch.day % 336 + 1),
                GOLD,
            )
        };
        let text = if watch.firebreak {
            format!("{text} (cortafuegos)")
        } else {
            text
        };
        label(&text, 620.0, 678.0, 14.0, color);
        if !watch.firebreak && demo.world.can_cut_firebreak(self.town).is_ok() {
            button("Cortafuegos", FIREBREAK, cursor, false);
        }
    }

    fn groups(&self, campaign: &Campaign) {
        label("Peso de cada grupo", 301.0, 556.0, 17.0, GOLD);
        let clout = campaign.clout(self.town);
        for (i, name) in GROUPS.iter().enumerate() {
            label(name, 301.0, 580.0 + i as f32 * 22.0, 15.0, TEXT);
            bar(420.0, 566.0 + i as f32 * 22.0, 150.0, clout.clout[i], 1_000);
        }
        if let Some(rising) = campaign.rebellion(self.town) {
            label(
                &format!("Rebelión en curso: ronda {}", rising.rounds),
                301.0,
                654.0,
                16.0,
                color_u8!(220, 90, 70, 255),
            );
        }
    }

    fn foreign(&self, campaign: &Campaign, demo: &Demo) {
        let x = 620.0;
        label("Relaciones", x, 282.0, 17.0, GOLD);
        let mut y = 306.0;
        for other in (0..TOWN_COUNT).filter(|&t| t != self.town) {
            let relation = campaign.relation(self.town, other);
            let note = if campaign.at_war(self.town, other) {
                "en guerra"
            } else if campaign.has_pact(self.town, other) {
                "pacto"
            } else {
                ""
            };
            label(TOWN_NAMES[other], x, y, 15.0, TEXT);
            label(&format!("{relation:+}"), x + 120.0, y, 15.0, MUTED);
            label(note, x + 175.0, y, 15.0, GOLD);
            y += 22.0;
        }
        label("Guerras", x, y + 18.0, 17.0, GOLD);
        let mut any = false;
        for war in campaign
            .wars()
            .iter()
            .filter(|w| w.attacker == self.town || w.defender == self.town)
        {
            any = true;
            y += 22.0;
            label(
                &format!(
                    "{} contra {} (mes {})",
                    TOWN_NAMES[war.attacker], TOWN_NAMES[war.defender], war.rounds
                ),
                x,
                y + 18.0,
                15.0,
                color_u8!(220, 90, 70, 255),
            );
        }
        if !any {
            label("En paz.", x, y + 40.0, 15.0, MUTED);
        }
        let _ = demo;
    }
}

fn meter(name: &str, value: u32, y: f32) {
    label(name, 301.0, y + 14.0, 16.0, TEXT);
    bar(430.0, y, 300.0, value, 1_000);
    label(&format!("{value}"), 740.0, y + 14.0, 15.0, MUTED);
}

fn bar(x: f32, y: f32, width: f32, value: u32, max: u32) {
    draw_rectangle(x, y, width, 16.0, color_u8!(30, 26, 22, 255));
    let filled = width * value.min(max) as f32 / max as f32;
    draw_rectangle(x, y, filled, 16.0, GOLD);
    draw_rectangle_lines(x, y, width, 16.0, 1.0, EDGE);
}

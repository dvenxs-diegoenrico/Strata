//! Linaje panel: descent tree of the followed life (or the largest founder
//! line) and population statistics. All numbers come from
//! `strata_sim::reports`; nothing here changes the simulation.

use macroquad::prelude::*;
use strata_sim::reports::{self, Stats};

use super::{button, label, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const CLOSE: Rect = Rect::new(859.0, 658.0, 120.0, 35.0);
const BACK: Rect = Rect::new(301.0, 658.0, 135.0, 35.0);
const NEXT: Rect = Rect::new(445.0, 658.0, 135.0, 35.0);
const TAB_TREE: Rect = Rect::new(301.0, 214.0, 150.0, 34.0);
const TAB_STATS: Rect = Rect::new(461.0, 214.0, 170.0, 34.0);
const SOURCE: Rect = Rect::new(759.0, 214.0, 220.0, 34.0);
const ROWS: usize = 11;
const DEPTH: u32 = 12;
const BAR: Rect = Rect::new(301.0, 330.0, 330.0, 190.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Tree,
    Stats,
}

pub struct Lineage {
    tab: Tab,
    own: bool,
    page: usize,
    lines: Vec<String>,
    stats: Stats,
}

impl Lineage {
    pub fn new(demo: &Demo) -> Self {
        let mut panel = Self {
            tab: Tab::Tree,
            own: demo.followed.is_some(),
            page: 0,
            lines: Vec::new(),
            stats: reports::stats(&demo.world, 10),
        };
        panel.rebuild(demo);
        panel
    }

    fn rebuild(&mut self, demo: &Demo) {
        let root = demo
            .followed
            .filter(|_| self.own)
            .or_else(|| reports::largest_lineage(&demo.world));
        self.lines = root.map_or_else(Vec::new, |id| reports::descent_tree(&demo.world, id, DEPTH));
        self.page = 0;
    }

    /// Returns false when the panel should close.
    pub fn click(&mut self, demo: &Demo, cursor: Vec2) -> bool {
        if CLOSE.contains(cursor) {
            return false;
        }
        if TAB_TREE.contains(cursor) {
            self.tab = Tab::Tree;
        } else if TAB_STATS.contains(cursor) {
            self.tab = Tab::Stats;
        } else if self.tab == Tab::Tree {
            if SOURCE.contains(cursor) && demo.followed.is_some() {
                self.own = !self.own;
                self.rebuild(demo);
            } else if BACK.contains(cursor) {
                self.page = self.page.saturating_sub(1);
            } else if NEXT.contains(cursor) && (self.page + 1) * ROWS < self.lines.len() {
                self.page += 1;
            }
        }
        true
    }

    pub fn draw(&self, demo: &Demo, cursor: Vec2) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
        draw_rectangle(274.0, 202.0, 732.0, 518.0, PANEL);
        draw_rectangle_lines(274.0, 202.0, 732.0, 518.0, 2.0, EDGE);
        button("Descendencia", TAB_TREE, cursor, self.tab == Tab::Tree);
        button("Estadísticas", TAB_STATS, cursor, self.tab == Tab::Stats);
        match self.tab {
            Tab::Tree => self.draw_tree(demo, cursor),
            Tab::Stats => self.draw_stats(),
        }
        button("Cerrar", CLOSE, cursor, false);
    }

    fn draw_tree(&self, demo: &Demo, cursor: Vec2) {
        if demo.followed.is_some() {
            button(
                if self.own {
                    "Ver el linaje mayor"
                } else {
                    "Ver vida seguida"
                },
                SOURCE,
                cursor,
                false,
            );
        }
        label(
            &format!(
                "{} · {} personas",
                if self.own {
                    "Descendencia de la vida seguida"
                } else {
                    "Linaje fundador más numeroso"
                },
                self.lines.len()
            ),
            301.0,
            276.0,
            18.0,
            GOLD,
        );
        if self.lines.is_empty() {
            label(
                "Aún no hay descendencia registrada.",
                301.0,
                320.0,
                20.0,
                MUTED,
            );
        }
        for (i, line) in self
            .lines
            .iter()
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
        {
            let display = line
                .replace(['└', '├'], "+")
                .replace('─', "-")
                .replace('│', "|")
                .replace('†', "(f.) ");
            label(&display, 301.0, 312.0 + i as f32 * 29.0, 19.0, TEXT);
        }
        if self.page > 0 {
            button("Anterior", BACK, cursor, false);
        }
        if (self.page + 1) * ROWS < self.lines.len() {
            button("Siguiente", NEXT, cursor, false);
        }
    }

    fn draw_stats(&self) {
        let stats = &self.stats;
        label("Población por década", 301.0, 276.0, 18.0, GOLD);
        let peak = stats
            .history
            .iter()
            .map(|(_, n)| *n)
            .max()
            .unwrap_or(1)
            .max(1);
        let slot = BAR.w / stats.history.len().max(1) as f32;
        for (i, (year, population)) in stats.history.iter().enumerate() {
            let height = BAR.h * *population as f32 / peak as f32;
            let x = BAR.x + i as f32 * slot;
            draw_rectangle(x + 4.0, BAR.y + BAR.h - height, slot - 8.0, height, GOLD);
            label(
                &format!("{year}"),
                x + 4.0,
                BAR.y + BAR.h + 20.0,
                14.0,
                MUTED,
            );
            label(
                &format!("{population}"),
                x + 4.0,
                BAR.y + BAR.h - height - 6.0,
                14.0,
                TEXT,
            );
        }
        label("Habitantes vivos", 659.0, 276.0, 18.0, GOLD);
        for (i, count) in stats.towns.iter().enumerate() {
            label(
                &format!("{}: {count}", strata_sim::demo_world::TOWN_NAMES[i]),
                659.0,
                312.0 + i as f32 * 26.0,
                18.0,
                TEXT,
            );
        }
        label("Causas de muerte", 659.0, 462.0, 18.0, GOLD);
        for (i, cause) in reports::CAUSES.iter().enumerate() {
            label(
                &format!("{}: {}", cause.name(), stats.deaths_by_cause[i]),
                659.0 + (i / 3) as f32 * 170.0,
                494.0 + (i % 3) as f32 * 24.0,
                16.0,
                TEXT,
            );
        }
        label(
            &format!("Persona viva de más edad: {} años", stats.oldest_living),
            301.0,
            600.0,
            18.0,
            MUTED,
        );
    }
}

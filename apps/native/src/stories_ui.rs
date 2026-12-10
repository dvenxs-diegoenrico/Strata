//! Historias panel: the stories the sifter finds in the world's events, best first, and a
//! «Crisis» tab with the causal threads of the chronicle (`strata_sim::chains`): each crisis, what
//! followed from it, and buttons to go to its town or watch the people it touched. Read-only: it
//! never changes the world; going to a town or watching people only changes the view.

use macroquad::prelude::*;
use strata_sim::chains::{self, Thread};
use strata_sim::demo_world::TOWN_NAMES;
use strata_sim::lab::DAYS_PER_YEAR;
use strata_sim::stories::{self, Story};

use super::campaign_ui::{date, shorten, wrap};
use super::icons::Icons;
use super::{button, label, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const OPEN: Rect = Rect::new(932.0, 787.0, 100.0, 37.0);
const CLOSE: Rect = Rect::new(859.0, 658.0, 120.0, 35.0);
const BACK: Rect = Rect::new(301.0, 658.0, 135.0, 35.0);
const NEXT: Rect = Rect::new(445.0, 658.0, 135.0, 35.0);
const ROWS: usize = 5;
const STORIES_TAB: Rect = Rect::new(640.0, 222.0, 120.0, 32.0);
pub const CRISIS_TAB: Rect = Rect::new(768.0, 222.0, 120.0, 32.0);
/// People added to the watch list per crisis, so one click does not flood the census.
const WATCH_LIMIT: usize = 8;

/// What a click asks of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Stay,
    Close,
    /// Select and centre this town.
    GoTo(usize),
    /// Add these living people to the watch list (census «Vigilados»).
    Watch(Vec<usize>),
}

/// The two jump buttons of a crisis row.
pub fn row_buttons(slot: usize) -> (Rect, Rect) {
    let y = 268.0 + slot as f32 * 70.0;
    (
        Rect::new(842.0, y, 70.0, 26.0),
        Rect::new(918.0, y, 78.0, 26.0),
    )
}

/// Badge icon of a story pattern (`strata_sim::stories::PATTERNS`).
pub fn icon_for(pattern: &str) -> &'static str {
    match pattern {
        "Dinastía" => "dynasty",
        "Del pueblo al trono" => "rise",
        "Caída del gobernante" => "fall",
        "Huérfano en el trono" => "orphan",
        "Rivalidad" => "rivalry",
        "Magnate del mar" => "magnate",
        "Ruina en el mar" => "shipwreck",
        "Funeral multitudinario" => "crowd",
        "Guerra decisiva" => "decisive",
        "Diques salvadores" => "saved",
        _ => "renown",
    }
}

/// One crisis as the panel shows it: the thread, the root's text and the last consequence's.
pub struct Crisis {
    pub thread: Thread,
    pub root_text: String,
    pub last_text: Option<String>,
    /// Living people of the thread, ascending, at most `WATCH_LIMIT`.
    pub living: Vec<usize>,
}

pub fn crises(world: &strata_sim::demo_world::World, limit: usize) -> Vec<Crisis> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    chains::threads(world, 2, limit)
        .into_iter()
        .map(|thread| {
            let text = |id: usize| campaign.event(id).map(|e| e.text.clone());
            let last = chains::consequences(world, thread.root, usize::MAX).pop();
            let living = thread
                .people
                .iter()
                .copied()
                .filter(|&id| world.person(id).died.is_none())
                .take(WATCH_LIMIT)
                .collect();
            Crisis {
                root_text: text(thread.root).unwrap_or_default(),
                last_text: last.and_then(text),
                living,
                thread,
            }
        })
        .collect()
}

pub struct Stories {
    icons: Icons,
    items: Vec<Story>,
    crises: Vec<Crisis>,
    crisis_tab: bool,
    page: usize,
}

impl Stories {
    pub fn new(demo: &Demo) -> Self {
        Self {
            icons: Icons::new(),
            items: stories::sift(&demo.world, 40),
            crises: crises(&demo.world, 40),
            crisis_tab: false,
            page: 0,
        }
    }

    fn len(&self) -> usize {
        if self.crisis_tab {
            self.crises.len()
        } else {
            self.items.len()
        }
    }

    pub fn click(&mut self, cursor: Vec2) -> Action {
        if CLOSE.contains(cursor) {
            return Action::Close;
        }
        if STORIES_TAB.contains(cursor) || CRISIS_TAB.contains(cursor) {
            self.crisis_tab = CRISIS_TAB.contains(cursor);
            self.page = 0;
        } else if BACK.contains(cursor) {
            self.page = self.page.saturating_sub(1);
        } else if NEXT.contains(cursor) && (self.page + 1) * ROWS < self.len() {
            self.page += 1;
        } else if self.crisis_tab {
            for (slot, crisis) in self
                .crises
                .iter()
                .skip(self.page * ROWS)
                .take(ROWS)
                .enumerate()
            {
                let (go, watch) = row_buttons(slot);
                if go.contains(cursor) {
                    if let Some(town) = crisis.thread.town {
                        return Action::GoTo(town);
                    }
                } else if watch.contains(cursor) && !crisis.living.is_empty() {
                    return Action::Watch(crisis.living.clone());
                }
            }
        }
        Action::Stay
    }

    pub fn draw(&self, cursor: Vec2) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
        draw_rectangle(274.0, 202.0, 732.0, 518.0, PANEL);
        draw_rectangle_lines(274.0, 202.0, 732.0, 518.0, 2.0, EDGE);
        label("Historias de la isla", 301.0, 244.0, 24.0, GOLD);
        button("Historias", STORIES_TAB, cursor, !self.crisis_tab);
        button("Crisis", CRISIS_TAB, cursor, self.crisis_tab);
        if self.crisis_tab {
            self.draw_crises(cursor);
        } else {
            self.draw_stories();
        }
        button("Anterior", BACK, cursor, false);
        button("Siguiente", NEXT, cursor, false);
        button("Cerrar", CLOSE, cursor, false);
    }

    fn draw_crises(&self, cursor: Vec2) {
        if self.crises.is_empty() {
            label(
                "Aún no hay crisis con consecuencias.",
                301.0,
                300.0,
                17.0,
                MUTED,
            );
        }
        for (slot, crisis) in self
            .crises
            .iter()
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
        {
            let t = &crisis.thread;
            let y = 280.0 + slot as f32 * 70.0;
            let town = t.town.map_or("toda la isla", |i| TOWN_NAMES[i]);
            label(
                &format!(
                    "{} · {} · año {}",
                    chains::kind_name(t.kind),
                    town,
                    t.day / DAYS_PER_YEAR
                ),
                301.0,
                y,
                18.0,
                TEXT,
            );
            label(
                &format!(
                    "{} consecuencias · {} eslabones · {} muertes · {} oficios · {} disturbios · {} leyes",
                    t.size, t.depth, t.deaths, t.careers, t.unrest, t.laws
                ),
                301.0,
                y + 20.0,
                14.0,
                GOLD,
            );
            let why = match &crisis.last_text {
                Some(last) => format!("{} » {}", crisis.root_text, last),
                None => crisis.root_text.clone(),
            };
            label(&shorten(&why, 96), 301.0, y + 38.0, 14.0, MUTED);
            let (go, watch) = row_buttons(slot);
            if t.town.is_some() {
                button("Ir", go, cursor, false);
            }
            if !crisis.living.is_empty() {
                button("Vigilar", watch, cursor, false);
            }
        }
    }

    fn draw_stories(&self) {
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
            self.icons
                .draw(icon_for(story.pattern), vec2(301.0, y - 14.0), 3.0);
            label(&shorten(&story.title, 62), 357.0, y, 18.0, TEXT);
            label(
                &format!(
                    "{} · {} · drama {}",
                    story.pattern,
                    date(story.day),
                    story.drama
                ),
                357.0,
                y + 20.0,
                14.0,
                GOLD,
            );
            for (line, text) in wrap(&story.summary, 86).into_iter().take(2).enumerate() {
                label(&text, 357.0, y + 38.0 + line as f32 * 16.0, 14.0, MUTED);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_story_pattern_has_its_own_packed_icon() {
        let rects = crate::icons::rects();
        let mut seen = std::collections::BTreeSet::new();
        for pattern in stories::PATTERNS {
            let name = icon_for(pattern);
            assert!(rects.contains_key(name), "{pattern}: no icon {name}");
            assert_ne!(name, "renown", "{pattern} falls back to the default");
            assert!(seen.insert(name), "{name} used twice");
        }
        assert!(rects.contains_key("renown"));
    }

    #[test]
    fn crises_read_the_world_and_offer_only_living_people() {
        use strata_sim::campaign::{CampaignOptions, Difficulty};
        let world = strata_sim::lab::run_world(7, 12, Difficulty::Gentle, CampaignOptions::ALL);
        let before = strata_sim::replay::encode(&world);
        let list = crises(&world, 10);
        assert!(
            !list.is_empty(),
            "twelve years bring at least one crisis thread"
        );
        assert_eq!(
            strata_sim::replay::encode(&world),
            before,
            "the panel never writes"
        );
        for crisis in &list {
            assert!(crisis.thread.size >= 2);
            assert!(crisis.living.len() <= WATCH_LIMIT);
            assert!(crisis
                .living
                .iter()
                .all(|&id| world.person(id).died.is_none()));
            assert!(!crisis.root_text.is_empty());
        }
    }

    #[test]
    fn crisis_rows_keep_their_buttons_inside_the_panel_and_apart() {
        for slot in 0..ROWS {
            let (go, watch) = row_buttons(slot);
            assert!(!go.overlaps(&watch));
            assert!(watch.right() <= 1006.0 && go.x >= 274.0);
            assert!(watch.bottom() < BACK.y);
        }
        assert!(!STORIES_TAB.overlaps(&CRISIS_TAB));
    }
}

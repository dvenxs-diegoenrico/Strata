use super::*;
use strata_sim::campaign::{Campaign, WorkKind};

pub const OPEN: Rect = Rect::new(1026.0, 69.0, 101.0, 25.0);
const FARM: Rect = Rect::new(876.0, 260.0, 162.0, 38.0);
const FISHERY: Rect = Rect::new(1046.0, 260.0, 179.0, 38.0);
pub const CONFIRM: Rect = Rect::new(876.0, 496.0, 349.0, 42.0);
pub const LEAVE: Rect = Rect::new(876.0, 553.0, 349.0, 40.0);
const FOCUS: Rect = Rect::new(876.0, 604.0, 349.0, 35.0);

pub struct Planner {
    founding: Option<Vec<bool>>,
    initial: bool,
    kind: WorkKind,
    selected: Option<usize>,
}

impl Planner {
    pub fn new(campaign: &Campaign) -> Self {
        let initial = campaign.can_found_puerto();
        Self {
            founding: initial.then(|| campaign.founding_sites()),
            initial,
            kind: WorkKind::Farm,
            selected: None,
        }
    }

    pub fn is_founding(&self) -> bool {
        self.founding.is_some()
    }

    fn crew_available(&self, game: &Campaign) -> bool {
        !game
            .works()
            .iter()
            .any(|work| work.ready_day > game.day() || work.kind == self.kind)
    }

    fn available(&self, game: &Campaign, tile: usize) -> bool {
        self.founding.as_ref().map_or_else(
            || self.crew_available(game) && game.work_bonus(tile, self.kind).is_ok(),
            |sites| sites.get(tile).copied().unwrap_or(false),
        )
    }

    pub fn available_tiles<'a>(&'a self, game: &'a Campaign) -> impl Iterator<Item = usize> + 'a {
        let crew = self.crew_available(game);
        game.terrain()
            .tiles
            .iter()
            .enumerate()
            .filter_map(move |(index, tile)| {
                let allowed = self.founding.as_ref().map_or_else(
                    || crew && tile.town == 1 && game.work_bonus(index, self.kind).is_ok(),
                    |sites| sites[index],
                );
                allowed.then_some(index)
            })
    }

    pub fn selection(&self, game: &Campaign) -> Option<(usize, Color)> {
        let tile = self.selected?;
        Some((
            tile,
            if self.available(game, tile) {
                GOLD
            } else {
                RED
            },
        ))
    }

    pub fn click(mut self, demo: &mut Demo, cursor: Vec2) -> Option<Self> {
        let game = demo.world.campaign().expect("settlement planning");
        if MENU.contains(cursor) {
            demo.title = true;
            demo.set_speed(0);
        } else if relief::TOGGLE.contains(cursor) {
            demo.toggle_relief();
            if !self.is_founding() {
                focus_on_puerto(demo);
            }
        } else if ZOOM_MINUS.contains(cursor) || ZOOM_PLUS.contains(cursor) {
            let notch = if ZOOM_PLUS.contains(cursor) {
                1.0
            } else {
                -1.0
            };
            if let Some(relief) = &mut demo.relief {
                relief.zoom_by(notch);
            } else {
                demo.view.zoom_at(notch, MAP.center());
            }
        } else if MAP_RESET.contains(cursor) {
            if let Some(relief) = &mut demo.relief {
                relief.reset();
            } else {
                demo.view.reset();
            }
        } else if MAP.contains(cursor) {
            self.selected = if let Some(relief) = &mut demo.relief {
                if relief.click_control(cursor) {
                    return Some(self);
                }
                relief.pick_cell(cursor)
            } else {
                demo.seeded_map
                    .as_ref()
                    .and_then(|map| map.grid.at(demo.view.world(cursor)))
            };
        } else if !self.is_founding() && (FARM.contains(cursor) || FISHERY.contains(cursor)) {
            self.kind = if FARM.contains(cursor) {
                WorkKind::Farm
            } else {
                WorkKind::Fishery
            };
        } else if !self.is_founding() && FOCUS.contains(cursor) {
            focus_on_puerto(demo);
        } else if CONFIRM.contains(cursor) {
            if let Some(tile) = self.selected.filter(|&tile| self.available(game, tile)) {
                let result = if self.is_founding() {
                    demo.world.found_puerto(tile)
                } else {
                    demo.world.build_puerto(tile, self.kind)
                };
                match result {
                    Ok(()) if self.is_founding() => {
                        self.founding = None;
                        self.selected = None;
                        let relief = demo.relief.take();
                        demo.configure_map(false);
                        demo.relief = relief;
                        if let Some(relief) = &mut demo.relief {
                            relief.refresh_terrain();
                        }
                        focus_on_puerto(demo);
                    }
                    Ok(()) => self.selected = None,
                    Err(error) => demo.notify(error),
                }
            }
        } else if LEAVE.contains(cursor) && !self.is_founding() {
            if self.initial {
                demo.set_speed(1);
            }
            return None;
        }
        Some(self)
    }

    pub fn draw(&self, demo: &Demo, cursor: Vec2) {
        let game = demo.world.campaign().expect("settlement planning");
        let terrain = game.terrain();
        let panel = Rect::new(850.0, MAP.y, 404.0, 690.0);
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, PANEL);
        draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 1.0, EDGE);
        let title = if self.is_founding() {
            "Fundar Puerto"
        } else {
            "Obras de Puerto"
        };
        label(title, 876.0, 196.0, 32.0, TEXT);
        if self.is_founding() {
            label(
                "Elige una casilla resaltada en la isla principal.",
                876.0,
                232.0,
                17.0,
                MUTED,
            );
            label(
                "El terreno cercano determina qué podrás producir.",
                876.0,
                258.0,
                16.0,
                MUTED,
            );
        } else {
            label(
                &format!(
                    "Una cuadrilla ocupa {}% del trabajo productivo.",
                    game.crew_percent()
                ),
                876.0,
                232.0,
                17.0,
                MUTED,
            );
            button("Huerto", FARM, cursor, self.kind == WorkKind::Farm);
            button("Pesquería", FISHERY, cursor, self.kind == WorkKind::Fishery);
            let detail = match self.kind {
                WorkKind::Farm => "Siembra a 4 casillas o menos del agua dulce.",
                WorkKind::Fishery => "Construye junto a una casilla de agua con peces.",
            };
            label(detail, 876.0, 328.0, 17.0, MUTED);
        }
        let blocked = if self.is_founding() || self.crew_available(game) {
            None
        } else if game.works().iter().any(|work| work.ready_day > game.day()) {
            Some("La cuadrilla está trabajando.")
        } else {
            Some("Puerto ya tiene esta obra.")
        };
        if let Some(message) = blocked {
            label(message, 876.0, 371.0, 20.0, GOLD);
        } else if let Some(index) = self.selected {
            let tile = &terrain.tiles[index];
            label(
                &format!(
                    "{} · Casilla {}, {}",
                    hex_view::tile_name(tile),
                    index % terrain.width + 1,
                    index / terrain.width + 1
                ),
                876.0,
                371.0,
                21.0,
                TEXT,
            );
            if self.is_founding() {
                let access = terrain.water_access(index).unwrap_or_default();
                let river = access.river.map_or("lejos".into(), |n| format!("a {n}"));
                let lake = access.lake.map_or("lejos".into(), |n| format!("a {n}"));
                label(
                    &format!("Río {river} · Lago {lake} · Suelo {}", tile.yields().food),
                    876.0,
                    403.0,
                    17.0,
                    MUTED,
                );
                let (hint, tone) = if !self.available(game, index) {
                    ("Elige tierra habitable lejos de otros pueblos.", RED)
                } else if access.river == Some(1) {
                    ("La ribera protege a Puerto de la sequía.", GREEN)
                } else if access.lake.is_some_and(|n| n <= 1) {
                    ("El lago cercano amortigua la sequía.", GREEN)
                } else {
                    ("Busca un sitio junto al río para evitar sequías.", MUTED)
                };
                label(hint, 876.0, 436.0, 17.0, tone);
            } else {
                match game.work_bonus(index, self.kind) {
                    Ok(bonus) => {
                        let effect = match self.kind {
                            WorkKind::Farm => format!("+{bonus} puntos al rendimiento del grano"),
                            WorkKind::Fishery => format!("+{bonus}% al rendimiento de la pesca"),
                        };
                        label(&effect, 876.0, 403.0, 19.0, GREEN);
                        label(
                            &format!("{} días de obra", self.kind.days()),
                            876.0,
                            436.0,
                            17.0,
                            MUTED,
                        );
                    }
                    Err(error) => label(error, 876.0, 403.0, 16.0, RED),
                }
            }
        } else {
            label(
                "Selecciona una casilla en el mapa.",
                876.0,
                371.0,
                20.0,
                TEXT,
            );
        }
        if self.selected.is_some_and(|tile| self.available(game, tile)) {
            button(
                if self.is_founding() {
                    "Fundar aquí"
                } else {
                    "Construir aquí"
                },
                CONFIRM,
                cursor,
                true,
            );
        }
        if !self.is_founding() {
            button(
                if self.initial {
                    "Empezar partida"
                } else {
                    "Volver al pueblo"
                },
                LEAVE,
                cursor,
                false,
            );
            button("Centrar en Puerto", FOCUS, cursor, false);
            for (row, work) in game.works().iter().enumerate() {
                let remaining = work.ready_day.saturating_sub(game.day());
                let status = if remaining == 0 {
                    "En producción".into()
                } else {
                    format!("{remaining} días restantes")
                };
                label(
                    &format!("{} · {status}", work.kind.name()),
                    876.0,
                    687.0 + row as f32 * 27.0,
                    19.0,
                    GOLD,
                );
            }
        }
    }

    pub fn paint(&self, demo: &Demo) {
        let (Some(map), Some(game)) = (&demo.seeded_map, demo.world.campaign()) else {
            return;
        };
        let visible = demo.view.visible();
        let (radius, fill) = if self.is_founding() {
            (map.grid.radius, color_u8!(193, 232, 154, 83))
        } else {
            (map.grid.radius * 0.91, color_u8!(195, 233, 146, 107))
        };
        for tile in self.available_tiles(game) {
            let p = map.grid.center(tile);
            if visible.contains(p) {
                draw_poly(p.x, p.y, 6, radius, 30.0, fill);
            }
        }
        if let Some((tile, color)) = self.selection(game) {
            let p = map.grid.center(tile);
            draw_poly_lines(
                p.x,
                p.y,
                6,
                map.grid.radius * 1.06,
                30.0,
                2.0 / demo.view.zoom(),
                color,
            );
        }
    }
}

pub fn focus_on_puerto(demo: &mut Demo) {
    if let Some(map) = &demo.seeded_map {
        demo.view.focus(map.towns[0]);
    }
    if let Some(relief) = &mut demo.relief {
        relief.focus_town(0);
    }
}

pub fn markers(demo: &Demo) {
    let (Some(map), Some(game)) = (&demo.seeded_map, demo.world.campaign()) else {
        return;
    };
    for work in game.works() {
        let caption = if game.day() < work.ready_day {
            "En obra"
        } else {
            work.kind.name()
        };
        let (point, zoom) = if let Some(relief) = &demo.relief {
            let visible = relief
                .cell_cursor(work.tile)
                .filter(|&point| relief.pick_cell(point) == Some(work.tile));
            (visible, relief.zoom())
        } else {
            (
                Some(demo.view.screen(map.grid.center(work.tile))),
                demo.view.zoom(),
            )
        };
        if let Some(center) = point {
            let pin = Rect::new(center.x - 40.0, center.y - 19.0, 80.0, 38.0);
            if !MAP.contains(pin.point()) || !MAP.contains(pin.point() + pin.size()) {
                continue;
            }
            draw_circle(center.x, center.y, 6.0, BACK);
            draw_circle(
                center.x,
                center.y,
                3.0,
                if game.day() < work.ready_day {
                    GOLD
                } else {
                    GREEN
                },
            );
            if zoom >= 2.5 {
                draw_rectangle(pin.x, pin.y - 5.0, pin.w, 16.0, BACK);
                let width = UI_FONT.with(|font| measure_text(caption, Some(font), 14, 1.0).width);
                label(caption, center.x - width / 2.0, pin.y + 7.0, 14.0, TEXT);
            }
        }
    }
}

pub fn paint_works(demo: &Demo, island: &Island) {
    let (Some(map), Some(game)) = (&demo.seeded_map, demo.world.campaign()) else {
        return;
    };
    for work in game.works() {
        let sprite = work_sprite(work.kind, game.day() >= work.ready_day);
        island.sprite(
            map.grid.center(work.tile),
            island.frame(sprite, 0),
            map.grid.radius * 3.2,
            false,
        );
    }
}

pub fn work_sprite(kind: WorkKind, ready: bool) -> &'static str {
    match (kind, ready) {
        (WorkKind::Farm, false) => "building_terraced_village_farm-a_construction",
        (WorkKind::Farm, true) => "building_terraced_village_farm-a_intact",
        (WorkKind::Fishery, false) => "prop_harbor_town_crate-a_intact",
        (WorkKind::Fishery, true) => "prop_coastal_village_boat-a_base",
    }
}

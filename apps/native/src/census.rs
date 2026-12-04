use std::collections::BTreeSet;

use macroquad::prelude::*;
use strata_sim::calendar::Calendar;
use strata_sim::demo_world::{LifeAction, Person, World, TOWN_NAMES};

use super::{button, label, BACK, EDGE, GOLD, GREEN, MUTED, PANEL, RED, TEXT};

pub const OPEN: Rect = Rect::new(563.0, 787.0, 106.0, 37.0);
pub const FAMILY: Rect = Rect::new(1115.0, 586.0, 111.0, 34.0);
pub const CLOSE: Rect = Rect::new(1107.0, 93.0, 104.0, 36.0);
pub const SEARCH: Rect = Rect::new(72.0, 211.0, 520.0, 37.0);
pub const STATUS: Rect = Rect::new(604.0, 211.0, 173.0, 37.0);
pub const WATCH: Rect = Rect::new(827.0, 463.0, 177.0, 40.0);
pub const KIN: Rect = Rect::new(1020.0, 463.0, 182.0, 40.0);
pub const FOLLOW: Rect = Rect::new(827.0, 516.0, 375.0, 42.0);
pub const BACK_PAGE: Rect = Rect::new(435.0, 725.0, 153.0, 35.0);
pub const NEXT_PAGE: Rect = Rect::new(606.0, 725.0, 171.0, 35.0);
const LINES: usize = 11;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Town,
    Island,
    Watched,
    Family,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Alive,
    Newborn,
    All,
    Dead,
}

#[derive(Clone, Copy)]
struct Row {
    id: usize,
    relation: &'static str,
}

pub enum Navigation {
    Stay,
    Close,
    Follow(usize),
}

pub struct Census {
    scope: Scope,
    status: Status,
    town: usize,
    family_anchor: Option<usize>,
    selected: Option<usize>,
    query: String,
    typing: bool,
    page: usize,
    rows: Vec<Row>,
}

impl Census {
    pub fn new(
        world: &World,
        town: usize,
        selected: Option<usize>,
        watched: &BTreeSet<usize>,
        scope: Scope,
    ) -> Self {
        let mut census = Self {
            scope,
            status: if matches!(scope, Scope::Watched | Scope::Family) {
                Status::All
            } else {
                Status::Alive
            },
            town,
            family_anchor: selected,
            selected,
            query: String::new(),
            typing: false,
            page: 0,
            rows: Vec::new(),
        };
        census.rebuild(world, watched);
        if let Some(position) = census.rows.iter().position(|row| Some(row.id) == selected) {
            census.page = position / LINES;
        }
        census
    }

    fn rebuild(&mut self, world: &World, watched: &BTreeSet<usize>) {
        self.rows.clear();
        self.page = 0;
        let query = self.query.trim().trim_start_matches('#').to_lowercase();
        let matches = |id: usize, person: &Person| {
            let fits_status = match self.status {
                Status::Alive => person.died.is_none(),
                Status::Newborn => {
                    person.died.is_none() && person.born >= 0 && person.age(world.month()) == 0
                }
                Status::Dead => person.died.is_some(),
                Status::All => true,
            };
            fits_status
                && (query.is_empty()
                    || match query.parse::<usize>() {
                        Ok(number) => id + 1 == number,
                        Err(_) => person.name(id).to_lowercase().contains(&query),
                    })
        };
        if self.scope == Scope::Family {
            if let Some(anchor) = self.family_anchor {
                let person = world.person(anchor);
                let mut related = vec![(anchor, "Persona de referencia")];
                if let Some(parents) = person.parents {
                    related.extend(parents.map(|id| (id, "Progenitor")));
                }
                if let Some(partner) = person.partner {
                    related.push((partner, "Pareja registrada"));
                }
                related.extend(
                    world
                        .children_of(anchor)
                        .map(|id| (id, "Descendiente directo")),
                );
                self.rows.extend(
                    related
                        .into_iter()
                        .filter(|&(id, _)| matches(id, world.person(id)))
                        .map(|(id, relation)| Row { id, relation }),
                );
            }
        } else {
            self.rows.extend(world.people().filter_map(|(id, person)| {
                let in_scope = match self.scope {
                    Scope::Town => person.town == self.town,
                    Scope::Watched => watched.contains(&id),
                    _ => true,
                };
                (in_scope && matches(id, person)).then_some(Row { id, relation: "" })
            }));
        }
        if !self.rows.iter().any(|row| Some(row.id) == self.selected) {
            self.selected = self.rows.first().map(|row| row.id);
        }
    }

    pub fn click(
        &mut self,
        point: Vec2,
        world: &World,
        watched: &mut BTreeSet<usize>,
    ) -> Navigation {
        if CLOSE.contains(point) {
            return Navigation::Close;
        }
        self.typing = SEARCH.contains(point);
        for (index, scope) in [Scope::Town, Scope::Island, Scope::Watched, Scope::Family]
            .into_iter()
            .enumerate()
        {
            if tab(index).contains(point) {
                if scope == Scope::Family {
                    self.family_anchor = self.selected.or(self.family_anchor);
                }
                self.scope = scope;
                self.status = if matches!(scope, Scope::Family | Scope::Watched) {
                    Status::All
                } else {
                    Status::Alive
                };
                self.query.clear();
                self.rebuild(world, watched);
                return Navigation::Stay;
            }
        }
        if STATUS.contains(point) {
            self.status = match self.status {
                Status::Alive => Status::Newborn,
                Status::Newborn => Status::All,
                Status::All => Status::Dead,
                Status::Dead => Status::Alive,
            };
            self.rebuild(world, watched);
        } else if BACK_PAGE.contains(point) || NEXT_PAGE.contains(point) {
            self.turn_page(NEXT_PAGE.contains(point));
        } else if let Some(id) = self.selected.filter(|_| FOLLOW.contains(point)) {
            return Navigation::Follow(id);
        } else if let Some(id) = self.selected.filter(|_| WATCH.contains(point)) {
            if !watched.remove(&id) {
                watched.insert(id);
            }
            if self.scope == Scope::Watched {
                self.rebuild(world, watched);
            }
        } else if let Some(id) = self.selected.filter(|_| KIN.contains(point)) {
            self.family_anchor = Some(id);
            self.scope = Scope::Family;
            self.status = Status::All;
            self.query.clear();
            self.rebuild(world, watched);
        } else {
            for (index, row) in self
                .rows
                .iter()
                .skip(self.page * LINES)
                .take(LINES)
                .enumerate()
            {
                if row_rect(index).contains(point) {
                    self.selected = Some(row.id);
                    break;
                }
            }
        }
        Navigation::Stay
    }

    fn turn_page(&mut self, forward: bool) {
        let last = self.rows.len().saturating_sub(1) / LINES;
        self.page = if forward {
            (self.page + 1).min(last)
        } else {
            self.page.saturating_sub(1)
        };
    }

    pub fn input(&mut self, world: &World, watched: &BTreeSet<usize>) {
        if is_key_pressed(KeyCode::PageDown) || mouse_wheel().1 < 0.0 {
            self.turn_page(true);
        }
        if is_key_pressed(KeyCode::PageUp) || mouse_wheel().1 > 0.0 {
            self.turn_page(false);
        }
        let mut changed = false;
        while let Some(character) = get_char_pressed() {
            if self.typing
                && (character.is_alphanumeric() || matches!(character, ' ' | '#'))
                && self.query.chars().count() < 42
            {
                self.query.push(character);
                changed = true;
            }
        }
        if self.typing && is_key_pressed(KeyCode::Backspace) && self.query.pop().is_some() {
            changed = true;
        }
        if changed {
            self.rebuild(world, watched);
        }
    }

    pub fn draw(
        &self,
        world: &World,
        watched: &BTreeSet<usize>,
        portraits: &Texture2D,
        cursor: Vec2,
    ) {
        draw_rectangle(0.0, 0.0, 1280.0, 864.0, color_u8!(0, 0, 0, 180));
        draw_rectangle(48.0, 69.0, 1184.0, 716.0, PANEL);
        draw_rectangle_lines(48.0, 69.0, 1184.0, 716.0, 2.0, EDGE);
        label("Padrón de la isla", 72.0, 119.0, 35.0, TEXT);
        label(
            &format!(
                "{} vivos en la isla · {} en {}",
                world.population(),
                world.towns()[self.town].population,
                TOWN_NAMES[self.town]
            ),
            72.0,
            151.0,
            18.0,
            MUTED,
        );
        button("Cerrar", CLOSE, cursor, false);
        for (i, (scope, title)) in [
            (Scope::Town, TOWN_NAMES[self.town]),
            (Scope::Island, "Toda la isla"),
            (Scope::Watched, "Seguidos"),
            (Scope::Family, "Familia"),
        ]
        .into_iter()
        .enumerate()
        {
            let text = if scope == Scope::Watched {
                format!("Seguidos ({})", watched.len())
            } else {
                title.to_owned()
            };
            button(&text, tab(i), cursor, self.scope == scope);
        }
        draw_rectangle(SEARCH.x, SEARCH.y, SEARCH.w, SEARCH.h, BACK);
        draw_rectangle_lines(
            SEARCH.x,
            SEARCH.y,
            SEARCH.w,
            SEARCH.h,
            1.0,
            if self.typing { GOLD } else { EDGE },
        );
        label(
            if self.query.is_empty() {
                "Buscar por nombre o número"
            } else {
                &self.query
            },
            84.0,
            235.0,
            18.0,
            if self.query.is_empty() { MUTED } else { TEXT },
        );
        button(
            match self.status {
                Status::Alive => "Vivos",
                Status::Newborn => "Menores de 1 año",
                Status::All => "Cualquier estado",
                Status::Dead => "Fallecidos",
            },
            STATUS,
            cursor,
            false,
        );

        label("NOMBRE", 86.0, 275.0, 15.0, GOLD);
        label(
            if self.scope == Scope::Family {
                "VÍNCULO"
            } else {
                "PUEBLO"
            },
            287.0,
            275.0,
            15.0,
            GOLD,
        );
        label("EDAD", 551.0, 275.0, 15.0, GOLD);
        label("ESTADO", 645.0, 275.0, 15.0, GOLD);
        for (index, row) in self
            .rows
            .iter()
            .skip(self.page * LINES)
            .take(LINES)
            .enumerate()
        {
            let r = row_rect(index);
            let person = world.person(row.id);
            let focused = self.selected == Some(row.id);
            if focused || r.contains(cursor) {
                draw_rectangle(r.x, r.y, r.w, r.h, EDGE);
                if focused {
                    draw_rectangle(r.x, r.y, 3.0, r.h, GOLD);
                }
            } else if index % 2 == 0 {
                draw_rectangle(r.x, r.y, r.w, r.h, BACK);
            }
            let y = r.y + 23.0;
            label(&person.name(row.id), 86.0, y, 18.0, TEXT);
            if watched.contains(&row.id) {
                draw_circle(265.0, y - 5.0, 3.0, GOLD);
            }
            label(
                if row.relation.is_empty() {
                    TOWN_NAMES[person.town]
                } else {
                    row.relation
                },
                287.0,
                y,
                17.0,
                MUTED,
            );
            label(
                &person.age(world.month()).to_string(),
                551.0,
                y,
                17.0,
                MUTED,
            );
            label(
                if person.died.is_some() {
                    "Falleció"
                } else {
                    "Vive"
                },
                645.0,
                y,
                17.0,
                if person.died.is_some() { MUTED } else { GREEN },
            );
        }
        if self.rows.is_empty() {
            let empty = if self.scope == Scope::Watched && watched.is_empty() {
                "Marca a alguien desde su ficha para verlo aquí."
            } else {
                "No hay habitantes que coincidan con este filtro."
            };
            label(empty, 86.0, 325.0, 19.0, MUTED);
        }
        let first = if self.rows.is_empty() {
            0
        } else {
            self.page * LINES + 1
        };
        let end = ((self.page + 1) * LINES).min(self.rows.len());
        label(
            &format!("{first}–{end} de {} registros", self.rows.len()),
            72.0,
            748.0,
            17.0,
            MUTED,
        );
        if self.page > 0 {
            button("Página anterior", BACK_PAGE, cursor, false);
        }
        if end < self.rows.len() {
            button("Página siguiente", NEXT_PAGE, cursor, false);
        }

        draw_line(802.0, 170.0, 802.0, 761.0, 1.0, EDGE);
        if let Some(id) = self.selected {
            draw_person(world, watched, portraits, id, cursor);
        }
    }
}

fn draw_person(
    world: &World,
    watched: &BTreeSet<usize>,
    portraits: &Texture2D,
    id: usize,
    cursor: Vec2,
) {
    let person = world.person(id);
    let age = person.age(world.month());
    let mood = if person.died.is_some() {
        336.0
    } else if world.towns()[person.town].shortage >= 15 {
        192.0
    } else {
        0.0
    };
    let face = if person.female { 0.0 } else { 48.0 };
    draw_texture_ex(
        portraits,
        1134.0,
        189.0,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(mood, face, 48.0, 48.0)),
            dest_size: Some(vec2(64.0, 64.0)),
            ..Default::default()
        },
    );
    label("HISTORIA PERSONAL", 827.0, 200.0, 15.0, GOLD);
    label(&person.name(id), 827.0, 239.0, 32.0, TEXT);
    label(
        &format!(
            "{} años · {} · Generación {}",
            age, TOWN_NAMES[person.town], person.generation
        ),
        827.0,
        272.0,
        18.0,
        MUTED,
    );
    let status = if person.starved {
        "Falleció por falta de alimento"
    } else if person.died.is_some() {
        "Falleció por causas naturales"
    } else if world.towns()[person.town].shortage >= 15 {
        "Vive en un pueblo con raciones escasas"
    } else if (16..70).contains(&age) {
        "En edad de trabajar"
    } else {
        "Vive en el pueblo"
    };
    label(
        status,
        827.0,
        305.0,
        18.0,
        if person.died.is_some() { RED } else { GREEN },
    );
    let birth = if person.born < 0 {
        "Vivía antes del inicio de la crónica".into()
    } else {
        format!("Nació en el año {}", person.born / 12 + 1)
    };
    label(&birth, 827.0, 339.0, 17.0, MUTED);
    let partner = person.partner.map_or("Sin pareja registrada".into(), |id| {
        format!("Pareja registrada: {}", world.person(id).name(id))
    });
    label(&partner, 827.0, 365.0, 17.0, MUTED);
    label(
        &format!("{} descendientes directos", person.children),
        827.0,
        391.0,
        17.0,
        MUTED,
    );
    if let Some(death) = person.died {
        label(
            &format!("Falleció en el año {}", death / 12 + 1),
            827.0,
            417.0,
            17.0,
            MUTED,
        );
    }
    let marked = watched.contains(&id);
    button(
        if marked {
            "Quitar de seguidos"
        } else {
            "Añadir a seguidos"
        },
        WATCH,
        cursor,
        marked,
    );
    button("Ver familia", KIN, cursor, false);
    button(
        if person.died.is_some() {
            "Abrir ficha en el mapa"
        } else {
            "Seguir en el mapa"
        },
        FOLLOW,
        cursor,
        true,
    );
    let birth = person.latest_child.map(|child| {
        let child_record = world.person(child);
        format!(
            "Año {} · Nació {}",
            child_record.born / 12 + 1,
            child_record.name(child)
        )
    });
    let decision = world
        .life_orders()
        .iter()
        .rev()
        .find(|order| order.person == id && order.tick < world.tick())
        .map(|order| {
            let year = Calendar::at(order.tick + strata_sim::calendar::HOURS_PER_MONTH).year + 1;
            let activity = match order.action {
                LifeAction::Help => "Ayudó en la cosecha",
                LifeAction::Rest => "Descansó por orden del jugador",
            };
            format!("Año {year} · {activity}")
        });
    let milestones: Vec<_> = [birth, decision].into_iter().flatten().collect();
    if !milestones.is_empty() {
        draw_line(827.0, 582.0, 1202.0, 582.0, 1.0, EDGE);
        label("HITOS REGISTRADOS", 827.0, 610.0, 15.0, GOLD);
        for (index, text) in milestones.iter().enumerate() {
            label(text, 827.0, 640.0 + index as f32 * 29.0, 17.0, MUTED);
        }
    }
}

fn tab(index: usize) -> Rect {
    Rect::new(72.0 + index as f32 * 179.0, 166.0, 168.0, 35.0)
}
fn row_rect(index: usize) -> Rect {
    Rect::new(72.0, 286.0 + index as f32 * 38.0, 705.0, 36.0)
}

pub fn exercise(world: &World) {
    let mut watched = BTreeSet::new();
    let mut book = Census::new(world, 0, None, &watched, Scope::Island);
    assert_eq!(book.rows.len(), world.population());
    let first = book.rows[0].id;
    book.click(WATCH.center(), world, &mut watched);
    assert!(watched.contains(&first));
    book.click(tab(2).center(), world, &mut watched);
    assert_eq!(book.rows.len(), 1);
    book.click(tab(1).center(), world, &mut watched);
    book.query = format!("#{}", book.rows.last().unwrap().id + 1);
    book.rebuild(world, &watched);
    assert_eq!(book.rows.len(), 1);
    let child = world
        .people()
        .find_map(|(id, person)| person.parents.map(|parents| (id, parents)));
    if let Some((child, parents)) = child {
        book.selected = Some(child);
        book.click(KIN.center(), world, &mut watched);
        assert!(parents
            .into_iter()
            .all(|parent| book.rows.iter().any(|row| row.id == parent)));
        assert!(
            matches!(book.click(FOLLOW.center(), world, &mut watched), Navigation::Follow(id) if id == child)
        );
    }
}

pub fn exercise_watches(world: &World, watched: &mut BTreeSet<usize>) -> usize {
    let mut book = Census::new(world, 0, None, watched, Scope::Island);
    for index in 0..10 {
        book.click(row_rect(index).center(), world, watched);
        book.click(WATCH.center(), world, watched);
    }
    let selected = book.selected.expect("one of the displayed residents");
    book.click(tab(2).center(), world, watched);
    assert_eq!(book.rows.len(), 10);
    assert!(
        matches!(book.click(FOLLOW.center(), world, watched), Navigation::Follow(id) if id == selected)
    );
    selected
}

use macroquad::prelude::*;
use strata_sim::calendar::DAYS_PER_MONTH;
use strata_sim::campaign::{Activity, Campaign, Event, EventKind};

use super::{button, label, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const JOURNAL: Rect = Rect::new(1117.0, 728.0, 110.0, 27.0);
pub const LEDGER: Rect = Rect::new(1117.0, 550.0, 110.0, 28.0);
pub const DAY: Rect = Rect::new(674.0, 787.0, 63.0, 37.0);
const CLOSE: Rect = Rect::new(859.0, 658.0, 120.0, 35.0);
const BACK: Rect = Rect::new(301.0, 658.0, 135.0, 35.0);
const NEXT: Rect = Rect::new(445.0, 658.0, 135.0, 35.0);
const SCOPE: Rect = Rect::new(803.0, 224.0, 176.0, 34.0);
const CAUSE: Rect = Rect::new(301.0, 601.0, 212.0, 37.0);
const ROWS: usize = 7;

#[derive(Debug, Default)]
pub struct Journal {
    personal: bool,
    page: usize,
    selected: Option<usize>,
}

impl Journal {
    pub fn new(personal: bool) -> Self {
        Self {
            personal,
            ..Self::default()
        }
    }

    fn records<'a>(&self, campaign: &'a Campaign, followed: Option<usize>) -> Vec<&'a Event> {
        if self.personal {
            let Some(life) = followed.and_then(|id| campaign.life(id)) else {
                return Vec::new();
            };
            return life
                .history
                .iter()
                .rev()
                .filter_map(|&id| campaign.event(id))
                .skip(self.page * ROWS)
                .take(ROWS + 1)
                .collect();
        }
        campaign
            .events()
            .rev()
            .filter(|event| {
                !matches!(
                    event.kind,
                    strata_sim::campaign::EventKind::Recovery
                        | strata_sim::campaign::EventKind::Illness
                )
            })
            .skip(self.page * ROWS)
            .take(ROWS + 1)
            .collect()
    }

    pub fn click(&mut self, campaign: &Campaign, followed: Option<usize>, cursor: Vec2) -> bool {
        if CLOSE.contains(cursor) {
            return false;
        }
        if let Some(event) = self.selected.and_then(|id| campaign.event(id)) {
            if BACK.contains(cursor) {
                self.selected = None;
            }
            if CAUSE.contains(cursor) && event.cause.is_some() {
                self.selected = event.cause;
            }
        } else if SCOPE.contains(cursor) && followed.is_some() {
            self.personal = !self.personal;
            self.page = 0;
        } else if BACK.contains(cursor) {
            self.page = self.page.saturating_sub(1);
        } else {
            let records = self.records(campaign, followed);
            if NEXT.contains(cursor) && records.len() > ROWS {
                self.page += 1;
            } else if let Some((_, event)) = records
                .iter()
                .take(ROWS)
                .enumerate()
                .find(|(i, _)| event_row(*i).contains(cursor))
            {
                self.selected = Some(event.id);
            }
        }
        true
    }

    pub fn draw(&self, demo: &Demo, cursor: Vec2) {
        let Some(campaign) = demo.world.campaign() else {
            return;
        };
        panel();
        if let Some(event) = self.selected.and_then(|id| campaign.event(id)) {
            label("Detalle de la crónica", 301.0, 253.0, 30.0, TEXT);
            label(&date(event.day), 301.0, 300.0, 18.0, GOLD);
            let lines = wrap(&event.text, 75);
            for (i, line) in lines.iter().enumerate() {
                label(line, 301.0, 353.0 + i as f32 * 29.0, 22.0, TEXT);
            }
            if event.cause.is_some() {
                button("Ver la causa", CAUSE, cursor, false);
            }
            button("Volver al historial", BACK, cursor, false);
        } else {
            label(
                if self.personal {
                    "Historial personal"
                } else {
                    "Crónica de la isla"
                },
                301.0,
                253.0,
                30.0,
                TEXT,
            );
            if demo.followed.is_some() {
                button(
                    if self.personal {
                        "Ver toda la isla"
                    } else {
                        "Ver vida seguida"
                    },
                    SCOPE,
                    cursor,
                    false,
                );
            }
            label(
                &format!(
                    "{} · Página {}",
                    if self.personal {
                        demo.followed
                            .map_or_else(String::new, |id| demo.world.person(id).name(id))
                    } else {
                        demo.world
                            .campaign()
                            .unwrap()
                            .difficulty()
                            .name()
                            .to_owned()
                    },
                    self.page + 1
                ),
                301.0,
                290.0,
                18.0,
                GOLD,
            );
            let records = self.records(campaign, demo.followed);
            if records.is_empty() {
                label(
                    "Todavía no hay sucesos registrados.",
                    301.0,
                    346.0,
                    20.0,
                    MUTED,
                );
            }
            for (i, event) in records.iter().take(ROWS).enumerate() {
                let row = event_row(i);
                draw_rectangle_lines(row.x, row.y, row.w, row.h, 1.0, EDGE);
                if row.contains(cursor) {
                    draw_rectangle(row.x, row.y, row.w, row.h, color_u8!(82, 112, 87, 70));
                }
                label(&date(event.day), row.x + 10.0, row.y + 24.0, 16.0, GOLD);
                label(
                    &shorten(&event.text, 66),
                    row.x + 144.0,
                    row.y + 24.0,
                    17.0,
                    TEXT,
                );
            }
            if self.page > 0 {
                button("Anterior", BACK, cursor, false);
            }
            if records.len() > ROWS {
                button("Siguiente", NEXT, cursor, false);
            }
        }
        button("Cerrar", CLOSE, cursor, false);
    }
}

pub fn life_click(demo: &mut Demo, cursor: Vec2) -> Option<&'static str> {
    if CLOSE.contains(cursor) {
        demo.choose_life = false;
        return None;
    }
    let id = demo.followed?;
    let campaign = demo.world.campaign()?;
    if SCOPE.contains(cursor) {
        demo.choose_life = false;
        demo.journal = Some(Journal::new(true));
        return None;
    }
    let age = demo.world.person(id).age(demo.world.month());
    let activity = campaign
        .options(id, age)
        .find(|&activity| activity_rect(activity).contains(cursor))?;
    match demo.world.decide(id, activity) {
        Ok(()) => {
            demo.choose_life = false;
            Some("Actividad elegida para su próxima jornada.")
        }
        Err(error) => Some(error),
    }
}

pub fn life_draw(demo: &Demo, campaign: &Campaign, id: usize, cursor: Vec2) {
    let person = demo.world.person(id);
    let Some(life) = campaign.life(id) else {
        return;
    };
    panel();
    let age = person.age(demo.world.month());
    label(&person.name(id), 301.0, 253.0, 30.0, TEXT);
    button("Historial personal", SCOPE, cursor, false);
    let home = campaign.household(life.household).unwrap();
    let health = life
        .death
        .map(|cause| format!("Falleció por {}", cause.name()))
        .or_else(|| life.condition.map(|condition| condition.name().to_owned()))
        .unwrap_or_else(|| {
            if life.practitioner {
                "Ejerce la medicina".into()
            } else {
                "Salud estable".into()
            }
        });
    label(
        &format!(
            "{age} años · Hogar {} · {} monedas · {health}",
            life.household + 1,
            home.coins
        ),
        301.0,
        289.0,
        17.0,
        TEXT,
    );
    label(
        &format!(
            "Ánimo {} % · Hambre {} % · Energía {} % · Convivencia {} %",
            u32::from(life.mood) * 100 / 255,
            life.hunger,
            u32::from(life.needs[1]) * 100 / 255,
            u32::from(life.needs[2]) * 100 / 255
        ),
        301.0,
        321.0,
        18.0,
        MUTED,
    );
    let quirks: Vec<_> = life.quirk_names().collect();
    if !quirks.is_empty() {
        label(&quirks.join(" · "), 301.0, 350.0, 17.0, MUTED);
    }
    let activity = campaign.activity_due(id).map_or_else(
        || format!("Actividad actual · {}", life.activity.name()),
        |(action, day)| format!("Programada · {} · {}", action.name(), date(day)),
    );
    label(&activity, 301.0, 385.0, 19.0, GOLD);
    if person.died.is_none() && !demo.world.finished() && campaign.activity_due(id).is_none() {
        for action in campaign.options(id, age) {
            button(
                action.name(),
                activity_rect(action),
                cursor,
                life.activity == action,
            );
        }
    }
    if let Some((_, day)) = demo.activity_result.filter(|&(target, _)| target == id) {
        let result = life
            .history
            .iter()
            .rev()
            .filter_map(|&event| campaign.event(event))
            .find(|event| event.kind == EventKind::Decision && event.day == day);
        let text = result.map_or("La decisión quedó sin realizar.", |event| {
            event.text.as_str()
        });
        for (index, line) in wrap(text, 78).iter().enumerate() {
            label(line, 301.0, 620.0 + index as f32 * 22.0, 17.0, GOLD);
        }
    } else if life.due().is_some() {
        label("Embarazo registrado", 301.0, 681.0, 17.0, GOLD);
    }
    button("Cerrar", CLOSE, cursor, false);
}

pub fn activity_rect(activity: Activity) -> Rect {
    let i = activity as usize;
    Rect::new(
        301.0 + (i % 3) as f32 * 227.0,
        402.0 + (i / 3) as f32 * 42.0,
        216.0,
        35.0,
    )
}

fn panel() {
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
    draw_rectangle(274.0, 202.0, 732.0, 518.0, PANEL);
    draw_rectangle_lines(274.0, 202.0, 732.0, 518.0, 2.0, EDGE);
}

fn event_row(index: usize) -> Rect {
    Rect::new(301.0, 310.0 + index as f32 * 45.0, 678.0, 39.0)
}

pub fn date(day: u32) -> String {
    let month = day / DAYS_PER_MONTH;
    format!(
        "A{} · M{} · D{}",
        month / 12 + 1,
        month % 12 + 1,
        day % DAYS_PER_MONTH + 1
    )
}

pub fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.into();
    }
    text.chars().take(max - 3).collect::<String>() + "..."
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

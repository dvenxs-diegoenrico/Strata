use macroquad::prelude::*;
use strata_sim::calendar::DAYS_PER_MONTH;
use strata_sim::campaign::{Activity, Campaign, Event, EventKind};
use strata_sim::demo_world::World;

use super::{button, label, Demo, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, WIDTH};

pub const JOURNAL: Rect = Rect::new(1117.0, 728.0, 110.0, 27.0);
pub const LEDGER: Rect = Rect::new(1117.0, 550.0, 110.0, 28.0);
pub const DAY: Rect = Rect::new(674.0, 787.0, 63.0, 37.0);
pub const LINEAGE: Rect = Rect::new(600.0, 658.0, 235.0, 35.0);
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

    pub fn at(event: usize) -> Self {
        Self {
            selected: Some(event),
            ..Self::new(true)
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
        button("Linaje y estadísticas (F)", LINEAGE, cursor, false);
        button("Cerrar", CLOSE, cursor, false);
    }
}

pub const LIFE_CONFIRM: Rect = Rect::new(647.0, 680.0, 202.0, 35.0);
pub const LIFE_CLOSE: Rect = Rect::new(859.0, 680.0, 120.0, 35.0);
/// One small button per track, shown while a person is still at the first rungs.
fn track_button(track: usize) -> Rect {
    Rect::new(301.0 + track as f32 * 94.0, 586.0, 88.0, 22.0)
}

fn can_switch(campaign: &Campaign, id: usize) -> bool {
    campaign.job(id).is_some_and(|job| job.rank <= 2)
}

const LIFE_HISTORY: Rect = Rect::new(803.0, 190.0, 176.0, 34.0);

pub fn life_click(demo: &mut Demo, cursor: Vec2) -> Option<&'static str> {
    if LIFE_CLOSE.contains(cursor) {
        demo.choose_life = false;
        demo.life_draft = None;
        return None;
    }
    let id = demo.followed?;
    let campaign = demo.world.campaign()?;
    if LIFE_HISTORY.contains(cursor) {
        demo.choose_life = false;
        demo.life_draft = None;
        demo.journal = Some(Journal::new(true));
        return None;
    }
    if demo.world.person(id).died.is_some() || demo.world.finished() {
        return None;
    }
    if can_switch(campaign, id) {
        if let Some(track) =
            (0..strata_sim::campaign::track_count()).find(|&t| track_button(t).contains(cursor))
        {
            return demo.world.choose_track(id, track).err();
        }
    }
    if campaign.activity_due(id).is_some() {
        if LIFE_CONFIRM.contains(cursor) {
            demo.take_life_turn(id);
        }
        return None;
    }
    if !LIFE_CONFIRM.contains(cursor) {
        let age = demo.world.person(id).age(demo.world.month());
        demo.life_draft = campaign
            .options(id, age)
            .find(|&action| activity_rect(action).contains(cursor))
            .or(demo.life_draft);
        demo.notice = None;
        return None;
    }
    match demo.world.decide(id, demo.life_draft?) {
        Ok(()) => {
            demo.life_draft = None;
            demo.activity_result = None;
            if demo.tutorial == Some(super::tutorial::Stage::Activity) {
                demo.tutorial = Some(super::tutorial::Stage::Scheduled);
            }
            None
        }
        Err(error) => Some(error),
    }
}

pub fn life_draw(demo: &Demo, campaign: &Campaign, id: usize, cursor: Vec2) {
    let person = demo.world.person(id);
    let Some(life) = campaign.life(id) else {
        return;
    };
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(0, 0, 0, 175));
    draw_rectangle(274.0, 165.0, 732.0, 565.0, PANEL);
    draw_rectangle_lines(274.0, 165.0, 732.0, 565.0, 2.0, EDGE);
    let age = person.age(demo.world.month());
    let home = campaign.household(life.household).unwrap();
    let health = life
        .death
        .map(|cause| format!("Falleció por {}", cause.name()))
        .or_else(|| life.condition.map(|condition| condition.name().into()))
        .unwrap_or_else(|| {
            if life.practitioner {
                "Ejerce la medicina".into()
            } else {
                "Salud estable".into()
            }
        });
    label(&person.name(id), 301.0, 217.0, 30.0, TEXT);
    button("Historial personal", LIFE_HISTORY, cursor, false);
    label(
        &format!(
            "{age} años · Hogar {} · {} monedas · {health}",
            life.household + 1,
            home.coins
        ),
        301.0,
        247.0,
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
        277.0,
        18.0,
        MUTED,
    );
    let quirks: Vec<_> = life.quirk_names().collect();
    if !quirks.is_empty() {
        label(&quirks.join(" · "), 301.0, 303.0, 17.0, MUTED);
    }
    let pending = campaign.activity_due(id);
    let status = pending.map_or_else(
        || format!("Actividad actual · {}", life.activity.name()),
        |(action, day)| format!("Programada · {} · {}", action.name(), date(day)),
    );
    label(&status, 301.0, 330.0, 19.0, GOLD);
    let [family, town] = campaign.standing(id);
    label(
        &format!("Reputación · familia {family:+} · pueblo {town:+}").replace('-', "−"),
        640.0,
        303.0,
        15.0,
        MUTED,
    );
    if let Some(debt) = campaign.obligation(id) {
        let creditor = demo.world.person(debt.creditor).name(debt.creditor);
        label(
            &format!("Debe {} a {creditor} · {}", debt.amount, date(debt.due)),
            700.0,
            247.0,
            15.0,
            GOLD,
        );
    }
    if person.died.is_none() && !demo.world.finished() {
        if pending.is_some() {
            label(
                "La orden se ejecutará en su próxima jornada semanal.",
                301.0,
                382.0,
                20.0,
                TEXT,
            );
            label(
                "Avanza a ese día o deja correr la partida a tu ritmo.",
                301.0,
                413.0,
                18.0,
                MUTED,
            );
            button("Ir a la decisión", LIFE_CONFIRM, cursor, true);
        } else {
            life_choices(demo, campaign, id, age, home.coins, cursor);
        }
    }
    career_block(campaign, &demo.world, id, cursor);
    if demo.life_draft.is_none() {
        if let Some((_, day)) = demo.activity_result.filter(|&(target, _)| target == id) {
            let result = life
                .history
                .iter()
                .rev()
                .filter_map(|&id| campaign.event(id))
                .find(|event| event.kind == EventKind::Decision && event.day == day);
            let text = result.map_or("La decisión quedó sin realizar.", |event| {
                event.text.as_str()
            });
            for (index, line) in wrap(text, 78).iter().enumerate() {
                label(line, 301.0, 646.0 + index as f32 * 18.0, 17.0, GOLD);
            }
        } else if life.due().is_some() {
            label("Embarazo registrado", 301.0, 704.0, 17.0, GOLD);
        }
    }
    button("Cerrar", LIFE_CLOSE, cursor, false);
}

fn career_block(campaign: &Campaign, world: &World, id: usize, cursor: Vec2) {
    use strata_sim::campaign::{rank_title, track_name};
    let Some(job) = campaign.job(id) else {
        return;
    };
    let track = usize::from(job.track);
    label(
        &format!(
            "Oficio · {} · {} (rango {}) · habilidad {}",
            track_name(track),
            rank_title(track, usize::from(job.rank)),
            job.rank,
            job.skill
        ),
        301.0,
        577.0,
        16.0,
        GOLD,
    );
    if can_switch(campaign, id) {
        for t in 0..strata_sim::campaign::track_count() {
            let rect = track_button(t);
            let active = t == track;
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if active || rect.contains(cursor) {
                    EDGE
                } else {
                    super::BACK
                },
            );
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.0,
                if active { GOLD } else { EDGE },
            );
            label(
                track_name(t),
                rect.x + 6.0,
                rect.y + 16.0,
                14.0,
                if active { GOLD } else { TEXT },
            );
        }
    }
    let gates = campaign.next_gate(world, id).unwrap_or_default();
    let text = if gates.is_empty() {
        "Cumple lo necesario para el siguiente rango cuando haya plaza.".to_string()
    } else {
        format!("Para ascender: {}", gates.join("; "))
    };
    label(&text, 301.0, 625.0, 14.0, MUTED);
}

fn life_choices(demo: &Demo, campaign: &Campaign, id: usize, age: u32, coins: u64, cursor: Vec2) {
    let mut hovered = None;
    for action in campaign.options(id, age) {
        let card = activity_rect(action);
        let selected = demo.life_draft == Some(action);
        if card.contains(cursor) {
            hovered = Some(action);
        }
        draw_rectangle(
            card.x,
            card.y,
            card.w,
            card.h,
            if selected || card.contains(cursor) {
                EDGE
            } else {
                super::BACK
            },
        );
        draw_rectangle_lines(
            card.x,
            card.y,
            card.w,
            card.h,
            1.0,
            if selected { GOLD } else { EDGE },
        );
        label(
            action.name(),
            card.x + 10.0,
            card.y + 19.0,
            17.0,
            if selected { GOLD } else { TEXT },
        );
        label(
            activity_text(action).0,
            card.x + 10.0,
            card.y + 37.0,
            15.0,
            MUTED,
        );
    }
    if let Some(action) = demo
        .life_draft
        .or_else(|| demo.activity_result.is_none().then_some(hovered).flatten())
    {
        label(activity_text(action).1, 301.0, 646.0, 16.0, TEXT);
        if matches!(action, Activity::Help | Activity::Spend) {
            let cost = action.coins_spent(coins);
            let budget = if cost == 0 {
                "Con el saldo actual, el hogar no puede pagar esta actividad.".into()
            } else {
                format!("Coste estimado con el saldo actual: {cost} monedas.")
            };
            label(&budget, 301.0, 667.0, 16.0, GOLD);
        }
    } else if demo.activity_result.is_none() {
        label(
            "Selecciona una actividad para ver su efecto antes de confirmarla.",
            301.0,
            647.0,
            17.0,
            MUTED,
        );
    }
    if demo.life_draft.is_some() {
        button("Confirmar actividad", LIFE_CONFIRM, cursor, true);
        if let Some((notice, _)) = demo.notice.filter(|(_, expires)| get_time() < *expires) {
            label(notice, 301.0, 704.0, 16.0, super::RED);
        }
    }
}

fn activity_text(action: Activity) -> (&'static str, &'static str) {
    match action {
        Activity::Work => (
            "Cosecha y salario",
            "Produce grano y cobra salario en el pueblo. Consume energía.",
        ),
        Activity::Thrift => (
            "Trabajo con menos desgaste",
            "Trabaja y cobra salario con menos desgaste que Trabajar la tierra.",
        ),
        Activity::Rest => (
            "Recupera energía",
            "Recupera energía a cambio de dedicar la jornada al descanso.",
        ),
        Activity::Loaf => (
            "Recupera algo de energía",
            "Recupera menos energía que Descansar y reduce un poco la comodidad.",
        ),
        Activity::Socialize => (
            "Mejora la convivencia",
            "Dedica la jornada a convivir y mejora la relación si encuentra a un vecino.",
        ),
        Activity::Help => (
            "Comparte monedas",
            "Da parte del dinero del hogar a otro hogar si encuentra a un vecino.",
        ),
        Activity::Spend => (
            "Gasta para ganar comodidad",
            "Usa monedas del hogar en el mercado para aumentar la comodidad.",
        ),
        Activity::Pray => (
            "Aporta sentido personal",
            "Mejora el sentido personal y consume un poco de energía.",
        ),
        Activity::Study => (
            "Aporta a la medicina",
            "Si estudia al cerrar el año, aporta al conocimiento médico de la isla.",
        ),
        Activity::Quarrel => (
            "Deteriora una relación",
            "Consume energía y empeora la relación con el vecino si lo encuentra.",
        ),
        Activity::Play => (
            "Juego y convivencia",
            "Aumenta la convivencia y el sentido personal a cambio de energía.",
        ),
        Activity::Learn => (
            "Aprendizaje infantil",
            "Aumenta el sentido personal y consume parte de la energía.",
        ),
        Activity::Chore => (
            "Ayuda en casa",
            "Mejora la comodidad y el sentido personal del menor a cambio de energía.",
        ),
    }
}

pub fn activity_rect(activity: Activity) -> Rect {
    let i = activity as usize;
    Rect::new(
        301.0 + (i % 3) as f32 * 227.0,
        347.0 + (i / 3) as f32 * 54.0,
        216.0,
        47.0,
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

pub fn wrap(text: &str, width: usize) -> Vec<String> {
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

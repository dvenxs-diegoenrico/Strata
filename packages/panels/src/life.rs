//! La ficha de la vida seguida: quién es, cómo está, su oficio y la actividad de su próxima
//! jornada. Es el modo Vida del juego de macroquad, con las mismas palabras.
use strata_sim::campaign::{
    rank_title, track_name, Activity, Campaign, EventKind, Life, Manner, Relation,
};
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{date, wrap};

/// A short and a long word on each activity, shown before the player confirms it.
pub fn activity_text(action: Activity) -> (&'static str, &'static str) {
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

/// What someone eats and the height their childhood gave them (diet rules).
fn table(world: &World, campaign: &Campaign, id: usize) -> Option<String> {
    let eats = match campaign.fare(id)? {
        ..=-500 => "vive de pan",
        -499..=299 => "algo de pescado y leche",
        _ => "buena mesa",
    };
    let mut text = format!("Dieta · {eats}");
    if let Some(mm) = campaign.grown_height(world, id) {
        text += &format!(" · mide {},{:02} m", mm / 1_000, mm % 1_000 / 10);
    }
    Some(text)
}

/// What the person's household owes and is owed (credit rules).
fn ledger(campaign: &Campaign, id: usize) -> Option<String> {
    if !campaign.credit_enabled() {
        return None;
    }
    let home = campaign.life(id)?.household;
    let (owes, owed) = (
        campaign.household_debt(home),
        campaign.household_claims(home),
    );
    let mut parts = Vec::new();
    if campaign.moneylender(home) {
        parts.push("casa de prestamistas".to_string());
    }
    if owed > 0 {
        parts.extend(campaign.lending_manner(home).map(|manner| {
            match manner {
                Manner::Fair => "fía el pan sin interés",
                Manner::Greedy => "saca provecho de quien pide",
            }
            .to_string()
        }));
    }
    if owes > 0 {
        parts.push(format!("debe {owes} monedas"));
    }
    if owed > 0 {
        parts.push(format!("le deben {owed}"));
    }
    let saved = campaign.household_deposit(home);
    if saved > 0 {
        parts.push(format!("{saved} en el banco"));
    }
    (!parts.is_empty()).then(|| format!("Cuentas · {}", parts.join(" · ")))
}

/// A person can still change trade while at the first ranks.
pub fn can_switch(campaign: &Campaign, id: usize) -> bool {
    campaign.job(id).is_some_and(|job| job.rank <= 2)
}

/// What the life panel holds between frames: the activity picked but not yet confirmed, and the
/// person and day of the last turn taken, to show what came of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub activity: Option<Activity>,
    pub result: Option<(usize, u32)>,
    /// The pending decision card is on show instead of the life.
    pub card: bool,
    /// The page of its people is on show, and whom it looks at.
    pub people: bool,
    pub person: Option<usize>,
    /// The page of how it finds food in need is on show.
    pub fend: bool,
    /// The page of the year is on show instead of the life.
    pub year: bool,
    /// The homes that expect a child are on show instead of the life.
    pub cradles: bool,
    /// What is marked on it, a bit per leaning; `None` while it is as the world has it.
    pub leanings: Option<u32>,
    /// How many cards have been answered from this panel, and the last answer: whoever shows the
    /// card shows then what was chosen.
    pub answered: Option<(u32, usize)>,
}

pub fn sheet(world: &World, followed: Option<usize>, draft: &Draft) -> Sheet {
    let mut sheet = Sheet::new("Vida seguida");
    let Some(campaign) = world.campaign() else {
        sheet.line("Esta partida no sigue vidas.", Tone::Muted);
        return sheet;
    };
    if draft.cradles {
        return crate::cradle::sheet(world);
    }
    if let Some(waiting) = crate::cradle::waiting(world) {
        return waiting;
    }
    let Some((id, life)) = followed.and_then(|id| campaign.life(id).map(|life| (id, life))) else {
        sheet.line("Todavía no sigues ninguna vida.", Tone::Plain);
        sheet.line(
            "Abre el censo (P), elige a alguien y pulsa Seguir esta vida.",
            Tone::Muted,
        );
        sheet
            .buttons
            .push(("Abrir el censo".into(), Action::Show(crate::Kind::Census)));
        sheet.buttons.extend(crate::cradle::button(world));
        return sheet;
    };
    if life.death.is_some() {
        return crate::mind::beside(campaign, farewell(world, id, life));
    }
    let moment = world.moment(id);
    if let Some(card) = moment.as_ref().filter(|_| draft.card) {
        return crate::moment::sheet(world, card);
    }
    let people = crate::people::button(world, id);
    if draft.people && people.is_some() {
        return crate::people::sheet(world, id, draft.person);
    }
    let fend = crate::fend::button(world, id);
    if draft.fend && fend.is_some() {
        return crate::fend::sheet(world, id);
    }
    let year = world.year_page(id);
    if let Some(page) = year.as_ref().filter(|_| draft.year) {
        let picks = draft.leanings.unwrap_or_else(|| crate::year::chosen(page));
        return crate::year::sheet(world, page, picks);
    }
    let card = world.card(id);
    if let Some(card) = card.as_ref().filter(|_| draft.card) {
        return crate::card::sheet(world, card);
    }
    let person = world.person(id);
    let age = person.age(world.month());
    let coins = campaign
        .household(life.household)
        .map_or(0, |home| home.coins);
    let health = life
        .death
        .map(|cause| cause.told())
        .or_else(|| {
            // What goes about the town is kept apart from an illness of one's own.
            let case = campaign.outbreak_case(id)?;
            Some(case.disease.map_or_else(
                || "En cama por el brote".into(),
                |(_, disease)| format!("En cama: {disease}"),
            ))
        })
        .or_else(|| life.condition.map(|condition| condition.name().into()))
        .unwrap_or_else(|| {
            if life.practitioner {
                "Ejerce la medicina".into()
            } else {
                "Salud estable".into()
            }
        });
    sheet.title = person.name(id);
    sheet.subtitle = format!(
        "{age} años · Hogar {} · {coins} monedas · {health}",
        life.household + 1
    );
    sheet.line(
        format!(
            "Ánimo {} % · Hambre {} % · Energía {} % · Convivencia {} %",
            u32::from(life.mood) * 100 / 255,
            life.hunger,
            u32::from(life.needs[1]) * 100 / 255,
            u32::from(life.needs[2]) * 100 / 255
        ),
        Tone::Muted,
    );
    for text in crate::fend::notice(world, id).into_iter().flatten() {
        sheet.line(text, Tone::Accent);
    }
    if let Some(text) = crate::cradle::cared_by(world, id) {
        sheet.line(text, Tone::Accent);
    }
    if let Some(text) = table(world, campaign, id) {
        sheet.line(text, Tone::Muted);
    }
    if let Some(text) = ledger(campaign, id) {
        sheet.line(text, Tone::Muted);
    }
    let quirks: Vec<_> = life.quirk_names().collect();
    if !quirks.is_empty() {
        sheet.line(quirks.join(" · "), Tone::Muted);
    }
    let [family, town] = campaign.standing(id);
    sheet.line(
        format!("Reputación · familia {family:+} · pueblo {town:+}").replace('-', "−"),
        Tone::Muted,
    );
    if let Some(debt) = campaign.obligation(id) {
        let creditor = world.person(debt.creditor).name(debt.creditor);
        sheet.line(
            format!("Debe {} a {creditor} · {}", debt.amount, date(debt.due)),
            Tone::Accent,
        );
    }
    let pending = campaign.activity_due(id);
    sheet.left.push(Item::Heading(match pending {
        Some((action, day)) => format!("Programada · {} · {}", action.name(), date(day)),
        None => format!("Actividad actual · {}", life.activity.name()),
    }));
    let alive = person.died.is_none() && !world.finished();
    if alive && pending.is_some() {
        sheet.line(
            "La orden se ejecutará en su próxima jornada semanal.",
            Tone::Plain,
        );
        sheet.line(
            "Avanza a ese día o deja correr la partida a tu ritmo.",
            Tone::Muted,
        );
        sheet
            .buttons
            .push(("Ir a la decisión".into(), Action::Run(Command::Turn(id))));
    } else if alive {
        for action in campaign.options(id, age) {
            sheet.left.push(Item::Row {
                lead: action.name().into(),
                text: activity_text(action).0.into(),
                action: Action::Draft(action),
                selected: draft.activity == Some(action),
            });
        }
        if let Some(action) = draft.activity {
            sheet.buttons.push((
                "Confirmar actividad".into(),
                Action::Run(Command::Decide(id, action)),
            ));
        }
    }
    career(&mut sheet, world, campaign, id, alive);
    sheet.right.push(Item::Gap);
    if let Some(action) = draft.activity.filter(|_| alive && pending.is_none()) {
        sheet.right.push(Item::Heading(action.name().into()));
        for line in wrap(activity_text(action).1, 44) {
            sheet.right.push(Item::Line(line, Tone::Plain));
        }
        if matches!(action, Activity::Help | Activity::Spend) {
            let cost = action.coins_spent(coins);
            let budget = if cost == 0 {
                "Con el saldo actual, el hogar no puede pagar esta actividad.".into()
            } else {
                format!("Coste estimado con el saldo actual: {cost} monedas.")
            };
            for line in wrap(&budget, 44) {
                sheet.right.push(Item::Line(line, Tone::Accent));
            }
        }
    } else if let Some((_, day)) = draft.result.filter(|&(target, _)| target == id) {
        let text = life
            .history
            .iter()
            .rev()
            .filter_map(|&event| campaign.event(event))
            .find(|event| event.kind == EventKind::Decision && event.day == day)
            .map_or("La decisión quedó sin realizar.", |event| {
                event.text.as_str()
            });
        sheet
            .right
            .push(Item::Heading("Resultado de la jornada".into()));
        for line in wrap(text, 44) {
            sheet.right.push(Item::Line(line, Tone::Accent));
        }
    } else if alive && pending.is_none() {
        sheet.right.push(Item::Line(
            "Selecciona una actividad para ver su efecto antes de confirmarla.".into(),
            Tone::Muted,
        ));
    } else if life.due().is_some() {
        sheet
            .right
            .push(Item::Line("Embarazo registrado".into(), Tone::Accent));
    }
    if year.is_some() {
        sheet.buttons.insert(0, ("Este año".into(), Action::Year));
    }
    if let Some(button) = people {
        sheet.buttons.insert(1, button);
    }
    if card.is_some() || moment.is_some() {
        sheet
            .buttons
            .insert(0, ("Decisión pendiente".into(), Action::Card));
    }
    sheet.buttons.push((
        "Historial personal".into(),
        Action::Show(crate::Kind::Chronicle),
    ));
    if campaign.holdings_enabled() {
        sheet
            .buttons
            .push(("Propiedad".into(), Action::Show(crate::Kind::Holding)));
    }
    sheet.buttons.extend(fend);
    sheet.buttons.extend(crate::moment::taken_back(world, id));
    sheet.buttons.extend(crate::cradle::button(world));
    crate::mind::beside(campaign, sheet)
}

/// The farewell when the followed life ends: who they were, how they died, and up to three living
/// people who can carry the lineage on, best claim first (the "Despedida" of the macroquad game).
pub fn farewell(world: &World, id: usize, life: &Life) -> Sheet {
    let person = world.person(id);
    let mut sheet = Sheet::new(person.name(id));
    sheet.subtitle = format!(
        "Despedida · {} años · {} · Generación {}",
        person.age(world.month()),
        TOWN_NAMES[person.town],
        person.generation
    );
    if let Some(cause) = life.death {
        sheet.line(
            format!(
                "{} · {}",
                cause.told(),
                date(life.died_day.unwrap_or_default())
            ),
            Tone::Accent,
        );
    }
    let children = match life.children.len() {
        1 => "1 hijo".into(),
        n => format!("{n} hijos"),
    };
    sheet.line(format!("Casa {} · {children}", life.house + 1), Tone::Muted);
    sheet.left.push(Item::Gap);
    sheet.left.push(Item::Heading("Continuar el linaje".into()));
    let candidates = world.lineage_candidates(id);
    if candidates.is_empty() {
        sheet.line("No queda nadie vivo en la isla.", Tone::Muted);
    } else if candidates[0].relation == Relation::Stranger {
        for line in wrap(
            "No quedan parientes vivos: toma una vida al azar del pueblo o elige en el censo.",
            44,
        ) {
            sheet.left.push(Item::Line(line, Tone::Muted));
        }
    }
    for candidate in candidates {
        let heir = world.person(candidate.id);
        let age = match heir.age(world.month()) {
            0 => "menor de 1 año".into(),
            1 => "1 año".into(),
            n => format!("{n} años"),
        };
        sheet.left.push(Item::Row {
            lead: format!(
                "{} · {}",
                heir.name(candidate.id),
                candidate.relation.label(heir.female)
            ),
            text: format!("{age} · {}", TOWN_NAMES[heir.town]),
            action: Action::Run(Command::Follow(candidate.id)),
            selected: false,
        });
    }
    sheet.buttons.extend(crate::cradle::carry_on(world, id));
    sheet.buttons.push((
        "Elegir en el censo".into(),
        Action::Show(crate::Kind::Census),
    ));
    sheet.buttons.push((
        "Ver en la crónica".into(),
        Action::Show(crate::Kind::Chronicle),
    ));
    sheet
}

fn career(sheet: &mut Sheet, world: &World, campaign: &Campaign, id: usize, alive: bool) {
    let Some(job) = campaign.job(id) else {
        return;
    };
    let track = usize::from(job.track);
    sheet.right.push(Item::Heading("Oficio".into()));
    sheet.right.push(Item::Line(
        format!(
            "{} · {} (rango {}) · habilidad {}",
            track_name(track),
            rank_title(track, usize::from(job.rank)),
            job.rank,
            job.skill
        ),
        Tone::Accent,
    ));
    if alive && can_switch(campaign, id) {
        for t in 0..campaign.track_total() {
            sheet.right.push(Item::Row {
                lead: track_name(t).into(),
                text: if t == track {
                    "su oficio".into()
                } else {
                    "cambiar a este".into()
                },
                action: Action::Run(Command::Track(id, t)),
                selected: t == track,
            });
        }
    }
    let gates = campaign.next_gate(world, id).unwrap_or_default();
    let text = if gates.is_empty() {
        "Cumple lo necesario para el siguiente rango cuando haya plaza.".to_string()
    } else {
        format!("Para ascender: {}", gates.join("; "))
    };
    let decides = campaign.promotion_outlook(world, id);
    for text in [Some(text), decides].into_iter().flatten() {
        for line in wrap(&text, 44) {
            sheet.right.push(Item::Line(line, Tone::Muted));
        }
    }
}

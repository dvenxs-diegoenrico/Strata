//! La página del año: cada cumpleaños de la vida seguida, lo que dejó el año que termina y a qué se
//! dedican los días libres del que empieza. Lo elegido es un borrador hasta que se vive el año.
use strata_sim::campaign::{YearPage, NO_DAYS};
use strata_sim::demo_world::World;

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};

/// The leanings the world has picked, a bit each.
pub fn chosen(page: &YearPage) -> u32 {
    let picked = page.options.iter().filter(|option| option.chosen);
    picked.fold(0, |bits, option| bits | 1 << option.index)
}

/// Turns the year of `person` into `picks` and begins it, all of it or nothing.
pub fn live(world: &mut World, person: usize, picks: u32) -> Result<String, &'static str> {
    let due = world.year_due(person);
    world.plan_year(person, picks)?;
    let name = world.person(person).name(person);
    Ok(if due {
        format!("Empieza el año de {name}.")
    } else {
        format!("El año de {name} cambia desde hoy.")
    })
}

pub fn sheet(world: &World, page: &YearPage, picks: u32) -> Sheet {
    let person = world.person(page.person);
    let name = person.name(page.person);
    let birthday = !page.begun
        && world.tick() == world.month() * 28 * 24
        && (world.month() as i32 - person.born) % 12 == 0;
    let mut sheet = Sheet::new(if birthday {
        format!("{name} cumple {}", page.age)
    } else {
        format!("El año de {name} · {} años", page.age)
    });
    sheet.subtitle = if page.begun {
        "El año está en marcha: lo que cambies cuenta desde hoy".into()
    } else {
        "La partida espera a que empiece el año".into()
    };
    let left = page.days_left(picks).unwrap_or(0);
    sheet
        .left
        .push(Item::Heading("¿A qué dedica este año?".into()));
    sheet.line(
        format!("días libres: {} · quedan {left}", page.free_days),
        Tone::Accent,
    );
    // Short enough for a line each: all of them and the buttons have to fit on the screen.
    for option in &page.options {
        let picked = picks >> option.index & 1 == 1;
        let blocked = option
            .blocked
            .filter(|&reason| reason != NO_DAYS)
            .or(page
                .days_left(picks | 1 << option.index)
                .is_none()
                .then_some(NO_DAYS))
            .filter(|_| !picked);
        if let Some(reason) = blocked {
            let text = format!("{} · {} días · {reason}", option.label, option.days);
            sheet.line(text, Tone::Muted);
            continue;
        }
        sheet.left.push(Item::Row {
            lead: option.label.into(),
            text: format!("{} días · {}", option.days, option.gives),
            action: Action::Lean(option.index),
            selected: picked,
        });
    }
    if page.last_year.is_empty() {
        let text = "Lo que marques llenará sus semanas libres. El resto, y las que se lleven el \
                    hambre o la enfermedad, lo decide su carácter.";
        sheet.right.push(Item::Line(text.into(), Tone::Plain));
    } else {
        let since = if page.whole_year {
            "El año pasado"
        } else {
            "Desde que tomaste su vida"
        };
        sheet.right.push(Item::Heading(since.into()));
        for told in &page.last_year {
            sheet.right.push(Item::Line(told.clone(), Tone::Plain));
        }
    }
    sheet.right.push(Item::Gap);
    sheet.right.push(Item::Heading("Lo que cuesta".into()));
    let mut costs: Vec<(&str, Vec<&str>)> = Vec::new();
    for option in page.options.iter().filter(|o| !o.costs.is_empty()) {
        match costs.iter_mut().find(|(cost, _)| *cost == option.costs) {
            Some((_, labels)) => labels.push(option.label),
            None => costs.push((&option.costs, vec![option.label])),
        }
    }
    for (cost, labels) in costs {
        let text = format!("{}: {cost}.", labels.join(", "));
        sheet.right.push(Item::Line(text, Tone::Muted));
    }
    let go = if page.begun {
        "Seguir con este año"
    } else {
        "Vivir este año"
    };
    sheet
        .buttons
        .push((go.into(), Action::Run(Command::Year(page.person, picks))));
    sheet.buttons.push((
        format!("Que decida {name}"),
        Action::Run(Command::Year(page.person, 0)),
    ));
    sheet
        .buttons
        .extend(crate::people::button(world, page.person));
    sheet
}

/// The picks a sheet shows, with one of them flipped.
pub fn flipped(sheet: &Sheet, leaning: usize) -> u32 {
    let shown = sheet.left.iter().fold(0, |bits, item| match item {
        Item::Row {
            action: Action::Lean(index),
            selected: true,
            ..
        } => bits | 1 << index,
        _ => bits,
    });
    shown ^ 1 << leaning
}

#[cfg(test)]
mod tests;

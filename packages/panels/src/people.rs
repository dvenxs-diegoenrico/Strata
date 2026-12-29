//! «Su gente»: a quién conoce la vida seguida, cómo la miran y por qué, y qué puede hacer con cada
//! uno. Las palabras son del mundo (`World::people_known`).
use strata_sim::campaign::{track_name, Acquaintance};
use strata_sim::demo_world::World;

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::wrap;

/// The button that opens the page, when the game has these rules and the life its year.
pub fn button(world: &World, person: usize) -> Option<(String, Action)> {
    let on = world.campaign()?.ties_enabled() && world.year_page(person).is_some();
    on.then(|| ("Su gente".into(), Action::People))
}

pub fn sheet(world: &World, person: usize, open: Option<usize>) -> Sheet {
    page(world, person, &world.people_known(person), open)
}

fn page(world: &World, person: usize, known: &[Acquaintance], open: Option<usize>) -> Sheet {
    let name = world.person(person).name(person);
    let mut sheet = Sheet::new(format!("La gente de {name}"));
    let left = world.year_page(person).map_or(0, |year| year.left_days);
    sheet.subtitle = format!("días libres: {left} · cada visita lleva 7");
    let chosen = open.and_then(|id| known.iter().find(|one| one.id == id));
    let chosen = chosen.or(known.first());
    for one in known {
        let star = if one.picked { " (primero)" } else { "" };
        sheet.left.push(Item::Row {
            lead: format!("{} · {}{star}", world.person(one.id).name(one.id), one.bond),
            text: one.regard.into(),
            action: Action::Person(one.id),
            selected: chosen.is_some_and(|other| other.id == one.id),
        });
    }
    match chosen {
        Some(one) => beside(&mut sheet, world, person, one),
        None => sheet.line(
            "No conoce a nadie en el pueblo todavía. Dedicar días a la gente le hará amistades.",
            Tone::Muted,
        ),
    }
    let back = (format!("Volver a {name}"), Action::People);
    sheet.buttons.push(back);
    sheet
}

/// The one picked: who they are, why each thinks what they do, and what can be done.
fn beside(sheet: &mut Sheet, world: &World, person: usize, one: &Acquaintance) {
    let who = world.person(one.id);
    let name = who.name(one.id);
    let campaign = world.campaign();
    let job = campaign.and_then(|campaign| campaign.job(one.id));
    let mut about = vec![
        one.bond.to_string(),
        format!("{} años", who.age(world.month())),
    ];
    about.extend(job.map(|job| track_name(usize::from(job.track)).to_lowercase()));
    let mut say = |text: &str, tone| {
        for line in wrap(text, 44) {
            sheet.right.push(Item::Line(line, tone));
        }
    };
    say(&format!("{name} · {}", about.join(" · ")), Tone::Accent);
    say(one.regard, Tone::Plain);
    if let Some(why) = &one.why_theirs {
        say(&format!("Lo que recuerda de ti: {why}."), Tone::Plain);
    }
    if let Some(why) = &one.why_mine {
        say(&format!("Lo que recuerdas: {why}."), Tone::Plain);
    }
    if let Some(days) = one.seen_days {
        say(&last_seen(days), Tone::Muted);
    }
    sheet.right.push(Item::Gap);
    for (act, _) in one.acts.iter().filter(|(_, why)| why.is_none()) {
        sheet.right.push(Item::Row {
            lead: act.label().into(),
            text: String::new(),
            action: Action::Run(Command::Talk(person, one.id, *act)),
            selected: false,
        });
    }
    for (act, why) in &one.acts {
        if let Some(why) = why {
            let text = format!("{} · {why}", act.label());
            sheet.right.push(Item::Line(text, Tone::Muted));
        }
    }
    let label = if one.picked {
        "Dejar de verle a menudo"
    } else {
        "Verle a menudo"
    };
    let command = Command::See(person, one.id, !one.picked);
    sheet.buttons.push((label.into(), Action::Run(command)));
}

/// When they last saw each other, in the words of the island's calendar.
fn last_seen(days: u32) -> String {
    match days {
        0 => "Os habéis visto hoy.".into(),
        1 => "Os visteis ayer.".into(),
        2..56 => format!("Os visteis hace {days} días."),
        56..336 => format!("Os visteis hace {} meses.", days / 28),
        336..672 => "Os visteis hace más de un año.".into(),
        _ => format!("Os visteis hace {} años.", days / 336),
    }
}

#[cfg(test)]
mod tests;

//! Censo: the living people of a town or of the whole island, and the card of one person.
use strata_sim::calendar::{Calendar, HOURS_PER_MONTH};
use strata_sim::demo_world::{LifeAction, World, TOWN_NAMES};

use crate::sheet::{Action, Item, Sheet, Tone};

pub const LINES: usize = 11;
pub const TABS: [&str; 2] = ["Este pueblo", "Toda la isla"];

/// How a person is doing, in the words of the census card.
pub fn status(world: &World, id: usize) -> &'static str {
    let person = world.person(id);
    let age = person.age(world.month());
    if person.starved {
        "Falleció por falta de alimento"
    } else if person.died.is_some() {
        "Falleció por causas naturales"
    } else if world.towns()[person.town].shortage >= 15 {
        "Vive en un pueblo con raciones escasas"
    } else if (16..70).contains(&age) {
        "En edad de trabajar"
    } else {
        "Vive en el pueblo"
    }
}

/// The facts under the name on a person's card: birth, partner, children and death.
pub fn facts(world: &World, id: usize) -> Vec<String> {
    let person = world.person(id);
    let mut out = vec![
        if person.born < 0 {
            "Vivía antes del inicio de la crónica".into()
        } else {
            format!("Nació en el año {}", person.born / 12 + 1)
        },
        person
            .partner
            .map_or("Sin pareja registrada".into(), |other| {
                format!("Pareja registrada: {}", world.person(other).name(other))
            }),
        format!("{} descendientes directos", person.children),
    ];
    if let Some(death) = person.died {
        out.push(format!("Falleció en el año {}", death / 12 + 1));
    }
    out
}

/// The milestones of a person's card: the latest child and the player's latest order.
pub fn milestones(world: &World, id: usize) -> Vec<String> {
    let person = world.person(id);
    let birth = person.latest_child.map(|child| {
        let record = world.person(child);
        format!(
            "Año {} · Nació {}",
            record.born / 12 + 1,
            record.name(child)
        )
    });
    let decision = world
        .life_orders()
        .iter()
        .rev()
        .find(|order| order.person == id && order.tick < world.tick())
        .map(|order| {
            let year = Calendar::at(order.tick + HOURS_PER_MONTH).year + 1;
            let activity = match order.action {
                LifeAction::Help => "Ayudó en la cosecha",
                LifeAction::Rest => "Descansó por orden del jugador",
            };
            format!("Año {year} · {activity}")
        });
    [birth, decision].into_iter().flatten().collect()
}

/// The living people the census lists: of `town`, or of the whole island.
pub fn rows(world: &World, town: Option<usize>) -> Vec<usize> {
    world
        .people()
        .filter(|(_, person)| person.died.is_none() && town.is_none_or(|t| person.town == t))
        .map(|(id, _)| id)
        .collect()
}

pub fn sheet(
    world: &World,
    town: usize,
    tab: usize,
    page: usize,
    selected: Option<usize>,
) -> Sheet {
    let mut sheet = Sheet::new("Censo");
    sheet.tabs = TABS.iter().map(|&t| t.into()).collect();
    sheet.tab = tab.min(1);
    let ids = rows(world, (sheet.tab == 0).then_some(town));
    sheet.subtitle = format!(
        "{} · {} habitantes vivos",
        if sheet.tab == 0 {
            TOWN_NAMES[town]
        } else {
            "La isla"
        },
        ids.len()
    );
    if ids.is_empty() {
        sheet.line("No quedan habitantes en este pueblo.", Tone::Muted);
    }
    let pages = ids.len().div_ceil(LINES).max(1);
    let page = page.min(pages - 1);
    for &id in ids.iter().skip(page * LINES).take(LINES) {
        let person = world.person(id);
        sheet.left.push(Item::Row {
            lead: person.name(id),
            text: format!(
                "{} · {} años",
                TOWN_NAMES[person.town],
                person.age(world.month())
            ),
            action: Action::Open(id),
            selected: selected == Some(id),
        });
    }
    sheet.page = page;
    sheet.pages = pages;
    let Some(id) = selected else {
        sheet.right.push(Item::Line(
            "Pulsa un nombre para ver su historia.".into(),
            Tone::Muted,
        ));
        return sheet;
    };
    {
        let person = world.person(id);
        sheet.right.push(Item::Heading("Historia personal".into()));
        sheet.right.push(Item::Line(person.name(id), Tone::Plain));
        sheet.right.push(Item::Line(
            format!(
                "{} años · {} · Generación {}",
                person.age(world.month()),
                TOWN_NAMES[person.town],
                person.generation
            ),
            Tone::Muted,
        ));
        let tone = if person.died.is_some() {
            Tone::Alarm
        } else {
            Tone::Good
        };
        sheet.right.push(Item::Line(status(world, id).into(), tone));
        for fact in facts(world, id) {
            sheet.right.push(Item::Line(fact, Tone::Muted));
        }
        let followed = world.campaign().and_then(|campaign| campaign.followed());
        if followed == Some(id) {
            sheet
                .right
                .push(Item::Line("Sigues esta vida.".into(), Tone::Accent));
        } else if person.died.is_none()
            && world
                .campaign()
                .is_some_and(|campaign| campaign.life(id).is_some())
        {
            sheet.buttons.push((
                "Seguir esta vida".into(),
                Action::Run(crate::Command::Follow(id)),
            ));
        }
        let marks = milestones(world, id);
        if !marks.is_empty() {
            sheet.right.push(Item::Gap);
            sheet.right.push(Item::Heading("Hitos registrados".into()));
            for mark in marks {
                sheet.right.push(Item::Line(mark, Tone::Muted));
            }
        }
    }
    sheet
}

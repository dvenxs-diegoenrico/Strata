//! Censo: the people of a town, of the whole island, the ones the player keeps an eye on, or one
//! person's close family; filtered by state and found by name or number; and the card of one
//! person, as in the macroquad game's padrón.
use std::collections::BTreeSet;

use strata_sim::calendar::{Calendar, HOURS_PER_MONTH};
use strata_sim::demo_world::{LifeAction, Person, World, TOWN_NAMES};

use crate::sheet::{Action, Item, Sheet, Tone};

/// People listed on one page, under the search and state rows.
pub const LINES: usize = 9;
pub const TOWN: usize = 0;
pub const ISLAND: usize = 1;
pub const WATCHED: usize = 2;
pub const FAMILY: usize = 3;
/// Longest search the census keeps.
pub const QUERY: usize = 42;

/// Which people a list keeps by whether they live.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum State {
    #[default]
    Alive,
    Newborn,
    All,
    Dead,
}

impl State {
    pub fn next(self) -> Self {
        match self {
            Self::Alive => Self::Newborn,
            Self::Newborn => Self::All,
            Self::All => Self::Dead,
            Self::Dead => Self::Alive,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Alive => "Vivos",
            Self::Newborn => "Menores de 1 año",
            Self::All => "Cualquier estado",
            Self::Dead => "Fallecidos",
        }
    }

    /// The state a list starts with: the living, except for the marked and a family.
    pub fn of_tab(tab: usize) -> Self {
        if tab >= WATCHED {
            Self::All
        } else {
            Self::Alive
        }
    }

    fn keeps(self, world: &World, person: &Person) -> bool {
        match self {
            Self::Alive => person.died.is_none(),
            Self::Newborn => {
                person.died.is_none() && person.born >= 0 && person.age(world.month()) == 0
            }
            Self::All => true,
            Self::Dead => person.died.is_some(),
        }
    }
}

/// How the census is narrowed: the state, the search and whose family is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub state: State,
    pub query: String,
    /// Whether keys go into the search.
    pub typing: bool,
    /// The person whose family the family tab shows.
    pub family: Option<usize>,
}

impl Filter {
    /// Add a typed character to the search, if it fits.
    pub fn type_char(&mut self, character: char) {
        if !character.is_control() && self.query.chars().count() < QUERY {
            self.query.push(character);
        }
    }

    /// Whether a person fits the search: by name, or by number with or without `#`.
    pub fn finds(&self, id: usize, person: &Person) -> bool {
        let query = self.query.trim().trim_start_matches('#').to_lowercase();
        query.is_empty()
            || match query.parse::<usize>() {
                Ok(number) => id + 1 == number,
                Err(_) => person.name(id).to_lowercase().contains(&query),
            }
    }
}

pub fn tabs(watched: &BTreeSet<usize>) -> Vec<String> {
    vec![
        "Este pueblo".into(),
        "Toda la isla".into(),
        format!("Seguidos ({})", watched.len()),
        "Familia".into(),
    ]
}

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
    if let Some(campaign) = world.campaign().filter(|c| c.letters_enabled()) {
        out.push(
            if campaign.reads(id) {
                "Sabe leer y escribir"
            } else {
                "No sabe leer"
            }
            .into(),
        );
    }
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

/// The living people of `town`, or of the whole island.
pub fn rows(world: &World, town: Option<usize>) -> Vec<usize> {
    world
        .people()
        .filter(|(_, person)| person.died.is_none() && town.is_none_or(|t| person.town == t))
        .map(|(id, _)| id)
        .collect()
}

/// The people a tab lists through the filter, each with its tie to the family's person.
pub fn listed(
    world: &World,
    town: usize,
    tab: usize,
    filter: &Filter,
    watched: &BTreeSet<usize>,
) -> Vec<(usize, &'static str)> {
    let fits = |id: usize| {
        let person = world.person(id);
        filter.state.keeps(world, person) && filter.finds(id, person)
    };
    if tab == FAMILY {
        let Some(anchor) = filter.family else {
            return Vec::new();
        };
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
        return related.into_iter().filter(|&(id, _)| fits(id)).collect();
    }
    world
        .people()
        .filter(|&(id, person)| match tab {
            TOWN => person.town == town,
            WATCHED => watched.contains(&id),
            _ => true,
        })
        .filter(|&(id, _)| fits(id))
        .map(|(id, _)| (id, ""))
        .collect()
}

pub fn sheet(
    world: &World,
    town: usize,
    tab: usize,
    page: usize,
    selected: Option<usize>,
    filter: &Filter,
    watched: &BTreeSet<usize>,
) -> Sheet {
    let mut sheet = Sheet::new("Censo");
    sheet.tabs = tabs(watched);
    sheet.tab = tab.min(FAMILY);
    let ids = listed(world, town, sheet.tab, filter, watched);
    let living = world.people().filter(|(_, p)| p.died.is_none()).count();
    sheet.subtitle = match sheet.tab {
        TOWN => format!("{} · {} registros", TOWN_NAMES[town], ids.len()),
        FAMILY => match filter.family {
            Some(anchor) => format!("Familia de {}", world.person(anchor).name(anchor)),
            None => "Familia".into(),
        },
        _ => format!("{living} vivos en la isla · {} registros", ids.len()),
    };
    let search = if filter.typing {
        format!("{}|", filter.query)
    } else if filter.query.is_empty() {
        "nombre o número".into()
    } else {
        filter.query.clone()
    };
    sheet.left.push(Item::Row {
        lead: "Buscar".into(),
        text: search,
        action: Action::Search,
        selected: filter.typing,
    });
    sheet.left.push(Item::Row {
        lead: "Estado".into(),
        text: filter.state.name().into(),
        action: Action::State,
        selected: false,
    });
    if ids.is_empty() {
        sheet.line(
            match sheet.tab {
                WATCHED if watched.is_empty() => "Marca a alguien desde su ficha para verlo aquí.",
                FAMILY if filter.family.is_none() => "Abre una ficha y pulsa Ver familia.",
                _ => "No hay habitantes que coincidan con este filtro.",
            },
            Tone::Muted,
        );
    }
    let pages = ids.len().div_ceil(LINES).max(1);
    let page = page.min(pages - 1);
    for &(id, relation) in ids.iter().skip(page * LINES).take(LINES) {
        let person = world.person(id);
        let place = if relation.is_empty() {
            TOWN_NAMES[person.town]
        } else {
            relation
        };
        let text = if person.died.is_some() {
            format!("{place} · falleció")
        } else {
            format!("{place} · {} años", person.age(world.month()))
        };
        sheet.left.push(Item::Row {
            lead: person.name(id),
            text,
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
    let person = world.person(id);
    sheet.right.push(Item::Heading("Historia personal".into()));
    sheet.right.push(Item::Line(
        format!("{} · nº {}", person.name(id), id + 1),
        Tone::Plain,
    ));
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
    sheet.right.push(Item::Row {
        lead: if watched.contains(&id) {
            "Quitar de seguidos".into()
        } else {
            "Añadir a seguidos".into()
        },
        text: String::new(),
        action: Action::Watch(id),
        selected: false,
    });
    sheet.right.push(Item::Row {
        lead: "Ver familia".into(),
        text: String::new(),
        action: Action::Kin(id),
        selected: false,
    });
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
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    #[test]
    fn a_card_says_whether_the_person_reads_with_the_letters_ladder() {
        let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let id = world.people().next().unwrap().0;
        // Founders arrive before anyone on the island writes.
        assert!(facts(&world, id).contains(&"No sabe leer".to_owned()));
        let off = CampaignOptions {
            letters: false,
            goods: false,
            ..CampaignOptions::GAME
        };
        let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, off);
        let id = world.people().next().unwrap().0;
        assert!(!facts(&world, id).iter().any(|f| f.contains("leer")));
    }
}

//! Historias: the stories the sifter finds in the world's events, best first.
use strata_sim::demo_world::World;
use strata_sim::stories::{self, Story};

use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{date, shorten, wrap};

pub const ROWS: usize = 5;
/// How many stories the panel asks the sifter for.
pub const LIMIT: usize = 40;

/// Badge icon of a story pattern (`strata_sim::stories::PATTERNS`), by its name in the packed icons.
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
        "Cadena del desastre" => "casualties",
        "Del hambre a la cumbre" => "prestige",
        "Caída en desgracia" => "ruined",
        "Contra todo pronóstico" => "immunity",
        "Empezar de nuevo" => "migration",
        "Hasta el final" => "faithful",
        "Amor entre enemigos" => "pact",
        "La familia que se apagó" => "embers",
        "Enterró a sus hijos" => "funeral",
        "Un solo tronco" => "population",
        "Traición" => "theft",
        "Robo de ida y vuelta" => "stalemate",
        "El inocente señalado" => "rumor",
        "Ladrón en el trono" => "justice",
        "Una sangre, varios tronos" => "relations",
        "Libros en llamas" => "knowledge",
        _ => "renown",
    }
}

/// A number that tells a story from the others and stays with it as the days go by: what it is
/// about and who is in it, not when it was looked for. Never zero.
pub fn number(story: &Story) -> usize {
    let mut hash = 0x811c_9dc5_u32;
    let mut mix = |byte: u8| hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    story.pattern.bytes().for_each(&mut mix);
    let ids = story.cast.iter().chain([&usize::MAX]).chain(&story.events);
    for &id in ids {
        (id as u32).to_le_bytes().into_iter().for_each(&mut mix);
    }
    hash.max(1) as usize
}

/// The stories a page shows: the last page when there are fewer.
pub fn on_page(stories: &[Story], page: usize) -> &[Story] {
    let page = page.min(stories.len().div_ceil(ROWS).max(1) - 1);
    &stories[page * ROWS..stories.len().min((page + 1) * ROWS)]
}

/// The stories, the best first. `open` is the one being seen (`number`).
pub fn sheet(world: &World, page: usize, open: Option<usize>) -> Sheet {
    let items = stories::sift(world, LIMIT);
    let mut sheet = Sheet::new("Historias de la isla");
    if items.is_empty() {
        sheet.line("Aún no ha pasado nada digno de contarse.", Tone::Muted);
    }
    let pages = items.len().div_ceil(ROWS).max(1);
    let page = page.min(pages - 1);
    for story in on_page(&items, page) {
        let id = number(story);
        sheet.left.push(Item::Badge {
            icon: icon_for(story.pattern),
            text: shorten(&story.title, 62),
        });
        // Pressing it puts the story on the stage.
        sheet.left.push(Item::Row {
            lead: date(story.day),
            text: story.pattern.to_owned(),
            action: Action::Open(id),
            selected: open == Some(id),
        });
        for text in wrap(&story.summary, 86).into_iter().take(2) {
            sheet.left.push(Item::Line(text, Tone::Muted));
        }
        sheet.left.push(Item::Gap);
    }
    sheet.page = page;
    sheet.pages = pages;
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(pattern: &'static str, cast: Vec<usize>, day: u32) -> Story {
        Story {
            pattern,
            title: String::new(),
            cast,
            events: vec![7],
            day,
            drama: 1,
            summary: String::new(),
        }
    }

    #[test]
    fn a_story_keeps_its_number_as_the_days_go_by() {
        let first = story("Rivalidad", vec![1, 2], 30);
        assert_eq!(number(&first), number(&story("Rivalidad", vec![1, 2], 31)));
        assert_ne!(number(&first), number(&story("Rivalidad", vec![2, 1], 30)));
        assert_ne!(number(&first), number(&story("Traición", vec![1, 2], 30)));
        assert_ne!(number(&first), 0);
    }

    #[test]
    fn a_page_past_the_end_is_the_last() {
        let all: Vec<Story> = (0..ROWS + 2)
            .map(|n| story("Rivalidad", vec![n], 1))
            .collect();
        assert_eq!(on_page(&all, 0).len(), ROWS);
        assert_eq!(on_page(&all, 1).len(), 2);
        assert_eq!(on_page(&all, 9), on_page(&all, 1));
        assert!(on_page(&[], 3).is_empty());
    }
}

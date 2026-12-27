//! Historias: the stories the sifter finds in the world's events, best first.
use strata_sim::demo_world::World;
use strata_sim::stories;

use crate::sheet::{Item, Sheet, Tone};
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

pub fn sheet(world: &World, page: usize) -> Sheet {
    let items = stories::sift(world, LIMIT);
    let mut sheet = Sheet::new("Historias de la isla");
    if items.is_empty() {
        sheet.line("Aún no ha pasado nada digno de contarse.", Tone::Muted);
    }
    let pages = items.len().div_ceil(ROWS).max(1);
    let page = page.min(pages - 1);
    for story in items.iter().skip(page * ROWS).take(ROWS) {
        sheet.left.push(Item::Badge {
            icon: icon_for(story.pattern),
            text: shorten(&story.title, 62),
        });
        sheet.left.push(Item::Line(
            format!(
                "{} · {} · drama {}",
                story.pattern,
                date(story.day),
                story.drama
            ),
            Tone::Accent,
        ));
        for text in wrap(&story.summary, 86).into_iter().take(2) {
            sheet.left.push(Item::Line(text, Tone::Muted));
        }
        sheet.left.push(Item::Gap);
    }
    sheet.page = page;
    sheet.pages = pages;
    sheet
}

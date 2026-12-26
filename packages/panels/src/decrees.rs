//! Decretos: las bendiciones que cuestan providencia y la sequía que la devuelve, pueblo por
//! pueblo, como el diálogo de bendecir del juego de macroquad.
use strata_sim::campaign::DroughtProtection;
use strata_sim::demo_world::{Decree, World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};

pub const BLESSINGS: [Decree; 3] = [Decree::Bless, Decree::Shelter, Decree::Families];
/// The row opened when the player asks for a drought, to confirm it.
pub const DROUGHT: usize = 1;

pub fn effect(world: &World, decree: Decree) -> &'static str {
    match decree {
        Decree::Bless => "+45 % de producción de grano",
        Decree::Shelter => "Menor riesgo de muerte natural",
        Decree::Families if world.campaign().is_some() => {
            "+55 % a la probabilidad de concepción elegible"
        }
        Decree::Families => "+12 puntos a la probabilidad de nacimiento elegible",
        Decree::Drought => "Retiene las lluvias del pueblo",
    }
}

pub fn sheet(world: &World, town: usize, asking: bool) -> Sheet {
    let town = town.min(world.town_count() - 1);
    let mut sheet = Sheet::new(format!("Decretos en {}", TOWN_NAMES[town]));
    sheet.subtitle = format!("Disponibles: {} puntos de providencia", world.providence());
    sheet.tabs = TOWN_NAMES
        .iter()
        .take(world.town_count())
        .map(|&t| t.into())
        .collect();
    sheet.tab = town;
    let order = world.towns()[town].order;
    let free = order.is_none() && !world.finished();
    if let Some((decree, months)) = order {
        sheet.line(
            format!("Decreto vigente: {} · quedan {months} meses", decree.name()),
            Tone::Accent,
        );
        sheet.left.push(Item::Gap);
    }
    sheet.left.push(Item::Heading("Bendiciones".into()));
    for decree in BLESSINGS {
        let lead = decree.name().to_string();
        let text = format!(
            "{} pt · {} meses · {}",
            decree.cost(),
            decree.duration(),
            effect(world, decree)
        );
        if free && decree.cost() <= world.providence() {
            sheet.left.push(Item::Row {
                lead,
                text,
                action: Action::Run(Command::Decree(town, decree)),
                selected: false,
            });
        } else {
            sheet.line(format!("{lead} · {text}"), Tone::Muted);
        }
    }
    if order.is_some() {
        sheet.line("Ya hay un decreto activo en este pueblo.", Tone::Muted);
    } else if world.providence() == 0 {
        sheet.line("Te falta providencia: una sequía la devuelve.", Tone::Muted);
    }
    sheet.right.push(Item::Heading("Sequía".into()));
    let river = world
        .campaign()
        .is_some_and(|campaign| campaign.drought_protection(town) == DroughtProtection::River);
    if river {
        sheet.right.push(Item::Line(
            "El río protege a este pueblo de la sequía.".into(),
            Tone::Muted,
        ));
        return sheet;
    }
    let kept = world
        .campaign()
        .map_or(50, |campaign| campaign.drought_decree_yield(town));
    let gain = 2.min(9u8.saturating_sub(world.providence()));
    for (text, tone) in [
        (
            format!("El pueblo conservará el {kept} % de su cosecha"),
            Tone::Alarm,
        ),
        (
            "durante 12 meses. Su abasto puede empeorar.".to_string(),
            Tone::Muted,
        ),
        (
            format!("Recibes {gain} puntos de providencia."),
            Tone::Accent,
        ),
    ] {
        sheet.right.push(Item::Line(text, tone));
    }
    if !free {
        sheet.right.push(Item::Line(
            "El pueblo no puede aceptar el decreto.".into(),
            Tone::Muted,
        ));
    } else if asking {
        sheet.buttons.push((
            "Confirmar sequía".into(),
            Action::Run(Command::Decree(town, Decree::Drought)),
        ));
        sheet.buttons.push(("Volver".into(), Action::Back));
    } else {
        sheet.right.push(Item::Row {
            lead: "Retener lluvias".into(),
            text: format!("en {}", TOWN_NAMES[town]),
            action: Action::Open(DROUGHT),
            selected: false,
        });
    }
    sheet
}

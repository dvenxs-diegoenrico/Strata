//! La carta de decisión: la partida se detiene y pregunta por la vida seguida. Cada opción muestra
//! su coste conocido, una banda de riesgo y el valor al que sirve, seguidas de la intuición de la
//! persona y la opinión de su pareja, como la carta del juego de macroquad. La simulación pone el
//! contenido; la ficha solo lo ordena y la elección vuelve como orden.
use strata_sim::campaign::{Card, Risk};
use strata_sim::demo_world::World;

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};

pub fn sheet(world: &World, card: &Card) -> Sheet {
    let mut sheet = face(world, card, |option| Command::Card(card.person, option));
    sheet.buttons.push(("Decidir luego".into(), Action::Card));
    sheet
}

/// The card without its buttons; `order` says what pressing an option orders.
pub(crate) fn face(world: &World, card: &Card, order: impl Fn(usize) -> Command) -> Sheet {
    let mut sheet = Sheet::new(format!(
        "Decisión · {}",
        world.person(card.person).name(card.person)
    ));
    sheet.subtitle = "La partida espera tu elección".into();
    // Whole paragraphs, which take the width there is: cut into lines, the spouse's word fell below
    // the edge of the panel.
    sheet
        .left
        .push(Item::Line(card.situation.clone(), Tone::Plain));
    sheet.left.push(Item::Gap);
    for (index, option) in card.options.iter().enumerate() {
        match option.blocked {
            Some(reason) => {
                sheet
                    .left
                    .push(Item::Line(option.label.into(), Tone::Muted));
                sheet.left.push(Item::Line(reason.into(), Tone::Muted));
            }
            None => sheet.left.push(Item::Row {
                lead: option.label.into(),
                text: option.cost.clone(),
                action: Action::Run(order(index)),
                selected: false,
            }),
        }
    }
    sheet.right.push(Item::Heading("Riesgo y valor".into()));
    for option in card
        .options
        .iter()
        .filter(|option| option.blocked.is_none())
    {
        let tone = if option.risk == Risk::High {
            Tone::Alarm
        } else {
            Tone::Accent
        };
        sheet.right.push(Item::Line(
            format!(
                "{} · riesgo {} · sirve {}",
                option.label,
                option.risk.name(),
                option.serves()
            ),
            tone,
        ));
    }
    sheet.right.push(Item::Gap);
    sheet.right.push(Item::Heading("Intuición".into()));
    sheet
        .right
        .push(Item::Line(format!("«{}»", card.gut), Tone::Muted));
    if let Some(advice) = &card.advice {
        sheet.right.push(Item::Gap);
        sheet.right.push(Item::Line(advice.clone(), Tone::Muted));
    }
    sheet
}

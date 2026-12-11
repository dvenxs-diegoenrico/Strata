//! Crónica: the island's events newest first (or the followed life's own history), and the detail
//! of one event with the event that caused it.
use strata_sim::campaign::{Campaign, Event, EventKind};
use strata_sim::demo_world::World;

use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{date, shorten, wrap};

pub const ROWS: usize = 7;

/// How many records the chronicle holds in all, to count its pages.
pub fn total(campaign: &Campaign, personal: Option<usize>) -> usize {
    match personal {
        Some(id) => campaign.life(id).map_or(0, |life| life.history.len()),
        None => campaign
            .events()
            .filter(|event| !matches!(event.kind, EventKind::Recovery | EventKind::Illness))
            .count(),
    }
}

/// One page of records, with one more than fits so the caller knows whether a next page exists.
/// Illness and recovery stay out of the island's chronicle; they are in each life's history.
pub fn records(
    campaign: &Campaign,
    personal: Option<usize>,
    page: usize,
    rows: usize,
) -> Vec<&Event> {
    if let Some(id) = personal {
        let Some(life) = campaign.life(id) else {
            return Vec::new();
        };
        return life
            .history
            .iter()
            .rev()
            .filter_map(|&id| campaign.event(id))
            .skip(page * rows)
            .take(rows + 1)
            .collect();
    }
    campaign
        .events()
        .rev()
        .filter(|event| !matches!(event.kind, EventKind::Recovery | EventKind::Illness))
        .skip(page * rows)
        .take(rows + 1)
        .collect()
}

pub fn sheet(world: &World, personal: Option<usize>, page: usize, open: Option<usize>) -> Sheet {
    let Some(campaign) = world.campaign() else {
        return Sheet::new("Crónica de la isla");
    };
    if let Some(event) = open.and_then(|id| campaign.event(id)) {
        let mut sheet = Sheet::new("Detalle de la crónica");
        sheet.subtitle = date(event.day);
        for line in wrap(&event.text, 70) {
            sheet.line(line, Tone::Plain);
        }
        if let Some(cause) = event.cause.and_then(|id| campaign.event(id)) {
            sheet.left.push(Item::Gap);
            sheet.left.push(Item::Heading("Causa".into()));
            sheet.left.push(Item::Row {
                lead: date(cause.day),
                text: shorten(&cause.text, 60),
                action: Action::Open(cause.id),
                selected: false,
            });
        }
        sheet
            .buttons
            .push(("Volver al historial".into(), Action::Back));
        return sheet;
    }
    let mut sheet = Sheet::new(if personal.is_some() {
        "Historial personal"
    } else {
        "Crónica de la isla"
    });
    sheet.subtitle = match personal {
        Some(id) => world.person(id).name(id),
        None => campaign.difficulty().name().to_owned(),
    };
    let found = records(campaign, personal, page, ROWS);
    if found.is_empty() {
        sheet.line("Todavía no hay sucesos registrados.", Tone::Muted);
    }
    for event in found.iter().take(ROWS) {
        sheet.left.push(Item::Row {
            lead: date(event.day),
            text: shorten(&event.text, 66),
            action: Action::Open(event.id),
            selected: false,
        });
    }
    sheet.page = page;
    sheet.pages = total(campaign, personal).div_ceil(ROWS).max(page + 1);
    sheet
}

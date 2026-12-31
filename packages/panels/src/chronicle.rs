//! Crónica: the island's events newest first (or the followed life's own history), and the detail
//! of one event with the event that caused it.
use strata_sim::campaign::{Campaign, Event, EventKind};
use strata_sim::demo_world::World;

use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{date, shorten, wrap};

pub const ROWS: usize = 7;

/// Whether an event belongs in the island's chronicle. Illness, recovery, the debts a household
/// could not pay, the ovens it makes, how it finds food and what people do for each other are too many for it: they are
/// in each life's history, and so is what children take and how they are judged. A day of remembrance kept as every year is no news to anybody.
fn of_the_island(campaign: &Campaign, event: &Event) -> bool {
    !campaign.is_routine(event.id)
        && !campaign.is_young_case(event)
        && !matches!(
            event.kind,
            EventKind::Recovery
                | EventKind::Illness
                | EventKind::Default
                | EventKind::Homemade
                | EventKind::Holding
                | EventKind::Talk
                | EventKind::Work
                | EventKind::Survival
        )
        && !(event.kind == EventKind::Refuge && !event.actors.is_empty())
}

/// Whether an event belongs on a person's page. Whoever is good at it builds ovens for many homes, and
/// that would bury their own life: each oven is told on the page of the home it is for, which is the
/// last one named.
fn of_their_own(event: &Event, id: usize) -> bool {
    event.kind != EventKind::Homemade || event.actors.last() == Some(&id)
}

fn of_a_life(campaign: &Campaign, id: usize) -> impl Iterator<Item = &Event> {
    let history = campaign.life(id).map_or(&[][..], |life| &life.history);
    let events = history.iter().rev().filter_map(|&id| campaign.event(id));
    events.filter(move |event| of_their_own(event, id) && !campaign.is_routine(event.id))
}

/// How many records the chronicle holds in all, to count its pages.
pub fn total(campaign: &Campaign, personal: Option<usize>) -> usize {
    match personal {
        Some(id) => of_a_life(campaign, id).count(),
        None => campaign
            .events()
            .filter(|event| of_the_island(campaign, event))
            .count(),
    }
}

/// One page of records, with one more than fits so the caller knows whether a next page exists.
/// What `of_the_island` leaves out is in each life's history, except what is no news to anybody.
pub fn records(
    campaign: &Campaign,
    personal: Option<usize>,
    page: usize,
    rows: usize,
) -> Vec<&Event> {
    if let Some(id) = personal {
        return of_a_life(campaign, id)
            .skip(page * rows)
            .take(rows + 1)
            .collect();
    }
    campaign
        .events()
        .rev()
        .filter(|event| of_the_island(campaign, event))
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

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    #[test]
    fn a_persons_page_leaves_out_the_ovens_they_build_for_others() {
        // Three islands: few build their own, and one island can have just the ten that are too few.
        let lives = [7, 8, 9].map(|seed| std::thread::spawn(move || ovens(seed)));
        let counts = lives.map(|life| life.join().unwrap());
        let sum = |of: fn(&(u32, u32)) -> u32| counts.iter().map(of).sum::<u32>();
        let (left_out, kept) = (sum(|count| count.0), sum(|count| count.1));
        assert!(left_out > 3 * 10 && kept > 3 * 10, "{counts:?}");
    }

    /// Forty years of an island: ovens built for others, and those people built for themselves.
    fn ovens(seed: u32) -> (u32, u32) {
        let mut world =
            World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..40 * 336 {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        let made = || campaign.events().filter(|e| e.kind == EventKind::Homemade);
        let hired = made().filter(|e| e.actors.len() == 2);
        let (mut left_out, mut kept) = (0, 0);
        for event in hired {
            let page = |id| records(campaign, Some(id), 0, usize::MAX - 1);
            let shows = |id| page(id).iter().any(|e| e.id == event.id);
            assert!(!shows(event.actors[0]), "work done for another home");
            assert!(shows(event.actors[1]), "an oven at home");
            left_out += 1;
        }
        for event in made().filter(|e| e.actors.len() == 1) {
            let id = event.actors[0];
            let page = records(campaign, Some(id), 0, usize::MAX - 1);
            assert_eq!(page.len(), total(campaign, Some(id)));
            assert!(page.iter().any(|e| e.id == event.id), "made for themselves");
            kept += 1;
        }
        (left_out, kept)
    }

    /// What a child takes and how they are judged is on the page of their life, not in the island's.
    #[test]
    fn a_childs_case_is_told_only_in_their_life() {
        let options = CampaignOptions {
            minors: true,
            // (Island 5 as it was when these cases were looked for, before the catch had owners.)
            fish_trade: false,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options);
        for _ in 0..12 * 336 {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        let of = |id| records(campaign, id, 0, usize::MAX - 1);
        let island = of(None);
        assert_eq!(island.len(), total(campaign, None));
        // Only a child's says how old they are.
        let law = |event: &&&Event| matches!(event.kind, EventKind::Crime | EventKind::Justice);
        let young = |event: &&Event| event.text.contains(" años") || event.text.contains("olvida");
        assert_eq!(island.iter().filter(law).find(|event| young(event)), None);
        // An adult's still is.
        assert!(island.iter().any(|event| event.kind == EventKind::Justice));
        let cases: Vec<&Event> = (campaign.events())
            .filter(|event| campaign.is_young_case(event))
            .collect();
        for text in [
            "se llevó",
            "avisó",
            "la mitad de la multa",
            "trabajará",
            "terminó",
            "olvida",
        ] {
            let told = cases.iter().find(|event| event.text.contains(text));
            let told = told.unwrap_or_else(|| panic!("nobody: {text}"));
            assert!(of(Some(told.actors[0]))
                .iter()
                .any(|event| event.id == told.id));
        }
    }
}

//! Crónica: the island's events newest first (or the followed life's own history), and the detail
//! of one event with the event that caused it.
use std::borrow::Cow;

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
    // On somebody's own page, no more than they know.
    let told = |event| match personal {
        Some(id) => campaign.told_to(id, event),
        None => Cow::Borrowed(event.text.as_str()),
    };
    if let Some(event) = open.and_then(|id| campaign.event(id)) {
        let mut sheet = Sheet::new("Detalle de la crónica");
        sheet.subtitle = date(event.day);
        for line in wrap(&told(event), 70) {
            sheet.line(line, Tone::Plain);
        }
        let cause = event.cause.and_then(|id| campaign.event(id));
        // Why a child took something says who it was; and the island's page tells no child's case.
        let cause = cause.filter(|cause| match personal {
            Some(id) => campaign.may_know(id, event.id),
            None => !campaign.is_young_case(cause),
        });
        if let Some(cause) = cause {
            sheet.left.push(Item::Gap);
            sheet.left.push(Item::Heading("Causa".into()));
            sheet.left.push(Item::Row {
                lead: date(cause.day),
                text: shorten(&told(cause), 60),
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
            text: shorten(&told(event), 66),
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

    fn lived_with_minors(seed: u32, years: u32) -> World {
        let options = CampaignOptions {
            minors: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
        for _ in 0..years * 336 {
            world.advance_day();
        }
        world
    }

    /// What a child takes and how they are judged is on the page of their life, not in the island's.
    #[test]
    fn a_childs_case_is_told_only_in_their_life() {
        // Long enough for every sort of sentence to have been given.
        let world = lived_with_minors(3, 20);
        let campaign = world.campaign().unwrap();
        let of = |id| records(campaign, id, 0, usize::MAX - 1);
        let island = of(None);
        assert_eq!(island.len(), total(campaign, None));
        // Only a child's says how old they are.
        let law = |event: &&&Event| matches!(event.kind, EventKind::Crime | EventKind::Justice);
        let young = |event: &&Event| {
            let mut says = [" años", "olvida", "se comenta"].iter();
            says.any(|says| event.text.contains(says))
        };
        assert_eq!(island.iter().filter(law).find(|event| young(event)), None);
        // An adult's still is.
        assert!(island.iter().any(|event| event.kind == EventKind::Justice));
        let cases: Vec<&Event> = (campaign.events())
            .filter(|event| campaign.is_young_case(event))
            .collect();
        for text in [
            "se comenta",
            "se llevó",
            "avisa a los suyos",
            "ante el pueblo",
            "le manda pedir perdón",
            "la mitad de la multa",
            "le manda trabajar",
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

    /// Whoever a child robbed unseen reads that they were robbed, and nowhere by whom.
    #[test]
    fn a_childs_secret_is_kept() {
        let world = lived_with_minors(2, 10);
        let world = &world;
        let campaign = world.campaign().unwrap();
        let read = |id: usize, open: usize| sheet(world, Some(id), 0, Some(open)).words().join(" ");
        let (mut secrets, mut reasons, mut suspected) = (0, 0, 0);
        for (theft, file) in campaign.case_files().filter(|(_, file)| !file.public) {
            let name = world.person(file.child).name(file.child);
            let event = campaign.event(theft).unwrap();
            assert!(read(file.child, theft).contains(&name));
            assert!(!campaign.may_know(file.owner, theft));
            let page = read(file.owner, theft);
            assert!(page.contains("Un robo en casa de los suyos."), "{page}");
            assert!(!page.contains(&name) && !page.contains("Causa"), "{page}");
            secrets += 1;
            reasons += usize::from(event.cause.is_some());
            // The list, on whichever of its pages it is.
            let own = records(campaign, Some(file.owner), 0, usize::MAX - 1);
            assert_eq!(own.len(), total(campaign, Some(file.owner)));
            let place = own.iter().position(|event| event.id == theft).unwrap();
            let list = sheet(world, Some(file.owner), place / ROWS, None);
            assert_eq!(list.pages, own.len().div_ceil(ROWS));
            let row = list.left.iter().find_map(|item| match item {
                Item::Row { text, action, .. } if *action == Action::Open(theft) => Some(text),
                _ => None,
            });
            assert_eq!(row.unwrap(), "Un robo en casa de los suyos.");
            // Nor by asking where a suspicion of somebody else comes from, on either page.
            for talk in campaign.events().filter(|e| e.cause == Some(theft)) {
                if talk.kind == EventKind::Rumor && !talk.text.contains(&name) {
                    assert!(!read(file.owner, talk.id).contains(&name));
                    // Nobody robbed whoever is wrongly suspected.
                    let suspect = talk.actors[1];
                    for open in [talk.id, theft] {
                        let page = read(suspect, open);
                        assert!(page.contains("Un robo en un hogar vecino."), "{page}");
                        assert!(!page.contains(&name), "{page}");
                        assert!(!page.contains("en casa de los suyos"), "{page}");
                    }
                    let island = sheet(world, None, 0, Some(talk.id)).words().join(" ");
                    assert!(!island.contains(&name), "{island}");
                    suspected += 1;
                }
            }
        }
        let seen = (secrets, reasons, suspected);
        assert!(secrets > 0 && reasons > 0 && suspected > 0, "{seen:?}");
    }
}

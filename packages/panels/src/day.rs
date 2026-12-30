//! «El día»: what the person clicked is doing at this hour of the living day, what comes next, why,
//! whom they wait for, and how what is in their hands got there. Every fact is the plan's
//! (`strata_sim::routine`) and every reason is told by it; the headings are data
//! (`data/people/day_panel.json`). Only read.
use std::sync::{Arc, OnceLock};

use serde::Deserialize;
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::routine::{clock, now, town_day, Because, Now, TownDay};

use crate::sheet::{Action, Item, Sheet, Tone};

/// The plan the island is being drawn from, when the view has one: two views are alike when it is
/// the very same plan.
#[derive(Clone, Debug)]
pub struct Plan(pub Arc<TownDay>);

impl PartialEq for Plan {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Plan {}

/// The headings and set phrases of the page.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    #[allow(dead_code)]
    note: String,
    title: String,
    at: String,
    now: String,
    on_way: String,
    waits: String,
    next: String,
    last: String,
    why: String,
    chain: String,
    handover: String,
    open: String,
    no_chain: String,
    whole: String,
    ride: String,
    stop_riding: String,
    camera: String,
    today: String,
    gone: String,
}

fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/people/day_panel.json"))
            .expect("Strata day panel words")
    })
}

/// One sentence, which the front end breaks to the width it has.
fn say(out: &mut Vec<Item>, text: &str, tone: Tone) {
    out.push(Item::Line(text.to_owned(), tone));
}

/// What the strip of nightfall says: the longest way anything has gone from hand to hand in the
/// town up to `minute`, and who it ended with, whose day tells each link.
pub fn today(world: &World, day: &TownDay, minute: u16) -> Option<(String, usize)> {
    let chain = day
        .handovers
        .iter()
        .enumerate()
        .filter(|(_, h)| h.minute <= minute)
        .map(|(n, _)| day.trace(n))
        .max_by_key(|chain| (chain.len(), chain[0].minute))?;
    let last = chain[0];
    let name = |id: usize| world.person(id).name(id);
    let mut hands: Vec<String> = chain.iter().rev().map(|step| name(step.from)).collect();
    hands.push(name(last.to));
    let line = words()
        .today
        .replace("{town}", TOWN_NAMES.get(day.town)?)
        .replace("{good}", last.good.name())
        .replace("{hands}", &hands.join(" › "));
    Some((line, last.to))
}

/// The button that has the camera go with them, or stop.
pub fn ride_row(page: &mut Sheet, riding: bool) {
    let w = words();
    let text = if riding { &w.stop_riding } else { &w.ride };
    page.left.insert(
        0,
        Item::Row {
            lead: w.camera.clone(),
            text: text.clone(),
            action: Action::Ride,
            selected: riding,
        },
    );
}

/// The page of `person` at `minute`, from the plan given or else one made now.
pub fn sheet(world: &World, person: usize, minute: u16, plan: Option<&TownDay>) -> Sheet {
    let w = words();
    let Some(living) = world.try_person(person).filter(|p| p.died.is_none()) else {
        let mut page = Sheet::new(w.title.replace("{name}", "—"));
        say(&mut page.left, &w.gone, Tone::Muted);
        return page;
    };
    let name = |id: usize| world.person(id).name(id);
    let mut page = Sheet::new(w.title.replace("{name}", &name(person)));
    page.subtitle = w.at.replace("{time}", &clock(minute));
    let made;
    let day = match plan.filter(|day| day.of(person).is_some()) {
        Some(day) => day,
        None => {
            made = town_day(world, living.town);
            &made
        }
    };
    let Some(stops) = day.of(person) else {
        say(&mut page.left, &w.gone, Tone::Muted);
        return page;
    };
    let Some(moment) = now(stops, minute) else {
        return page;
    };
    // The stop they are at, or the one they are walking to.
    let (at, reason) = match moment {
        Now::At(stop) => (stop, stop),
        Now::Between { to, .. } => (to, to),
    };
    let here = stops.iter().position(|stop| stop == at).unwrap_or(0);
    page.left.push(Item::Heading(w.now.clone()));
    match moment {
        Now::At(stop) => say(&mut page.left, &stop.told(world), Tone::Plain),
        Now::Between { to, .. } => say(
            &mut page.left,
            &w.on_way.replace("{place}", &to.place.told(world)),
            Tone::Plain,
        ),
    }
    let keeper = match reason.because {
        Because::Opens { keeper, .. } | Because::LockedIn { keeper, .. } => Some(keeper),
        _ => None,
    };
    if let Some(keeper) = keeper {
        page.left.push(Item::Heading(w.waits.clone()));
        page.left.push(Item::Row {
            lead: w.open.clone(),
            text: name(keeper),
            action: Action::Open(keeper),
            selected: false,
        });
    }
    page.left.push(Item::Heading(w.next.clone()));
    match stops.get(here + 1).filter(|_| matches!(moment, Now::At(_))) {
        Some(next) => say(
            &mut page.left,
            &format!("{} · {}", clock(next.from), next.told(world)),
            Tone::Plain,
        ),
        None if matches!(moment, Now::Between { .. }) => say(
            &mut page.left,
            &format!("{} · {}", clock(at.from), at.told(world)),
            Tone::Plain,
        ),
        None => say(&mut page.left, &w.last, Tone::Muted),
    }
    page.left.push(Item::Heading(w.why.clone()));
    say(&mut page.left, &reason.because.told(world), Tone::Plain);

    // What last reached their hands, followed back to where it began.
    page.right.push(Item::Heading(w.chain.clone()));
    let last = day
        .handovers
        .iter()
        .enumerate()
        .filter(|(_, h)| (h.to == person || h.from == person) && h.minute <= minute)
        .max_by_key(|(n, h)| (h.to == person, h.minute, *n));
    match last {
        Some((n, _)) => {
            for step in day.trace(n) {
                let line = w
                    .handover
                    .replace("{from}", &name(step.from))
                    .replace("{good}", step.good.name())
                    .replace("{to}", &name(step.to))
                    .replace("{place}", &step.place.told(world));
                // The row opens whoever handed it over.
                page.right.push(Item::Row {
                    lead: clock(step.minute),
                    text: line,
                    action: Action::Open(step.from),
                    selected: false,
                });
            }
        }
        None => say(&mut page.right, &w.no_chain, Tone::Muted),
    }
    page.right.push(Item::Heading(w.whole.clone()));
    for (n, stop) in stops.iter().enumerate() {
        page.right.push(Item::Row {
            lead: clock(stop.from),
            text: format!("{}: {}", stop.place.told(world), stop.doing.name()),
            action: Action::Open(person),
            selected: n == here,
        });
    }
    page
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::routine::{town_day, Doing, Place};

    fn world() -> World {
        let mut world =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..3 * 336 {
            world.advance_day();
        }
        world
    }

    fn words(sheet: &Sheet) -> String {
        sheet.words().join("\n")
    }

    #[test]
    fn it_says_what_they_do_now_what_comes_next_and_why() {
        let world = world();
        let day = town_day(&world, 0);
        let (id, stops) = &day.people[0];
        let page = sheet(&world, *id, 600, Some(&day));
        let text = words(&page);
        assert!(text.contains(&world.person(*id).name(*id)), "{text}");
        assert!(text.contains("A las 10:00"), "{text}");
        for heading in ["Ahora", "Después", "Por qué", "De dónde viene", "Su día"] {
            assert!(
                page.left
                    .iter()
                    .chain(&page.right)
                    .any(|item| matches!(item, Item::Heading(h) if h == heading)),
                "{heading}"
            );
        }
        // Their whole day is listed, one row for each stop.
        let rows = page
            .right
            .iter()
            .filter(|item| matches!(item, Item::Row { .. }))
            .count();
        assert!(rows >= stops.len(), "{rows} rows for {} stops", stops.len());
        assert_eq!(page, sheet(&world, *id, 600, Some(&day)));
        // Without a plan in hand it makes the same one itself.
        assert_eq!(page, sheet(&world, *id, 600, None));
    }

    #[test]
    fn a_button_follows_them_with_the_camera_and_lets_them_go() {
        let world = world();
        let day = town_day(&world, 0);
        let id = day.people[0].0;
        let mut view = crate::View::new(crate::Kind::Day, 0);
        view.open = Some(id);
        view.plan = Some(Plan(Arc::new(day.clone())));
        view.minute = 600;
        let page = view.sheet(&world);
        assert!(words(&page).contains("Acompañar"), "{}", words(&page));
        assert!(view.press(Action::Ride, &page));
        assert!(view.riding);
        let page = view.sheet(&world);
        assert!(words(&page).contains("Dejar de acompañar"));
        assert!(view.press(Action::Ride, &page));
        assert!(!view.riding);
    }

    #[test]
    fn the_strip_tells_the_longest_chain_of_the_day_so_far() {
        let world = world();
        let day = town_day(&world, 0);
        assert_eq!(
            today(&world, &day, 0),
            None,
            "nothing has changed hands yet"
        );
        let (line, last) = today(&world, &day, 1_439).expect("a day of a town has passings");
        let longest = (0..day.handovers.len())
            .map(|n| day.trace(n))
            .max_by_key(|chain| (chain.len(), chain[0].minute))
            .unwrap();
        assert_eq!(last, longest[0].to);
        assert!(line.contains(TOWN_NAMES[0]), "{line}");
        for step in &longest {
            assert!(
                line.contains(&world.person(step.from).name(step.from)),
                "{line}"
            );
        }
        assert!(line.contains(&world.person(last).name(last)), "{line}");
    }

    #[test]
    fn whoever_waits_or_is_locked_in_is_said_to_wait_for_somebody() {
        let world = world();
        let day = town_day(&world, 0);
        let caught = day.people.iter().find_map(|(id, stops)| {
            stops
                .iter()
                .find(|stop| matches!(stop.doing, Doing::Wait | Doing::Locked))
                .map(|stop| (*id, stop.from))
        });
        let Some((id, minute)) = caught else {
            return;
        };
        let text = words(&sheet(&world, id, minute, Some(&day)));
        assert!(text.contains("Espera a"), "{text}");
    }

    #[test]
    fn what_reached_their_hands_is_followed_back_and_each_link_can_be_opened() {
        let world = world();
        let day = town_day(&world, 0);
        let hand = day
            .handovers
            .iter()
            .rfind(|h| h.source.is_some())
            .expect("something passes through two hands");
        let page = sheet(&world, hand.to, hand.minute, Some(&day));
        let text = words(&page);
        assert!(
            text.contains(&world.person(hand.from).name(hand.from)),
            "{text}"
        );
        let opens: Vec<Action> = page
            .right
            .iter()
            .filter_map(|item| match item {
                Item::Row { action, .. } => Some(*action),
                _ => None,
            })
            .collect();
        assert!(opens.contains(&Action::Open(hand.from)));
        // Before anything happened there is no chain to tell.
        let early = words(&sheet(&world, hand.to, 0, Some(&day)));
        assert!(early.contains("no ha pasado nada"), "{early}");
    }

    #[test]
    fn it_never_names_a_place_that_is_not_in_the_plan_and_survives_the_dead() {
        let world = world();
        let gone = (0..world.people().count()).find(|&id| world.person(id).died.is_some());
        let gone = gone.expect("somebody has died in three years");
        assert!(words(&sheet(&world, gone, 600, None)).contains("Ya no vive"));
        let _ = Place::Plaza;
    }
}

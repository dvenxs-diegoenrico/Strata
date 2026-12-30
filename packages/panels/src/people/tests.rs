use super::*;
use crate::{Kind, View};
use strata_sim::campaign::{Act, CampaignOptions, Difficulty};

/// A prime adult followed from their birthday, their year begun, on the page of their people.
fn open(ties: bool) -> (World, usize, View) {
    let options = CampaignOptions {
        choices: true,
        ties,
        psyche: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    for _ in 0..12 * 28 {
        world.advance_day();
    }
    let month = world.month();
    let id = world
        .residents(0)
        .find(|&id| (30..45).contains(&world.person(id).age(month)))
        .unwrap();
    world.follow(id).unwrap();
    world.begin_year(id).unwrap();
    let mut view = View::new(Kind::Life, 0);
    view.press(Action::People, &Sheet::default());
    (world, id, view)
}

fn rows(items: &[Item]) -> Vec<(&str, &str, Action)> {
    let rows = items.iter().filter_map(|item| match item {
        Item::Row {
            lead, text, action, ..
        } => Some((&**lead, &**text, *action)),
        _ => None,
    });
    rows.collect()
}

fn says(sheet: &Sheet, text: &str) -> bool {
    sheet.words().iter().any(|word| word.contains(text))
}

#[test]
fn everyone_known_is_listed() {
    let (world, id, view) = open(true);
    let sheet = view.sheet(&world);
    let known = world.people_known(id);
    let listed: Vec<_> = rows(&sheet.left).iter().map(|row| row.2).collect();
    let all: Vec<_> = known.iter().map(|one| Action::Person(one.id)).collect();
    assert_eq!(listed, all);
    assert!(says(&sheet, known[0].regard));
}

#[test]
fn a_blocked_act_says_why() {
    let (world, id, mut view) = open(true);
    let known = world.people_known(id);
    let blocked = known.iter().find_map(|one| {
        let found = one.acts.iter().find(|(_, why)| why.is_some())?;
        Some((one.id, found.0, found.1.unwrap()))
    });
    let (peer, act, why) = blocked.unwrap();
    view.press(Action::Person(peer), &view.sheet(&world));
    let sheet = view.sheet(&world);
    assert!(says(&sheet, &format!("{} · {why}", act.label())));
    assert!(rows(&sheet.right).iter().all(|row| row.0 != act.label()));
}

#[test]
fn the_days_go_down_after_a_talk() {
    let (mut world, id, mut view) = open(true);
    let left = world.year_page(id).unwrap().left_days;
    assert!(says(&view.sheet(&world), &format!("días libres: {left}")));
    let known = world.people_known(id);
    let able = |one: &&Acquaintance| one.acts.contains(&(Act::Talk, None));
    let peer = known.iter().find(able).unwrap().id;
    view.press(Action::Person(peer), &view.sheet(&world));
    let command = Command::Talk(id, peer, Act::Talk);
    let sheet = view.sheet(&world);
    assert!(rows(&sheet.right)
        .iter()
        .any(|row| row.2 == Action::Run(command)));
    assert!(view.run(&mut world, command));
    let sheet = view.sheet(&world);
    assert!(says(&sheet, &format!("días libres: {}", left - 7)));
    let name = world.person(peer).name(peer);
    assert!(view.notice.as_ref().unwrap().0.contains(&name));
    let command = Command::See(id, peer, true);
    assert!(sheet
        .buttons
        .iter()
        .any(|(_, a)| *a == Action::Run(command)));
    assert!(view.run(&mut world, command));
    assert!(says(&view.sheet(&world), "(primero)"));
}

#[test]
fn the_page_leads_back_to_the_life() {
    let (world, _, mut view) = open(true);
    let sheet = view.sheet(&world);
    assert!(sheet.buttons.iter().any(|(_, a)| *a == Action::People));
    view.press(Action::People, &sheet);
    let life = view.sheet(&world);
    let button = ("Su gente".to_string(), Action::People);
    assert!(life.buttons.contains(&button));
    view.press(Action::Year, &life);
    assert!(view.sheet(&world).buttons.contains(&button));
    // From the year to the people, not both at once.
    view.press(Action::People, &view.sheet(&world));
    assert_eq!(view.sheet(&world).title, sheet.title);
}

#[test]
fn a_lonely_life_reads_well() {
    let (world, id, _) = open(true);
    let sheet = page(&world, id, &[], None);
    assert!(says(&sheet, "No conoce a nadie"));
    assert!(rows(&sheet.left).is_empty());
}

#[test]
fn the_life_panel_is_unchanged_without_the_layer() {
    let (world, _, mut view) = open(false);
    let sheet = view.sheet(&world);
    let people = |sheet: &Sheet| sheet.buttons.iter().any(|(_, a)| *a == Action::People);
    assert!(!people(&sheet));
    view.press(Action::Year, &sheet);
    assert!(!people(&view.sheet(&world)));
}

#[test]
fn long_ago_is_told_in_months_and_years() {
    let told = [
        (0, "Os habéis visto hoy."),
        (1, "Os visteis ayer."),
        (20, "Os visteis hace 20 días."),
        (60, "Os visteis hace 2 meses."),
        (400, "Os visteis hace más de un año."),
        (1_090, "Os visteis hace 3 años."),
    ];
    for (days, text) in told {
        assert_eq!(last_seen(days), text);
    }
}

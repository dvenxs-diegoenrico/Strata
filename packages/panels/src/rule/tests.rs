use super::*;
use crate::{Kind, View};
use strata_sim::campaign::{CampaignOptions, Difficulty};

const RULE: CampaignOptions = CampaignOptions {
    hands: true,
    posts: true,
    careers: true,
    land: true,
    offices: true,
    ..CampaignOptions::GAME
};

fn world(options: CampaignOptions, months: u32) -> World {
    let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
    for _ in 0..months {
        world.advance();
    }
    world
}

/// The panel open on who runs what, in a ruled town that fishes.
fn open(world: &World) -> (View, usize) {
    let campaign = world.campaign().unwrap();
    let town = (0..world.town_count())
        .find(|&t| campaign.seat(t).is_some() && campaign.default_shares(t)[1] > 0)
        .unwrap();
    let mut view = View::new(Kind::Government, town);
    let sheet = view.sheet(world);
    assert!(sheet
        .buttons
        .contains(&("Quién lleva qué".into(), Action::Rule)));
    view.press(Action::Rule, &sheet);
    (view, town)
}

fn rows(sheet: &Sheet) -> Vec<(String, String, Action)> {
    let items = sheet.left.iter().chain(&sheet.right);
    items
        .filter_map(|item| match item {
            Item::Row {
                lead, text, action, ..
            } => Some((lead.clone(), text.clone(), *action)),
            _ => None,
        })
        .collect()
}

fn button(sheet: &Sheet, label: &str) -> Option<Action> {
    let found = sheet.buttons.iter().find(|(text, _)| text == label);
    found.map(|&(_, action)| action)
}

fn press(view: &mut View, world: &World, lead: &str) -> Sheet {
    let sheet = view.sheet(world);
    let row = rows(&sheet).into_iter().find(|(l, ..)| l == lead);
    view.press(row.unwrap_or_else(|| panic!("no {lead}")).2, &sheet);
    view.sheet(world)
}

#[test]
fn hands_are_counted_in_people() {
    let world = world(RULE, 6);
    let (view, town) = open(&world);
    let people = world.campaign().unwrap().hand_count(&world, town);
    let bars: Vec<(u32, u32)> = view
        .sheet(&world)
        .left
        .iter()
        .filter_map(|item| match item {
            Item::Meter { value, max, .. } => Some((*value, *max)),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 5);
    assert_eq!(bars.iter().map(|b| b.0).sum::<u32>(), people);
    assert!(bars.iter().all(|b| b.1 == people));
}

#[test]
fn the_draft_never_leaves_a_sum_other_than_a_thousand() {
    let world = world(RULE, 6);
    let (mut view, town) = open(&world);
    let mut moves = 0;
    // Push every way there is, long past every limit.
    for turn in 0..300 {
        let sheet = view.sheet(&world);
        let hands: Vec<Action> = rows(&sheet)
            .into_iter()
            .map(|row| row.2)
            .filter(|action| matches!(action, Action::Hands(_)))
            .collect();
        assert!(!hands.is_empty());
        for action in &hands {
            let Action::Hands(shares) = *action else {
                unreachable!()
            };
            assert_eq!(shares.iter().sum::<u32>(), 1_000);
            assert!(world.can_set_hands(town, shares).is_ok(), "{shares:?}");
        }
        view.press(hands[turn % 2 * (hands.len() - 1)], &sheet);
        moves += 1;
    }
    assert_eq!(moves, 300);
}

#[test]
fn the_cost_is_shown_before_ordering() {
    let mut world = world(RULE, 6);
    let (mut view, town) = open(&world);
    assert_eq!(
        button(&view.sheet(&world), "Ordenar"),
        None,
        "nothing to order yet"
    );
    let mut sheet = press(&mut view, &world, "+ Guardia");
    for _ in 0..3 {
        sheet = press(&mut view, &world, "+ Guardia");
    }
    let draft = view.rule.as_ref().unwrap().shares.unwrap();
    let campaign = world.campaign().unwrap();
    let (people, coins) = campaign.hire(&world, town, draft);
    let months = campaign.hand_months(town, draft);
    let words = sheet.words().join(" ");
    assert!(people > 0 && coins > 0 && months > 1);
    assert!(
        words.contains(&format!("{coins} monedas al mes")),
        "{words}"
    );
    assert!(words.contains(&format!("{months} meses")));
    let Some(Action::Run(order)) = button(&sheet, "Ordenar") else {
        panic!("no order")
    };
    assert_eq!(order, Command::Hands(town, draft));
    assert!(view.run(&mut world, order));
    assert_eq!(world.campaign().unwrap().hand_orders(town).targets, draft);
    assert_eq!(button(&view.sheet(&world), "Ordenar"), None);
}

#[test]
fn a_candidate_shows_no_numbers() {
    let mut world = world(RULE, 6);
    let (mut view, town) = open(&world);
    let sheet = view.sheet(&world);
    view.press(Action::Pick(Some(Post::Woods)), &sheet);
    let sheet = view.sheet(&world);
    let named: Vec<_> = rows(&sheet)
        .into_iter()
        .filter(|row| matches!(row.2, Action::Run(Command::Name(..))))
        .collect();
    assert!((1..=6).contains(&named.len()));
    for item in sheet.left.iter().chain(&sheet.right) {
        let text = match item {
            // The row leads with the name, whose lineage number is part of it everywhere.
            Item::Row { text, .. } => text.clone(),
            Item::Line(text, _) | Item::Heading(text) => text.clone(),
            _ => String::new(),
        };
        assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}");
    }
    let Action::Run(order) = named[0].2 else {
        unreachable!()
    };
    assert!(view.run(&mut world, order));
    let Command::Name(_, _, person) = order else {
        unreachable!()
    };
    assert_eq!(
        world
            .campaign()
            .unwrap()
            .holder(town, Post::Woods)
            .unwrap()
            .person,
        person
    );
    // Back on the table, and what they make of it takes a season to show.
    let words = view.sheet(&world).words().join("\n");
    assert!(words.contains(&world.person(person).name(person)));
    assert!(words.contains("aún no se nota"));
}

#[test]
fn a_post_is_taken_back_and_labour_forced_from_the_panel() {
    let mut world = world(RULE, 10);
    let (mut view, town) = open(&world);
    let sheet = view.sheet(&world);
    view.press(Action::Pick(Some(Post::Fields)), &sheet);
    let Some(Action::Run(order)) = button(&view.sheet(&world), "Retirar el cargo") else {
        panic!("rulers fill the fields first")
    };
    assert!(view.run(&mut world, order));
    assert!(world
        .campaign()
        .unwrap()
        .holder(town, Post::Fields)
        .is_none());
    for (label, forced) in [("Trabajo forzado", true), ("Volver a pagar", false)] {
        let Some(Action::Run(order)) = button(&view.sheet(&world), label) else {
            panic!("no {label}")
        };
        assert!(view.run(&mut world, order));
        assert_eq!(world.campaign().unwrap().hand_orders(town).forced, forced);
    }
}

/// A line holds about this many letters in the left and the right column, and a row's text fewer.
const LINE: [usize; 2] = [46, 34];
const TEXT: [usize; 2] = [26, 14];

/// How tall a column is, in pixels, from the heights the panel draws.
fn height(items: &[Item], side: usize) -> usize {
    let tall = |item: &Item| match item {
        Item::Row { text, .. } => 38 + 20 * (text.chars().count().saturating_sub(1) / TEXT[side]),
        Item::Line(text, _) => {
            assert!(text.chars().count() <= LINE[side], "{text}");
            26
        }
        _ => 26,
    };
    items.iter().map(tall).sum()
}

#[test]
fn the_page_leaves_room_for_its_buttons() {
    let world = world(RULE, 14);
    let (mut view, _) = open(&world);
    for town in 0..world.town_count() {
        view.tab = town;
        for post in std::iter::once(None).chain(Post::ALL.map(Some)) {
            view.rule.as_mut().unwrap().post = post;
            let sheet = view.sheet(&world);
            for (side, items) in [&sheet.left, &sheet.right].into_iter().enumerate() {
                let height = height(items, side);
                assert!(height <= 600, "{town} {post:?} {side}: {height}");
            }
        }
    }
}

#[test]
fn another_town_starts_a_clean_draft() {
    let world = world(RULE, 6);
    let (mut view, town) = open(&world);
    let sheet = press(&mut view, &world, "+ Obras");
    view.press(Action::Tab((town + 1) % world.town_count()), &sheet);
    let draft = view.rule.as_ref().unwrap();
    assert_eq!((draft.shares, draft.post), (None, None));
    assert_eq!(button(&view.sheet(&world), "Volver"), Some(Action::Rule));
}

#[test]
fn without_the_layer_the_panel_is_unchanged() {
    let options = CampaignOptions {
        hands: false,
        posts: false,
        holdings: false,
        goods: false,
        ..CampaignOptions::GAME
    };
    let plain = world(options, 6);
    let mut view = View::new(Kind::Government, 0);
    let sheet = view.sheet(&plain);
    assert_eq!(button(&sheet, "Quién lleva qué"), None);
    // Even a view left on the page by another game shows the government.
    view.press(Action::Rule, &sheet);
    assert_eq!(view.sheet(&plain), sheet);
}

#[test]
fn a_finished_game_offers_no_orders() {
    let mut world = world(RULE, 24);
    while !world.finished() {
        world.advance();
    }
    let held = |town| {
        Post::ALL
            .iter()
            .any(|&post| world.campaign().unwrap().holder(town, post).is_some())
    };
    assert!(
        (0..world.town_count()).any(held),
        "someone to take a post from"
    );
    for town in 0..world.town_count() {
        for post in std::iter::once(None).chain(Post::ALL.map(Some)) {
            let draft = Draft { shares: None, post };
            let Some(page) = sheet(&world, town, &draft) else {
                continue;
            };
            let orders = rows(&page).into_iter().map(|(.., action)| action);
            let orders = orders.chain(page.buttons.iter().map(|&(_, action)| action));
            let orders: Vec<Action> = orders.filter(|a| matches!(a, Action::Run(_))).collect();
            assert!(orders.is_empty(), "{town} {post:?}: {orders:?}");
        }
    }
}

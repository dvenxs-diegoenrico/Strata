use super::*;
use crate::{Kind, View};
use strata_sim::campaign::{CampaignOptions, Difficulty};

/// A prime adult followed from their birthday, with the page of the year open.
fn open() -> (World, usize, View) {
    let options = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    // On island 3 the one followed dies of pox before their birthday.
    let mut world = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, options);
    let id = world
        .residents(0)
        .find(|&id| world.person(id).born % 12 == 0 && (30..45).contains(&world.person(id).age(0)))
        .unwrap();
    world.follow(id).unwrap();
    let mut view = View::new(Kind::Life, 0);
    view.press(Action::Year, &Sheet::default());
    (world, id, view)
}

fn row(sheet: &Sheet, label: &str) -> Option<(Action, bool)> {
    sheet.left.iter().find_map(|item| match item {
        Item::Row {
            lead,
            action,
            selected,
            ..
        } if lead == label => Some((*action, *selected)),
        _ => None,
    })
}

fn button(sheet: &Sheet, label: &str) -> Action {
    let found = sheet.buttons.iter().find(|(text, _)| text == label);
    found
        .unwrap_or_else(|| panic!("{label}: {:?}", sheet.buttons))
        .1
}

fn says(sheet: &Sheet, text: &str) -> bool {
    sheet.words().iter().any(|word| word.contains(text))
}

#[test]
fn picks_count_down_the_days() {
    let (world, id, mut view) = open();
    let page = world.year_page(id).unwrap();
    let sheet = view.sheet(&world);
    let free = page.free_days;
    assert!(says(
        &sheet,
        &format!("días libres: {free} · quedan {free}")
    ));
    let (study, picked) = row(&sheet, "Estudiar").unwrap();
    assert!(!picked);
    view.press(study, &sheet);
    let sheet = view.sheet(&world);
    assert!(row(&sheet, "Estudiar").unwrap().1);
    assert!(says(&sheet, &format!("quedan {}", free - 70)));
    view.press(study, &sheet);
    let sheet = view.sheet(&world);
    assert!(!row(&sheet, "Estudiar").unwrap().1);
    assert!(says(&sheet, &format!("quedan {free}")));
    assert_eq!(world.year_page(id).unwrap(), page, "a pick is only a draft");
}

#[test]
fn a_blocked_leaning_cannot_be_pressed() {
    let (world, id, mut view) = open();
    let sheet = view.sheet(&world);
    // Nobody has a rival on the first day.
    assert!(row(&sheet, "Plantar cara a un rival").is_none());
    assert!(says(&sheet, "No tienes rivales."));
    // The days run out as they are picked.
    for label in ["Estudiar", "Rezar"] {
        let sheet = view.sheet(&world);
        view.press(row(&sheet, label).unwrap().0, &sheet);
    }
    let sheet = view.sheet(&world);
    let left = world.year_page(id).unwrap().free_days - 70 - 42;
    assert!(says(&sheet, &format!("quedan {left}")));
    assert!(row(&sheet, "Trabajar más").is_none() && says(&sheet, "No te quedan días."));
    assert!(
        row(&sheet, "Estudiar").is_some(),
        "a picked one can be dropped"
    );
}

#[test]
fn living_the_year_sends_only_changes() {
    let (mut world, id, mut view) = open();
    for label in ["Estudiar", "Rezar"] {
        let sheet = view.sheet(&world);
        view.press(row(&sheet, label).unwrap().0, &sheet);
    }
    let Action::Run(live) = button(&view.sheet(&world), "Vivir este año") else {
        panic!("not an order");
    };
    assert!(view.run(&mut world, live));
    assert!(!world.year_due(id));
    assert_eq!(view.draft, crate::life::Draft::default());
    let orders = |world: &World| strata_sim::replay::encode(world).len();
    let before = orders(&world);

    // Reopened in the year: drop one, add one, and only that is sent.
    for _ in 0..56 {
        world.advance_day();
    }
    view.press(Action::Year, &Sheet::default());
    for label in ["Rezar", "Descansar"] {
        let sheet = view.sheet(&world);
        view.press(row(&sheet, label).unwrap().0, &sheet);
    }
    let Action::Run(change) = button(&view.sheet(&world), "Seguir con este año") else {
        panic!("not an order");
    };
    assert!(view.run(&mut world, change));
    let chosen: Vec<_> = world
        .year_page(id)
        .unwrap()
        .options
        .into_iter()
        .filter(|option| option.chosen)
        .map(|option| option.label)
        .collect();
    assert_eq!(chosen, ["Estudiar", "Descansar"]);
    // An order takes nine bytes in a save.
    assert_eq!(orders(&world) - before, 2 * 9);
    assert!(
        !view.run(&mut world, Command::Year(id, u32::MAX)),
        "no room"
    );
    assert_eq!(orders(&world) - before, 2 * 9, "refused whole");
}

#[test]
fn weeks_that_no_longer_fit_are_not_given_back() {
    let (mut world, id, mut view) = open();
    let picks = |sheet: &Sheet, label| match row(sheet, label).unwrap().0 {
        Action::Lean(index) => 1 << index,
        other => panic!("{other:?}"),
    };
    let sheet = view.sheet(&world);
    let (study, pray) = (picks(&sheet, "Estudiar"), picks(&sheet, "Rezar"));
    assert!(view.run(&mut world, Command::Year(id, study)));
    // Every week is ordered, so none is for study, until three are left.
    while world.year_page(id).unwrap().turn_days > 21 {
        if world.campaign().unwrap().activity_due(id).is_none() {
            let rest = strata_sim::campaign::Activity::Rest;
            world.decide(id, rest).unwrap();
        }
        world.advance_day();
    }
    view.press(Action::Year, &Sheet::default());
    let sheet = view.sheet(&world);
    assert!(says(&sheet, "quedan 0"), "{:?}", sheet.words());
    view.press(row(&sheet, "Estudiar").unwrap().0, &sheet);
    let sheet = view.sheet(&world);
    assert!(says(&sheet, "quedan 21"), "{:?}", sheet.words());
    assert!(row(&sheet, "Rezar").is_none(), "six weeks do not fit");
    assert!(
        row(&sheet, "Estudiar").is_some(),
        "what is planned can stay"
    );

    let saved = strata_sim::replay::encode(&world);
    assert_eq!(Command::Year(id, pray).run(&mut world), Err(NO_DAYS));
    assert!(strata_sim::replay::encode(&world) == saved);
    assert!(world
        .year_page(id)
        .unwrap()
        .options
        .iter()
        .any(|o| o.chosen));
    assert!(Command::Year(id, 0).run(&mut world).is_ok());
    assert_eq!(world.year_page(id).unwrap().left_days, 21);
}

#[test]
fn the_character_can_be_left_to_decide() {
    let (mut world, id, mut view) = open();
    let name = world.person(id).name(id);
    let sheet = view.sheet(&world);
    view.press(row(&sheet, "Estudiar").unwrap().0, &sheet);
    let Action::Run(leave) = button(&view.sheet(&world), &format!("Que decida {name}")) else {
        panic!("not an order");
    };
    assert!(view.run(&mut world, leave));
    let page = world.year_page(id).unwrap();
    assert!(page.begun && page.options.iter().all(|option| !option.chosen));
}

#[test]
fn a_birthday_tells_the_year_before() {
    let (mut world, id, mut view) = open();
    world.begin_year(id).unwrap();
    while !world.year_due(id) {
        assert!(world.alive(id), "they died before their birthday");
        world.advance_day();
    }
    view.press(Action::Year, &Sheet::default());
    view.press(Action::Year, &Sheet::default());
    let sheet = view.sheet(&world);
    let age = world.person(id).age(world.month());
    assert_eq!(
        sheet.title,
        format!("{} cumple {age}", world.person(id).name(id))
    );
    let page = world.year_page(id).unwrap();
    assert!(!page.last_year.is_empty());
    let told = sheet.words().join(" ");
    for line in page.last_year {
        assert!(told.contains(&line), "{line}: {told}");
    }
}

#[test]
fn the_life_panel_is_unchanged_without_the_layer() {
    let (with, id, _) = open();
    // As a save from before the layer joined the game holds it.
    let old = CampaignOptions {
        choices: false,
        ..CampaignOptions::GAME
    };
    let mut without = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, old);
    without.follow(id).unwrap();
    let view = View::new(Kind::Life, 0);
    let (with, without) = (view.sheet(&with), view.sheet(&without));
    assert!(with.buttons.contains(&("Este año".into(), Action::Year)));
    // Childhood goes with the layer, and adds the homes where another life can begin.
    let planned =
        |action: &Action| matches!(action, Action::Year | Action::People | Action::Cradles);
    assert!(!without.buttons.iter().any(|(_, action)| planned(action)));
    let kept: Vec<_> = with
        .buttons
        .iter()
        .filter(|(_, action)| !planned(action))
        .collect();
    assert_eq!(kept, without.buttons.iter().collect::<Vec<_>>());
    assert_eq!((with.left, with.right), (without.left, without.right));
    // Even a view that asks for the page shows the life when there is none.
    let mut asking = View::new(Kind::Life, 0);
    asking.press(Action::Year, &Sheet::default());
    let mut plain = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, old);
    plain.follow(id).unwrap();
    assert_eq!(asking.sheet(&plain), view.sheet(&plain));
}

#[test]
fn a_turn_does_not_run_past_the_birthday() {
    let options = CampaignOptions {
        choices: true,
        // With the land and office careers somebody asks for this hand in marriage on that very day.
        land: false,
        offices: false,
        lore: false,
        // And a house for sale would be offered to them in the days the turn goes through.
        deals: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    for _ in 0..335 {
        world.advance_day();
    }
    // Whoever turns a year older tomorrow and whose weekly turn comes later.
    let id = world
        .residents(0)
        .find(|&id| {
            let person = world.person(id);
            person.born % 12 == 0
                && (20..60).contains(&person.age(world.month()))
                && (336 + 3) % 7 == id as u32 % 7
        })
        .unwrap();
    world.follow(id).unwrap();
    // The one day before the birthday leaves nothing to plan.
    assert!(!world.year_due(id));
    world
        .decide(id, strata_sim::campaign::Activity::Rest)
        .unwrap();
    let (_, due) = world.campaign().unwrap().activity_due(id).unwrap();
    assert!(due > 336, "{due}");
    let day = |world: &World| world.campaign().unwrap().day();
    let answer = Command::Turn(id).run(&mut world);
    assert_eq!(answer, Err("Antes hay algo que decidir."));
    assert_eq!(day(&world), 336);
    assert!(world.year_due(id));
    assert!(Command::Turn(id).run(&mut world).is_err());
    assert_eq!(day(&world), 336);
    world.begin_year(id).unwrap();
    assert!(Command::Turn(id).run(&mut world).is_ok());
    assert_eq!(day(&world), due);
}

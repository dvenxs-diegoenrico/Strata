use super::*;
use crate::{Kind, View};
use strata_sim::campaign::{CampaignOptions, Difficulty, Mercy, Roof};

fn start(holdings: bool, months: u32) -> World {
    let options = CampaignOptions {
        holdings,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    for _ in 0..months {
        world.advance();
    }
    world
}

/// A field somebody alive owns, with people at work on it, and its owner.
fn worked(world: &World) -> (usize, usize) {
    let campaign = world.campaign().unwrap();
    let all = campaign.holdings().iter().enumerate();
    all.filter(|(_, h)| h.kind == HoldingKind::Field && h.town == 0)
        .find_map(|(id, h)| match h.parts[0].owner {
            Owner::Person(owner)
                if world.person(owner).died.is_none()
                    && world.person(owner).age(world.month()) >= 16
                    && !campaign.workers_of(id).is_empty() =>
            {
                Some((id, owner))
            }
            _ => None,
        })
        .unwrap()
}

fn read(sheet: &Sheet) -> String {
    sheet.words().join("\n")
}

fn orders(sheet: &Sheet) -> usize {
    let runs = |action: &Action| matches!(action, Action::Run(_) | Action::Deed(Deed::Sell(_)));
    sheet.buttons.iter().filter(|(_, a)| runs(a)).count()
}

#[test]
fn the_sheet_says_who_works_it_and_what_it_leaves() {
    let world = start(true, 14);
    let campaign = world.campaign().unwrap();
    let (field, owner) = worked(&world);
    let text = read(&sheet(&world, field).unwrap());
    let worker = campaign.workers_of(field)[0];
    assert!(text.contains(&world.person(worker).name(worker)), "{text}");
    assert!(text.contains(&world.person(owner).name(owner)), "{text}");
    let month = campaign.holdings()[field].paid() / 12;
    assert!(text.contains(&format!("{month} moneda")), "{text}");
    assert!(text.contains(&campaign.price(field).to_string()), "{text}");
    assert!(text.contains(campaign.ground(campaign.holdings()[field].tile)));
}

#[test]
fn a_house_says_who_lives_in_it() {
    let world = start(true, 14);
    let campaign = world.campaign().unwrap();
    let mut homes = 0..campaign.holdings().len();
    let (house, home) = homes
        .find_map(|id| {
            let living = campaign.households_in(id);
            let home = *living.first()?;
            matches!(campaign.roof(home), Roof::Rented(_)).then_some((id, home))
        })
        .expect("somebody rents");
    let text = read(&sheet(&world, house).unwrap());
    let head = campaign.head_of(&world, home).unwrap();
    assert!(text.contains(&world.person(head).name(head)), "{text}");
    assert!(text.contains("alquil"), "{text}");
}

#[test]
fn others_property_has_no_owner_buttons() {
    let mut world = start(true, 14);
    let (field, owner) = worked(&world);
    assert_eq!(orders(&sheet(&world, field).unwrap()), 0, "nobody followed");
    world.follow(owner).unwrap();
    let mine = sheet(&world, field).unwrap();
    assert!(orders(&mine) >= 2, "{:?}", mine.buttons);
    let campaign = world.campaign().unwrap();
    let home = campaign.life(owner).unwrap().household;
    let other = (0..world.people().len())
        .find(|&id| {
            let person = world.person(id);
            person.died.is_none()
                && person.town == 0
                && person.age(world.month()) >= 16
                && campaign.life(id).unwrap().household != home
        })
        .unwrap();
    world.follow(other).unwrap();
    let theirs = sheet(&world, field).unwrap();
    let owns = |(_, action): &(String, Action)| {
        matches!(
            action,
            Action::Deed(Deed::Sell(_)) | Action::Run(Command::Rent(..) | Command::Arrears(..))
        )
    };
    assert!(!theirs.buttons.iter().any(owns));
    assert!(sheet(&world, usize::MAX).is_none());
}

#[test]
fn the_history_reads_in_order() {
    let world = start(true, 120);
    let campaign = world.campaign().unwrap();
    let all = campaign.holdings().iter().enumerate();
    let (id, holding) = all.max_by_key(|(_, h)| h.history.len()).unwrap();
    assert!(holding.history.len() >= 3);
    let text = read(&sheet(&world, id).unwrap()).replace('\n', " ");
    let mut from = 0;
    for &event in &holding.history {
        let told = &campaign.event(event).unwrap().text;
        let at = text[from..].find(told.as_str());
        from += at.unwrap_or_else(|| panic!("{told} after {from} in {text}")) + told.len();
    }
}

#[test]
fn the_estate_lists_what_is_theirs_and_opens_it() {
    let mut world = start(true, 14);
    let (field, owner) = worked(&world);
    world.follow(owner).unwrap();
    let life = View::new(Kind::Life, 0).sheet(&world);
    let door = (Action::Show(Kind::Holding), "Propiedad");
    assert!(life
        .buttons
        .iter()
        .any(|(t, a)| *a == door.0 && t == door.1));
    let mut view = View::new(Kind::Life, 0);
    view.press(door.0, &life);
    let page = view.sheet(&world);
    let opens = |item: &Item| matches!(item, Item::Row { action, .. } if *action == Action::Deed(Deed::One(field)));
    assert!(page.left.iter().any(opens));
    view.press(Action::Deed(Deed::One(field)), &page);
    let one = view.sheet(&world);
    assert_eq!(one, sheet(&world, field).unwrap());
    // Selling asks to whom first.
    view.press(Action::Deed(Deed::Sell(field)), &one);
    let buyers = world.campaign().unwrap().buyers(&world, field);
    let list = view.sheet(&world);
    let sells = |item: &Item| {
        matches!(
            item,
            Item::Row {
                action: Action::Run(Command::Sell(..)),
                ..
            }
        )
    };
    assert!(list.left.iter().filter(|item| sells(item)).count() <= buyers.len());
}

#[test]
fn orders_answer_and_change_the_world() {
    let mut world = start(true, 14);
    let (field, owner) = worked(&world);
    world.follow(owner).unwrap();
    let mut view = View::new(Kind::Holding, 0);
    view.deed = Deed::One(field);
    assert!(view.run(&mut world, Command::Rent(field, 300)));
    assert_eq!(
        world.campaign().unwrap().holdings()[field].rent_permille,
        300
    );
    assert!(!view.run(&mut world, Command::Arrears(field, Mercy::Forgive)));
    assert!(read(&view.sheet(&world)).contains("Nadie te debe"));
}

#[test]
fn a_piece_of_ground_lists_its_plots() {
    let world = start(true, 1);
    let campaign = world.campaign().unwrap();
    let (field, _) = worked(&world);
    let tile = campaign.holdings()[field].tile;
    let page = tile_sheet(&world, tile).unwrap();
    let opens = |item: &&Item| {
        matches!(
            item,
            Item::Row {
                action: Action::Deed(Deed::One(_)),
                ..
            }
        )
    };
    assert_eq!(
        page.left.iter().filter(opens).count(),
        campaign.plots_at(tile).len()
    );
    let sea = (0..campaign.terrain().tiles.len()).find(|&t| campaign.terrain().tiles[t].is_sea());
    assert!(tile_sheet(&world, sea.unwrap()).is_none());
}

#[test]
fn without_the_layer_nothing_is_added() {
    let mut world = start(false, 2);
    world.follow(0).unwrap();
    assert!(sheet(&world, 0).is_none() && tile_sheet(&world, 40).is_none());
    let life = View::new(Kind::Life, 0).sheet(&world);
    assert!(!life
        .buttons
        .iter()
        .any(|(_, a)| *a == Action::Show(Kind::Holding)));
    assert!(!read(&life).contains("Propiedad"));
}

/// The coin that is shown is the coin that came in.
#[test]
fn the_estate_counts_only_what_was_paid() {
    let world = start(true, 26);
    let campaign = world.campaign().unwrap();
    let own = |id: usize| {
        let standing = campaign.standing_of(id);
        standing == Some(strata_sim::campaign::Standing::Own) && world.person(id).died.is_none()
    };
    let person = (0..world.people().len()).find(|&id| {
        let field = campaign.field_of(id);
        own(id)
            && field.is_some_and(|f| campaign.holdings()[f].paid() < campaign.holdings()[f].year())
    });
    let person = person.expect("somebody works their own field");
    let home = campaign.life(person).unwrap().household;
    let year = campaign.property_year(home);
    let page = estate(&world, person).unwrap();
    assert!(
        page.subtitle.contains(&format!("este año {year:+} moneda")),
        "{}",
        page.subtitle
    );
    let field = campaign.field_of(person).unwrap();
    let month = campaign.holdings()[field].paid() / 12;
    assert!(read(&page).contains(&format!("{month} al mes")));
}

#[test]
fn a_towns_things_say_what_they_cost_and_to_whom() {
    let world = start(true, 240);
    let campaign = world.campaign().unwrap();
    let towns = |kind| {
        let mut all = campaign.holdings().iter();
        all.position(|h| h.kind == kind && !h.gone && matches!(h.parts[0].owner, Owner::Town(_)))
    };
    let field = towns(HoldingKind::Field).expect("somebody died without heirs");
    let text = read(&sheet(&world, field).unwrap());
    assert!(
        text.contains("Deja al pueblo") && !text.contains("nadie paga"),
        "{text}"
    );
    if let Some(house) = towns(HoldingKind::House) {
        let text = read(&sheet(&world, house).unwrap());
        assert!(text.contains("el pueblo no cobra"), "{text}");
    }
}

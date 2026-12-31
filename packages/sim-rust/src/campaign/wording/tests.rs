use super::*;
use crate::campaign::{CampaignOptions, Difficulty};
use crate::replay;

fn followed(seed: u32) -> (World, usize) {
    // These lives were chosen because a card comes back to them soon. Ties change whom they meet,
    // and so do owners for the land, named posts, the trades of the land and the town and daily bread.
    let options = CampaignOptions {
        holdings: false,
        posts: false,
        ties: false,
        survival: false,
        refuge: false,
        land: false,
        offices: false,
        lore: false,
        // Nor the rules of 2026-12-30: another history, where no card comes back in three years.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        daily_bread: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    let id = world
        .residents(0)
        .find(|&id| world.person(id).age(0) == 20)
        .unwrap();
    world.follow(id).unwrap();
    (world, id)
}

/// Three years answered by turns. `lost` leaves the chronicle without a word every night.
fn lived(seed: u32, lost: bool) -> (World, Vec<String>) {
    let (mut world, id) = followed(seed);
    let mut read = Vec::new();
    for _ in 0..3 * 336 {
        if !world.alive(id) {
            break;
        }
        while let Some(card) = world.moment(id) {
            read.push(card.situation.clone());
            let turn = read.len();
            let open = |option: &usize| card.options[*option].blocked.is_none();
            let mut options = (0..card.options.len()).map(|k| (k + turn) % card.options.len());
            let option = options.find(open);
            world.answer(id, option).unwrap();
        }
        if let Some(card) = world.card(id) {
            read.push(card.situation.clone());
            let mut options = 0..card.options.len();
            if let Some(option) = options.find(|&k| card.options[k].blocked.is_none()) {
                world.choose_card(id, option).unwrap();
            }
        }
        if world.year_due(id) {
            world.begin_year(id).unwrap();
        }
        if lost {
            let campaign = world.campaign.as_mut().unwrap();
            for event in campaign.events.iter_mut().rev().take(400) {
                event.text.clear();
            }
        }
        assert!(!world.waiting());
        world.advance_day();
    }
    (world, read)
}

#[test]
fn the_words_change_no_history_and_read_the_same_twice() {
    for seed in [3, 11] {
        let runs = [false, false, true].map(|lost| std::thread::spawn(move || lived(seed, lost)));
        let [one, two, mute] = runs.map(|run| run.join().unwrap());
        assert_eq!(one.1, two.1, "seed {seed}");
        assert_ne!(one.1, mute.1, "seed {seed}: the cards remember");
        let digest = |world: &World| replay::state_digest(world);
        assert_eq!(digest(&one.0), digest(&mute.0), "seed {seed}");
        for pair in one.1.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
        assert!(one.1.iter().all(|text| !text.contains(['{', '}'])));
        assert!(one.1.iter().all(|text| !text.contains("  ")));
    }
}

#[test]
fn a_card_that_comes_back_says_what_was_chosen_and_whether_it_is_the_same_illness() {
    let (mut world, id) = followed(5);
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[id].hunger = 0;
    let town = campaign.homes[campaign.lives[id].household].town;
    let fall_ill = |campaign: &mut Campaign| {
        let text = "enfermó".to_owned();
        let event = campaign.event_add(EventKind::Illness, Some(town), &[id], None, text);
        campaign.injure(id, campaign.day + 90, event);
    };
    fall_ill(campaign);
    let first = world.card(id).unwrap();
    assert!(
        first.situation.contains("una herida"),
        "{}",
        first.situation
    );
    assert!(!first.situation.contains("La última vez"));
    let rest = |card: &Card| {
        let mut labels = card.options.iter().map(|option| option.label);
        labels
            .position(|label| label == "Guardar cama en casa")
            .unwrap()
    };
    world.choose_card(id, rest(&first)).unwrap();
    let campaign = world.campaign.as_mut().unwrap();
    campaign.day += 20;
    let still = world.card(id).unwrap();
    assert!(still.situation.contains("20 días"), "{}", still.situation);
    let ending = "La última vez elegiste «guardar cama en casa».";
    assert!(still.situation.contains(ending), "{}", still.situation);
    // Another illness is not the same one.
    fall_ill(world.campaign.as_mut().unwrap());
    let other = world.card(id).unwrap();
    assert!(
        !other.situation.contains("sigue con"),
        "{}",
        other.situation
    );
    assert!(other.situation.contains(ending), "{}", other.situation);
    // Nor is hunger an illness.
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[id].condition = None;
    campaign.lives[id].hunger = 60;
    let hungry = world.card(id).unwrap();
    assert!(!hungry.situation.contains("La última vez"));
}

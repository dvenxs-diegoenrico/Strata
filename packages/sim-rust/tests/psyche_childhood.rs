//! The inner life of someone whose life is followed from the cradle: `psyche` and `childhood` in
//! one game.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MindPart};
use strata_sim::demo_world::World;
use strata_sim::replay::{self, Fidelity};

const DAYS: u32 = 336;

/// Lives on, leaving every question to character.
fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        if let Some(id) = world.campaign().unwrap().followed() {
            if world.year_due(id) {
                world.begin_year(id).unwrap();
            }
            while world.moment(id).is_some() {
                world.answer(id, None).unwrap();
            }
        }
        world.advance_day();
    }
}

#[test]
fn a_life_followed_from_birth_grows_a_mind_and_breaks_only_when_older() {
    let options = CampaignOptions {
        psyche: true,
        childhood: true,
        choices: true,
        surprises: true,
        promotions: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    // A mother can die before the birth, and the seat is empty again: then another home is waited for.
    while world.campaign().unwrap().followed().is_none() {
        while world.cradles(0).is_empty() {
            live(&mut world, 28);
        }
        let mother = world.cradles(0)[0].mother;
        world.expect(mother).unwrap();
        while world.expecting().is_some() {
            live(&mut world, 1);
        }
    }
    let child = world.campaign().unwrap().followed().unwrap();
    // Too young to have a character to tell: the page says so instead of naming any side of it.
    let campaign = world.campaign().unwrap();
    let page = campaign.mind_view(&world, child).unwrap();
    let told = campaign.mind_told(&world, child, &page);
    let character = told.iter().find(|said| said.part == MindPart::Character);
    assert!(!character.unwrap().text.is_empty() && page.character.is_empty());
    live(&mut world, 14 * DAYS);

    let campaign = world.campaign().unwrap();
    let mut crises = 0;
    let mut played = 0;
    let mut felt = 0;
    for event in campaign.events() {
        if campaign.crisis_told(&world, event.id).is_some() {
            let age = (event.day / 28) as i32 - world.person(event.actors[0]).born;
            assert!(age >= 13 * 12, "a crisis at {age} months: {}", event.text);
            crises += 1;
        }
        if event.kind == EventKind::Bond && event.text.contains("jugando") {
            played += 1;
            let of = |id: &usize| campaign.mind(*id).unwrap().memories.iter();
            let kept = event.actors.iter().flat_map(of);
            felt += u32::from(kept.into_iter().any(|memory| memory.event == event.id));
        }
    }
    assert!(crises > 0, "nobody broke");
    assert!(
        felt > 0,
        "{played} friendships by playing and none remembered"
    );
    let (back, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
}

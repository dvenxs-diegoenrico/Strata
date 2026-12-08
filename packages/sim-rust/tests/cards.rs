use strata_sim::campaign::{Difficulty, EventKind};
use strata_sim::demo_world::{Decree, World};
use strata_sim::replay;

/// Plays a drought year and answers the first few hunger cards that appear.
fn play(answer: bool) -> World {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Historical);
    world.decree(0, Decree::Drought).unwrap();
    let mut answered = 0;
    for _ in 0..200 {
        world.advance_day();
        if !answer || answered >= 12 {
            continue;
        }
        let candidates: Vec<_> = world
            .people()
            .filter(|&(id, person)| {
                person.town == 0 && person.died.is_none() && world.card(id).is_some()
            })
            .map(|(id, _)| id)
            .take(3)
            .collect();
        for id in candidates {
            let card = world.card(id).unwrap();
            // Rotate through the options so wages, loans and endurance all get exercised.
            let pick = (0..card.options.len())
                .map(|step| (answered + step) % card.options.len())
                .find(|&index| card.options[index].blocked.is_none())
                .unwrap();
            world.choose_card(id, pick).unwrap();
            answered += 1;
        }
    }
    world
}

#[test]
fn a_drought_offers_cards_and_answers_replay_exactly() {
    let world = play(true);
    let campaign = world.campaign().unwrap();
    let choices = campaign
        .events()
        .filter(|event| event.kind == EventKind::Choice)
        .count();
    assert!(
        choices >= 12,
        "the drought should have raised cards, got {choices}"
    );
    let texts: Vec<_> = campaign.events().map(|event| event.text.as_str()).collect();
    assert!(texts
        .iter()
        .any(|text| text.contains("Trabajar horas extra")));
    assert!(texts
        .iter()
        .any(|text| text.contains("prestó") || text.contains("negó el favor")));
    assert!(texts.iter().any(|text| text.contains("Aguantar")));
    let bytes = replay::encode(&world);
    assert_eq!(
        u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
        9,
        "answering a card needs the card ruleset"
    );
    let restored = replay::restore(&bytes).unwrap();
    let again = restored.campaign().unwrap();
    assert_eq!(again.total_coins(), campaign.total_coins());
    assert_eq!(
        again
            .events()
            .map(|event| event.text.clone())
            .collect::<Vec<_>>(),
        campaign
            .events()
            .map(|event| event.text.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(replay::encode(&restored), bytes);
    assert_eq!(restored.deaths(), world.deaths());
}

#[test]
fn games_without_choices_keep_their_old_save_version() {
    let world = play(false);
    let bytes = replay::encode(&world);
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 4);
    assert_eq!(replay::encode(&replay::restore(&bytes).unwrap()), bytes);
}

#[test]
fn money_is_conserved_through_a_year_of_cards() {
    let fresh = World::new_campaign(42, 1_100, Difficulty::Historical);
    let start = fresh.campaign().unwrap().total_coins();
    for answered in [false, true] {
        let world = play(answered);
        assert_eq!(
            world.campaign().unwrap().total_coins(),
            start,
            "cards must never mint or burn money (answered: {answered})"
        );
    }
}

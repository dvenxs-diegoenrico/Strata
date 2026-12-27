//! What only shows from inside: a year of illness, and whose dice a planned week throws.
use super::*;

fn scenario() -> (World, usize) {
    let options = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    let person = world
        .living
        .iter()
        .copied()
        .find(|&id| world.people[id].born % 12 == 0 && (30..40).contains(&world.people[id].age(0)))
        .expect("an adult born in the first month");
    world.follow(person).unwrap();
    (world, person)
}

const STUDY: usize = 2;
const PEOPLE: usize = 3;

#[test]
fn hunger_and_illness_take_the_week() {
    for ill in [true, false] {
        let (mut world, person) = scenario();
        world.lean(person, STUDY, true).unwrap();
        world.begin_year(person).unwrap();
        while world
            .campaign
            .as_ref()
            .unwrap()
            .year
            .as_ref()
            .unwrap()
            .begun
        {
            let life = &mut world.campaign.as_mut().unwrap().lives[person];
            if ill {
                life.condition = Some(Condition::Fever);
                life.illness_until = u32::MAX;
            } else {
                life.hunger = 20;
            }
            let year = world.campaign.as_ref().unwrap().year.as_ref().unwrap();
            assert_eq!(year.lived, [0; LEANINGS]);
            world.advance_day();
        }
        let page = world.year_page(person).unwrap();
        let said = |text: &str| page.last_year.iter().any(|line| line.contains(text));
        assert!(
            said("No hubo tiempo para «Estudiar»."),
            "{:?}",
            page.last_year
        );
        let why = ["semanas de hambre", "semanas de enfermedad"][usize::from(ill)];
        assert!(said(why), "{:?}", page.last_year);
    }
}

#[test]
fn a_planned_week_moves_nobody_elses_dice() {
    let (mut planned, person) = scenario();
    let (mut free, _) = scenario();
    planned.lean(person, PEOPLE, true).unwrap();
    planned.begin_year(person).unwrap();
    let lived = |world: &World| {
        world
            .campaign
            .as_ref()
            .unwrap()
            .year
            .as_ref()
            .unwrap()
            .lived
    };
    while lived(&planned) == [0; LEANINGS] {
        planned.advance_day();
        free.advance_day();
    }
    let decisions = |world: &World| {
        let states = world.rng.export_states();
        let stream = states.into_iter().find(|s| s.name == "campaign.decisions");
        stream.unwrap().state
    };
    assert_eq!(decisions(&planned), decisions(&free));
}

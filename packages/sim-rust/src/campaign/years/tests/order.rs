//! The whole year ordered at once: all of it is done, or nothing is.
use super::*;

const PRAY: usize = 5;

/// A year of study that illness ate until only three turns were left.
fn three_turns_left() -> (World, usize) {
    let (mut world, person) = turning_on(3);
    world.plan_year(person, 1 << STUDY).unwrap();
    for _ in 0..45 * DAYS_PER_WEEK {
        let life = &mut campaign_mut(&mut world).lives[person];
        life.condition = Some(Condition::Fever);
        life.illness_until = u32::MAX;
        world.advance_day();
    }
    (world, person)
}

#[test]
fn only_the_turns_to_come_can_be_given_away() {
    let (mut world, person) = three_turns_left();
    let page = world.year_page(person).unwrap();
    assert_eq!((page.left_days, page.turn_days), (0, 21));
    assert_eq!(page.options[STUDY].ahead, 70);
    assert_eq!(page.days_left(1 << STUDY), Some(0), "what is planned stays");
    assert_eq!(page.days_left(0), Some(21));
    assert_eq!(page.days_left(1 << PRAY), None);

    let before = (page, replay::encode(&world));
    assert_eq!(world.plan_year(person, 1 << PRAY), Err(NO_DAYS));
    let now = (world.year_page(person).unwrap(), replay::encode(&world));
    assert!(
        now == before,
        "a refusal leaves the plan and the save alone"
    );

    world.plan_year(person, 0).unwrap();
    assert_eq!(world.year_page(person).unwrap().left_days, 21);
}

#[test]
fn an_order_without_room_in_the_save_is_refused_whole() {
    let (mut world, person) = turning_on(3);
    let full = Input::Begin { tick: 0, person };
    let limit = Err("Se alcanzó el límite de órdenes de la partida.");
    // Two leanings and the beginning are three orders.
    let picks = 1 << STUDY | 1 << PRAY;
    campaign_mut(&mut world).inputs.resize(MAX_INPUTS - 2, full);
    let before = world.year_page(person).unwrap();
    assert_eq!(world.plan_year(person, picks), limit);
    assert_eq!(world.year_page(person).unwrap(), before);
    assert_eq!(campaign(&world).inputs.len(), MAX_INPUTS - 2);
    campaign_mut(&mut world).inputs.pop();
    world.plan_year(person, picks).unwrap();
    // Going on with the same year orders nothing, so it needs no room.
    world.plan_year(person, picks).unwrap();
    assert_eq!(campaign(&world).inputs.len(), MAX_INPUTS);
}

#[test]
fn a_healer_loses_no_wage_on_a_week_off() {
    let (mut world, person) = turning_on(3);
    for healer in [false, true] {
        campaign_mut(&mut world).lives[person].practitioner = healer;
        let page = world.year_page(person).unwrap();
        let unpaid = |option: &&LeaningOption| option.costs.contains(&*rules().no_wage);
        assert_eq!(page.options.iter().find(unpaid).is_some(), !healer);
    }
}

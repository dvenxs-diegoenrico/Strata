//! An evening that waits for the followed life's answer (`psyche_evening`): what the town did that day,
//! a table or a day of remembrance, is judged once and as on any other day, however the wait ends.
use super::super::super::customs::Asked;
use super::table_case::{Case, NO};
use super::*;

/// Everything there is to feel or to think, by who feels it.
fn minds(world: &World) -> Vec<(Mind, Vec<(usize, i8)>)> {
    let campaign = world.campaign().unwrap();
    let lives = campaign.lives.iter();
    let minds = campaign.psyche.minds.iter().cloned();
    minds.zip(lives.map(|life| life.opinions.clone())).collect()
}

/// Ends this day three ways (with nothing to answer, answering, and leaving it to the next dawn), and
/// they are the same. `who` is asked something about a table, and says no.
fn ends_alike(mut world: World, who: usize, ask: Asked) {
    let campaign_ = campaign(&mut world);
    campaign_.followed = Some(who);
    let (events, before) = (campaign_.events.len(), minds(&world));
    let mut plain = world.clone();
    with(&mut plain, |campaign, world| campaign.psyche_evening(world));
    assert!(plain.campaign().unwrap().psyche_judged());
    let felt = minds(&plain);
    assert!(felt != before, "somebody feels it");

    with(&mut world, |campaign, world| {
        campaign.custom_arises(world, who, NO, ask);
        campaign.psyche_evening(world);
    });
    assert!(world.moment(who).is_some());
    assert!(!world.campaign().unwrap().psyche_judged());
    assert!(minds(&world) == before, "nobody feels it yet");
    // Kept for when it is judged: which day it is, and what already moved an opinion.
    let kept = |world: &World| {
        let psyche = &world.campaign().unwrap().psyche;
        (psyche.days.len(), psyche.opined.len())
    };
    let waits = kept(&world);

    let mut silent = world.clone();
    world.answer(who, Some(NO)).unwrap();
    with(&mut silent, |campaign, world| campaign.psyche_dawn(world));
    for mut world in [world, silent] {
        assert!(world.campaign().unwrap().psyche_judged());
        assert!(minds(&world) == felt, "as on any other day");
        assert_eq!(kept(&world), (0, 0), "from {waits:?}, and only for a day");
        assert!(world.campaign().unwrap().events.len() >= events);
        // Neither the dawn after an answer nor a second one judges it again.
        with(&mut world, |campaign, world| campaign.psyche_dawn(world));
        assert!(minds(&world) == felt, "once");
    }
}

#[test]
fn a_table_laid_on_an_evening_that_waits_is_felt_once() {
    let mut case = Case::kept(&[2]);
    let (eats, who) = (case.adults[3], case.adults[5]);
    case.hungry(&[eats]);
    case.comes();
    let opined = &case.campaign().psyche.opined;
    assert!(!opined.is_empty(), "the table has moved what they think");
    // Whether their home helps to pay for it too.
    let event = case.custom().event;
    ends_alike(case.world, who, Asked::Join { event });
}

#[test]
fn a_day_of_remembrance_on_an_evening_that_waits_is_felt_once() {
    let mut case = super::anniversary::case();
    let [lost, lived, parent, who] = case.here[..4] else {
        unreachable!()
    };
    let hunger = tell(&mut case.world, EventKind::Hunger, 0, &[lived]);
    day_ends(&mut case.world);
    campaign(&mut case.world).psyche_forget(&case.here);
    let event = case.event;
    case.hold(&[
        (lost, super::anniversary::lived(event, true)),
        (lived, super::anniversary::lived(event, false)),
        (parent, super::anniversary::lived(event, false)),
    ]);
    case.comes(1);
    assert!(!case.world.campaign().unwrap().psyche.days.is_empty());
    let ask = Asked::Begin {
        kind: CustomKind::LastLoaves,
        cause: hunger,
        otherwise: None,
    };
    ends_alike(case.world, who, ask);
}

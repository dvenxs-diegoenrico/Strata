//! Greed and prudence, on the settled island of the credit tests.
use super::super::tests::{needy, pair, pin, settled};
use super::super::Lender;
use super::*;

/// A hungry home and a rich one beside it, the only one with coin to lend, with the layer on.
fn island(stage: &str) -> (Campaign, usize, usize) {
    let (_, campaign, poor, rich) = island_with_world(stage);
    (campaign, poor, rich)
}

fn island_with_world(stage: &str) -> (World, Campaign, usize, usize) {
    let (world, mut campaign) = settled();
    campaign.temper_turn_on();
    campaign.lending.lessons.clear();
    campaign.lending.failures.clear();
    pin(&mut campaign, stage);
    let (poor, rich) = pair(&campaign);
    for home in campaign.active_homes.clone() {
        if home != poor && home != rich {
            campaign.homes[home].coins = 0;
        }
    }
    needy(&mut campaign, poor);
    campaign.homes[rich].coins = 5_000_000;
    // Nobody is kin, nobody is known, everyone is as calm and fair as most.
    let strangers = campaign.lives.len();
    for (i, home) in [poor, rich].into_iter().enumerate() {
        for id in campaign.homes[home].members.clone() {
            campaign.lives[id].house = strangers + i;
            campaign.lives[id].opinions.clear();
            campaign.lives[id].values = [50; 10];
            campaign.lives[id].traits = [50; 7];
        }
    }
    campaign.markets[0].grain = campaign.lending.residents[0] * GRAIN_PER_DAY * 400;
    campaign.posito[0] = 0;
    campaign.lending.ranked = None;
    (world, campaign, poor, rich)
}

fn make_greedy(campaign: &mut Campaign, home: usize) {
    let head = campaign.head(home).unwrap();
    let life = &mut campaign.lives[head];
    (life.values[WEALTH], life.values[FAIRNESS]) = (80, 20);
    life.traits[AGREEABLE] = 15;
}

fn opinion(campaign: &Campaign, of: usize, about: usize) -> i8 {
    let (of, about) = (campaign.head(of).unwrap(), campaign.head(about).unwrap());
    let known = &campaign.lives[of].opinions;
    known.iter().find(|(id, _)| *id == about).map_or(0, |o| o.1)
}

#[test]
fn the_fair_lend_bread_free_and_are_thanked() {
    let (mut campaign, poor, rich) = island("contract");
    campaign.borrow_for_bread(poor);
    let loan = campaign.loans()[0];
    assert_eq!(loan.lender, Lender::Home(rich));
    assert_eq!(loan.owed, loan.principal);
    assert_eq!(opinion(&campaign, poor, rich), rules().thanks);
    assert_eq!(campaign.lending_manner(rich), Some(Manner::Fair));
}

#[test]
fn the_greedy_take_interest_and_are_resented() {
    let (mut campaign, poor, rich) = island("contract");
    make_greedy(&mut campaign, rich);
    let total = campaign.total_coins();
    campaign.borrow_for_bread(poor);
    let loan = campaign.loans()[0];
    assert_eq!(loan.lender, Lender::Home(rich));
    let most = loan.principal * rules().usury_max / 1_000;
    assert!(loan.owed > loan.principal && loan.owed <= loan.principal + most);
    assert_eq!(opinion(&campaign, poor, rich), -rules().resentment);
    assert_eq!(campaign.lending_manner(rich), Some(Manner::Greedy));
    let totals = campaign.credit_totals();
    assert_eq!((totals.usury_loans, totals.usury_lent), (1, loan.principal));
    assert_eq!(campaign.total_coins(), total);
}

#[test]
fn where_a_debt_is_a_word_the_greedy_lend_to_kin_alone() {
    let (mut campaign, poor, rich) = island("favor");
    make_greedy(&mut campaign, rich);
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty());
    let (asks, has) = (campaign.head(poor).unwrap(), campaign.head(rich).unwrap());
    campaign.lives[has].house = campaign.lives[asks].house;
    campaign.borrow_for_bread(poor);
    let loan = campaign.loans()[0];
    assert_eq!(
        (loan.lender, loan.owed),
        (Lender::Home(rich), loan.principal)
    );
}

#[test]
fn nobody_lends_bread_to_whom_they_loathe() {
    let (mut campaign, poor, rich) = island("contract");
    let (asks, has) = (campaign.head(poor).unwrap(), campaign.head(rich).unwrap());
    campaign.lives[has].opinions = vec![(asks, rules().grudge_at)];
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty());
    campaign.lives[has].opinions = vec![(asks, rules().grudge_at + 1)];
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans().len(), 1);
}

#[test]
fn a_low_granary_is_not_lent_against() {
    let (mut campaign, poor, _) = island("contract");
    let least = campaign.lending.residents[0] * GRAIN_PER_DAY * rules().guard_days;
    campaign.markets[0].grain = least - 1;
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.credit_totals().guarded_days, 1);
    campaign.markets[0].grain = least;
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans().len(), 1);
}

#[test]
fn the_proud_wait_unless_a_child_is_hungry() {
    let (mut campaign, poor, _) = island("contract");
    let members = campaign.homes[poor].members.clone();
    let grown = campaign.day as i32 - 30 * DAYS_PER_YEAR as i32;
    for &id in &members {
        campaign.lives[id].hunger = 9;
        campaign.lives[id].born_day = grown;
    }
    let head = campaign.head(poor).unwrap();
    campaign.lives[head].values[STATUS] = 80;
    campaign.lives[head].traits[NERVOUS] = 85;
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.credit_totals().proud_days, 1);
    // Hungrier, pride gives way; and at once for a child.
    let mut later = campaign.asks_at(poor, 9);
    assert!(later > 9 && u64::from(later) <= 9 + rules().shame_max);
    campaign.lives[members[1]].born_day = campaign.day as i32 - 5 * DAYS_PER_YEAR as i32;
    later = campaign.asks_at(poor, 9);
    assert_eq!(later, 9);
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans().len(), 1);
}

#[test]
fn the_patient_ask_for_less() {
    let (mut campaign, poor, _) = island("contract");
    let head = campaign.head(poor).unwrap();
    let mut days = |patience: u8| {
        campaign.lives[head].traits[PATIENT] = patience;
        campaign.asks_days(poor, 7)
    };
    assert_eq!((days(80), days(50), days(20)), (4, 7, 10));
}

/// The loan of an island after it came due with nothing to pay it.
fn due(campaign: &mut Campaign, world: &mut World, poor: usize) {
    campaign.lending.loans[0].due = campaign.day;
    campaign.homes[poor].coins = 0;
    campaign.monthly_credit(world);
}

#[test]
fn a_kind_creditor_gives_more_time_but_only_once() {
    let (mut world, mut campaign, poor, _) = island_with_world("contract");
    campaign.borrow_for_bread(poor);
    due(&mut campaign, &mut world, poor);
    let loan = campaign.loans()[0];
    assert!(loan.forborne && loan.defaulted.is_none() && loan.due > campaign.day);
    assert_eq!(campaign.credit_totals().forborne, 1);
    due(&mut campaign, &mut world, poor);
    assert!(campaign.loans()[0].defaulted.is_some());
}

#[test]
fn the_greedy_give_no_time_and_leave_less_bread() {
    let (mut world, mut campaign, poor, rich) = island_with_world("contract");
    make_greedy(&mut campaign, rich);
    let greedy = campaign.leaves_days(Lender::Home(rich), 14);
    assert_eq!(greedy, rules().greedy_leaves_days);
    assert_eq!(campaign.leaves_days(Lender::Treasury(0), 14), 14);
    campaign.borrow_for_bread(poor);
    due(&mut campaign, &mut world, poor);
    assert!(campaign.loans()[0].defaulted.is_some());
}

#[test]
fn a_bad_debt_hardens_and_free_bread_softens_and_both_wear_off() {
    let (mut world, mut campaign, poor, rich) = island_with_world("contract");
    let (asks, has) = (campaign.head(poor).unwrap(), campaign.head(rich).unwrap());
    let before = (campaign.greed(asks), campaign.greed(has));
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.greed(asks), before.0 - rules().softened as u64);
    campaign.lending.loans[0].forborne = true;
    due(&mut campaign, &mut world, poor);
    assert!(campaign.greed(has) > before.1);
    for _ in 0..rules().lesson_max {
        campaign.temper_month();
    }
    assert_eq!((campaign.greed(asks), campaign.greed(has)), before);
}

#[test]
fn a_generous_neighbour_feeds_who_has_no_wage_to_pledge() {
    let (_, mut campaign, poor, rich) = island_with_world("contract");
    let head = campaign.head(rich).unwrap();
    campaign.lives[head].values[FAIRNESS] = 90;
    campaign.lives[head].traits[AGREEABLE] = 90;
    campaign.lending.earned_last[poor] = 0;
    campaign.lending.earned[poor] = 0;
    let (total, day) = (campaign.total_coins(), campaign.bread_cost(poor));
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.homes[poor].coins, day * rules().gift_days);
    assert_eq!(campaign.credit_totals().gifts, 1);
    assert_eq!(campaign.total_coins(), total);
    assert_eq!(opinion(&campaign, poor, rich), rules().thanks);
    // The greedy give nothing.
    let (_, mut campaign, poor, rich) = island_with_world("contract");
    make_greedy(&mut campaign, rich);
    campaign.lending.earned_last[poor] = 0;
    campaign.lending.earned[poor] = 0;
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.homes[poor].coins, 0);
}

#[test]
fn who_failed_before_pays_the_greedy_more_until_they_repay() {
    let (_, mut campaign, poor, rich) = island_with_world("contract");
    make_greedy(&mut campaign, rich);
    // Greedy, but not so much that the most they may ask hides the difference.
    let head = campaign.head(rich).unwrap();
    campaign.lives[head].values = [60; 10];
    campaign.lives[head].values[FAIRNESS] = 40;
    campaign.lives[head].traits[AGREEABLE] = 45;
    let clean = campaign.usury(rich, poor, false);
    campaign.note_failure(poor);
    assert_eq!(
        campaign.usury(rich, poor, false),
        clean + rules().risk_per_failure
    );
    campaign.note_repaid(poor);
    assert_eq!(campaign.usury(rich, poor, false), clean);
}

#[test]
fn usury_costs_a_name_in_town() {
    let (_, mut campaign, poor, rich) = island_with_world("contract");
    make_greedy(&mut campaign, rich);
    let head = campaign.head(rich).unwrap();
    let before = campaign.standing(head)[1];
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.standing(head)[1], before - rules().usury_standing);
}

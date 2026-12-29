use super::super::homes::tests::{let_house, start, with};
use super::*;
use crate::demo_world::World;

/// Values: wealth, .., faith, .., fairness. Traits: agreeable is the fourth, patience the seventh.
fn like(campaign: &mut Campaign, owner: usize, greed: u8, patience: u8) {
    let life = &mut campaign.lives[owner];
    // Neither fair enough to forgive at three months nor greedy enough to put out then.
    (life.values[0], life.values[6]) = (greed, 100 - greed);
    (life.traits[3], life.traits[6]) = (100 - greed, patience);
    life.values[3] = 0;
}

/// A tenant who never pays, and whether the owner waits on after this many months.
fn owes(greed: u8, patience: u8, months: u32) -> (World, usize, usize, usize) {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    with(&mut world, |campaign, world| {
        campaign.landlords_turn_on();
        campaign.holdings.all[house].rent = 10;
        like(campaign, owner, greed, patience);
        let theirs = campaign.lives[owner].household;
        campaign.homes[theirs].coins = 1_000_000;
        pass(campaign, world, tenant, house, months);
    });
    (world, tenant, owner, house)
}

fn pass(campaign: &mut Campaign, world: &World, tenant: usize, house: usize, months: u32) {
    for _ in 0..months {
        campaign.homes[tenant].coins = 0;
        campaign.pay_rent(world, tenant, house);
    }
}

#[test]
fn each_owner_ends_a_very_old_debt_in_their_own_way() {
    for (greed, stays, left, ended) in [
        (36, true, 0, [1, 0, 0]),
        (48, true, 30, [0, 1, 0]),
        (62, false, 0, [0, 0, 1]),
    ] {
        let (mut world, tenant, _, house) = owes(greed, 50, 11);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.owed(tenant), 110, "greed {greed}: waited so far");
        assert_eq!(campaign.old_debts_ended(), [0; 3]);
        with(&mut world, |campaign, world| {
            pass(campaign, world, tenant, house, 1);
            assert_eq!(campaign.old_debts_ended(), ended, "greed {greed}");
            assert_eq!(campaign.owed(tenant), left, "greed {greed}");
            assert_eq!(campaign.roof(tenant) == Roof::Rented(house), stays);
            let told = &campaign.events().next_back().unwrap().text;
            assert!(!told.contains('{') && told.contains("12 meses"), "{told}");
        });
    }
}

#[test]
fn the_patient_wait_longer_and_the_impatient_less() {
    for (patience, months) in [(20, 8), (50, 12), (80, 24)] {
        let (mut world, tenant, owner, house) = owes(48, patience, months - 1);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.waits_for_rents(owner), u64::from(months));
        assert_eq!(campaign.old_debts_ended(), [0; 3], "patience {patience}");
        with(&mut world, |campaign, world| {
            pass(campaign, world, tenant, house, 1);
            assert_eq!(campaign.old_debts_ended(), [0, 1, 0]);
        });
    }
}

/// The same person, with another life behind.
#[test]
fn what_an_owner_has_lived_changes_how_they_end_it() {
    let (mut world, _, owner, _) = owes(50, 50, 0);
    with(&mut world, |campaign, _| {
        assert_eq!(campaign.ending_by(owner, None), Ending::Settles);
        campaign.live_rents(owner, ways().lost);
        campaign.live_rents(owner, ways().lost);
        assert_eq!(campaign.ending_by(owner, None), Ending::PutsOut);
        campaign.holdings.landlords.lived.clear();
        campaign.live_rents(owner, ways().put_out);
        assert_eq!(campaign.ending_by(owner, None), Ending::WritesOff);
        // It never makes another person of them, and it wears off.
        for _ in 0..10 {
            campaign.live_rents(owner, ways().put_out);
        }
        assert_eq!(campaign.lived_with_rents(owner), -ways().lived_max);
        for month in 0..ways().lived_max as u32 * ways().fade_months {
            campaign.day = month * DAYS_PER_MONTH;
            campaign.landlords_month();
        }
        assert_eq!(campaign.lived_with_rents(owner), 0);
    });
}

#[test]
fn an_owner_treats_a_friend_and_a_rival_differently() {
    for (greed, opinion, ending) in [(45, 30, Ending::WritesOff), (55, -30, Ending::PutsOut)] {
        let (mut world, tenant, owner, _) = owes(greed, 50, 0);
        with(&mut world, |campaign, world| {
            let debtor = campaign.head_of(world, tenant);
            assert_eq!(campaign.ending_by(owner, debtor), Ending::Settles);
            campaign.move_opinion(owner, debtor.unwrap(), opinion);
            assert_eq!(campaign.ending_by(owner, debtor), ending);
        });
    }
}

#[test]
fn both_sides_keep_what_happened() {
    // Put out: the family will remember it when it owns a house.
    let (mut world, tenant, owner, house) = owes(62, 50, 12);
    let head = with(&mut world, |campaign, world| {
        campaign.head_of(world, tenant)
    });
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.lived_with_rents(head.unwrap()), ways().put_out);
    assert_eq!(campaign.lived_with_rents(owner), ways().lost);
    assert_ne!(campaign.roof(tenant), Roof::Rented(house));
    // Paid after months: the owner trusts more.
    let (mut world, tenant, owner, house) = owes(48, 50, 4);
    with(&mut world, |campaign, world| {
        campaign.homes[tenant].coins = 1_000_000;
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.owed(tenant), 0);
        assert_eq!(campaign.lived_with_rents(owner), ways().repaid);
    });
}

#[test]
fn without_the_layer_an_owner_waits_as_before() {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    with(&mut world, |campaign, world| {
        campaign.holdings.landlords = Landlords::default();
        campaign.holdings.all[house].rent = 10;
        like(campaign, owner, 48, 50);
        let theirs = campaign.lives[owner].household;
        campaign.homes[theirs].coins = 1_000_000;
        pass(campaign, world, tenant, house, 60);
        assert_eq!(campaign.owed(tenant), 600);
        assert!(campaign.holdings.landlords.lived.is_empty());
    });
}

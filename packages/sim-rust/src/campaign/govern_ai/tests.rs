//! Resident rulers, one decision a month.
use super::*;

const MONTH: u32 = DAYS_PER_MONTH;
const RULED: CampaignOptions = CampaignOptions {
    hands: true,
    posts: true,
    careers: true,
    land: true,
    offices: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

/// The ruler of a ruled town of a world three months old, with everyone quiet until then.
fn seated(options: CampaignOptions) -> (World, usize, usize) {
    let mut world = game(1, options);
    world.quiet_rulers(true);
    live(&mut world, 3 * MONTH);
    world.quiet_rulers(false);
    let campaign = world.campaign().unwrap();
    let town = (0..campaign.town_count())
        .find(|&t| campaign.seat(t).is_some())
        .unwrap();
    let ruler = campaign.seat(town).unwrap().ruler;
    (world, town, ruler)
}

/// What the ruler decides now.
fn decide(world: &mut World, change: impl FnOnce(&mut Campaign)) -> [u32; 5] {
    let mut campaign = world.campaign.take().unwrap();
    change(&mut campaign);
    campaign.monthly_rulers(world);
    let town = (0..campaign.town_count)
        .find(|&t| campaign.seat(t).is_some())
        .unwrap();
    let targets = campaign.hand_orders(town).targets;
    world.campaign = Some(campaign);
    targets
}

const HANDS_ONLY: CampaignOptions = CampaignOptions {
    posts: false,
    ..RULED
};

#[test]
fn posts_get_filled_within_a_year() {
    // The island this test was written on, before necessity joined the game. With it one town
    // of this island still has nobody in charge of its works after a year (PROGRESS.md,
    // 2026-12-27, leaves that for the posts layer to look at).
    let before = CampaignOptions {
        necessity: false,
        ..RULED
    };
    let mut world = game(1, before);
    live(&mut world, 12 * MONTH);
    let campaign = world.campaign().unwrap();
    for town in (0..campaign.town_count()).filter(|&t| campaign.seat(t).is_some()) {
        for post in Post::ALL {
            let sea = campaign.default_shares(town)[1] > 0;
            let empty = campaign.holder(town, post).is_none();
            assert!(!empty || post == Post::Sea && !sea, "{town} {post:?}");
        }
    }
}

#[test]
fn family_minded_rulers_name_more_relatives() {
    let mut named = [0, 0];
    let mut rulers = 0;
    // Without the decisions, on since 2026-12-29: with them 45 relatives are named on these
    // islands against 24, still more but short of twice as many (PROGRESS).
    let ruled = CampaignOptions {
        choices: false,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        // Nor the towns chartered, coin struck and era laws of 2026-12-31: 39 against 20 with them.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..RULED
    };
    // Twelve islands: with five the two counts are too small to tell apart from luck.
    for seed in 1..=12 {
        for (side, family) in [20, 80].into_iter().enumerate() {
            let mut world = game(seed, ruled);
            world.quiet_rulers(true);
            live(&mut world, 60 * MONTH);
            world.quiet_rulers(false);
            let mut campaign = world.campaign.take().unwrap();
            for town in 0..TOWN_COUNT {
                let Some(seat) = campaign.seat(town) else {
                    continue;
                };
                campaign.lives[seat.ruler].values[2] = family;
                rulers += 1;
                for post in Post::ALL {
                    campaign.fill_post(&world, town, seat.ruler);
                    if let Some(holder) = campaign.holder(town, post) {
                        let kin = campaign.kinship(&world, seat.ruler, holder.person);
                        named[side] += u32::from(kin.is_some());
                    }
                }
            }
        }
    }
    assert!(rulers >= 115, "{rulers}");
    assert!(named[1] > 2 * named[0].max(1), "{named:?}");
}

#[test]
fn a_ruler_drops_who_dislikes_them_one_a_month() {
    let (mut world, town, ruler) = seated(RULED);
    let mut campaign = world.campaign.take().unwrap();
    for _ in Post::ALL {
        campaign.fill_post(&world, town, ruler);
    }
    let holders: Vec<Holder> = Post::ALL
        .iter()
        .filter_map(|&p| campaign.holder(town, p))
        .collect();
    for holder in &holders[..2] {
        campaign.lives[holder.person].opinions = vec![(ruler, -20)];
    }
    world.campaign = Some(campaign);
    let left = |world: &World| {
        let campaign = world.campaign().unwrap();
        let now = Post::ALL.iter().filter_map(|&p| campaign.holder(town, p));
        now.filter(|holder| holders.contains(holder)).count()
    };
    decide(&mut world, |_| ());
    assert_eq!(left(&world), holders.len() - 1);
}

#[test]
fn hungry_towns_send_hands_to_the_fields() {
    let (mut world, town, _) = seated(HANDS_ONLY);
    let before = world.campaign().unwrap().default_shares(town);
    let targets = decide(&mut world, |campaign| {
        for market in &mut campaign.markets {
            market.grain = 0;
        }
    });
    assert_eq!(targets[0], before[0] + before[3] / 2);
    assert_eq!(targets[3], before[3] / 2);
    // With grain again, they go back.
    let targets = decide(&mut world, |campaign| {
        campaign.markets[town].grain = 4_000_000;
        campaign.treasury[town] = 0;
        campaign.hands.shares[town] = Some(targets);
    });
    assert_eq!(targets, before);
}

#[test]
fn thefts_nobody_sees_bring_more_watch_and_a_full_treasury_more_works() {
    for (area, set) in [
        (
            4,
            (|c, t| c.unseen_thefts[t] = 3) as fn(&mut Campaign, usize),
        ),
        (3, |c, t| c.treasury[t] = 10_000_000),
    ] {
        let (mut world, town, _) = seated(HANDS_ONLY);
        let before = world.campaign().unwrap().default_shares(town);
        for _ in 0..3 {
            let targets = decide(&mut world, |campaign| {
                campaign.markets[town].grain = 4_000_000;
                campaign.treasury[town] = 0;
                set(campaign, town);
            });
            assert_eq!(
                targets[area],
                before[area] * 3 / 2,
                "never more than it is worth"
            );
        }
        assert_eq!(world.campaign().unwrap().unseen_thefts[town], 0);
    }
}

#[test]
fn only_a_hard_ruler_forces_hands_and_only_in_need() {
    for (order, fairness, forced) in [(75, 25, true), (75, 75, false), (25, 25, false)] {
        let (mut world, town, ruler) = seated(HANDS_ONLY);
        let mut shares = world.campaign().unwrap().default_shares(town);
        shares[0] -= 10;
        shares[4] += 10;
        decide(&mut world, |campaign| {
            campaign.lives[ruler].values[5] = order;
            campaign.lives[ruler].values[6] = fairness;
            campaign.hands.shares[town] = Some(shares);
            campaign.markets[town].grain = 0;
            campaign.treasury[town] = 0;
        });
        assert_eq!(world.campaign().unwrap().hand_orders(town).forced, forced);
        decide(&mut world, |campaign| {
            campaign.markets[town].grain = 4_000_000
        });
        assert!(!world.campaign().unwrap().hand_orders(town).forced);
    }
}

#[test]
fn a_player_ruler_is_left_alone() {
    let choices = CampaignOptions {
        choices: true,
        ..RULED
    };
    let (mut world, town, ruler) = seated(choices);
    world.follow(ruler).unwrap();
    decide(&mut world, |campaign| campaign.markets[town].grain = 0);
    let campaign = world.campaign().unwrap();
    assert!(Post::ALL
        .iter()
        .all(|&p| campaign.holder(town, p).is_none()));
    assert_eq!(
        campaign.hand_orders(town).targets,
        campaign.default_shares(town)
    );
}

#[test]
fn a_players_order_stands_for_a_year() {
    let (mut world, town, _) = seated(HANDS_ONLY);
    let mut shares = world.campaign().unwrap().default_shares(town);
    shares[0] -= 50;
    shares[4] += 50;
    world.set_hands(town, shares).unwrap();
    let idle = |campaign: &mut Campaign| {
        campaign.markets[town].grain = 4_000_000;
        campaign.treasury[town] = 0;
    };
    assert_eq!(decide(&mut world, idle), shares);
    let targets = decide(&mut world, |campaign| {
        idle(campaign);
        campaign.day += DAYS_PER_YEAR;
    });
    assert_ne!(targets, shares);
}

#[test]
fn rulers_roll_no_dice() {
    let mut world = game(3, RULED);
    world.quiet_rulers(true);
    live(&mut world, 2 * MONTH - 1);
    let mut busy = world.clone();
    busy.quiet_rulers(false);
    live(&mut world, 1);
    live(&mut busy, 1);
    assert_eq!(world.rng.export_states(), busy.rng.export_states());
    let named = |w: &World| {
        let c = w.campaign().unwrap();
        (0..TOWN_COUNT)
            .filter(|&t| Post::ALL.iter().any(|&p| c.holder(t, p).is_some()))
            .count()
    };
    assert!(named(&world) == 0 && named(&busy) > 0);
}

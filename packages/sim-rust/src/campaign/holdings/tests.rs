use super::*;
use crate::demo_world::World;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions {
    holdings: false,
    ..CampaignOptions::GAME
};

/// Twenty arable tiles give forty plots, for more families than that.
#[test]
fn a_town_short_of_plots_leaves_the_last_families_without() {
    let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, OFF);
    let mut campaign = world.campaign.take().unwrap();
    let mut left = 20;
    for land in &mut campaign.terrain.tiles {
        if land.town == 1 && land.yields().food > 0 {
            if left == 0 {
                land.town = 0;
            } else {
                left -= 1;
            }
        }
    }
    campaign.holdings_found(&world);
    let of = |kind, private: bool| {
        let all = campaign.holdings().iter();
        all.filter(|h| h.town == 0 && h.kind == kind)
            .filter(|h| (h.parts[0].owner != Owner::Common) == private)
            .count()
    };
    let families = of(HoldingKind::House, true);
    assert!(families > 40, "{families}");
    assert_eq!(of(HoldingKind::Field, true), 40);
    assert_eq!(of(HoldingKind::Field, false), 0);
    let told = |words: &str| {
        let events = campaign.events().filter(|e| e.town == Some(0));
        events.filter(|e| e.text.contains(words)).count()
    };
    assert_eq!(told("ya no quedaba tierra"), families - 40);
}

/// The oldest map, which a few experiments still use, now and then finds room for four towns only.
#[test]
fn a_town_the_map_had_no_room_for_has_houses_and_no_land() {
    for options in [CampaignOptions::GAME, CampaignOptions::ALL] {
        let mut world = World::new_campaign_with_options(173, 1_100, Difficulty::Gentle, options);
        assert_eq!(state(&world).terrain().towns.len(), 4);
        live(&mut world, 336);
        let there = |kind: HoldingKind| {
            let all = state(&world).holdings().iter();
            all.filter(|one| one.town == 4 && one.kind == kind).count()
        };
        assert!(there(HoldingKind::House) > 0);
        assert_eq!(there(HoldingKind::Field), 0);
    }
}

#[test]
fn a_town_nobody_lives_in_yet_has_rested_land() {
    let world = start(1);
    let campaign = state(&world);
    for town in campaign.town_count..MAX_TOWNS {
        assert_eq!(campaign.field_rest(town), 1_000);
    }
}

#[test]
fn shares_of_a_thing_add_up() {
    for owners in 1..=4 {
        let parts = shared(&(0..owners).collect::<Vec<_>>());
        assert_eq!(parts.iter().map(|p| p.permille).sum::<u16>(), 1_000);
        assert!(parts.windows(2).all(|p| p[0].permille >= p[1].permille));
    }
}

#[test]
fn bad_data_is_refused() {
    let good = include_str!("../../../../../data/world/holdings.json");
    assert!(parse(good).is_ok());
    let bad = [
        ("\"plotsPerTile\": 2", "\"plotsPerTile\": 0"),
        ("\"foundingPermille\": 1500", "\"foundingPermille\": 900"),
        ("\"ownerPermille\": 250", "\"ownerPermille\": 1250"),
        ("\"upTo\": 255", "\"upTo\": 200"),
        ("\"upTo\": 35", "\"upTo\": 5"),
    ];
    for (from, to) in bad {
        assert!(good.contains(from), "{from}");
        assert!(parse(&good.replace(from, to)).is_err(), "{to}");
    }
    const { assert!(ON.holdings) };
}

fn start(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn state(world: &World) -> &Campaign {
    world.campaign().unwrap()
}

/// Gives every common field of a town to somebody of another, so that its workers must rent.
fn enclose(world: &mut World, town: usize, owner: usize) {
    let campaign = world.campaign.as_mut().unwrap();
    for holding in &mut campaign.holdings.all {
        if holding.town == town && holding.parts[0].owner == Owner::Common {
            holding.parts = shared(&[owner]);
        }
    }
}

fn standings(campaign: &Campaign, world: &World, town: usize, standing: Standing) -> Vec<usize> {
    let living = world.residents(town);
    living
        .filter(|&id| campaign.standing_of(id) == Some(standing))
        .collect()
}

#[test]
fn the_pool_is_the_same_and_only_its_split_changes() {
    let mut with = start(3);
    let mut without = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, OFF);
    live(&mut with, 1);
    live(&mut without, 1);
    let (a, b) = (state(&with), state(&without));
    for town in 0..5 {
        assert_eq!(a.markets[town].month.wages, b.markets[town].month.wages);
        assert_eq!(a.markets[town].firm, b.markets[town].firm);
        assert_eq!(a.markets[town].daily, b.markets[town].daily);
    }
    assert_eq!(a.total_coins(), b.total_coins());
    let purses = |c: &Campaign| c.homes.iter().map(|h| h.coins).collect::<Vec<_>>();
    assert_ne!(purses(a), purses(b));
}

#[test]
fn the_first_month_harvests_as_without_the_layer() {
    let mut with = start(3);
    let mut without = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, OFF);
    // People choose their weeks by their purse, so the same hands work only the first days.
    for _ in 0..27 {
        live(&mut with, 1);
        live(&mut without, 1);
        for town in 0..5 {
            assert_eq!(state(&with).field_rest(town), 1_000);
        }
    }
    let grown = |w: &World| {
        (0..5)
            .map(|t| state(w).markets[t].month.produced)
            .sum::<u32>()
    };
    let (a, b) = (grown(&with), grown(&without));
    assert!(a.abs_diff(b) * 50 < b, "{a} against {b}");
}

#[test]
fn good_ground_pays_better() {
    let world = start(6);
    let campaign = state(&world);
    let tiles = &campaign.terrain.tiles;
    let mut fields: Vec<(u32, u32)> = (0..campaign.holdings().len())
        .filter(|&id| campaign.holdings()[id].kind == HoldingKind::Field)
        .map(|id| {
            let food = tiles[campaign.holdings()[id].tile].yields().food;
            (food, campaign.field_weight(id))
        })
        .collect();
    fields.sort_unstable();
    assert!(fields.windows(2).all(|p| p[0].1 <= p[1].1));
    assert_eq!(fields[0], (1, 755));
    assert!(fields.last().unwrap().1 > 880);
}

#[test]
fn an_owner_gets_a_quarter_and_coin_is_conserved() {
    let mut world = start(3);
    let owner = world.residents(1).next().unwrap();
    enclose(&mut world, 0, owner);
    let mut campaign = world.campaign.take().unwrap();
    campaign.place_workers(&world, 0);
    let tenant = standings(&campaign, &world, 0, Standing::Tenant)[0];
    let (theirs, mine) = (
        campaign.lives[owner].household,
        campaign.lives[tenant].household,
    );
    let (coins, before) = (campaign.total_coins(), campaign.homes[theirs].coins);
    campaign.day = 5;
    let purse = campaign.homes[mine].coins;
    assert_eq!(campaign.pay_owners(tenant, 400), 300);
    // Paid out of the town where the field is, to wherever its owner lives.
    assert_eq!(campaign.homes[theirs].coins, before + 100);
    assert_eq!(campaign.homes[mine].coins, purse - 100);
    assert_eq!(campaign.total_coins(), coins);
    let field = campaign.field_of(tenant).unwrap();
    assert_eq!(campaign.holdings()[field].earned[0], 100);
}

#[test]
fn a_town_is_paid_for_its_fields() {
    let mut world = start(3);
    let owner = world.residents(1).next().unwrap();
    enclose(&mut world, 0, owner);
    let mut campaign = world.campaign.take().unwrap();
    for holding in &mut campaign.holdings.all {
        if holding.parts[0].owner == Owner::Person(owner) {
            holding.parts[0].owner = Owner::Town(0);
        }
    }
    campaign.place_workers(&world, 0);
    campaign.day = 1;
    let tenants = standings(&campaign, &world, 0, Standing::Tenant);
    let public = |&&id: &&usize| {
        let field = campaign.field_of(id).unwrap();
        campaign.holdings()[field].parts[0].owner == Owner::Town(0)
    };
    let tenant = *tenants.iter().find(public).unwrap();
    let before = campaign.treasury[0];
    assert_eq!(campaign.pay_owners(tenant, 400), 300);
    assert_eq!(campaign.treasury[0], before + 100);
}

#[test]
fn nobody_rents_rock() {
    // Town 4 of island 1 stands on rock.
    let mut world = start(1);
    let owner = world.residents(1).next().unwrap();
    enclose(&mut world, 4, owner);
    let mut campaign = world.campaign.take().unwrap();
    campaign.place_workers(&world, 4);
    assert!(standings(&campaign, &world, 4, Standing::Tenant).is_empty());
    assert!(standings(&campaign, &world, 4, Standing::Labourer).len() > 5);
    assert!(!standings(&campaign, &world, 4, Standing::Own).is_empty());
}

#[test]
fn a_tenant_stays_for_years() {
    let mut world = start(3);
    let owner = world.residents(1).next().unwrap();
    enclose(&mut world, 0, owner);
    live(&mut world, 28);
    let field = |w: &World, id| state(w).field_of(id);
    let tenants: Vec<(usize, Option<usize>)> =
        standings(state(&world), &world, 0, Standing::Tenant)
            .into_iter()
            .map(|id| (id, field(&world, id)))
            .collect();
    assert!(tenants.len() > 10, "{}", tenants.len());
    live(&mut world, 336 * 2);
    let here = |id: usize| world.alive(id) && world.person(id).town == 0;
    let left: Vec<_> = tenants.iter().filter(|(id, _)| here(*id)).collect();
    let same = left
        .iter()
        .filter(|(id, f)| field(&world, *id) == *f)
        .count();
    assert!(same * 10 >= left.len() * 8, "{same} of {}", left.len());
}

#[test]
fn common_land_tires_first() {
    let mut world = start(3);
    live(&mut world, 336 * 3);
    let campaign = state(&world);
    let mean = |common: bool| {
        let (mut sum, mut count) = (0, 0);
        for (id, holding) in campaign.holdings().iter().enumerate() {
            let same = (holding.parts[0].owner == Owner::Common) == common;
            if same && holding.kind == HoldingKind::Field && !campaign.workers_of(id).is_empty() {
                sum += u32::from(holding.condition);
                count += 1;
            }
        }
        sum / count
    };
    assert!(
        mean(true) + 20 < mean(false),
        "{} {}",
        mean(true),
        mean(false)
    );
}

#[test]
fn moving_hands_away_sends_labourers_first() {
    let mut world = start(1);
    let owner = world.residents(1).next().unwrap();
    enclose(&mut world, 4, owner);
    let mut campaign = world.campaign.take().unwrap();
    campaign.place_workers(&world, 4);
    let count = |c: &Campaign, s| standings(c, &world, 4, s).len();
    let (labourers, own) = (
        count(&campaign, Standing::Labourer),
        count(&campaign, Standing::Own),
    );
    let mut shares = campaign.shares(4);
    shares[0] -= 100;
    shares[3] += 100;
    campaign.hands.shares[4] = Some(shares);
    campaign.place_workers(&world, 4);
    assert!(count(&campaign, Standing::Labourer) < labourers);
    assert_eq!(count(&campaign, Standing::Own), own);
}

#[test]
fn whoever_dies_or_goes_leaves_the_field_that_day() {
    let mut world = start(3);
    // In the middle of a month: on its first day everybody has just found their place.
    live(&mut world, 336 * 6 + 15);
    let campaign = state(&world);
    for id in 0..campaign.lives.len() {
        if let Some(field) = campaign.field_of(id) {
            assert!(world.alive(id));
            assert_eq!(world.person(id).town, campaign.holdings()[field].town);
        }
    }
    let crowded = (0..campaign.holdings().len()).any(|id| campaign.workers_of(id).len() > 3);
    assert!(!crowded);
}

/// Whoever holds it decides where a field settles, and none is worked to death by its usual hands.
#[test]
fn land_settles_by_who_holds_it() {
    let settle = |owner: Option<bool>, workers: u16, extra: u16, from: u16| {
        (0..600).fold(from, |state, _| {
            fields::worn(state, owner, workers, extra, true)
        })
    };
    let (own, let_out, common) = (Some(true), Some(false), None);
    for from in [400, 1_000] {
        let [own, let_out, common] = [own, let_out, common].map(|o| settle(o, 3, 0, from));
        assert!(
            own > let_out && let_out > common,
            "{own} {let_out} {common}"
        );
        assert!(common > 780 && own > 920, "{own} {common}");
        assert!(
            settle(None, 0, 0, from) > 980,
            "land nobody works comes back"
        );
    }
    // More hands than usual, or an owner who does not pay for its care, wear it further.
    assert!(settle(common, 3, 4, 1_000) < 750);
    let unpaid = (0..600).fold(900, |state, _| fields::worn(state, let_out, 3, 0, false));
    assert!(unpaid < 700, "{unpaid}");
}

/// The owner takes what is past the bread of whoever works the field (`daily_bread`), and no more.
#[test]
fn an_owner_waits_for_the_bread_of_whoever_works_the_field() {
    let mut world = start(3);
    let owner = world.residents(1).next().unwrap();
    enclose(&mut world, 0, owner);
    let mut campaign = world.campaign.take().unwrap();
    campaign.place_workers(&world, 0);
    campaign.day = 5;
    let tenant = standings(&campaign, &world, 0, Standing::Tenant)[0];
    let mine = campaign.lives[tenant].household;
    let bread = campaign.bread_cost(mine);
    let coins = campaign.total_coins();
    let spent = campaign.homes[mine].coins - (bread + 40);
    campaign.homes[mine].coins -= spent;
    campaign.treasury[0] += spent;
    assert_eq!(campaign.pay_owners(tenant, 400), 360);
    assert_eq!(campaign.homes[mine].coins, bread);
    assert_eq!(campaign.pay_owners(tenant, 400), 400);
    assert_eq!(campaign.total_coins(), coins);
    // What was not paid is not counted as earned.
    let field = campaign.field_of(tenant).unwrap();
    assert_eq!(campaign.holdings()[field].earned[0], 40);
}

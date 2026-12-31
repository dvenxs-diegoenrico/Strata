use super::super::rent::Mercy;
use super::*;
use crate::demo_world::World;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};

pub(in super::super) fn start(seed: u32) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON);
    for _ in 0..7 {
        world.advance_day();
    }
    world
}

pub(in super::super) fn with<T>(
    world: &mut World,
    act: impl FnOnce(&mut Campaign, &World) -> T,
) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

pub(in super::super) fn family(campaign: &Campaign, town: usize, n: usize) -> usize {
    let homes = campaign.active_homes.iter().copied();
    let mut here = homes.filter(|&home| campaign.homes[home].town == town);
    here.nth(n).unwrap()
}

/// The first family rents its house from the head of the second. Returns tenant, owner, house.
pub(in super::super) fn let_house(campaign: &mut Campaign, world: &World) -> (usize, usize, usize) {
    let (tenant, host) = (family(campaign, 0, 0), family(campaign, 0, 1));
    let owner = campaign.heads(world, host)[0];
    let Roof::Own(house) = campaign.roof(tenant) else {
        panic!("founders own their houses")
    };
    campaign.holdings.all[house].parts = shared(&[owner]);
    campaign.holdings.all[house].rent = 10;
    campaign.holdings.set_roof(tenant, Roof::Rented(house));
    // Nobody is too fair, greedy, pious or poor to do as the custom says.
    campaign.lives[owner].values = [50; 10];
    campaign.homes[host].coins = 100_000;
    (tenant, owner, house)
}

#[test]
fn a_couple_that_cannot_pay_lodges_with_its_parents() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let parents = family(campaign, 0, 0);
        let child = campaign.homes[parents].members[0];
        let mut world = world.clone();
        let host = family(campaign, 0, 1);
        let parent = campaign.homes[host].members[0];
        campaign.lives[parent].children.push(child);
        world.people[child].parents = Some([parent, parent]);
        let home = campaign.new_home(0);
        campaign.move_home(child, home);
        assert_eq!(campaign.roof(home), Roof::Rough);
        // A co-owner of the old house would go back to it: this one has nothing.
        for holding in &mut campaign.holdings.all {
            holding
                .parts
                .retain(|part| part.owner != Owner::Person(child));
            if holding.parts.is_empty() {
                holding.parts = shared(&[parent]);
            }
        }
        campaign.homes[home].coins = 0;
        campaign.weekly_roofs(&world, 0, 5);
        let Roof::Lodging(with) = campaign.roof(home) else {
            panic!("{:?}", campaign.roof(home))
        };
        assert!(campaign.kin_homes(&world, home).any(|kin| kin == with));
        assert!(campaign.roof_comfort(home) < 0 && campaign.roof_comfort(with) < 0);
        assert!(!campaign.sleeps_rough(home));
    });
}

/// A family that rents moves, with the one it took in, to an empty house it has a part in; whoever
/// owns the rest of that house and sleeps rough comes too late: there is room for two.
#[test]
fn whoever_lodges_takes_up_room_where_their_hosts_move() {
    for (on, inside) in [(true, 2), (false, 3)] {
        let mut world = start(1);
        with(&mut world, |campaign, world| {
            campaign.holdings.lodgers = on;
            let (tenant, ..) = let_house(campaign, world);
            let (rough, lodger) = (family(campaign, 0, 2), family(campaign, 0, 3));
            let Roof::Own(empty) = campaign.roof(rough) else {
                panic!("founders own their houses")
            };
            let heads = [tenant, rough].map(|home| campaign.heads(world, home)[0]);
            campaign.holdings.all[empty].parts = shared(&heads);
            campaign.holdings.set_roof(rough, Roof::Rough);
            let Roof::Own(old) = campaign.roof(lodger) else {
                panic!("founders own their houses")
            };
            campaign.holdings.all[old].parts = shared(&heads[..1]);
            for dwelling in &mut campaign.scene.houses[0] {
                if dwelling.holding == Some(old as u32) {
                    dwelling.fallen = Some(Fall::Abandoned(campaign.day));
                }
            }
            campaign.holdings.set_roof(lodger, Roof::Lodging(tenant));
            campaign.weekly_roofs(world, 0, 0);
            assert_eq!(campaign.roof(tenant), Roof::Own(empty));
            assert_eq!(campaign.roof(lodger), Roof::Lodging(tenant));
            assert_eq!(campaign.households_in(empty).len(), inside);
        });
    }
}

#[test]
fn rent_moves_coin_and_makes_none() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        let host = campaign.lives[owner].household;
        let bread = campaign.bread_cost(tenant) * rules().rents.bread_days;
        campaign.homes[tenant].coins = bread + 25;
        let all = campaign.total_coins();
        let before = campaign.homes[host].coins;
        campaign.pay_rent(world, tenant, house);
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.homes[host].coins, before + 20);
        assert_eq!(campaign.owed(tenant), 0);
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.homes[host].coins, before + 25);
        assert_eq!(
            (campaign.homes[tenant].coins, campaign.owed(tenant)),
            (bread, 5)
        );
        assert_eq!(campaign.total_coins(), all);
        let earned: u32 = campaign.holdings.all[house].earned.iter().sum();
        assert_eq!(earned, 25);
    });
}

#[test]
fn a_tenant_eats_before_paying() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, _, house) = let_house(campaign, world);
        let bread = campaign.bread_cost(tenant) * 7;
        campaign.homes[tenant].coins = bread + 4;
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.homes[tenant].coins, bread);
        assert_eq!(campaign.owed(tenant), 6);
    });
}

#[test]
fn three_months_owed_ask_the_owner() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        campaign.homes[tenant].coins = 0;
        campaign.day = 28 * 5;
        campaign.lives[owner].values[0] = 90;
        for _ in 0..2 {
            campaign.pay_rent(world, tenant, house);
            assert_eq!(campaign.roof(tenant), Roof::Rented(house));
        }
        assert_eq!(campaign.mercy(world, tenant, house), Mercy::PutOut);
        campaign.lives[owner].values[0] = 50;
        assert_eq!(campaign.mercy(world, tenant, house), Mercy::Wait);
        campaign.homes[campaign.lives[owner].household].coins = 0;
        assert_eq!(
            campaign.mercy(world, tenant, house),
            Mercy::PutOut,
            "in need"
        );
        campaign.lives[owner].values[3] = 90;
        campaign.day = 28 * 11;
        assert_eq!(
            campaign.mercy(world, tenant, house),
            Mercy::Wait,
            "first winter month"
        );
        campaign.day = 28 * 12;
        assert_eq!(campaign.mercy(world, tenant, house), Mercy::PutOut);
        campaign.lives[owner].values[6] = 90;
        assert_eq!(campaign.mercy(world, tenant, house), Mercy::Forgive);
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.owed(tenant), 0);
        assert_eq!(campaign.roof(tenant), Roof::Rented(house));
    });
}

#[test]
fn being_put_out_is_remembered_and_has_a_cause() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        campaign.homes[tenant].coins = 0;
        campaign.day = 28 * 5;
        campaign.lives[owner].values[0] = 90;
        let adult = campaign.heads(world, tenant)[0];
        campaign.lives[adult]
            .opinions
            .retain(|&(peer, _)| peer != owner);
        for _ in 0..3 {
            campaign.pay_rent(world, tenant, house);
        }
        assert_eq!(campaign.roof(tenant), Roof::Rough);
        assert_eq!(campaign.owed(tenant), 0);
        let opinions = &campaign.lives[adult].opinions;
        assert!(opinions.contains(&(owner, -40)), "{opinions:?}");
        let told: Vec<_> = campaign
            .events()
            .filter(|e| e.kind == EventKind::Holding)
            .collect();
        let last = told[told.len() - 1];
        assert!(last.text.contains("echa de casa"), "{}", last.text);
        let cause = campaign.event(last.cause.unwrap()).unwrap();
        assert!(cause.text.contains("debe tres meses"), "{}", cause.text);
        // They do not go back to the same house while somebody else owns it.
        campaign.homes[tenant].coins = 0;
        campaign.weekly_roofs(world, 0, 5);
        assert_ne!(campaign.roof(tenant), Roof::Rented(house));
    });
}

#[test]
fn a_fire_leaves_tenants_without_roof_and_owner_without_house() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, _, house) = let_house(campaign, world);
        campaign.homes[tenant].coins = 0;
        let day = campaign.day;
        let mut houses = campaign.scene.houses[0].iter_mut();
        let drawn = houses.find(|h| h.holding == Some(house as u32)).unwrap();
        drawn.fallen = Some(Fall::Disaster(day));
        campaign.weekly_roofs(world, 0, 5);
        assert!(!matches!(campaign.roof(tenant), Roof::Rented(h) | Roof::Own(h) if h == house));
        assert!(!campaign.holdings.all[house].gone, "it can be raised again");
    });
}

#[test]
fn an_empty_house_goes_to_ruin_and_a_kept_one_does_not() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (_, _, house) = let_house(campaign, world);
        campaign.holdings.all[house].condition = 215;
        let nobody = BTreeSet::new();
        campaign.care_for_houses(0, &nobody);
        let ruined = |campaign: &Campaign| {
            let mut houses = campaign.scene.houses[0].iter();
            let drawn = houses.find(|h| h.holding == Some(house as u32)).unwrap();
            drawn.fallen.is_some()
        };
        assert!(!ruined(campaign));
        campaign.care_for_houses(0, &nobody);
        assert!(ruined(campaign));
        let kept = campaign.holdings.all[house + 1].condition;
        campaign.holdings.all[house + 1].condition = 500;
        campaign.care_for_houses(0, &BTreeSet::from([house + 1]));
        assert!(campaign.holdings.all[house + 1].condition > 500, "{kept}");
    });
}

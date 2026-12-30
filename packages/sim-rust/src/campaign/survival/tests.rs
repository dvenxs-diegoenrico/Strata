use super::*;

const TOWN: usize = 0;

/// A game on its first morning, and someone of 30 in the first town.
fn case() -> (World, usize) {
    let options = CampaignOptions {
        survival: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    with(&mut world, |campaign, world| campaign.survival_day(world));
    // June: in the first month of the year the woods give next to nothing.
    world.month = 5;
    let id = aged(&world, 30);
    (world, id)
}

fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

fn aged(world: &World, age: u32) -> usize {
    let of = |&&id: &&usize| world.people[id].town == TOWN && world.people[id].age(0) >= age;
    *world
        .living
        .iter()
        .filter(of)
        .min_by_key(|&&id| (world.people[id].age(0), id))
        .unwrap()
}

/// Nobody special: middling genes and character, no gift, nothing learned, in good health.
fn plain(campaign: &mut Campaign, id: usize) {
    let life = &mut campaign.lives[id];
    (life.genes, life.traits) = ([128; 7], [50; 7]);
    (life.hunger, life.condition, life.activity) = (0, None, Activity::Rest);
    life.opinions.clear();
    campaign.survival.wits[id] = Wits::default();
}

fn chance(world: &World, id: usize, way: usize) -> i32 {
    world
        .campaign
        .as_ref()
        .unwrap()
        .odds(world, id, way)
        .permille as i32
}

#[test]
fn every_reason_adds_up_to_the_chance() {
    let (world, _) = case();
    let campaign = world.campaign.as_ref().unwrap();
    let mut seen = 0;
    for &id in world
        .living
        .iter()
        .filter(|&&id| world.people[id].age(0) >= 5)
    {
        for way in 0..WAYS {
            let odds = campaign.odds(&world, id, way);
            let whole = odds.base + odds.reasons.iter().sum::<i32>();
            let whole = if odds.busy {
                whole * rules().busy_permille / FULL
            } else {
                whole
            };
            assert_eq!(
                odds.permille as i32,
                whole.clamp(rules().least, rules().most)
            );
            seen += 1;
        }
    }
    assert!(seen > 3_000);
}

#[test]
fn genes_gifts_practice_character_and_health_each_change_the_chance() {
    let (mut world, id) = case();
    plain(world.campaign.as_mut().unwrap(), id);
    let before = chance(&world, id, ERRANDS);
    type Change = fn(&mut Campaign, usize);
    let better: [Change; 5] = [
        |campaign, id| campaign.lives[id].genes[0] = 200,
        |campaign, id| campaign.lives[id].traits[1] = 95,
        |campaign, id| campaign.survival.wits[id].skill[ERRANDS] = 600,
        |campaign, id| campaign.survival.wits[id].gift = Some(ERRANDS as u8),
        |campaign, id| campaign.survival.wits[id].months = 10,
    ];
    for (at, change) in better.into_iter().enumerate() {
        plain(world.campaign.as_mut().unwrap(), id);
        change(world.campaign.as_mut().unwrap(), id);
        assert!(chance(&world, id, ERRANDS) > before, "{at}");
    }
    plain(world.campaign.as_mut().unwrap(), id);
    world.campaign.as_mut().unwrap().lives[id].hunger = 80;
    assert!(chance(&world, id, ERRANDS) < before);
}

#[test]
fn a_small_child_finds_less_than_the_same_child_grown() {
    let (mut world, id) = case();
    plain(world.campaign.as_mut().unwrap(), id);
    let grown = chance(&world, id, ERRANDS);
    world.people[id].born = -6 * 12;
    let small = world.campaign.as_ref().unwrap().odds(&world, id, ERRANDS);
    assert!(small.permille as i32 + 100 < grown, "{small:?} {grown}");
}

#[test]
fn a_gift_raises_how_far_one_can_learn_and_practice_never_passes_it() {
    let (mut world, id) = case();
    let campaign = world.campaign.as_mut().unwrap();
    plain(campaign, id);
    for _ in 0..1_000 {
        campaign.improve(id, TRAP, 5, FULL as u16);
    }
    let plain_best = campaign.survival_skill(id)[TRAP];
    assert_eq!(plain_best, campaign.ceiling(id, TRAP));
    campaign.survival.wits[id].gift = Some(TRAP as u8);
    for _ in 0..1_000 {
        campaign.improve(id, TRAP, 5, FULL as u16);
    }
    assert_eq!(
        i32::from(campaign.survival_skill(id)[TRAP] - plain_best),
        rules().ceiling_gift
    );
}

#[test]
fn gifts_run_in_families() {
    let (mut world, id) = case();
    let other = world
        .living
        .iter()
        .copied()
        .find(|&other| other != id)
        .unwrap();
    let child = world
        .living
        .iter()
        .copied()
        .find(|&c| c != id && c != other)
        .unwrap();
    world.people[child].parents = Some([id, other]);
    let mut heirs = [0, 0];
    for (at, gift) in [None, Some(TRAP as u8)].into_iter().enumerate() {
        with(&mut world, |campaign, world| {
            for parent in [id, other] {
                campaign.survival.wits[parent].gift = gift;
            }
            let rng = world.rng.stream("campaign.survival").unwrap();
            for _ in 0..2_000 {
                let born = campaign.born_with(&world.people, child, rng);
                heirs[at] += u32::from(born.gift == Some(TRAP as u8));
            }
        });
    }
    // One in 33 with any parents; about one in three with a parent who has it.
    assert!((30..100).contains(&heirs[0]) && heirs[1] > 600, "{heirs:?}");
}

/// Empties the home of `id` and everything that would feed it for nothing.
fn penniless(campaign: &mut Campaign, id: usize) -> usize {
    let home = campaign.lives[id].household;
    let coins = std::mem::take(&mut campaign.homes[home].coins);
    campaign.markets[TOWN].firm += coins + std::mem::take(&mut campaign.treasury[TOWN]);
    campaign.lives[id].hunger = 65;
    home
}

/// The same 400 days of need for one person, starting from what they are; the days with food.
fn good_days(world: &mut World, id: usize) -> u64 {
    with(world, |campaign, world| {
        let home = penniless(campaign, id);
        campaign.homes[home].members = vec![id];
        let wits = campaign.survival.wits[id].clone();
        let before = campaign.survival.totals.good_days;
        for _ in 0..400 {
            campaign.day += 1;
            campaign.survival.wits[id] = Wits {
                months: 0,
                days: 0,
                ..wits.clone()
            };
            let mut wild = [[50; 3]; MAX_TOWNS];
            campaign.seek_food(world, home, &mut wild);
            penniless(campaign, id);
        }
        campaign.survival.totals.good_days - before
    })
}

#[test]
fn who_is_gifted_and_practised_eats_far_more_days() {
    let (mut world, id) = case();
    plain(world.campaign.as_mut().unwrap(), id);
    world.people[id].born = -9 * 12;
    let common = good_days(&mut world, id);
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[id].genes = [190; 7];
    campaign.survival.wits[id] = Wits {
        skill: [800; WAYS],
        gift: Some(ERRANDS as u8),
        ..Wits::default()
    };
    let gifted = good_days(&mut world, id);
    // Being fed about four days in ten keeps a person alive (`health`).
    assert!(gifted > 150 && gifted > common * 2, "{common} {gifted}");
}

#[test]
fn a_home_that_can_pay_does_not_go_out() {
    let (mut world, id) = case();
    with(&mut world, |campaign, world| {
        let home = campaign.lives[id].household;
        assert!(campaign.homes[home].coins >= campaign.bread_cost(home));
        let mut wild = [[50; 3]; MAX_TOWNS];
        assert_eq!(campaign.seek_food(world, home, &mut wild), 0);
        assert_eq!(campaign.survival_totals(), SurvivalTotals::default());
    });
}

#[test]
fn alms_and_errands_move_coins_and_make_none() {
    let (mut world, id) = case();
    let founders = world.founders();
    for way in [ERRANDS, ASK] {
        with(&mut world, |campaign, world| {
            let home = penniless(campaign, id);
            campaign.survival.wits[id].way = Some(way as u8);
            campaign.survival.wits[id].chosen = true;
            let whole = campaign.total_coins();
            let mut wild = [[1; 3]; MAX_TOWNS];
            for _ in 0..60 {
                campaign.day += 1;
                campaign.seek_food(world, home, &mut wild);
                assert_eq!(campaign.total_coins(), whole);
                penniless(campaign, id);
            }
        });
    }
    let totals = world.campaign.as_ref().unwrap().survival_totals();
    assert!(
        totals.earned > 0 && totals.given > 0,
        "{totals:?} {founders}"
    );
}

#[test]
fn the_wild_gives_no_more_than_it_has() {
    let (mut world, id) = case();
    with(&mut world, |campaign, world| {
        let home = penniless(campaign, id);
        campaign.survival.wits[id].way = Some(TRAP as u8);
        campaign.survival.wits[id].chosen = true;
        let mut wild = [[1; 3]; MAX_TOWNS];
        let found: u32 = (0..100)
            .map(|_| campaign.seek_food(world, home, &mut wild))
            .sum();
        assert!(
            found <= 2 && wild[TOWN][TRAP] == 0,
            "{found} {:?}",
            wild[TOWN]
        );
    });
}

#[test]
fn what_the_wild_gives_comes_from_the_land_and_not_from_the_crowd() {
    let (mut world, _) = case();
    with(&mut world, |campaign, world| {
        // Whole woods and seas.
        campaign.ecology_on = false;
        let before = campaign.wild_today()[TOWN];
        world.towns[TOWN].population *= 3;
        let crowded = campaign.wild_today()[TOWN];
        assert_eq!(crowded[..ERRANDS], before[..ERRANDS]);
        // A town whose business has more coin has more errands.
        campaign.markets[TOWN].firm *= 4;
        assert!(campaign.wild_today()[TOWN][ERRANDS] > before[ERRANDS]);
        let land = &mut campaign.terrain.towns[TOWN].yields;
        (land.wood, land.fish) = (900, 400);
        let coast = campaign.wild_today()[TOWN];
        campaign.terrain.towns[TOWN].yields.fish = 0;
        let inland = campaign.wild_today()[TOWN];
        assert_eq!(coast[GATHER], inland[GATHER]);
        assert!(inland[TRAP] > 0 && coast[TRAP] >= 3 * inland[TRAP]);
        campaign.terrain.towns[TOWN].yields.wood = 0;
        assert_eq!(campaign.wild_today()[TOWN][..ERRANDS], [0, 0]);
    });
}

#[test]
fn the_player_picks_the_way_of_the_life_they_follow_and_of_no_other() {
    let (mut world, id) = case();
    let other = aged(&world, 40);
    world.follow(id).unwrap();
    assert!(world.fend(other, Fend::Way(1)).is_err());
    world.fend(id, Fend::Way(3)).unwrap();
    assert_eq!(world.campaign().unwrap().chosen_way(id), Some(3));
    assert_eq!(world.campaign().unwrap().survival_way(&world, id).way, 3);
    world.fend(id, Fend::BestWay).unwrap();
    assert_eq!(world.campaign().unwrap().chosen_way(id), None);
}

impl Campaign {
    /// Someone who knows this much of every way, for the tests of other layers.
    pub(in super::super) fn survival_teach(&mut self, id: usize, skill: u16) {
        self.survival.wits[id].skill = [skill; WAYS];
    }
}

impl Campaign {
    /// Tells that `id` went out for food with nothing at home, as the third day of need does.
    pub(in super::super) fn test_tells_need(&mut self, world: &World, id: usize) {
        self.tell_seeking(world, id, 0);
    }
}

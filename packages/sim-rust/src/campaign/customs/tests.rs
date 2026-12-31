use super::*;

mod asked;

const TOWN: usize = 0;
const ON: CampaignOptions = CampaignOptions {
    customs: true,
    remembrance: true,
    ..CampaignOptions::NONE
};
const KINDNESS: usize = 3;

struct Case {
    world: World,
    /// Adults of the town, each of a different home, in ascending id.
    adults: Vec<usize>,
}

/// A town where nobody is hungry, kind or known to anybody, and every home has bread for a year.
fn case() -> Case {
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, ON);
    world.advance_day();
    let mut campaign = world.campaign.take().unwrap();
    for id in 0..campaign.lives.len() {
        let life = &mut campaign.lives[id];
        life.hunger = 0;
        life.traits[KINDNESS] = 0;
        life.opinions.clear();
    }
    for home in campaign.active_homes.clone() {
        campaign.homes[home].coins = 365 * campaign.bread_cost(home);
    }
    campaign.markets[TOWN].grain = 100_000;
    let mut homes = Vec::new();
    let mut adults = Vec::new();
    for id in world.residents(TOWN) {
        let home = campaign.lives[id].household;
        if world.people[id].age(0) >= 20 && !homes.contains(&home) {
            homes.push(home);
            adults.push(id);
        }
    }
    world.campaign = Some(campaign);
    Case { world, adults }
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn edit<T>(&mut self, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
        let mut campaign = self.world.campaign.take().unwrap();
        let out = act(&mut campaign, &mut self.world);
        self.world.campaign = Some(campaign);
        out
    }

    fn hungry(&mut self, who: usize) -> usize {
        self.edit(|campaign, _| {
            let kind = EventKind::Hunger;
            let event = campaign.event_add(kind, Some(TOWN), &[who], None, String::new());
            campaign.note_hungry(who, event);
            event
        })
    }

    /// They die of it: what tells of it.
    fn starved(&mut self, who: usize) -> usize {
        self.edit(|campaign, world| {
            campaign.die(world, who, DeathCause::Hunger, None);
            let mut told = campaign.events().rev();
            told.find(|event| event.kind == EventKind::Death)
                .unwrap()
                .id
        })
    }

    /// Somebody kind who thinks well of whoever went hungry.
    fn moved(&mut self, who: usize, by: usize) {
        self.edit(|campaign, _| {
            campaign.lives[who].traits[KINDNESS] = 255;
            campaign.lives[who].opinions = vec![(by, 60)];
        });
    }

    fn begin(&mut self, day: u32) {
        self.edit(|campaign, world| {
            campaign.day = day;
            world.month = day / DAYS_PER_MONTH;
            campaign.begin_customs(world);
        });
    }

    /// The first adult begins one over the hunger of the second.
    fn begun() -> Self {
        let mut case = case();
        let (keeper, hungry) = (case.adults[0], case.adults[1]);
        case.starved(hungry);
        case.moved(keeper, hungry);
        case.begin(28);
        assert_eq!(case.custom().keeper, keeper);
        case
    }

    fn custom(&self) -> &Custom {
        self.campaign().customs(TOWN).next().unwrap()
    }

    fn count(&self) -> usize {
        self.campaign().customs(TOWN).count()
    }

    fn starve(&mut self, who: &[(usize, u8)]) {
        self.edit(|campaign, _| {
            for &(id, hunger) in who {
                campaign.lives[id].hunger = hunger;
            }
        });
    }

    /// The table comes round this many years on.
    fn lay(&mut self, years: u32) {
        let day = rules().kinds[self.custom().kind as usize].of_year + years * DAYS_PER_YEAR;
        self.edit(|campaign, world| {
            campaign.day = day;
            world.month = day / DAYS_PER_MONTH;
            campaign.lay_tables(world);
        });
    }

    fn table(&self) -> &Table {
        self.campaign().table_today(TOWN).unwrap()
    }

    fn told(&self) -> &Event {
        let mut told = self.campaign().events().rev();
        told.find(|event| event.kind == EventKind::Custom).unwrap()
    }

    fn leave(&mut self, who: usize) {
        self.edit(|campaign, world| campaign.die(world, who, DeathCause::OldAge, None));
    }

    fn home(&self, who: usize) -> usize {
        self.campaign().lives[who].household
    }
}

#[test]
fn somebody_kind_who_saw_hunger_begins_one_and_the_chronicle_says_why() {
    let mut case = case();
    let (keeper, hungry) = (case.adults[0], case.adults[1]);
    let event = case.starved(hungry);
    case.begin(28);
    assert_eq!(case.count(), 0, "nobody cares for them");
    case.moved(keeper, hungry);
    case.begin(56);
    assert!(
        case.told().text.contains(" murió de hambre, y cada año"),
        "{}",
        case.told().text
    );
    let custom = case.custom();
    assert_eq!((custom.founder, custom.keeper), (keeper, keeper));
    assert_eq!(custom.kind, CustomKind::LastLoaves);
    assert_eq!(
        (case.told().cause, case.told().id),
        (Some(event), custom.event)
    );
}

#[test]
fn neither_the_unkind_nor_the_poor_nor_children_begin_one() {
    let mut case = case();
    let (keeper, hungry) = (case.adults[0], case.adults[1]);
    case.starved(hungry);
    case.moved(keeper, hungry);
    let begins = |case: &Case| case.campaign().who_begins(&case.world, TOWN).is_some();
    assert!(begins(&case));
    let line = rules().begins.kindness;
    case.edit(|campaign, _| campaign.lives[keeper].traits[KINDNESS] = line - 1);
    assert!(!begins(&case));
    case.edit(|campaign, _| campaign.lives[keeper].traits[KINDNESS] = line);
    assert!(begins(&case));
    let home = case.home(keeper);
    let full = case.edit(|campaign, _| {
        let enough = rules().begins.spare_days * campaign.bread_cost(home);
        std::mem::replace(&mut campaign.homes[home].coins, enough - 1)
    });
    assert!(!begins(&case));
    case.edit(|campaign, _| campaign.homes[home].coins = full);
    assert!(begins(&case));
    let born = case.world.people[keeper].born;
    case.world.people[keeper].born = -12 * 10;
    assert!(!begins(&case));
    case.world.people[keeper].born = born;
    assert!(begins(&case));
}

#[test]
fn an_old_hunger_moves_nobody() {
    let mut case = case();
    let (keeper, hungry) = (case.adults[0], case.adults[1]);
    case.starved(hungry);
    case.moved(keeper, hungry);
    let late = (case.campaign().day + rules().begins.seen_days) / DAYS_PER_MONTH + 1;
    case.begin(late * DAYS_PER_MONTH);
    assert_eq!(case.count(), 0);
    assert!(case.campaign().customs.hungry.is_empty());
}

#[test]
fn a_town_takes_its_time_and_has_one_of_a_kind() {
    let mut case = Case::begun();
    let (other, hungry) = (case.adults[2], case.adults[1]);
    case.moved(other, hungry);
    case.begin(56);
    assert_eq!(case.count(), 1, "too soon");
    let later = 28 + rules().begins.rest_days;
    let next = case.adults[6];
    case.edit(|campaign, _| campaign.day = later - 28);
    case.starved(next);
    case.moved(other, next);
    case.begin(later);
    assert_eq!(case.count(), 1, "the town has that one already");
    assert_eq!(case.campaign().custom_totals().begun, [0, 1, 0]);
}

#[test]
fn hunger_that_nobody_dies_of_moves_only_whoever_lives_by_the_sea() {
    let mut case = case();
    let (keeper, hungry) = (case.adults[0], case.adults[1]);
    case.hungry(hungry);
    case.moved(keeper, hungry);
    case.begin(28);
    assert_eq!(case.count(), 0);
}

#[test]
fn whoever_mourns_lays_it_on_the_day_the_town_remembers() {
    let mut case = case();
    case.edit(|campaign, world| {
        campaign.day = 100;
        // One adult of each home with several, so that somebody grown up is left to mourn.
        let adult = |id: &usize| world.people[*id].age(0) >= 16;
        let mut gone = Vec::new();
        for &home in &campaign.active_homes {
            let household = &campaign.homes[home];
            let mut adults = household.members.iter().copied().filter(adult);
            if let (TOWN, Some(first), Some(_)) = (household.town, adults.next(), adults.next()) {
                gone.push(first);
            }
        }
        gone.truncate(12);
        for id in gone {
            campaign.die(world, id, DeathCause::Hunger, None);
        }
        campaign.day = 196;
        campaign.close_spells(world);
    });
    let event = case.campaign().days_kept(TOWN).next().unwrap().event;
    let mourner = case.world.residents(TOWN).find(|&id| {
        case.world.people[id].age(0) >= 16
            && case
                .campaign()
                .holds_of(id)
                .any(|held| held.event == event && held.loss)
    });
    let mourner = mourner.unwrap();
    let hungry =
        case.adults.iter().copied().find(|&id| {
            case.world.people[id].died.is_none() && case.home(id) != case.home(mourner)
        });
    let hungry = hungry.unwrap();
    case.hungry(hungry);
    case.moved(mourner, hungry);
    case.edit(|campaign, _| {
        let home = campaign.lives[mourner].household;
        campaign.homes[home].coins = 365 * campaign.bread_cost(home);
    });
    case.begin(224);
    assert_eq!(case.custom().kind, CustomKind::TableOfTheDay);
    let (_, to) = case.campaign().next_table(&case.world, TOWN).unwrap();
    assert_eq!((224 + to) % DAYS_PER_YEAR, 100);
    // Once nobody keeps that day, the table goes with it.
    case.edit(|campaign, world| {
        campaign.remembrance = Default::default();
        campaign.day = 2 * DAYS_PER_YEAR;
        campaign.lay_tables(world);
    });
    assert_eq!(case.count(), 0);
    assert!(
        case.told().text.contains("ya no guarda el día"),
        "{}",
        case.told().text
    );
}

#[test]
fn the_hungriest_eat_and_what_they_eat_is_paid_for() {
    let mut case = Case::begun();
    let (a, b) = (case.adults[3], case.adults[4]);
    case.starve(&[(a, 40), (b, 90)]);
    let home = case.home(case.adults[0]);
    let of = |case: &Case| {
        let campaign = case.campaign();
        let market = &campaign.markets[TOWN];
        (campaign.homes[home].coins, market.firm, market.grain)
    };
    let (coins, before) = (case.campaign().total_coins(), of(&case));
    case.lay(1);
    let table = case.table().clone();
    assert_eq!(table.eats, [b, a]);
    let campaign = case.campaign();
    let cost = 2 * u64::from(rules().table.portions) * u64::from(campaign.markets[TOWN].price);
    assert_eq!(table.pays, [(home, cost)]);
    let after = of(&case);
    assert_eq!((before.0 - after.0, after.1 - before.1), (cost, cost));
    let grain = (campaign.rations[a] + campaign.rations[b]) * rules().table.portions;
    assert_eq!((before.2 - after.2, table.grain), (grain, grain));
    assert_eq!(campaign.total_coins(), coins);
    let fed = HUNGER_FED * rules().table.portions as u8;
    assert_eq!(
        (campaign.lives[a].hunger, campaign.lives[b].hunger),
        (40 - fed, 90 - fed)
    );
}

#[test]
fn homes_that_think_well_of_the_keeper_share_the_cost() {
    let mut case = Case::begun();
    let (keeper, friend, distant) = (case.adults[0], case.adults[2], case.adults[5]);
    let likes = rules().joins.likes;
    case.edit(|campaign, _| {
        campaign.lives[friend].opinions = vec![(keeper, likes)];
        campaign.lives[distant].opinions = vec![(keeper, likes - 1)];
    });
    case.starve(&[(case.adults[3], 40), (case.adults[4], 90)]);
    case.lay(1);
    let mut homes = vec![case.home(keeper), case.home(friend)];
    homes.sort_unstable();
    let paid: Vec<usize> = case.table().pays.iter().map(|&(home, _)| home).collect();
    assert_eq!(paid, homes);
    assert_eq!(
        case.custom()
            .homes
            .iter()
            .filter(|(_, years)| *years == 1)
            .count(),
        2
    );
}

#[test]
fn nobody_goes_under_their_own_bread_for_it() {
    let mut case = Case::begun();
    let keeper = case.adults[0];
    let home = case.home(keeper);
    case.starve(&[(case.adults[3], 40)]);
    let keep = case.edit(|campaign, _| {
        let keep = rules().joins.keep_days * campaign.bread_cost(home);
        campaign.homes[home].coins = keep + 1;
        keep
    });
    case.lay(1);
    assert_eq!(case.campaign().homes[home].coins, keep + 1);
    assert!(case.table().missed && case.table().pays.is_empty());
}

#[test]
fn without_grain_there_is_no_table_and_three_years_end_it() {
    let mut case = Case::begun();
    case.starve(&[(case.adults[3], 40)]);
    case.edit(|campaign, _| campaign.markets[TOWN].grain = 0);
    let coins = case.campaign().homes.clone();
    for year in 1..rules().ends.missed {
        case.lay(year);
        assert_eq!(case.custom().missed, year);
    }
    case.lay(rules().ends.missed);
    assert_eq!(case.count(), 0);
    assert_eq!(case.campaign().homes, coins);
    assert!(case.told().text.contains("se deja"), "{}", case.told().text);
}

#[test]
fn a_year_without_hunger_is_no_missed_year() {
    let mut case = Case::begun();
    case.lay(1);
    assert!(!case.table().missed && case.table().pays.is_empty());
    assert_eq!((case.custom().missed, case.custom().times), (0, 1));
}

#[test]
fn whoever_ate_thinks_better_of_the_keeper_up_to_a_limit() {
    let mut case = Case::begun();
    let (keeper, fed) = (case.adults[0], case.adults[3]);
    case.starve(&[(fed, 90)]);
    case.lay(1);
    let rule = &rules().table;
    assert_eq!(case.campaign().opinion_of(fed, keeper), rule.bond);
    case.edit(|campaign, _| campaign.lives[fed].opinions = vec![(keeper, rule.bond_to - 1)]);
    case.starve(&[(fed, 90)]);
    case.lay(2);
    assert_eq!(case.campaign().opinion_of(fed, keeper), rule.bond_to);
}

#[test]
fn it_passes_to_the_home_with_most_years_and_ends_with_nobody() {
    let mut case = Case::begun();
    let (keeper, friend, hungry) = (case.adults[0], case.adults[2], case.adults[3]);
    case.edit(|campaign, _| campaign.lives[friend].opinions = vec![(keeper, 60)]);
    case.starve(&[(hungry, 90)]);
    case.lay(1);
    // Whoever is left of the keeper's own home has as many years of it, but thinks nothing of them.
    case.leave(keeper);
    let will = case.campaign().laying(&case.world, case.custom());
    case.starve(&[(hungry, 90)]);
    case.lay(2);
    assert_eq!(case.custom().keeper, friend);
    assert_eq!(will.custom.keeper, friend);
    assert!(case.table().handed_on && case.told().text.contains(" toma de "));
    assert_eq!(case.told().actors, [friend]);
    // Nobody of the homes that paid is left.
    let paid: Vec<usize> = case.custom().homes.iter().map(|&(home, _)| home).collect();
    let left: Vec<usize> = paid
        .iter()
        .flat_map(|&home| case.campaign().homes[home].members.clone())
        .collect();
    for id in left {
        case.leave(id);
    }
    case.lay(3);
    assert_eq!(case.count(), 0);
    assert!(
        case.told().text.contains("nadie la toma"),
        "{}",
        case.told().text
    );
}

#[test]
fn an_end_after_a_year_without_bread_is_told_as_an_end() {
    let mut case = Case::begun();
    let keeper = case.adults[0];
    case.edit(|campaign, _| campaign.customs.kept[0].missed = 1);
    case.leave(keeper);
    case.edit(|campaign, _| campaign.customs.kept[0].homes.clear());
    case.lay(1);
    let told = case.told();
    assert!(told.text.contains("nadie la toma") && told.actors.is_empty());
    assert_eq!(case.count(), 0);
}

#[test]
fn asked_ahead_it_is_what_then_happens() {
    let mut case = Case::begun();
    case.starve(&[(case.adults[3], 40), (case.adults[4], 90)]);
    let day = rules().kinds[case.custom().kind as usize].of_year;
    case.edit(|campaign, _| campaign.day = day + DAYS_PER_YEAR - 1);
    let (mut ahead, to) = case.campaign().next_table(&case.world, TOWN).unwrap();
    assert_eq!(to, 1);
    case.lay(1);
    ahead.custom.last = case.custom().last;
    assert_eq!(&ahead, case.table());
}

#[test]
fn a_usual_year_is_no_news() {
    let mut case = Case::begun();
    case.lay(1);
    assert!(!case.campaign().is_routine(case.told().id));
    case.lay(2);
    assert!(case.campaign().is_routine(case.told().id));
}

#[test]
fn the_digest_sees_the_customs() {
    let mut case = Case::begun();
    let digest = |case: &Case| crate::replay::state_digest(&case.world);
    let before = digest(&case);
    case.edit(|campaign, _| campaign.customs.kept[0].missed += 1);
    assert_ne!(digest(&case), before);
}

#[test]
fn a_cost_is_shared_out_to_the_last_coin() {
    for (shares, cost) in [
        (vec![(1, 7), (4, 7), (9, 3)], 11),
        (vec![(2, 1), (3, 1)], 1),
        (vec![], 0),
    ] {
        let parts = split(&shares, cost);
        assert_eq!(parts.iter().map(|&(_, part)| part).sum::<u64>(), cost);
        for (home, part) in parts {
            assert!(shares
                .iter()
                .any(|&(other, share)| other == home && part <= share));
        }
    }
}

#[test]
fn an_event_leads_to_its_own_table_and_to_all_who_ate_at_it() {
    let mut case = Case::begun();
    let begun = case.custom().event;
    let keeper = case.custom().keeper;
    // Another of its kind that is laid the same day, kept by somebody else.
    let other = case.adults[2];
    case.edit(|campaign, _| {
        let mut second = campaign.customs.kept[0].clone();
        (second.founder, second.keeper) = (other, other);
        second.homes = vec![(campaign.lives[other].household, 0)];
        campaign.customs.kept.push(second);
    });
    let hungry = [case.adults[3], case.adults[4]];
    case.starve(&[(hungry[0], 90), (hungry[1], 80)]);
    case.lay(1);
    let told: Vec<_> = {
        let events = case.campaign().events().rev();
        let customs = events.filter(|event| event.kind == EventKind::Custom);
        customs.take(2).map(|event| event.id).collect()
    };
    // Whoever each event names keeps the table it leads to, and the first one laid fed the hungry.
    let mut fed = Vec::new();
    for &event in &told {
        let keeper = case.campaign().events[event].actors[0];
        let table = case.campaign().table_of(event).unwrap();
        assert_eq!(table.custom.keeper, keeper);
        fed.push((keeper, table.eats.clone()));
    }
    fed.sort_unstable();
    assert_eq!(fed.iter().map(|&(id, _)| id).collect::<Vec<_>>(), {
        let mut both = [keeper, other];
        both.sort_unstable();
        both
    });
    assert!(case.campaign().table_of(begun).is_none());
    let event = told.into_iter().find(|&event| {
        let table = case.campaign().table_of(event).unwrap();
        table.eats == hungry
    });
    case.leave(hungry[0]);
    let table = case.campaign().table_of(event.unwrap()).unwrap();
    assert_eq!(table.eats, hungry);
}

/// Whoever hates the keeper and eats at their table hates them a little less. A game from before the inner
/// life keeps what it did.
#[test]
fn whoever_hates_the_keeper_thinks_a_little_better_of_them_too() {
    let bond = rules().table.bond;
    for (inner, after) in [(true, -90 + bond), (false, -100)] {
        let mut case = Case::begun();
        let (keeper, fed) = (case.adults[0], case.adults[2]);
        case.starve(&[(fed, 60)]);
        case.edit(|campaign, _| {
            if inner {
                campaign.psyche_turn_on();
            }
            campaign.lives[fed].opinions = vec![(keeper, -90)];
        });
        case.lay(1);
        assert_eq!(case.campaign().opinion_of(fed, keeper), after, "{inner}");
    }
}

//! What comes of a town's table with the years: what wears off of it and what does not, whoever takes it
//! on, a year without bread, its end, and two on one day.
use super::super::super::customs::Asked;
use super::super::rules::{rules, Wears};
use super::anniversary::{famine_in, lived};
use super::stress::feel;
use super::table::{Case, NO, NOBODY, TOWN, YES};
use super::*;
use Feeling::{Fear, Gratitude, Grief, Joy, Shame};

/// Hunger is real each time, and the joy of laying it is not new each year.
#[test]
fn eating_is_whole_every_year_and_the_joy_wears_off_by_the_years() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer, eats] = case.adults[..4] else {
        unreachable!()
    };
    let years: Vec<[u8; 3]> = (0..10)
        .map(|_| {
            case.forget();
            case.hungry(&[eats]);
            case.lay();
            let of = |id, feeling| feels(&case.world, id, feeling);
            [of(eats, Gratitude), of(keeper, Joy), of(payer, Joy)]
        })
        .collect();
    assert_eq!(
        years[..4],
        [[40, 20, 10], [40, 16, 8], [40, 12, 6], [40, 8, 4]]
    );
    assert!(years[4..].iter().all(|year| *year == [40, 8, 4]));
}

/// Ten years of it, and everything else that is told of customs or of anything is as new as ever.
#[test]
fn ten_years_of_it_dull_nothing_else() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer, eats] = case.adults[..4] else {
        unreachable!()
    };
    let before = [keeper, payer].map(|id| mind(&case.world, id).habits.clone());
    for _ in 0..10 {
        case.hungry(&[eats]);
        case.lay();
    }
    let after = [keeper, payer].map(|id| mind(&case.world, id).habits.clone());
    assert_eq!(before, after);
    case.forget();
    for id in [keeper, payer, eats] {
        tell(&mut case.world, EventKind::Illness, TOWN, &[id]);
    }
    day_ends(&mut case.world);
    for id in [keeper, payer, eats] {
        assert_eq!(case.felt(id), [(Fear, 60)]);
    }
    // Whoever ate for ten years helps to pay one, takes it on, and is as glad as anybody.
    campaign(&mut case.world).lives[eats].hunger = 0;
    case.hungry(&[case.adults[5]]);
    case.lay();
    case.goes(keeper);
    let ask = Asked::Take {
        event: case.custom().event,
    };
    with(&mut case.world, |campaign, world| {
        campaign.act_custom(world, eats, ask, YES, true)
    });
    case.lay();
    assert_eq!(case.custom().keeper, eats);
    assert_eq!(case.felt(eats), [(Joy, 50)]);
}

/// Every row of it that wears off by the years is told every year, and no other.
#[test]
fn only_what_comes_every_year_wears_off() {
    let of_it = rules().appraisals.iter();
    let of_it = of_it.filter(|entry| entry.kind == EventKind::Custom);
    let mut rows = 0;
    for entry in of_it {
        rows += 1;
        let by_the_year = entry.wears == Wears::Day;
        assert_eq!(by_the_year, entry.tone == 3, "{}", entry.tone);
        assert!(!matches!(entry.wears, Wears::Kind(_)), "{}", entry.tone);
        for to in entry.reach.iter().flatten() {
            let blow = to.blow.as_ref().unwrap();
            assert!(blow.for_life.is_none() && !blow.apart && !blow.betrays);
            // Nor could a child of ordinary nerves or the worst there are be marked by it for life.
            assert!(u32::from(blow.amount) * 150 / 100 < rules().memory.formative_from.into());
        }
    }
    assert_eq!(rows, 6);
}

#[test]
fn whoever_takes_it_on_is_proud_and_goes_on_mourning() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, heir, eats] = case.adults[..4] else {
        unreachable!()
    };
    case.likes(heir, keeper, 80);
    case.hungry(&[eats]);
    case.lay();
    dies(&mut case.world, keeper, DeathCause::OldAge, None);
    day_ends(&mut case.world);
    case.forget();
    feel(&mut case.world, heir, Grief, 90);
    let griefs = mind(&case.world, heir).griefs.clone();
    assert_eq!(griefs.len(), 1);
    case.hungry(&[eats]);
    let told = case.lay();
    assert_eq!(case.custom().keeper, heir);
    assert_eq!(case.felt(heir), [(Joy, 50), (Grief, 90)]);
    assert_eq!(mind(&case.world, heir).griefs, griefs);
    assert_eq!(case.remembered(heir), [(told, Joy)]);
    // To whom they owe it now.
    let memory = &mind(&case.world, eats).memories[0];
    assert_eq!(memory.blame, Blame::Person(heir));
}

#[test]
fn a_year_without_bread_shames_the_keeper_a_little_and_nobody_else() {
    let mut case = Case::kept(&[2]);
    let (keeper, eats) = (case.adults[0], case.adults[3]);
    case.no_bread();
    case.hungry(&[eats]);
    let told = case.lay();
    assert!(case.campaign().table_of(told).unwrap().missed);
    assert_eq!(case.felt(keeper), [(Shame, 15)]);
    assert_eq!(case.moved_but(&[keeper]), NOBODY);
    assert_eq!(case.remembered(keeper), []);
}

/// It is theirs from that day, and what lies ahead is more than that year.
#[test]
fn whoever_takes_it_on_in_a_year_without_bread_is_proud() {
    let mut case = Case::kept(&[2]);
    let (keeper, heir, eats) = (case.adults[0], case.adults[2], case.adults[3]);
    case.hungry(&[eats]);
    case.lay();
    case.goes(keeper);
    case.no_bread();
    case.hungry(&[eats]);
    let told = case.lay();
    let table = case.campaign().table_of(told).unwrap();
    assert!(table.missed && table.handed_on);
    assert_eq!(case.felt(heir), [(Joy, 50)]);
}

#[test]
fn its_end_for_want_of_bread_shames_the_keeper_more_and_saddens_who_paid() {
    let mut case = Case::kept(&[2, 4]);
    let [keeper, _, payer, eats, gone] = case.adults[..5] else {
        unreachable!()
    };
    case.hungry(&[eats]);
    case.lay();
    case.no_bread();
    for _ in 0..2 {
        case.hungry(&[eats]);
        case.lay();
    }
    // They live elsewhere now.
    for id in case.at_home(gone).into_iter().chain([gone]) {
        case.world.people[id].town = 1;
    }
    case.forget();
    case.hungry(&[eats]);
    let told = case.lay();
    assert!(case.campaign().table_of(told).unwrap().ends);
    assert_eq!(case.felt(keeper), [(Shame, 45)]);
    assert_eq!(case.remembered(keeper), [(told, Shame)]);
    assert_eq!(case.felt(payer), [(Grief, 15)]);
    assert_eq!(case.remembered(payer), []);
    let month = case.world.month();
    for id in case.moved_but(&[keeper, payer]) {
        assert_eq!(case.felt(id), [(Grief, 15)]);
        assert!(case.world.people[id].age(month) >= 16);
        let near = [keeper, payer].map(|id| case.at_home(id)).concat();
        assert!(near.contains(&id), "{id}");
    }
}

/// Not even whoever paid for it: they could have gone on with it.
#[test]
fn nobody_feels_the_end_of_one_that_nobody_takes_on() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer, eats] = case.adults[..4] else {
        unreachable!()
    };
    case.hungry(&[eats]);
    case.lay();
    let mate = case.at_home(keeper)[0];
    case.goes(keeper);
    let event = case.custom().event;
    for id in [payer, mate] {
        with(&mut case.world, |campaign, world| {
            campaign.act_custom(world, id, Asked::Take { event }, NO, true)
        });
    }
    let told = case.lay();
    let table = case.campaign().table_of(told).unwrap();
    assert!(table.ends && !table.missed);
    assert_eq!(case.moved_but(&[]), NOBODY);
}

/// Each is felt by its own people, with its own keeper and its own years.
#[test]
fn two_tables_on_one_day_are_two() {
    let mut world = island(1_100);
    // The famine falls on the day of the first catch.
    campaign(&mut world).day = DAYS_PER_YEAR + 60;
    let famine = famine_in(world, &[]);
    let (event, about) = (famine.event, famine.about);
    assert_eq!(about % DAYS_PER_YEAR, 60);
    let adults = neighbours(&famine.world, TOWN, 12);
    let world = famine.world;
    let mut case = Case { world, adults }.fed();
    let [one, hungry, other, eats, payer] = case.adults[..5] else {
        unreachable!()
    };
    with(&mut case.world, |campaign, world| {
        campaign.test_holds(world, &[(other, lived(event, true))]);
    });
    let cause = case.went_hungry(hungry);
    case.begins(one, cause, CustomKind::FirstCatch);
    case.lay();
    case.begins(other, cause, CustomKind::TableOfTheDay);
    case.likes(payer, other, 20);
    case.hungry(&[eats]);
    case.forget();
    case.lay();
    let tables = case.campaign().events().rev();
    let tables = tables.filter(|event| event.kind == EventKind::Custom);
    let tables: Vec<&Table> = tables
        .take(2)
        .map(|event| case.campaign().table_of(event.id).unwrap())
        .collect();
    let keepers: Vec<usize> = tables.iter().map(|table| table.custom.keeper).collect();
    assert!(keepers.contains(&one) && keepers.contains(&other));
    // The second year of one is the first of the other.
    assert_eq!(case.felt(one), [(Joy, 16)]);
    assert_eq!(case.felt(other), [(Joy, 20)]);
    // They were still hungry after the first, and owe something to each.
    assert!(tables.iter().all(|table| table.eats == [eats]));
    assert_eq!(case.felt(eats), [(Gratitude, 80)]);
    let memories = mind(&case.world, eats).memories.iter();
    let mut owed: Vec<Blame> = memories.map(|memory| memory.blame).collect();
    owed.sort_by_key(|blame| *blame != Blame::Person(one));
    assert_eq!(owed, [one, other].map(Blame::Person));
    for keeper in [one, other] {
        assert_eq!(case.campaign().opinion_of(eats, keeper), 6);
        let reason = case.campaign().opinion_reason(eats, keeper).unwrap();
        let table = case.campaign().table_of(reason).unwrap();
        assert_eq!(table.custom.keeper, keeper);
    }
}

//! What the card says, and what it does not.
use super::*;

#[test]
fn a_card_with_two_options_refuses_a_third() {
    let mut case = case();
    let card = case.world.moment(case.head).unwrap();
    let labels: Vec<_> = card.options.iter().map(|option| option.label).collect();
    assert_eq!(labels, ["Marcharse", "Quedarse"]);
    assert!(card.options.iter().all(|option| option.blocked.is_none()));
    let before = whole(&case);
    assert_eq!(case.answer(2), Err("Opción desconocida."));
    assert_eq!(whole(&case), before);
    assert!(case.world.moment(case.head).is_some());
    case.answer(STAY).unwrap();
}

#[test]
fn the_card_says_how_long_where_to_and_who_is_there() {
    let mut case = case();
    let (origin, destination) = (case.origin, case.destination);
    let members = case.members(case.home);
    for &id in &members {
        case.edit().lives[id].opinions.clear();
    }
    let shown = |case: &Case| case.world.moment(case.head).unwrap().situation;
    let text = shown(&case);
    for part in [
        format!("La crisis de {} dura ya 3 meses", TOWN_NAMES[origin]),
        format!("marcharse a {}", TOWN_NAMES[destination]),
        format!("En {} hay sequía", TOWN_NAMES[origin]),
        format!(
            "En {} no faltan ni la comida ni el agua.",
            TOWN_NAMES[destination]
        ),
        "Allí no vive nadie a quien en casa se aprecie.".into(),
    ] {
        assert!(text.contains(&part), "{text}");
    }
    assert!(!text.contains('{'), "{text}");
    // Someone two of them like is one person; someone they dislike is none.
    let there: Vec<_> = case.world.residents(destination).take(3).collect();
    case.edit().lives[members[0]].opinions = vec![(there[0], 9), (there[1], -9)];
    case.edit().lives[members[1]].opinions = vec![(there[0], 9)];
    assert!(shown(&case).contains("Allí vive una persona a la que"));
    case.edit().lives[members[1]].opinions = vec![(there[2], 9)];
    assert!(shown(&case).contains("Allí viven 2 personas a las que"));
}

/// The part of the card about each town.
fn towns(case: &Case) -> [String; 2] {
    let text = case.world.moment(case.head).unwrap().situation;
    [case.origin, case.destination].map(|town| {
        let from = text.find(&format!("En {} ", TOWN_NAMES[town])).unwrap();
        let end = text[from..].find('.').unwrap();
        let start = format!("En {} ", TOWN_NAMES[town]).len();
        text[from + start..from + end].to_owned()
    })
}

/// Sets how much of the food of a day is missing.
fn hunger(case: &mut Case, town: usize, percent: u32) {
    let daily = &mut case.edit().markets[town].daily;
    daily.demand = 1_000;
    daily.missing_grain = 10 * percent;
    daily.unaffordable = 0;
}

/// The month's crises are counted again.
fn count(case: &mut Case) {
    case.with(|campaign, world| campaign.monthly_migration(world));
}

const FINE: &str = "no faltan ni la comida ni el agua";

#[test]
fn the_card_names_the_crisis_it_is() {
    type Change = fn(&mut Case);
    let drought: Change = |case| case.world.towns[case.origin].order = Some((Decree::Drought, 9));
    let food: Change = |case| hunger(case, case.origin, 30);
    let houses: Change = |case| {
        let origin = case.origin;
        case.edit().damage[origin].homes_missing = 1_000;
    };
    let grief: Change = |case| {
        let origin = case.origin;
        case.edit().grievance[origin] = 150;
    };
    let mut base = case();
    base.world.towns[base.origin].order = None;
    base.world.towns[base.origin].weather = 100;
    let origin = base.origin;
    hunger(&mut base, origin, 0);
    let lost = "faltan muchas casas desde el último desastre";
    let hurt = "la gente sigue dolida por el último desastre";
    for (changes, says) in [
        (vec![drought], "hay sequía".to_owned()),
        (vec![food], "escasea la comida".into()),
        (vec![houses], lost.into()),
        (vec![grief], hurt.into()),
        (vec![houses, grief], format!("{lost} y {hurt}")),
        (
            vec![drought, food, grief],
            format!("hay sequía, escasea la comida y {hurt}"),
        ),
    ] {
        let mut case = base.clone();
        for change in changes {
            change(&mut case);
        }
        count(&mut case);
        assert!(case.campaign().crisis[origin] > 0);
        assert_eq!(towns(&case), [says, FINE.to_owned()]);
    }
    // The crisis is over, or what is left of it is no crisis.
    for percent in [0, 29] {
        let mut case = base.clone();
        hunger(&mut case, origin, percent);
        count(&mut case);
        assert_eq!(case.campaign().crisis[origin], 0);
        let over = "lo peor parece haber pasado".to_owned();
        assert_eq!(towns(&case), [over, FINE.to_owned()]);
    }
}

#[test]
fn a_little_hunger_counts_only_where_they_would_go() {
    let mut case = case();
    let town = case.destination;
    for (percent, there) in [(1, false), (2, true), (29, true)] {
        hunger(&mut case, town, percent);
        let short = |leaving| case.campaign().troubles(&case.world, town, leaving)[FOOD];
        assert_eq!((short(true), short(false)), (false, there), "{percent}");
    }
    let place = TOWN_NAMES[town];
    let water = [false, false, true, false, false];
    let food = [false, true, false, false, false];
    for (troubles, leaving, says) in [
        (water, true, "queda poca agua en los pozos"),
        (food, true, "escasea la comida"),
        (food, false, "la comida no llega para todos"),
        ([false; 5], false, FINE),
    ] {
        let text = town_state(town, troubles, leaving);
        assert_eq!(text, format!("En {place} {says}."));
    }
}

/// The grievance fades the same day, after the crisis was counted.
#[test]
fn a_grievance_that_has_faded_since_is_named() {
    let mut case = eve();
    let origin = case.origin;
    case.world.towns[origin].order = None;
    case.world.towns[origin].weather = 100;
    case.edit().grievance[origin] = 200;
    case.world.advance_day();
    assert_eq!(case.campaign().crisis[origin], 3);
    assert_eq!(case.campaign().grievance[origin], 120);
    let hurt = "la gente sigue dolida por el último desastre";
    assert_eq!(towns(&case), [hurt, FINE]);
}

#[test]
fn without_the_layer_no_reason_is_kept() {
    let mut case = eve();
    case.edit().surprises_on = false;
    case.world.advance_day();
    let campaign = case.campaign();
    assert_eq!(campaign.crisis[case.origin], 3);
    assert_eq!(campaign.moments.crises, [[false; 5]; MAX_TOWNS]);
}

/// A disaster may weigh on the other town and still not close it.
#[test]
fn a_disaster_there_is_told_too() {
    let mut case = case();
    let town = case.destination;
    case.edit().grievance[town] = 150;
    let hurt = "la gente sigue dolida por el último desastre";
    assert_eq!(towns(&case)[1], hurt);
}

#[test]
fn printing_does_not_say_what_character_would_do() {
    let printed = [GO, STAY].map(|usual| {
        let mut case = case();
        case.edit().moments.waiting[0].usual = usual;
        let card = case.world.moment(case.head);
        (format!("{:?}", case.campaign().moments), card)
    });
    assert!(printed[0].0.contains("Leaving"));
    assert_eq!(printed[0], printed[1]);
}

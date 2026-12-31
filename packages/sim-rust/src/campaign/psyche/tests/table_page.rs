//! What a page says of a town's table: true whenever it is read, of a man, a woman or the dead.
use super::breaks::breaks;
use super::stress::feel;
use super::table_case::{case, case_after_a_famine, Case};
use super::view::{lines, name, view};
use super::*;

/// What is said of the strongest thing somebody feels.
fn says(case: &Case, person: usize) -> String {
    view(&case.world, person).feelings[0].about.clone()
}

/// So that what they feel of it reaches the page by itself.
fn tender(case: &mut Case) {
    for life in &mut campaign(&mut case.world).lives {
        life.traits[4] = 250;
    }
}

/// Somebody dies long after the day was judged, with what they felt.
fn is_gone(case: &mut Case, person: usize) {
    dies(&mut case.world, person, DeathCause::OldAge, None);
}

#[test]
fn the_page_says_what_one_that_begins_is_to_whom() {
    let mut case = case();
    let (founder, hungry) = (case.adults[0], case.adults[1]);
    case.begun(founder, hungry);
    tender(&mut case);
    day_ends(&mut case.world);
    let own = "por empezar una mesa para quien no tiene pan";
    let thanks = format!("hacia {}, {own}", name(&case.world, founder));
    assert_eq!(says(&case, founder), own);
    assert_eq!(says(&case, hungry), thanks);
    is_gone(&mut case, hungry);
    let said = format!("Al morir: gratitud fuerte {thanks}.");
    assert_eq!(lines(&case.world, hungry)[0], said);
}

#[test]
fn the_page_says_what_a_table_was_to_each() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, payer, eats] = case.adults[..4] else {
        unreachable!()
    };
    case.hungry(&[eats]);
    tender(&mut case);
    // It is so little that only what else they are glad of brings it to the page.
    feel(&mut case.world, payer, Feeling::Joy, 20);
    let told = case.lay();
    let keeps = "por poner la mesa para quien no tiene pan";
    let pays = "por ayudar a pagar la mesa para quien no tiene pan";
    let ate = format!(
        "hacia {}, por el pan de la mesa para quien no tiene",
        name(&case.world, keeper)
    );
    assert_eq!(says(&case, keeper), keeps);
    assert_eq!(says(&case, payer), pays);
    assert_eq!(says(&case, eats), ate);
    // Felt and not remembered, and it can be opened all the same.
    assert!(view(&case.world, keeper).memories.is_empty());
    assert_eq!(view(&case.world, keeper).feelings[0].event, Some(told));
    for (person, words) in [(keeper, keeps), (payer, pays), (eats, &ate)] {
        is_gone(&mut case, person);
        let line = &lines(&case.world, person)[0];
        assert!(
            line.starts_with("Al morir: ") && line.contains(words),
            "{line}"
        );
    }
}

/// Whoever is not that tender feels it too little to remember it, and the page still says of what.
#[test]
fn a_thanks_that_is_not_remembered_has_its_words() {
    let mut case = Case::kept(&[2]);
    let eats = case.adults[3];
    case.hungry(&[eats]);
    campaign(&mut case.world).lives[eats].traits[4] = 40;
    feel(&mut case.world, eats, Feeling::Gratitude, 20);
    case.lay();
    assert!(mind(&case.world, eats).memories.is_empty());
    assert_eq!(
        says(&case, eats),
        "por el pan de la mesa para quien no tiene"
    );
}

/// Also when they feel it too little to remember it.
#[test]
fn a_keeper_who_eats_at_their_own_table_owes_it_to_nobody() {
    for (nerves, remembers) in [(250, true), (40, false)] {
        let mut case = Case::kept(&[2]);
        let keeper = case.adults[0];
        case.hungry(&[keeper]);
        campaign(&mut case.world).lives[keeper].traits[4] = nerves;
        feel(&mut case.world, keeper, Feeling::Gratitude, 20);
        case.lay();
        assert_eq!(!mind(&case.world, keeper).memories.is_empty(), remembers);
        assert_eq!(says(&case, keeper), "por el pan de su propia mesa");
    }
}

/// Whoever is calm feels that one begins too little to remember it, and the page still says of what.
#[test]
fn a_beginning_that_is_not_remembered_has_its_words() {
    let mut case = case();
    let (founder, hungry) = (case.adults[0], case.adults[1]);
    case.begun(founder, hungry);
    for (id, feeling) in [(founder, Feeling::Joy), (hungry, Feeling::Gratitude)] {
        campaign(&mut case.world).lives[id].traits[4] = 0;
        feel(&mut case.world, id, feeling, 40);
    }
    day_ends(&mut case.world);
    for id in [founder, hungry] {
        assert!(mind(&case.world, id).memories.is_empty());
        assert_eq!(
            says(&case, id),
            "por empezar una mesa para quien no tiene pan"
        );
    }
}

/// The table of a day of remembrance is laid that same day, and the grief of the day is still for the
/// day: whether they remember the table or are too calm to, and whichever is told first.
#[test]
fn whoever_eats_and_mourns_on_one_day_grieves_for_the_day() {
    for (nerves, table_first) in [(50, true), (40, true), (40, false)] {
        let (mut case, event) = case_after_a_famine();
        let [keeper, hungry, _, eats] = case.adults[..4] else {
            unreachable!()
        };
        case.mourn(event, &[keeper, eats]);
        let cause = case.went_hungry(hungry);
        case.begins(keeper, cause, CustomKind::TableOfTheDay);
        for year in 1..=2 {
            case.forget();
            campaign(&mut case.world).lives[eats].traits[4] = nerves;
            case.hungry(&[eats]);
            feel(&mut case.world, eats, Feeling::Grief, 60);
            if table_first {
                case.comes();
                with(&mut case.world, |campaign, world| campaign.keep_days(world));
            } else {
                let days = case.campaign().days_to_table(case.custom());
                with(&mut case.world, |campaign, world| {
                    campaign.day += days;
                    world.month = campaign.day / DAYS_PER_MONTH;
                    campaign.keep_days(world);
                    campaign.lay_tables(world);
                });
            }
            day_ends(&mut case.world);
            let remembers = !mind(&case.world, eats).memories.is_empty();
            assert_eq!(remembers, nerves == 50);
            let page = view(&case.world, eats).feelings;
            let grief = page.iter().find(|line| line.feeling == Feeling::Grief);
            let day = "por quienes perdió, al recordar el hambre del año 2";
            let of = (nerves, table_first, year);
            assert_eq!(grief.unwrap().about, day, "{of:?}");
        }
    }
}

/// The page has said already that leaving it is what broke them.
#[test]
fn what_broke_a_keeper_is_not_said_twice() {
    let mut case = Case::kept(&[2]);
    let (keeper, eats) = (case.adults[0], case.adults[3]);
    case.no_bread();
    for _ in 0..3 {
        case.forget();
        case.hungry(&[eats]);
        case.lay();
    }
    let told = case.last();
    assert!(case.campaign().table_of(told).unwrap().ends);
    let (_, cause, _) = breaks(&mut case.world, keeper);
    assert_eq!(cause, told);
    let (_, crisis) = mind(&case.world, keeper).crisis.unwrap();
    let lately = |case: &Case| case.campaign().weighed_lately(&case.world, keeper, crisis);
    assert_eq!(lately(&case), None);
    // Not even if it was noted as a day that is not remembered.
    let of = &mind(&case.world, keeper).memories[0].latest;
    let day = super::super::anniversary::Stirred {
        event: told,
        day: of.day,
        feeling: Feeling::Shame,
        amount: of.amount,
        role: of.role,
        tone: of.tone,
        kind: Calamity::Hunger,
        year: 1,
    };
    campaign(&mut case.world).psyche.minds[keeper].stirred = Some(day);
    assert_eq!(lately(&case), None);
}

#[test]
fn the_page_says_who_took_it_on_who_could_not_lay_it_and_how_it_ended() {
    let mut case = Case::kept(&[2]);
    let [keeper, _, heir, eats] = case.adults[..4] else {
        unreachable!()
    };
    case.hungry(&[eats]);
    case.lay();
    case.goes(keeper);
    tender(&mut case);
    case.hungry(&[eats]);
    case.lay();
    let takes = "por hacerse cargo de la mesa para quien no tiene pan";
    assert_eq!(says(&case, heir), takes);
    let mate = case.grown_at_home(heir);
    case.no_bread();
    let mut said = Vec::new();
    for _ in 0..3 {
        case.forget();
        tender(&mut case);
        case.hungry(&[eats]);
        case.lay();
        said.push(says(&case, heir));
    }
    let missed = "por no poder poner la mesa para quien no tiene pan";
    let ended = "por tener que dejar la mesa para quien no tiene pan";
    assert_eq!(said, [missed, missed, ended]);
    let lost = "por el final de la mesa para quien no tiene pan";
    assert_eq!(says(&case, mate), lost);
    for (person, words) in [(heir, ended), (mate, lost)] {
        is_gone(&mut case, person);
        let line = &lines(&case.world, person)[0];
        assert!(
            line.starts_with("Al morir: ") && line.contains(words),
            "{line}"
        );
    }
}

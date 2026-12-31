//! What a page says of a town's table: true whenever it is read, of a man, a woman or the dead.
use super::stress::feel;
use super::table::{case, Case};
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

#[test]
fn a_keeper_who_eats_at_their_own_table_owes_it_to_nobody() {
    let mut case = Case::kept(&[2]);
    let keeper = case.adults[0];
    case.hungry(&[keeper]);
    tender(&mut case);
    case.lay();
    assert_eq!(says(&case, keeper), "por el pan de su propia mesa");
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

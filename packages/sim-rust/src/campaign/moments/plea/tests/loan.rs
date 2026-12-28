//! The loan of a plea beside the neighbour's loan of the hunger card and those of credit.
use super::*;

fn lent() -> Case {
    let mut case = case();
    case.answer(LEND).unwrap();
    case
}

/// Lives on until the day before `due`, leaves the asker's home with `coins`, and one day more.
fn until(case: &mut Case, due: u32, coins: u64) {
    while case.campaign().day + 1 < due {
        case.world.advance_day();
    }
    let home = case.campaign().lives[case.asker].household;
    let town = case.campaign().homes[home].town;
    let campaign = case.edit();
    campaign.homes[home].coins = coins;
    if coins == 0 {
        campaign.markets[town].firm = 0;
    }
    case.world.advance_day();
}

#[test]
fn a_loan_comes_due_like_any_other() {
    let mut case = lent();
    let (asker, asked) = (case.asker, case.asked);
    let told = case.campaign().events.len() - 1;
    let debt = case.campaign().obligation(asker).unwrap();
    let amount = case.campaign().events[told]
        .text
        .split(' ')
        .find_map(|word| word.parse::<u64>().ok())
        .unwrap();
    assert_eq!((debt.creditor, debt.event), (asked, told));
    assert_eq!((debt.amount, debt.due), (amount + amount / 10, 2 * MONTH));
    // The same terms as the hunger card's.
    assert_eq!((debt.opinion_repaid, debt.opinion_defaulted), (15, 40));
    assert_eq!(debt.standing_repaid, [1, 4]);
    assert_eq!(debt.standing_defaulted, [-3, -8]);
    let ends = |case: &Case, text: &str| {
        let campaign = case.campaign();
        let mut events = campaign.events().filter(|event| event.cause == Some(told));
        events
            .find(|event| event.text.contains(text))
            .map(|event| event.id)
    };

    let mut paid = case.clone();
    until(&mut paid, debt.due, COINS);
    assert!(paid.campaign().obligation(asker).is_none());
    let event = ends(&paid, "devolvió").unwrap();
    assert!(paid.campaign().moments.harmless(event));

    until(&mut case, debt.due, 0);
    let late = case.campaign().obligation(asker).unwrap();
    assert!(late.amount > debt.amount);
    until(&mut case, late.due, 0);
    assert!(case.campaign().obligation(asker).is_none());
    let event = ends(&case, "se dio por perdida").unwrap();
    assert!(!case.campaign().moments.harmless(event));
}

/// Owing someone, or the lenders of the credit layer.
fn indebted(credit: bool) -> Case {
    let mut case = case();
    let (asker, asked) = (case.asker, case.asked);
    let poor = case.homes[0];
    let campaign = case.edit();
    if credit {
        campaign.credit_turn_on();
        campaign.credit_earned(poor, 0);
        campaign.lending.debt[poor] = 50;
    } else {
        let creditor = campaign.homes[campaign.lives[asked].household].members[0];
        let event = campaign.events.len() - 1;
        campaign.owe(asker, creditor, 50, event, cards::neighbour_loan());
    }
    case
}

#[test]
fn whoever_owes_already_is_not_lent_to() {
    for credit in [false, true] {
        let mut case = indebted(credit);
        let card = case.world.moment(case.asked).unwrap();
        let reason = "Ya debe a otra persona.";
        assert_eq!(card.options[GIVE].blocked, None);
        assert_eq!(card.options[LEND].blocked, Some(reason));
        let (coins, regard) = (case.coins(), case.regard());
        assert_eq!(case.answer(LEND), Err(reason));
        case.edit().moments.waiting[0].usual = LEND;
        case.world.answer(case.asked, None).unwrap();
        assert_eq!(case.coins(), coins);
        assert_eq!(case.regard()[0], regard[0] - 8, "it was refused");
    }
}

#[test]
fn a_home_that_owes_the_lenders_does_not_ask() {
    let mut case = indebted(true);
    let poor = case.homes[0];
    let pleader = |case: &Case| case.campaign().pleader(&case.world, poor);
    assert_eq!(pleader(&case), None);
    case.edit().lending.debt[poor] = 0;
    assert_eq!(pleader(&case), Some(case.asker));
    // A favour owed to a neighbour leaves asking for a gift open.
    let case = indebted(false);
    assert_eq!(pleader(&case), Some(case.asker));
}

#[test]
fn a_home_lent_to_by_a_neighbour_borrows_from_nobody_else() {
    for (option, surprises) in [(LEND, true), (REFUSE, true), (LEND, false)] {
        let mut case = case();
        case.answer(option).unwrap();
        let poor = case.homes[0];
        let (day, town) = (MONTH + 1, case.campaign().homes[poor].town);
        let campaign = case.edit();
        campaign.surprises_on = surprises;
        campaign.credit_turn_on();
        campaign.credit_earned(poor, COINS);
        campaign.day = day;
        campaign.homes[poor].coins = 0;
        campaign.treasury[town] = 0;
        for id in campaign.homes[poor].members.clone() {
            campaign.lives[id].hunger = 30;
        }
        campaign.borrow_for_bread(poor);
        let borrows = campaign.household_debt(poor) > 0;
        assert_eq!(borrows, option == REFUSE || !surprises, "{option}");
    }
}

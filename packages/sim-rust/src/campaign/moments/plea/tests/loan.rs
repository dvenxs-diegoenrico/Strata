//! The loan of a plea beside the neighbour's loan of the hunger card and those of credit.
use super::super::super::careers::Job;
use super::*;

const YEAR: u32 = 336;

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

/// The home of the asker owes: this member of it a neighbour, or the lenders of the credit layer.
fn indebted(debtor: Option<usize>) -> Case {
    let mut case = case();
    let (asked, poor) = (case.asked, case.homes[0]);
    let campaign = case.edit();
    if let Some(debtor) = debtor {
        let event = campaign.events.len() - 1;
        campaign.owe(debtor, asked, 50, event, cards::neighbour_loan());
    } else {
        campaign.credit_turn_on();
        campaign.credit_earned(poor, 0);
        campaign.lending.debt[poor] = 50;
    }
    case
}

#[test]
fn a_home_where_anyone_owes_is_not_lent_to() {
    let base = case();
    let members = &base.campaign().homes[base.homes[0]].members;
    let mate = members.iter().copied().find(|&id| id != base.asker);
    assert!(mate.is_some());
    for debtor in [Some(base.asker), mate, None] {
        let mut case = indebted(debtor);
        let card = case.world.moment(case.asked).unwrap();
        let reason = "Ya tiene una deuda.";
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

/// It went hungry with the loan and all, so it asks: at first it did not, and neither does it in
/// a game from then.
#[test]
fn a_home_that_owes_the_lenders_asks_as_well() {
    let mut case = indebted(None);
    let poor = case.homes[0];
    let pleader = |case: &Case| case.campaign().pleader(&case.world, poor);
    assert_eq!(pleader(&case), Some(case.asker));
    case.edit().surprise_level = 0;
    assert_eq!(pleader(&case), None);
    case.edit().lending.debt[poor] = 0;
    assert_eq!(pleader(&case), Some(case.asker));
    // A favour owed to a neighbour leaves asking for a gift open.
    let case = indebted(Some(case.asker));
    assert_eq!(pleader(&case), Some(case.asker));
}

/// A home lent to by a neighbour borrows from the lenders as well, and pays each on its own.
#[test]
fn a_loan_of_each_kind_can_stand_and_each_is_settled() {
    let mut case = lent();
    let (asker, poor) = (case.asker, case.homes[0]);
    let town = case.campaign().homes[poor].town;
    let campaign = case.edit();
    campaign.credit_turn_on();
    campaign.credit_earned(poor, COINS);
    campaign.day += 1;
    campaign.homes[poor].coins = 0;
    campaign.treasury[town] = 0;
    for id in campaign.homes[poor].members.clone() {
        campaign.lives[id].hunger = 30;
    }
    let total = campaign.total_coins();
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.credit_totals().barred_days, 0);
    assert!(campaign.household_debt(poor) > 0 && campaign.obligation(asker).is_some());
    assert_eq!(campaign.total_coins(), total);
    let (claims, debts) = campaign.credit_books();
    assert_eq!(claims, debts);
    // Good wages, which pay both.
    let wages = campaign.markets[town].firm / 2;
    campaign.markets[town].firm -= wages;
    campaign.homes[poor].coins += wages;
    let (mut neighbour, mut lenders) = (None, None);
    for _ in 0..YEAR {
        case.world.advance_day();
        let campaign = case.campaign();
        assert_eq!(campaign.total_coins(), total, "day {}", campaign.day);
        if campaign.obligation(asker).is_none() {
            neighbour.get_or_insert(campaign.day);
        }
        if campaign.household_debt(poor) == 0 {
            lenders.get_or_insert(campaign.day);
        }
        if neighbour.is_some() && lenders.is_some() {
            break;
        }
    }
    assert_eq!(neighbour, Some(2 * MONTH), "on its own day");
    assert!(lenders.is_some() && lenders != neighbour, "{lenders:?}");
    let mut events = case.campaign().events();
    assert!(
        events.any(|event| event.actors.first() == Some(&asker) && event.text.contains("devolvió"))
    );
}

/// Someone in a high place whom the town stops trusting, and what their fall is blamed on.
fn fall(case: &mut Case, person: usize) -> Option<usize> {
    let track = case.campaign().jobs.values().next().unwrap().track;
    let job = Job {
        track,
        rank: 3,
        skill: 500,
        since: 0,
    };
    // Of working age and fed: nothing else brings them down.
    case.world.people[person].born = case.world.month as i32 - 40 * 12;
    case.edit().lives[person].hunger = 0;
    case.edit().jobs.insert(person, job);
    case.edit().standing.insert(person, [0, -50]);
    case.with(|campaign, world| campaign.monthly_careers(world));
    let mut events = case.campaign().events();
    let fell = events.rfind(|event| {
        event.kind == EventKind::Career
            && event.actors[..] == [person]
            && event.text.contains("perdió la confianza")
    });
    fell.expect("they fell").cause
}

#[test]
fn a_lender_does_not_fall_for_a_default() {
    for surprises in [true, false] {
        let mut case = lent();
        let (asker, asked) = (case.asker, case.asked);
        for _ in 0..2 {
            let due = case.campaign().obligation(asker).unwrap().due;
            until(&mut case, due, 0);
        }
        let mut events = case.campaign().events();
        let default = events
            .rfind(|event| event.text.contains("se dio por perdida"))
            .unwrap();
        assert_eq!(default.actors[..], [asker, asked]);
        let default = default.id;
        drop(events);
        case.edit().surprises_on = surprises;
        let mut own = case.clone();
        let mut debtor = case.clone();
        // Without the layer, as before it.
        assert_eq!(fall(&mut case, asked), (!surprises).then_some(default));
        assert_eq!(fall(&mut debtor, asker), Some(default));
        let town = own.world.people[asked].town;
        let text = String::new();
        let campaign = own.edit();
        let choice = campaign.event_add(EventKind::Choice, Some(town), &[asked], None, text);
        assert_eq!(fall(&mut own, asked), Some(choice));
    }
}

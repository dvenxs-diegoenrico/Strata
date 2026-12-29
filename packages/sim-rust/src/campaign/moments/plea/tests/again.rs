//! The same neighbour at the door again: the card says so, and how the last visit ended.
use super::*;

/// The asker's home goes hungry once more, and the next month whose dice are due ends.
fn again(case: &mut Case) -> Card {
    let (asker, homes) = (case.asker, case.homes);
    let season = case.campaign().surprise_rules().plea.season_days;
    let day = (case.campaign().day + season).next_multiple_of(MONTH);
    let campaign = case.edit();
    campaign.homes[homes[0]].coins = 0;
    campaign.homes[homes[1]].coins = COINS;
    campaign.lives[asker].hunger = 30;
    campaign.lives[asker].unfed_unaffordable = 5;
    case.month(day);
    assert_eq!(case.world.moment_kind(case.asked), Some(MomentKind::Plea));
    case.world.moment(case.asked).unwrap()
}

#[test]
fn a_neighbour_who_returns_is_known_and_the_card_tells_how_it_ended() {
    let mut case = case();
    let first = case.world.moment(case.asked).unwrap().situation;
    assert!(!first.contains("La última vez"), "{first}");
    let mut before = first;
    for (turn, answer) in [GIVE, REFUSE, LEND, GIVE, REFUSE, GIVE, GIVE]
        .into_iter()
        .enumerate()
    {
        let (amount, asker) = (case.amount(), case.asker);
        case.answer(answer).unwrap();
        let debt = case.campaign().obligation(asker);
        assert_eq!(debt.is_some(), answer == LEND);
        let card = again(&mut case);
        let ending = match answer {
            GIVE => "La última vez le diste lo que pedía.".to_owned(),
            LEND => format!(
                "La última vez se lo prestaste, y aún te debe {}.",
                coins(amount + amount / 10)
            ),
            _ => "La última vez le dijiste que no.".to_owned(),
        };
        assert!(card.situation.ends_with(&ending), "{}", card.situation);
        assert!(card.situation.contains(&coins(case.amount())));
        assert!(!card.situation.contains('{'), "{}", card.situation);
        assert_ne!(card.situation, before);
        if card.situation.contains(" veces") {
            let count = ["dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho"][turn];
            assert!(card.situation.contains(&format!("van {count} veces")));
        }
        before = card.situation;
        // Paid back: nothing is owed any more.
        if answer == LEND {
            case.edit().obligations.clear();
            let card = case.world.moment(case.asked).unwrap();
            assert!(card.situation.ends_with("La última vez se lo prestaste."));
        }
    }
}

/// Someone else asks: nothing of the first one's visits is said.
#[test]
fn another_neighbour_is_not_the_one_who_came_before() {
    let mut case = case();
    case.answer(GIVE).unwrap();
    let (asked, asker) = (case.asked, case.asker);
    let campaign = case.campaign();
    assert_eq!(campaign.pleas_before(asked, asker).times, 1);
    assert_eq!(campaign.pleas_before(asker, asked).times, 0);
    let others = campaign.homes[case.homes[0]].members.iter();
    for &other in others.filter(|&&id| id != asker) {
        assert_eq!(campaign.pleas_before(asked, other).times, 0);
    }
}

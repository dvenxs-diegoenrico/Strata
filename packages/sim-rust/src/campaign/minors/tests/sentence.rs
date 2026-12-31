//! What each age is given for the same theft, who pays, and how it is told.
use super::*;

/// Forty coins: an adult is fined eighty.
const TAKE: u64 = 40;
const RICH: u64 = 10_000;

fn told(case: &Case) -> (String, String, &'static str) {
    let campaign = case.world.campaign().unwrap();
    let name = |id: usize| case.world.people[id].name(id);
    let town = TOWN_NAMES[case.world.people[case.child].town];
    (name(case.child), name(case.owner(campaign)), town)
}

#[test]
fn the_same_theft_is_judged_by_age() {
    let half = Sentence::Half { fine: TAKE };
    for (age, sentence, says, standing) in [
        (7, Sentence::Warning, " y avisó a los suyos", [-2, -2]),
        (11, Sentence::Warning, " y avisó a los suyos", [-2, -2]),
        (12, half, "", [-5, -10]),
        (15, half, "", [-5, -10]),
        (16, Sentence::Full { fine: 2 * TAKE }, "", [-5, -20]),
    ] {
        let mut case = case();
        case.aged(case.child, age);
        let (given, event) = case.caught(TAKE, RICH);
        assert_eq!(given, sentence, "at {age}");
        let (name, _, town) = told(&case);
        let caught = format!("La guardia de {town} sorprendió a {name}");
        let expected = match given {
            Sentence::Warning => format!("{caught}, de {age} años,{says}; no se llevó nada."),
            Sentence::Half { .. } => format!(
                "{caught}, de {age} años: su hogar paga 40 monedas, la mitad de la multa; no se llevó nada."
            ),
            _ => format!("{caught} y le impuso 80 monedas de multa; no se llevó nada."),
        };
        assert_eq!(event.text, expected);
        let (child, young) = (case.child, age < 16);
        let campaign = case.campaign();
        assert_eq!(campaign.standing(child), standing, "at {age}");
        assert_eq!(campaign.justice_totals().fines, given.fine());
        assert_eq!(campaign.is_adult_sentence(&event), !young);
        let totals = campaign.minor_totals();
        let counted = [totals.warnings, totals.halves].map(|n| n > 0);
        assert_eq!(counted, [age < 12, (12..16).contains(&age)]);
        let record = case.record();
        assert_eq!(record.is_some(), young, "at {age}");
        if let Some(record) = record {
            assert_eq!(record.cases, [event.id]);
            assert_eq!((record.owed, record.standing), (None, standing));
        }
    }
}

/// What a home has over its bread of the day pays half the fine; with one coin less it keeps them all.
#[test]
fn a_home_that_cannot_pay_sends_the_child_to_work() {
    // The bread stays at home whether rents and wages leave it there (`daily_bread`) or not.
    let with_bread = CampaignOptions {
        daily_bread: true,
        ..CampaignOptions::NONE
    };
    for (take, weeks, options) in [
        (20, 2, CampaignOptions::NONE),
        (40, 4, with_bread),
        (60, 6, CampaignOptions::NONE),
        (300, 6, with_bread),
    ] {
        let mut case = case_on(options);
        case.aged(case.child, 13);
        let bread = case.bread();
        let (given, event) = case.caught(take, bread + take - 1);
        assert_eq!(given, Sentence::Work { weeks }, "for {take}");
        let (name, owner, town) = told(&case);
        assert_eq!(
            event.text,
            format!(
                "La guardia de {town} sorprendió a {name}, de 13 años: trabajará {weeks} semanas para {owner}; no se llevó nada."
            )
        );
        let whom = case.owner(case.world.campaign().unwrap());
        let record = case.record().unwrap();
        assert_eq!(record.owed, Some((whom, weeks)));
        assert_eq!(record.standing, [-5, -10]);
        // With one coin more it pays.
        let mut case = case_on(options);
        case.aged(case.child, 13);
        assert_eq!(
            case.caught(take, bread + take).0,
            Sentence::Half { fine: take }
        );
        let campaign = case.world.campaign().unwrap();
        let home = campaign.lives[case.child].household;
        assert_eq!(campaign.homes[home].coins, bread);
    }
}

/// Stealing again never leaves them owing less, and the last one they went to rob is worked for.
#[test]
fn stealing_again_does_not_shorten_what_is_owed() {
    let mut case = case();
    case.aged(case.child, 13);
    case.caught(300, 0);
    assert_eq!(case.caught(20, 0).0, Sentence::Work { weeks: 6 });
    assert_eq!(case.record().unwrap().cases.len(), 2);
    // A fine leaves the work as it was.
    case.caught(20, RICH);
    assert_eq!(case.record().unwrap().owed.unwrap().1, 6);
}

/// Those who live with nobody grown pay nothing, however much there is at home.
#[test]
fn a_home_of_children_pays_nothing() {
    for (age, sentence) in [
        (9, Sentence::Warning),
        (13, Sentence::Work { weeks: 4 }),
        (15, Sentence::Work { weeks: 4 }),
    ] {
        let mut case = case();
        let child = case.child;
        let home = case.campaign().lives[child].household;
        for id in case.campaign().homes[home].members.clone() {
            case.aged(id, 5);
        }
        case.aged(child, age);
        let (given, event) = case.caught(TAKE, RICH);
        assert_eq!(given, sentence, "at {age}");
        let warned = event.text.contains(" años, y le hizo una advertencia; ");
        assert_eq!(warned, age == 9, "{}", event.text);
        // One who can answer for a home is enough.
        case.aged(case.grown, 16);
        let paid = age >= 12;
        assert_eq!(case.caught(TAKE, RICH).0.fine(), TAKE * u64::from(paid));
    }
}

#[test]
fn an_orphan_answers_with_the_home_that_took_them_in() {
    let mut case = case();
    case.aged(case.child, 13);
    let (child, host) = (case.child, case.friends[1]);
    let campaign = case.campaign();
    campaign.homes[campaign.lives[child].household].coins = 0;
    let home = campaign.lives[host].household;
    campaign.move_home(child, home);
    let members = case.campaign().homes[home].members.clone();
    let keeper = members.into_iter().find(|&id| id != child).unwrap();
    case.aged(keeper, 40);
    // `caught` checks that the coins leave the home where the child lives now.
    assert_eq!(case.caught(TAKE, RICH).0, Sentence::Half { fine: TAKE });
    assert_eq!(case.campaign().homes[home].coins, RICH - TAKE);
}

/// The town's law moves the sentence and not the theft: they take as much as an adult.
#[test]
fn sixteen_steals_as_an_adult_where_the_young_answer_until_eighteen() {
    for (full_age, sentence) in [
        (18, Sentence::Half { fine: 300 }),
        (16, Sentence::Full { fine: 600 }),
    ] {
        let mut case = case();
        case.aged(case.child, 16);
        case.campaign().minors.full_age = full_age;
        let mut campaign = case.world.campaign.take().unwrap();
        let victim = campaign.lives[case.friends[0]].household;
        let home = campaign.lives[case.child].household;
        campaign.homes[victim].coins = 50_000;
        campaign.homes[home].coins = RICH;
        assert_eq!(
            campaign.sentence_for(
                &case.world,
                case.child,
                case.world.people[case.child].town,
                300
            ),
            sentence
        );
        let seen = campaign.steal(&case.world, case.child, victim, true, None);
        assert_eq!(campaign.homes[home].coins, RICH - sentence.fine());
        let event = &campaign.events[seen.unwrap().crime + 1];
        assert_eq!(campaign.is_adult_sentence(event), full_age == 16);
        let taken = campaign.steal(&case.world, case.child, victim, false, None);
        assert_eq!(taken.unwrap().taken, 300);
        case.world.campaign = Some(campaign);
        assert_eq!(case.record().is_some(), full_age == 18);
    }
}

/// The mind hears of a punishment, and not of a warning nor of what comes after. Somebody young's is
/// another sort of news than an adult's.
#[test]
fn only_a_punishment_has_a_tone() {
    for (age, coins, tone) in [
        (9, RICH, None),
        (13, RICH, Some(-2)),
        (13, 0, Some(-2)),
        (16, RICH, Some(-1)),
    ] {
        let mut case = case_on(CampaignOptions {
            psyche: true,
            ..CampaignOptions::NONE
        });
        case.aged(case.child, age);
        let (_, event) = case.caught(TAKE, coins);
        assert_eq!(case.campaign().test_tone(event.id), tone, "at {age}");
        assert_eq!(case.campaign().test_tone(event.id - 1), Some(-1));
        let events = case.campaign().events.len();
        case.aged(case.child, 16);
        case.evening();
        let after = case.campaign().events.len();
        assert_eq!(after - events, usize::from(age < 16));
        assert_eq!(case.campaign().test_tone(events), None);
    }
}

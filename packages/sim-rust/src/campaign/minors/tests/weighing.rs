//! What each thing weighs before a judge, and that it adds up to the sentence told.
use super::judge::*;
use super::*;

fn part(judgement: &Judgement, what: Weighed) -> i32 {
    let parts = judgement.weighing.parts.iter();
    parts.filter(|(part, _)| *part == what).map(|p| p.1).sum()
}

/// Hunger is never judged hard the first time, however stern the judge.
#[test]
fn need_weighs_more_than_a_stern_judge() {
    for (age, need, wanting) in [
        (13, Sentence::Return, Sentence::Half { fine: 52 }),
        (9, Sentence::Warning, Sentence::Public),
    ] {
        let (mut case, judge) = before(STERN, age);
        let small = case.small;
        let who = [case.child, judge].map(|id| name(&case, id));
        let town = TOWN_NAMES[case.world.people[judge].town];
        let known = format!(
            "La guardia de {town} sorprendió a {}, de {age} años. ",
            who[0]
        );
        for reason in [Reason::Hunger, Reason::Sibling(small)] {
            let (mut case, _) = before(STERN, age);
            let (given, text) = judged(&mut case, reason);
            assert_eq!((given.sentence, given.judge), (need, Some(judge)));
            assert_eq!(part(&given, Weighed::Character), 45);
            assert_eq!(part(&given, Weighed::Need), -45);
            let gives = match age {
                9 => "avisa a los suyos y nada más",
                _ => "le manda pedir perdón y nada más",
            };
            let why = "porque en su casa se pasa hambre";
            assert_eq!(text, format!("{known}{} {gives} {why}.", who[1]));
            let cost = if age == 9 { [-2, -2] } else { [-2, -4] };
            let child = case.child;
            assert_eq!(case.campaign().standing(child), cost);
        }
        let (given, text) = judged(&mut case, Reason::Wanting);
        assert_eq!(given.sentence, wanting);
        // It was the judge's hardness, and nobody confesses it.
        let gives = match age {
            9 => "le hace una advertencia ante el pueblo",
            _ => "manda que su hogar pague 52 monedas, la mitad de la multa",
        };
        assert_eq!(text, format!("{known}{} {gives}.", who[1]));
        let cost = if age == 9 { [-3, -6] } else { [-5, -10] };
        let child = case.child;
        assert_eq!(case.campaign().standing(child), cost);
        // Nobody grown at home to tell, and nobody to pay for them.
        let (mut case, _) = before(STERN, age);
        let home = case.campaign().lives[child].household;
        for id in case.campaign().homes[home].members.clone() {
            if id != child {
                case.aged(id, 5);
            }
        }
        let (_, text) = judged(&mut case, Reason::Hunger);
        assert_eq!(
            text.contains("le hace una advertencia y nada más"),
            age == 9
        );
        let (given, _) = judged(&mut case, Reason::Wanting);
        let works = matches!(given.sentence, Sentence::Work { .. });
        assert_eq!(works, age == 13, "{given:?}");
    }
}

/// Whoever judges and whatever they think of the family, the first theft for need never gets the
/// hard sentence. The parts still say what each thing weighed; the second time they decide.
#[test]
fn a_first_theft_for_need_is_never_judged_hard() {
    for (age, mild, hard) in [
        (13, Sentence::Return, Sentence::Half { fine: 52 }),
        (9, Sentence::Warning, Sentence::Public),
    ] {
        let (mut case, judge) = before([100, 0], age);
        let (child, small) = (case.child, case.small);
        let campaign = case.campaign();
        campaign.lives[judge].values[6] = 0;
        campaign.move_opinion(judge, child, -100);
        let (given, text) = judged(&mut case, Reason::Sibling(small));
        assert_eq!(given.weighing.total(), 10 + 75 - 45 + 50);
        assert_eq!(given.sentence, mild);
        let why = " y nada más porque en su casa se pasa hambre.";
        assert!(text.ends_with(why), "{text}");
        let (given, _) = judged(&mut case, Reason::Hunger);
        assert_eq!(given.sentence, hard, "the second time");
        case.campaign().minors.files.clear();
        let (given, _) = judged(&mut case, Reason::Wanting);
        assert_eq!(given.sentence, hard, "for no need");
    }
}

#[test]
fn a_kind_judge_pardons_the_hungry() {
    for age in [9, 13] {
        let (mut case, judge) = before(KIND, age);
        let child = case.child;
        let coins = |case: &mut Case| {
            let campaign = case.campaign();
            (
                campaign.homes[campaign.lives[child].household].coins,
                campaign.total_coins(),
            )
        };
        // `steal` fills the purse of the home they go to rob: only then is the sum still.
        judged(&mut case, Reason::Wanting);
        let standing = case.campaign().standing(child);
        let (held, liked) = (coins(&mut case), thinks(&case, child, judge));
        case.campaign().minors.files.clear();
        let (given, text) = judged(&mut case, Reason::Hunger);
        assert_eq!(given.sentence, Sentence::Pardon);
        assert_eq!(case.campaign().standing(child), standing);
        assert_eq!(coins(&mut case), held);
        assert_eq!(thinks(&case, child, judge), liked + 10);
        let end = format!(
            "{} no le pone castigo porque en su casa se pasa hambre.",
            name(&case, judge)
        );
        assert!(text.ends_with(&end), "{text}");
    }
}

#[test]
fn the_second_time_is_judged_harder() {
    for (coins, hard) in [
        (RICH, Sentence::Half { fine: 52 }),
        (0, Sentence::Work { weeks: 5 }),
    ] {
        let (mut case, judge) = before(MIDDLING, 13);
        purse(&mut case, coins);
        let (first, _) = judged(&mut case, Reason::Wanting);
        assert_eq!(first.sentence, Sentence::Return);
        assert_eq!(first.weighing.parts, [(Weighed::Usual, 10)]);
        let (second, text) = judged(&mut case, Reason::Wanting);
        assert_eq!(second.sentence, hard);
        assert!(second.weighing.parts.contains(&(Weighed::Again, 20)));
        assert!(text.ends_with(" porque ya había pasado antes."), "{text}");
        if coins == 0 {
            let owner = case.owner(case.world.campaign().unwrap());
            let [judge, owner] = [judge, owner].map(|id| name(&case, id));
            let gives = format!("{judge} le manda trabajar 5 semanas para {owner} porque");
            assert!(text.contains(&gives), "{text}");
            // What they owed passes to the next one, and it is said apart from why.
            case.friends.reverse();
            let (_, text) = judged(&mut case, Reason::Wanting);
            let next = name(&case, case.owner(case.world.campaign().unwrap()));
            let passes = format!("antes. Las semanas que debía a {owner} pasan a {next}.");
            assert!(text.ends_with(&passes), "{text}");
        }
        for _ in 0..2 {
            let (more, _) = judged(&mut case, Reason::Wanting);
            assert_eq!(part(&more, Weighed::Again), 40, "no more than that");
        }
        // After two years it is as the first time.
        case.campaign().day += 96 * DAYS_PER_WEEK + 1;
        case.aged(case.child, 13);
        purse(&mut case, coins);
        let (later, _) = judged(&mut case, Reason::Wanting);
        assert_eq!(part(&later, Weighed::Again), 0);
    }
}

/// Owning up tips a doubtful case. A friend can do it too, and the child is not said to have.
#[test]
fn the_truth_counts_for_the_child() {
    let (mut case, judge) = before([60, 50], 13);
    let (given, text) = judged(&mut case, Reason::Wanting);
    assert_eq!(given.weighing.total(), 17);
    assert_eq!(given.sentence, Sentence::Half { fine: 52 });
    assert!(!text.contains("porque"), "{text}");
    let theft = judged_theft(&case);
    let (mut case, _) = before([60, 50], 13);
    let child = case.child;
    honest(&mut case, child, 50);
    let (given, text) = judged(&mut case, Reason::Wanting);
    assert_eq!(part(&given, Weighed::Truth), -10);
    assert_eq!(given.sentence, Sentence::Return);
    assert!(text.ends_with(" porque dijo la verdad."), "{text}");
    for (how, truth, says) in [(50, -20, " porque dijo la verdad"), (49, -10, "")] {
        honest(&mut case, child, how);
        let campaign = case.world.campaign().unwrap();
        let hearing = Hearing {
            theft,
            denied: true,
            helped: true,
        };
        let weighing = campaign.weigh_case(&case.world, judge, &hearing);
        assert!(weighing.parts.contains(&(Weighed::Truth, truth)));
        assert!(weighing.parts.contains(&(Weighed::Denied, 15)));
        assert_eq!(campaign.why(child, &weighing, false), says);
    }
}

fn judged_theft(case: &Case) -> usize {
    let campaign = case.world.campaign().unwrap();
    campaign.case_files().last().unwrap().0
}

#[test]
fn an_unfair_judge_favours_a_friends_child() {
    for (thought, fairness, weighs) in [(80, 0, -40), (80, 100, 0), (-80, 0, 40), (80, 50, -20)] {
        for parent in [false, true] {
            let (mut case, judge) = before(MIDDLING, 13);
            let child = case.child;
            let [father, mother] = [case.outsiders()[1], case.outsiders()[2]];
            case.world.people[child].parents = Some([father, mother]);
            let of = if parent { mother } else { child };
            let campaign = case.campaign();
            campaign.lives[judge].values[6] = fairness;
            campaign.move_opinion(judge, of, thought);
            if parent {
                // Weaker than what they think of the mother, so it is hers that counts. Where the
                // mother is an enemy they think as badly of the father.
                campaign.move_opinion(judge, child, 5);
                campaign.move_opinion(judge, father, thought.min(0));
            }
            let (given, text) = judged(&mut case, Reason::Wanting);
            assert_eq!(
                part(&given, Weighed::Family),
                weighs,
                "{thought} {fairness}"
            );
            // And it is never said.
            assert!(!text.contains("porque"), "{text}");
        }
    }
}

/// Whoever judges and whatever the case, what is told is what the parts add up to, but for a first
/// theft for need, which never gets the hard sentence.
#[test]
fn the_parts_add_up_to_the_sentence() {
    let mut seed = 7_u32;
    let mut roll = |sides: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % sides
    };
    let (mut case, judge) = before(MIDDLING, 13);
    let (small, child) = (case.small, case.child);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..200 {
        case.campaign().day += roll(100);
        if roll(2) == 0 {
            // As if it were the first time.
            case.campaign().minors.files.clear();
        }
        let age = 7 + roll(9);
        case.aged(child, age);
        purse(&mut case, u64::from(roll(2)) * RICH);
        let nature = [roll(101) as u8, roll(101) as u8];
        seat(&mut case, judge, nature);
        honest(&mut case, child, roll(101) as u8);
        let (fairness, thought) = (roll(101) as u8, roll(61) as i8 - 30);
        let campaign = case.campaign();
        campaign.lives[judge].values[6] = fairness;
        campaign.move_opinion(judge, child, thought);
        let reasons = [Reason::Hunger, Reason::Sibling(small), Reason::Wanting];
        let (given, text) = judged(&mut case, reasons[roll(3) as usize]);
        let parts: i32 = given.weighing.parts.iter().map(|part| part.1).sum();
        assert_eq!(given.weighing.total(), parts);
        let spared = part(&given, Weighed::Need) != 0 && part(&given, Weighed::Again) == 0;
        let weighs = if spared { parts.min(14) } else { parts };
        let (place, says) = match (given.sentence, weighs, age >= 12) {
            (Sentence::Pardon, ..=-55, _) => (0, "no le pone castigo"),
            (Sentence::Warning, -54..=14, false) => (1, "avisa a los suyos"),
            (Sentence::Return, -54..=14, true) => (2, "le manda pedir perdón"),
            (Sentence::Public, 15.., false) => (3, "ante el pueblo"),
            (Sentence::Half { .. }, 15.., true) => (4, "la mitad de la multa"),
            (Sentence::Work { .. }, 15.., true) => (5, "le manda trabajar"),
            other => panic!("{other:?}"),
        };
        assert!(text.contains(says), "{text}");
        seen.insert(place);
    }
    assert_eq!(seen.len(), 6, "every sentence came up: {seen:?}");
}

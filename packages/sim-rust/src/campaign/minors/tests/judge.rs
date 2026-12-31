//! Who judges, and what is said of a sentence harder than another. What each thing weighs is in
//! `weighing.rs`, on the same case.
use super::*;

pub(super) const RICH: u64 = 10_000;
/// Order and agreeableness of a hard judge, of a kind one, and of one who is neither.
pub(super) const STERN: [u8; 2] = [80, 20];
pub(super) const KIND: [u8; 2] = [20, 80];
pub(super) const MIDDLING: [u8; 2] = [50, 50];

/// A case in a town where this ruler judges. The child denies it, the judge is fair and nobody
/// thinks anything of anybody.
pub(super) fn before(nature: [u8; 2], age: u32) -> (Case, usize) {
    before_with(nature, age, CampaignOptions::NONE)
}

pub(super) fn before_with(nature: [u8; 2], age: u32, options: CampaignOptions) -> (Case, usize) {
    let mut case = case_on(CampaignOptions {
        polity: true,
        ..options
    });
    let child = case.child;
    case.aged(child, age);
    honest(&mut case, child, 0);
    purse(&mut case, RICH);
    let ruler = case.outsiders()[0];
    seat(&mut case, ruler, nature);
    (case, ruler)
}

pub(super) fn seat(case: &mut Case, ruler: usize, [order, agreeable]: [u8; 2]) {
    let town = case.world.people[case.child].town;
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.install(&case.world, town, ruler, 500, "", None);
    let life = &mut campaign.lives[ruler];
    (life.values[5], life.traits[3], life.values[6]) = (order, agreeable, 100);
    case.world.campaign = Some(campaign);
}

pub(super) fn honest(case: &mut Case, person: usize, how: u8) {
    let life = &mut case.campaign().lives[person];
    (life.traits[1], life.values[6]) = (how, how);
}

pub(super) fn purse(case: &mut Case, coins: u64) {
    let child = case.child;
    let campaign = case.campaign();
    let home = campaign.lives[child].household;
    campaign.homes[home].coins = coins;
}

/// The guards see them, and this is the judgement and how it was told.
pub(super) fn judged(case: &mut Case, reason: Reason) -> (Judgement, String) {
    let (_, theft) = case.steal(reason, true);
    let judgement = judgement(case, theft.id);
    let text = case.campaign().events[judgement.event].text.clone();
    (judgement, text)
}

pub(super) fn judgement(case: &Case, theft: usize) -> Judgement {
    let file = case.world.campaign().unwrap().case_file(theft).unwrap();
    file.judged.clone().unwrap()
}

pub(super) fn name(case: &Case, person: usize) -> String {
    case.world.people[person].name(person)
}

pub(super) fn thinks(case: &Case, of: usize, about: usize) -> i8 {
    case.world.campaign().unwrap().opinion_of(of, about)
}

impl Case {
    /// Grown people of the town who are nothing to the child, the owner or each other's homes.
    pub(super) fn outsiders(&self) -> Vec<usize> {
        let campaign = self.world.campaign().unwrap();
        let owner = self.owner(campaign);
        let mut homes: Vec<usize> = [self.child, owner, self.friends[0], self.friends[1]]
            .map(|id| campaign.lives[id].household)
            .into();
        let mut out = Vec::new();
        for &id in &self.world.living {
            let one = &self.world.people[id];
            let home = campaign.lives[id].household;
            let grown = (25..60).contains(&one.age(campaign.day / DAYS_PER_MONTH));
            let family = [self.child, owner]
                .iter()
                .any(|&other| refuge::kinship(&self.world, id, other) != refuge::Bond::None);
            let here = one.town == self.world.people[self.child].town;
            if here && grown && !family && !homes.contains(&home) {
                homes.push(home);
                out.push(id);
            }
        }
        out
    }
}

#[test]
fn nobody_judges_their_own() {
    let (mut case, ruler) = before(MIDDLING, 13);
    let child = case.child;
    let owner = case.owner(case.world.campaign().unwrap());
    let [low, high, same] = [1, 2, 3].map(|place| case.outsiders()[place]);
    let judge = |case: &Case| {
        let campaign = case.world.campaign().unwrap();
        campaign.judge_for(&case.world, child, owner)
    };
    assert_eq!(judge(&case), Some(ruler));
    let track = careers::track_index("judge").unwrap() as u8;
    let appoint = |case: &mut Case, id: usize, rank: u8| {
        let (skill, since) = (100, 0);
        let job = careers::Job {
            track,
            rank,
            skill,
            since,
        };
        case.campaign().jobs.insert(id, job);
    };
    appoint(&mut case, low, 3);
    assert_eq!(judge(&case), Some(ruler), "a prosecutor does not judge");
    appoint(&mut case, low, 4);
    assert_eq!(judge(&case), Some(low));
    appoint(&mut case, same, 5);
    appoint(&mut case, high, 5);
    assert_eq!(
        judge(&case),
        Some(high),
        "the highest, and then the lowest id"
    );
    // The child's mother, the owner's partner, somebody of 12 and one who died: the next one.
    case.world.people[child].parents = Some([high, high]);
    assert_eq!(judge(&case), Some(same));
    case.world.people[same].partner = Some(owner);
    assert_eq!(judge(&case), Some(low));
    case.aged(low, 12);
    assert_eq!(judge(&case), Some(ruler));
    case.world.people[ruler].died = Some(0);
    assert_eq!(judge(&case), None);
    case.world.people[ruler].died = None;
    // The ruler is the one robbed, lives with them, or is a child who inherited the seat.
    let mate = case.grown;
    let heir = case.outsiders()[4];
    case.aged(heir, 12);
    for party in [owner, child, mate, heir] {
        seat(&mut case, party, MIDDLING);
        assert_eq!(judge(&case), None, "{party}");
    }
    // And then each age is given its own.
    let (given, text) = judged(&mut case, Reason::Wanting);
    assert_eq!((given.judge, given.weighing), (None, Weighing::default()));
    assert!(text.contains("su hogar paga"), "{text}");
}

/// What the tests of `sentence.rs` say of each age, told of the file.
#[test]
fn with_nobody_to_judge_the_table_applies() {
    let half = Sentence::Half { fine: 40 };
    for (age, sentence) in [
        (7, Sentence::Warning),
        (11, Sentence::Warning),
        (12, half),
        (15, half),
        (16, Sentence::Full { fine: 80 }),
    ] {
        let mut case = case();
        case.aged(case.child, age);
        let (given, event) = case.caught(40, RICH);
        assert_eq!(given, sentence, "at {age}");
        let theft = event.cause.unwrap();
        assert_eq!(case.campaign().case_file(theft).is_some(), age < 16);
        if age < 16 {
            let given = judgement(&case, theft);
            assert_eq!((given.judge, given.event), (None, event.id));
        }
    }
    // Where the young answer from twelve as adults, nobody weighs anything.
    let (mut case, _) = before(KIND, 13);
    case.campaign().minors.full_age = 12;
    let (given, _) = judged(&mut case, Reason::Hunger);
    assert_eq!(
        (given.sentence, given.judge),
        (Sentence::Full { fine: 104 }, None)
    );
}

/// What was told to the guards by the one robbed is not told as if they had seen it.
#[test]
fn a_case_that_was_reported_says_by_whom() {
    for judged_by in [true, false] {
        let (mut case, judge) = before(MIDDLING, 13);
        if !judged_by {
            case.world.people[judge].died = Some(0);
        }
        let (_, theft) = case.steal(Reason::Wanting, false);
        let mut campaign = case.world.campaign.take().unwrap();
        let hearing = Hearing {
            theft: theft.id,
            denied: false,
            helped: false,
        };
        let event = campaign.judge_case(&case.world, hearing);
        case.world.campaign = Some(campaign);
        let [child, owner, judge] = [case.child, theft.actors[1], judge].map(|id| name(&case, id));
        let town = TOWN_NAMES[theft.town.unwrap()];
        let gives = if judged_by {
            format!("{judge} le manda devolver lo que se llevó y nada más.")
        } else {
            "La guardia manda que su hogar pague 52 monedas, la mitad de la multa.".to_owned()
        };
        assert_eq!(
            case.campaign().events[event].text,
            format!(
                "{owner} contó a la guardia de {town} lo que hizo {child}, de 13 años. {gives}"
            )
        );
    }
}

/// Two girls of 13 who took something because they wanted it, the one judged by somebody hard and
/// the other by somebody kind, in this order and with these days between.
fn two_alike(
    harder_first: bool,
    days: u32,
    options: CampaignOptions,
) -> (Case, [usize; 2], [usize; 2]) {
    let (mut case, first) = before_with(STERN, 13, options);
    let [kind, uncle, stranger] = [1, 2, 3].map(|place| case.outsiders()[place]);
    let girls = [case.child, case.friends[1]];
    case.aged(girls[1], 13);
    honest(&mut case, girls[1], 0);
    for girl in girls {
        case.world.people[girl].female = true;
        case.world.people[girl].parents = None;
    }
    case.campaign().move_opinion(uncle, girls[0], 30);
    case.campaign().move_opinion(stranger, girls[0], 19);
    // The first girl is always the one who is given more.
    let turns = [(girls[0], first, STERN), (girls[1], kind, KIND)];
    let turns = if harder_first {
        turns
    } else {
        [turns[1], turns[0]]
    };
    for (place, (girl, judge, nature)) in turns.into_iter().enumerate() {
        case.child = girl;
        case.campaign().day += place as u32 * days;
        purse(&mut case, RICH);
        seat(&mut case, judge, nature);
        judged(&mut case, Reason::Wanting);
    }
    case.child = girls[0];
    (case, [first, uncle], [girls[1], stranger])
}

fn unjust(case: &Case) -> Vec<Event> {
    let campaign = case.world.campaign().unwrap();
    let steps = campaign.case_files().flat_map(|(_, file)| &file.steps);
    let unjust = steps.filter(|(_, step)| *step == Step::Unjust);
    unjust.map(|&(id, _)| campaign.events[id].clone()).collect()
}

#[test]
fn the_harder_of_two_alike_is_unjust() {
    for harder_first in [true, false] {
        let psyche = CampaignOptions {
            psyche: true,
            ..CampaignOptions::NONE
        };
        let (mut case, [judge, uncle], [other, stranger]) = two_alike(harder_first, 336, psyche);
        let (child, grown) = (case.child, case.grown);
        let told = unjust(&case);
        assert_eq!(told.len(), 1, "harder first: {harder_first}");
        let town = TOWN_NAMES[case.world.people[child].town];
        let names = [child, other].map(|id| name(&case, id));
        let text = format!(
            "En {town} se comenta que a {} le tocó un castigo más duro que a {} por algo parecido.",
            names[0], names[1]
        );
        assert_eq!(told[0].text, text);
        assert_eq!(told[0].actors, [child, judge]);
        let files: Vec<usize> = case.campaign().case_files().map(|(id, _)| id).collect();
        for theft in files {
            let (judged, file) = (
                judgement(&case, theft),
                case.campaign().case_file(theft).unwrap().clone(),
            );
            assert_eq!(judged.unjust, file.child == child);
            if judged.unjust {
                assert_eq!(told[0].cause, Some(judged.event));
            }
        }
        assert_eq!(case.campaign().test_tone(told[0].id), Some(-4));
        let opinions = |case: &Case| [grown, uncle, stranger].map(|id| thinks(case, id, judge));
        assert_eq!(opinions(&case), [-12, -6, 0]);
        // The mind adds nothing to those, and knows why; the child is as angry as anybody.
        let before = thinks(&case, child, judge);
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.psyche_day(&case.world);
        case.world.campaign = Some(campaign);
        assert_eq!(opinions(&case), [-12, -6, 0]);
        assert!(thinks(&case, child, judge) < before);
        for person in [grown, uncle] {
            let reason = case.campaign().opinion_reason(person, judge);
            assert_eq!(reason, Some(told[0].id));
        }
        // It is said once, however many are given less after.
        case.child = other;
        case.campaign()
            .minors
            .files
            .retain(|_, file| file.child == child);
        judged(&mut case, Reason::Wanting);
        assert_eq!(unjust(&case).len(), 1);
    }
    // More than a year later nobody holds one against the other.
    for harder_first in [true, false] {
        let (case, ..) = two_alike(harder_first, 337, CampaignOptions::NONE);
        assert!(unjust(&case).is_empty());
    }
}

/// Two children of eleven are alike, though one of them died at twelve.
#[test]
fn the_age_that_counts_is_that_of_the_day() {
    let (mut case, stern) = before(KIND, 11);
    let first = case.child;
    judged(&mut case, Reason::Wanting);
    case.campaign().day += 200;
    let born = case.world.people[first].born;
    case.world.people[first].died = Some((born + 12 * 12) as u32);
    case.child = case.friends[1];
    let second = case.child;
    case.aged(second, 11);
    honest(&mut case, second, 0);
    purse(&mut case, RICH);
    seat(&mut case, stern, STERN);
    judged(&mut case, Reason::Wanting);
    assert_eq!(unjust(&case).len(), 1);
}

/// Only what is alike is compared, and only while there is somebody to be wronged and to blame.
#[test]
fn what_is_not_alike_is_not_unjust() {
    for what in 0..6 {
        let (mut case, judge) = before(STERN, 13);
        let first = case.child;
        judged(&mut case, Reason::Wanting);
        case.child = case.friends[1];
        let second = case.child;
        case.aged(second, if what == 0 { 11 } else { 13 });
        honest(&mut case, second, 0);
        let kind = case.outsiders()[1];
        seat(&mut case, kind, KIND);
        match what {
            // Hunger is another matter, and so is what comes after another time.
            1 | 2 => _ = judged(&mut case, Reason::Hunger),
            3 => case.world.people[first].died = Some(0),
            4 => case.world.people[judge].died = Some(0),
            // The town has forgotten what she did.
            5 => case.aged(first, 16),
            _ => {}
        }
        if what != 1 {
            judged(&mut case, Reason::Wanting);
        }
        assert!(unjust(&case).is_empty(), "case {what}");
    }
}

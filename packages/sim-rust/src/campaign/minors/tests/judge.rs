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
        campaign.judge_for(&case.world, case.world.people[child].town, [child, owner])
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
    // The owner's child, and somebody who only lives with the owner.
    case.world.people[low].parents = Some([owner, owner]);
    assert_eq!(judge(&case), Some(ruler));
    case.world.people[low].parents = None;
    assert_eq!(judge(&case), Some(low));
    let home = case.campaign().lives[low].household;
    case.campaign().lives[low].household = case.campaign().lives[owner].household;
    assert_eq!(judge(&case), Some(ruler));
    case.campaign().lives[low].household = home;
    assert_eq!(judge(&case), Some(low));
    case.aged(low, 12);
    assert_eq!(judge(&case), Some(ruler));
    case.world.people[ruler].died = Some(0);
    assert_eq!(judge(&case), None);
    case.world.people[ruler].died = None;
    // The ruler is the one robbed, the child, lives with them, or is a child who inherited the
    // seat. All but the last are old enough to judge anybody else.
    let mate = case.grown;
    let heir = case.outsiders()[4];
    for (party, age) in [(owner, 40), (child, 40), (mate, 40), (heir, 12)] {
        case.aged(party, age);
        seat(&mut case, party, MIDDLING);
        assert_eq!(judge(&case), None, "{party}");
    }
    case.aged(child, 13);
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

/// A case belongs to the town where it happened, wherever the child lives when it is judged.
#[test]
fn the_town_of_a_case_is_where_it_happened() {
    for judged_by in [true, false] {
        let (mut case, judge) = before(MIDDLING, 13);
        if !judged_by {
            case.world.people[judge].died = Some(0);
        }
        let (_, theft) = case.steal(Reason::Wanting, false);
        let (child, town) = (case.child, theft.town.unwrap());
        case.moved(&[child]);
        let mut campaign = case.world.campaign.take().unwrap();
        // Whoever rules where they live now has nothing to say.
        let there = case.world.people[child].town;
        let other = (case.world.living.iter().copied())
            .find(|&id| case.world.people[id].town == there && case.world.people[id].age(0) > 30);
        campaign.install(&case.world, there, other.unwrap(), 500, "", None);
        for foiled in [false, true] {
            campaign.minors.files.get_mut(&theft.id).unwrap().foiled = foiled;
            let hearing = Hearing {
                theft: theft.id,
                denied: false,
                helped: false,
            };
            let event = campaign.judge_case(&case.world, hearing);
            let file = campaign.case_file(theft.id).unwrap();
            let given = file.judged.as_ref().unwrap();
            assert_eq!(given.judge, judged_by.then_some(judge));
            let event = &campaign.events[event];
            assert_eq!(event.town, Some(town));
            assert!(event.text.contains(TOWN_NAMES[town]), "{}", event.text);
            assert!(!event.text.contains(TOWN_NAMES[there]), "{}", event.text);
        }
    }
}

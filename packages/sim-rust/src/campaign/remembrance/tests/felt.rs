//! What the day stirs in those who come, with the inner life on.
use super::*;
use crate::campaign::psyche::Feeling;

fn case() -> Case {
    case_of(CampaignOptions { psyche: true, ..ON })
}

/// A famine whose dead have been mourned long ago: every mind is as if nothing had happened.
fn long_after() -> Case {
    let mut case = case();
    case.famine(&[(30, 12)]);
    case.close(100);
    calm(&mut case);
    case
}

fn calm(case: &mut Case) {
    case.edit(|campaign, world| {
        campaign.psyche_day(world);
        campaign.psyche_calm();
    });
}

fn feels(case: &Case, id: usize, feeling: Feeling) -> u8 {
    case.campaign().mind(id).unwrap().feelings[feeling as usize]
}

/// Somebody of each: lost one of theirs, lived it, came without having lived it.
fn who(case: &Case) -> [Option<usize>; 3] {
    let kept = case.campaign().special_day(TOWN).unwrap();
    let held = |id: usize| case.campaign().held_of(id, kept.day.event);
    let find = |fits: &dyn Fn(Option<Held>) -> bool| {
        let mut come = kept.parts.iter().map(|&(id, _)| id);
        come.find(|&id| fits(held(id)))
    };
    [
        find(&|held| held.is_some_and(|held| held.lived && held.loss)),
        find(&|held| held.is_some_and(|held| held.lived && !held.loss)),
        find(&|held| held.is_none_or(|held| !held.lived)),
    ]
}

fn keep_and_judge(case: &mut Case, years: u32) {
    case.keep(years);
    case.edit(|campaign, world| campaign.psyche_day(world));
}

#[test]
fn it_hurts_whoever_lost_somebody_more_than_the_rest_and_far_less_than_the_loss() {
    let mut case = long_after();
    let lonely = Feeling::Loneliness;
    case.edit(|campaign, _| campaign.psyche_feel_all(lonely, 60));
    keep_and_judge(&mut case, 1);
    let [Some(mourner), Some(other), _] = who(&case) else {
        panic!("somebody of each")
    };
    let grief = [mourner, other].map(|id| feels(&case, id, Feeling::Grief));
    assert!(grief[0] > grief[1] && grief[1] > 0, "{grief:?}");
    // Losing one of their own home stirs 160 in an ordinary temperament.
    assert!(grief[0] < 60, "{grief:?}");
    let alone = [mourner, other].map(|id| feels(&case, id, lonely));
    assert_eq!(alone, [35, 50]);
}

#[test]
fn it_leaves_no_memory_and_neither_starts_nor_lifts_a_mourning() {
    let mut case = long_after();
    let told = |case: &Case| case.campaign().psyche_marks();
    let before = told(&case);
    for years in 1..=6 {
        keep_and_judge(&mut case, years);
    }
    assert_eq!(told(&case), before);
}

#[test]
fn with_the_years_it_hurts_less() {
    let mut case = long_after();
    let mut felt = Vec::new();
    for years in 1..=5 {
        keep_and_judge(&mut case, years);
        let [mourner, ..] = who(&case);
        felt.push(feels(&case, mourner.unwrap(), Feeling::Grief));
        case.edit(|campaign, _| campaign.psyche_calm());
    }
    assert!(felt[0] > felt[1] && felt[1] > felt[2], "{felt:?}");
    assert!(felt[4] > 0 && felt[4] * 2 < felt[0], "{felt:?}");
}

#[test]
fn a_feast_is_a_small_joy_for_everybody_who_comes_and_its_end_is_nobodys() {
    let mut case = long_after();
    let event = case.day().event;
    let everybody: Vec<(usize, Held)> = case
        .here
        .iter()
        .map(|&id| (id, held(event, false, 60)))
        .collect();
    case.only(&everybody);
    keep_and_judge(&mut case, 1);
    assert!(case.day().feast);
    let [_, _, Some(guest)] = who(&case) else {
        panic!("somebody who did not live it")
    };
    let joy = feels(&case, guest, Feeling::Joy);
    assert!(joy > 0 && joy < 40, "{joy}");
    assert_eq!(feels(&case, guest, Feeling::Grief), 0);
    case.edit(|campaign, _| campaign.psyche_calm());
    case.only(&[]);
    keep_and_judge(&mut case, 2);
    assert!(case.campaign().days_kept(TOWN).next().is_none());
    assert_eq!(feels(&case, guest, Feeling::Joy), 0);
}

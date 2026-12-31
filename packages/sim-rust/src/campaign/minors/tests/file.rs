//! The file of a case: who may know of it, and what a step of it is and is not.
use super::*;

const UNSEEN: &str = "Un robo en casa de los suyos";
const ELSEWHERE: &str = "Un robo en un hogar vecino";
/// A step, which is no other robbery: to the robbed, and to anybody else.
const STEP: [&str; 2] = [
    "Lo que siguió a un robo en casa de los suyos",
    "Lo que siguió a un robo en un hogar vecino",
];

/// A theft nobody saw, and whose home it was from.
fn unseen(case: &mut Case) -> (usize, usize) {
    let (_, theft) = case.steal(Reason::Wanting, false);
    (theft.id, theft.actors[1])
}

/// Where the inner life decides who may read an event (`psyche/about.rs`), it goes by the file.
#[test]
fn a_secret_is_known_only_to_who_was_told() {
    let mut case = case();
    let (theft, owner) = unseen(&mut case);
    let [child, grown, neighbour] = [case.child, case.grown, case.friends[1]];
    let knows = |case: &mut Case, person: usize| {
        let campaign = case.campaign();
        let may = campaign.may_know(person, theft);
        assert_eq!(campaign.known(person, theft), may.then_some(theft));
        may
    };
    let who = [child, owner, grown, neighbour];
    assert_eq!(
        who.map(|id| knows(&mut case, id)),
        [true, false, false, false]
    );
    case.campaign().tell_of_case(theft, &[grown, child, grown]);
    assert_eq!(
        who.map(|id| knows(&mut case, id)),
        [true, false, true, false]
    );
    let mut told = [child, grown];
    told.sort_unstable();
    let campaign = case.campaign();
    assert_eq!(campaign.case_file(theft).unwrap().knows, told);
    // A step is as secret as the theft it is of, and a sentence tells everybody.
    let step = Step::Home(HomeAnswer::Talk);
    let talk = campaign.add_step(theft, step, &[grown, child], theft, "Hablaron.".to_owned());
    let may = |campaign: &Campaign, event| who.map(|id| campaign.may_know(id, event));
    assert_eq!(may(campaign, talk), [true, false, true, false]);
    let actors = [child, owner];
    campaign.add_step(theft, Step::Judged, &actors, talk, "Sentencia.".to_owned());
    assert!(campaign.case_file(theft).unwrap().public);
    for event in [theft, talk] {
        assert_eq!(may(campaign, event), [true; 4]);
    }
    // Any other event is nobody's secret here.
    let text = "Llueve.".to_owned();
    let other = campaign.event_add(EventKind::Weather, None, &[], None, text);
    assert_eq!(may(campaign, other), [true; 4]);
}

#[test]
fn whoever_cannot_know_reads_no_name() {
    let mut case = case();
    let (theft, owner) = unseen(&mut case);
    let (child, grown) = (case.child, case.grown);
    let name = case.world.people[child].name(child);
    let campaign = case.campaign();
    let text = format!("Riñeron a {name}.");
    let step = Step::Home(HomeAnswer::Scold);
    let scold = campaign.add_step(theft, step, &[child, grown], theft, text);
    for (event, words) in [(theft, [UNSEEN, ELSEWHERE]), (scold, STEP)] {
        assert_eq!(campaign.recalled(owner, event), words[0]);
        assert_eq!(campaign.recalled(grown, event), words[1]);
        assert!(campaign.recalled(child, event).contains(&name));
    }
    campaign.tell_of_case(theft, &[owner]);
    for (event, words) in [(theft, ELSEWHERE), (scold, STEP[1])] {
        assert!(campaign.recalled(owner, event).contains(&name));
        assert_eq!(campaign.recalled(grown, event), words);
    }
}

/// What somebody reads on their own page: that they were robbed, and by whom once they know. An
/// adult's theft is told whole, as without the layer.
#[test]
fn the_page_of_the_robbed_names_the_child_once_they_know() {
    let mut case = case();
    let (theft, owner) = unseen(&mut case);
    let (child, grown) = (case.child, case.grown);
    let name = case.world.people[child].name(child);
    let campaign = case.campaign();
    let event = campaign.events[theft].clone();
    assert!(event.text.contains(&name));
    assert_eq!(campaign.told_to(child, &event), event.text);
    assert_eq!(campaign.told_to(owner, &event), format!("{UNSEEN}."));
    campaign.tell_of_case(theft, &[owner]);
    assert_eq!(campaign.told_to(owner, &event), event.text);
    let text = "Robo de un adulto.".to_owned();
    let other = campaign.event_add(EventKind::Crime, event.town, &[grown, owner], None, text);
    let event = campaign.events[other].clone();
    assert_eq!(campaign.told_to(owner, &event), event.text);
}

/// Only the home it was taken from was robbed: whoever is suspected of it, or has at home the child
/// who did it, reads of somebody else's.
#[test]
fn only_the_home_robbed_reads_that_it_was() {
    let mut case = case();
    let (theft, owner) = unseen(&mut case);
    let (child, grown, small) = (case.child, case.grown, case.small);
    let campaign = case.campaign();
    let home = campaign.lives[owner].household;
    let homes = [home, campaign.lives[child].household];
    let mut folk = 0..campaign.lives.len();
    let mate = folk.find(|&id| id != owner && campaign.lives[id].household == home);
    let mate = mate.expect("somebody else lives there");
    let mut folk = 0..campaign.lives.len();
    let suspect = folk.find(|&id| !homes.contains(&campaign.lives[id].household));
    let suspect = suspect.expect("a town has more homes");
    let text = "Lo hablaron.".to_owned();
    let step = Step::Home(HomeAnswer::Talk);
    let step = campaign.add_step(theft, step, &[child, grown], theft, text);
    for (event, [robbed, others]) in [(theft, [UNSEEN, ELSEWHERE]), (step, STEP)] {
        let event = campaign.events[event].clone();
        for (person, words) in [
            (owner, robbed),
            (mate, robbed),
            (suspect, others),
            (grown, others),
            (small, others),
        ] {
            assert_eq!(campaign.recalled(person, event.id), words);
            assert_eq!(campaign.told_to(person, &event), format!("{words}."));
        }
        assert_eq!(campaign.told_to(child, &event), event.text);
    }
}

/// The step comes right after the theft, where the guards' sentence would be.
#[test]
fn a_step_is_no_sentence_and_no_news_of_the_island() {
    let mut case = case();
    let (theft, owner) = unseen(&mut case);
    let child = case.child;
    let campaign = case.campaign();
    let step = Step::Owner(OwnerAnswer::LetGo);
    let text = "Lo dejó pasar.".to_owned();
    let id = campaign.add_step(theft, step, &[child, owner], theft, text);
    assert_eq!(id, theft + 1);
    let event = campaign.events[id].clone();
    assert_eq!((event.kind, event.cause), (EventKind::Justice, Some(theft)));
    assert_eq!(event.town, campaign.events[theft].town);
    assert!(!campaign.is_sentence(&event) && !campaign.is_adult_sentence(&event));
    assert!(campaign.is_young_case(&event));
    assert!(!campaign.was_foiled(&campaign.events[theft]));
    assert_eq!(campaign.case_of(theft), Some(theft));
    assert_eq!(campaign.case_of(id), Some(theft));
    assert_eq!(campaign.case_file(id), None, "a file goes by its theft");
    let file = campaign.case_file(theft).unwrap();
    assert_eq!(file.steps, [(id, step)]);
    assert!(!file.foiled && !file.public && file.missing > 0);
}

#[test]
fn the_guards_still_foil_what_they_see() {
    let mut case = case();
    let owner = case.owner(case.world.campaign().unwrap());
    let (_, event) = case.caught(40, 10_000);
    let (child, town) = (case.child, case.world.people[case.child].town);
    let campaign = case.world.campaign().unwrap();
    let theft = event.id - 1;
    let file = campaign.case_file(theft).unwrap();
    assert!(file.foiled && file.public);
    assert_eq!((file.child, file.owner, file.town), (child, owner, town));
    assert_eq!((file.reason, file.missing), (Reason::Wanting, 0));
    assert_eq!(file.steps, [(event.id, Step::Judged)]);
    assert!(campaign.was_foiled(&campaign.events[theft]));
    assert!(campaign.is_sentence(&event));
    assert_eq!(campaign.case_files().count(), 1);
    // Who steals as an adult has none.
    case.aged(child, 16);
    case.caught(40, 10_000);
    assert_eq!(case.campaign().case_files().count(), 1);
}

/// Whatever their nerves: a child can be marked for life by worse than a fine their home paid. This
/// is of one sentence; others that renew it can add up to more.
#[test]
fn half_a_fine_at_twelve_is_remembered_and_not_for_life() {
    for nerves in [50, 100] {
        let mut case = case_on(CampaignOptions {
            psyche: true,
            ..CampaignOptions::NONE
        });
        let child = case.child;
        case.aged(child, 12);
        case.campaign().lives[child].traits[4] = nerves;
        let (sentence, event) = case.caught(40, 10_000);
        assert!(matches!(sentence, Sentence::Half { .. }));
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.psyche_day(&case.world);
        let mut kept = campaign.mind(child).unwrap().memories.iter();
        let memory = kept.find(|memory| memory.event == event.id).unwrap();
        assert!((40..100).contains(&memory.weight), "{}", memory.weight);
        assert!(!memory.formative);
        case.world.campaign = Some(campaign);
    }
}

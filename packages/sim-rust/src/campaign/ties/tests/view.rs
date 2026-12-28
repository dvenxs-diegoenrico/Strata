//! What the page of the people of a life says, and what it keeps quiet.
use super::acts::seat_with;
use super::*;

fn seat() -> Case {
    seat_with(CampaignOptions {
        ties: true,
        choices: true,
        psyche: true,
        ..CampaignOptions::GAME
    })
}

impl Case {
    fn page(&self) -> Vec<Acquaintance> {
        self.world.people_known(self.id)
    }

    fn of(&self, peer: usize) -> Acquaintance {
        let page = self.page();
        page.into_iter().find(|one| one.id == peer).unwrap()
    }
}

#[test]
fn the_home_comes_first_and_then_whoever_matters_most() {
    let mut case = seat();
    let [a, b, c] = [case.others[0], case.others[1], case.others[2]];
    case.regard(a, 15, 15);
    case.regard(b, 60, 60);
    case.regard(c, -70, -10);
    let campaign = case.campaign();
    let home = &campaign.homes[campaign.lives[case.id].household].members;
    let page = case.page();
    let count = home.len() - 1;
    assert!(page[..count].iter().all(|one| home.contains(&one.id)));
    let at = |id| page.iter().position(|one| one.id == id).unwrap();
    assert!(at(c) >= count && at(c) < at(b) && at(b) < at(a));
    assert_eq!(page[at(c)].bond, "rival");
    assert_eq!(page[at(c)].regard, "No quiere ni verte.");
    assert_eq!(page[at(b)].bond, "amistad");
    assert!(page.iter().all(|one| one.id != case.id));
}

#[test]
fn nobody_counts_the_days_since_they_saw_who_lives_with_them() {
    let mut case = seat();
    let peer = case.others[0];
    let id = case.id;
    let house = &case.campaign().homes[case.campaign().lives[id].household];
    let home = house.members.iter().copied().find(|&peer| peer != id);
    let home = home.expect("a home of several");
    for seen in [home, peer] {
        case.edit().ties.seat.seen.insert(seen, 0);
    }
    case.edit().day += 18;
    case.regard(peer, 10, 10);
    assert_eq!(case.of(home).seen_days, None);
    assert!(case.of(peer).seen_days.is_some_and(|days| days >= 18));
}

#[test]
fn whoever_comes_to_see_them_was_seen_too() {
    let mut case = seat();
    let peer = case.others[0];
    let came = (0..336).any(|_| {
        // Someone who thinks the world of them, and goes to see whom they like.
        case.regard(peer, 70, 70);
        case.world.advance_day();
        while case.world.moment(case.id).is_some() {
            case.world.answer(case.id, None).unwrap();
        }
        if case.world.year_due(case.id) {
            case.world.begin_year(case.id).unwrap();
        }
        let seat = &case.campaign().ties.seat;
        let went = seat.met.get(&peer).copied();
        let day = case.campaign().day;
        case.of(peer)
            .seen_days
            .is_some_and(|days| went.is_none_or(|went| day - went > days))
    });
    assert!(came, "a year without a visit from them");
}

#[test]
fn being_comforted_is_the_reason_they_like_you() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    case.edit().lives[peer].condition = Some(Condition::Fever);
    case.edit().lives[peer].illness_until = 10_000;
    case.world.talk(case.id, peer, Act::Comfort).unwrap();
    case.world.advance_day();
    let name = case.world.people[case.id].name(case.id);
    let why = case.of(peer).why_theirs.expect("a reason");
    assert!(why.contains("consoló") && why.contains(&name), "{why}");
}

#[test]
fn an_unseen_thief_is_not_a_reason() {
    let mut case = seat();
    let thief = case.others[0];
    case.regard(thief, 0, 5);
    let id = case.id;
    let name = case.world.people[thief].name(thief);
    let campaign = case.edit();
    let text = format!("{name} robó a alguien.");
    let event = campaign.event_add(EventKind::Crime, Some(TOWN), &[thief, id], None, text);
    campaign.give_reason(id, thief, event, 40);
    let why = case.of(thief).why_mine.unwrap_or_default();
    assert!(!why.contains(&name), "{why}");
}

#[test]
fn without_the_mind_there_are_no_reasons() {
    let mut case = super::acts::seat();
    let peer = case.others[0];
    case.regard(peer, 60, 60);
    let known = case.of(peer);
    assert_eq!((known.why_theirs, known.why_mine), (None, None));
    assert_eq!(known.bond, "amistad");
}

#[test]
fn absurd_acts_are_not_offered_and_the_rest_say_why_not() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    let acts = case.of(peer).acts;
    let of = |act| {
        acts.iter()
            .find(|(one, _)| *one == act)
            .map(|(_, why)| *why)
    };
    assert_eq!(of(Act::Talk), Some(None));
    assert_eq!(of(Act::Comfort), Some(Some("No le hace falta.")));
    assert_eq!(of(Act::Confide), Some(Some("No se fía tanto de ti.")));
    assert_eq!(of(Act::AskCoin), None);
    assert_eq!(of(Act::Gossip), None);
    let campaign = case.campaign();
    let home = &campaign.homes[campaign.lives[case.id].household].members;
    let own = *home.iter().find(|&&id| id != case.id).unwrap();
    let acts = case.of(own).acts;
    let hidden = [Act::Court, Act::Propose, Act::Gift, Act::Gossip];
    assert!(acts.iter().all(|(act, _)| !hidden.contains(act)));
}

#[test]
fn the_page_is_the_followed_life_s_and_changes_nothing() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    let before = case.world.rng.export_states();
    assert!(!case.page().is_empty() && case.page().len() <= 16);
    assert_eq!(case.world.rng.export_states(), before);
    assert!(case.world.people_known(peer).is_empty());
}

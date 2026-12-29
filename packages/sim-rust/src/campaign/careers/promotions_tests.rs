//! Seats given by hand-made judges, so each reason can be seen alone.
use super::*;

const JUDGE: usize = 0;
const BEST: usize = 1;
const OTHER: usize = 2;

fn options(promotions: bool, choices: bool) -> CampaignOptions {
    CampaignOptions {
        promotions,
        choices,
        ..CampaignOptions::GAME
    }
}

/// A trade of one town with a free seat of rank 3, a judge above and two candidates below. The
/// first is the more skilled. Everyone thinks nothing of anyone, and the judge is a calm person of
/// no particular fairness.
fn guild(promotions: bool, choices: bool) -> (World, [usize; 3]) {
    let mut world =
        World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options(promotions, choices));
    for _ in 0..DAYS_PER_MONTH {
        world.advance_day();
    }
    let month = world.month;
    let campaign = world.campaign.as_ref().unwrap();
    let grown = |id: &usize| (30..45).contains(&world.people[*id].age(month));
    let (town, track) = (0..world.towns.len())
        .flat_map(|town| (0..4_u8).map(move |track| (town, track)))
        .max_by_key(|&(town, track)| {
            let group = campaign.group(&world, town, track);
            group.iter().filter(|(id, _)| grown(id)).count()
        })
        .unwrap();
    let group: Vec<usize> = campaign
        .group(&world, town, track)
        .iter()
        .map(|&(id, _)| id)
        .collect();
    // From homes of their own, so that nobody is kin.
    let mut homes = Vec::new();
    let mut three = Vec::new();
    for id in group.iter().copied().filter(grown) {
        let home = campaign.lives[id].household;
        if three.len() < 3 && !homes.contains(&home) {
            homes.push(home);
            three.push(id);
        }
    }
    let three: [usize; 3] = three.try_into().expect("three grown workers");
    let campaign = world.campaign.as_mut().unwrap();
    for &id in &group {
        campaign.jobs.get_mut(&id).unwrap().rank = 1;
        campaign.jobs.get_mut(&id).unwrap().skill = 0;
        campaign.lives[id].opinions.clear();
        // As far from the judge's values as people usually are: no first impression.
        campaign.lives[id].values = [30, 40, 30, 70, 30, 70, 30, 70, 30, 70];
    }
    for (id, rank, skill) in [
        (three[JUDGE], 5, 900),
        (three[BEST], 2, 420),
        (three[OTHER], 2, 400),
    ] {
        let job = campaign.jobs.get_mut(&id).unwrap();
        (job.rank, job.skill) = (rank, skill);
    }
    let judge = &mut campaign.lives[three[JUDGE]];
    judge.traits = [50; 7];
    judge.traits[4] = 20;
    judge.values = [50; 10];
    judge.values[1] = 20;
    (world, three)
}

fn job(world: &World, id: usize) -> Job {
    world.campaign().unwrap().jobs[&id]
}

/// Leaves a single free seat of rank 3 and lets the trade fill it.
fn fill(world: &mut World, three: [usize; 3]) {
    let person = three[OTHER];
    fill_in(world, world.people[person].town, job(world, person).track);
}

fn fill_in(world: &mut World, town: usize, track: u8) {
    let mut campaign = world.campaign.take().unwrap();
    let mut group = campaign.group(world, town, track);
    let seat = Seat {
        town,
        track: usize::from(track),
        target: 3,
        judge: None,
    };
    campaign.fill_seats(world, seat, 1, &mut group);
    let now: Vec<_> = group.iter().map(|(id, _)| campaign.jobs[id]).collect();
    assert_eq!(group.iter().map(|(_, job)| *job).collect::<Vec<_>>(), now);
    world.campaign = Some(campaign);
}

fn opinion(world: &mut World, of: usize, about: usize, points: i8) {
    let campaign = world.campaign.as_mut().unwrap();
    campaign.move_opinion(of, about, points);
}

fn last_texts(world: &World, count: usize) -> Vec<&Event> {
    let events = &world.campaign().unwrap().events;
    events[events.len() - count..].iter().collect()
}

#[test]
fn among_equals_in_favour_the_more_skilled_rises_and_the_event_says_who_chose() {
    let (mut world, three) = guild(true, false);
    fill(&mut world, three);
    assert_eq!(job(&world, three[BEST]).rank, 3);
    assert_eq!(job(&world, three[OTHER]).rank, 2);
    let event = last_texts(&world, 1)[0];
    let judge = world.people[three[JUDGE]].name(three[JUDGE]);
    assert!(event.text.contains(" ascendió de "), "{}", event.text);
    assert!(event.text.contains(&judge), "{}", event.text);
    assert_eq!(event.actors[..], [three[BEST]]);
}

#[test]
fn a_liked_candidate_rises_over_a_better_one_and_the_chronicle_says_so() {
    let (mut world, three) = guild(true, false);
    opinion(&mut world, three[JUDGE], three[OTHER], 60);
    fill(&mut world, three);
    assert_eq!(job(&world, three[OTHER]).rank, 3);
    assert_eq!(job(&world, three[BEST]).rank, 2);
    let events = last_texts(&world, 2);
    let better = world.people[three[BEST]].name(three[BEST]);
    assert!(events[0].text.contains(&better), "{}", events[0].text);
    assert_eq!(events[0].actors[..], [three[BEST], three[JUDGE]]);
    assert_eq!(
        events[1].cause,
        Some(events[0].id),
        "the rise points at why"
    );
}

#[test]
fn a_fair_judge_does_not_let_friendship_win() {
    let (mut world, three) = guild(true, false);
    opinion(&mut world, three[JUDGE], three[OTHER], 60);
    world
        .campaign
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&three[BEST])
        .unwrap()
        .skill = 500;
    let mut fair = world.clone();
    fair.campaign.as_mut().unwrap().lives[three[JUDGE]].values[6] = 80;
    fill(&mut world, three);
    fill(&mut fair, three);
    assert_eq!(
        job(&world, three[OTHER]).rank,
        3,
        "an ordinary judge favours a friend"
    );
    assert_eq!(job(&fair, three[BEST]).rank, 3, "a fair one does not");
}

#[test]
fn an_insecure_judge_holds_back_whoever_outshines_them() {
    let (mut world, three) = guild(true, false);
    let campaign = world.campaign.as_mut().unwrap();
    campaign.jobs.get_mut(&three[JUDGE]).unwrap().skill = 450;
    campaign.jobs.get_mut(&three[BEST]).unwrap().skill = 600;
    let mut nervous = world.clone();
    let judge = &mut nervous.campaign.as_mut().unwrap().lives[three[JUDGE]];
    (judge.traits[4], judge.values[1]) = (85, 80);
    fill(&mut world, three);
    fill(&mut nervous, three);
    assert_eq!(
        job(&world, three[BEST]).rank,
        3,
        "a calm judge is not afraid"
    );
    assert_eq!(job(&nervous, three[OTHER]).rank, 3, "a nervous one is");
}

#[test]
fn a_judge_favours_kin_as_much_as_family_matters_to_them() {
    let (mut world, three) = guild(true, false);
    world.campaign.as_mut().unwrap().lives[three[JUDGE]]
        .children
        .push(three[OTHER]);
    let regard = |world: &World| {
        world
            .campaign()
            .unwrap()
            .regard(world, three[JUDGE], three[OTHER])
    };
    let usual = regard(&world);
    assert!(usual > 0);
    world.campaign.as_mut().unwrap().lives[three[JUDGE]].values[2] = 80;
    assert!(regard(&world) > usual);
    fill(&mut world, three);
    assert_eq!(job(&world, three[OTHER]).rank, 3);
}

#[test]
fn a_judge_takes_to_a_stranger_who_values_the_same_until_they_know_them() {
    let (mut world, three) = guild(true, false);
    let regard = |world: &World, who: usize| {
        let campaign = world.campaign().unwrap();
        campaign.regard(world, three[JUDGE], three[who])
    };
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[three[OTHER]].values = campaign.lives[three[JUDGE]].values;
    campaign.lives[three[BEST]].values = [20, 80, 20, 80, 20, 80, 20, 80, 20, 80];
    assert!(regard(&world, OTHER) > 0 && regard(&world, BEST) < 0);
    fill(&mut world, three);
    assert_eq!(job(&world, three[OTHER]).rank, 3);
    opinion(&mut world, three[JUDGE], three[BEST], 5);
    assert!(
        regard(&world, BEST) > 0,
        "what they know counts, not the look"
    );
}

#[test]
fn workmates_count_and_decide_when_nobody_ranks_above() {
    let (mut world, three) = guild(true, false);
    let town = world.people[three[JUDGE]].town;
    let campaign = world.campaign.as_mut().unwrap();
    let track = campaign.jobs[&three[JUDGE]].track;
    campaign.jobs.remove(&three[JUDGE]);
    let mates = world.campaign().unwrap().group(&world, town, track);
    let mate = mates
        .iter()
        .map(|&(id, _)| id)
        .find(|id| !three.contains(id));
    opinion(&mut world, mate.expect("a workmate"), three[OTHER], 40);
    fill_in(&mut world, town, track);
    assert_eq!(job(&world, three[OTHER]).rank, 3);
    let text = &last_texts(&world, 1)[0].text;
    assert!(text.contains("compañeros"), "{text}");
}

#[test]
fn study_wins_a_seat_that_skill_alone_would_not() {
    let (mut world, three) = guild(true, false);
    let campaign = world.campaign.as_mut().unwrap();
    campaign.promotions.study.insert(three[OTHER], 500);
    fill(&mut world, three);
    assert_eq!(job(&world, three[OTHER]).rank, 3);
}

#[test]
fn a_judge_leaves_the_seat_empty_before_giving_it_to_someone_they_hate_and_says_it_once() {
    let (mut world, three) = guild(true, false);
    // Below rank 4 no sponsor is needed: only the judge's will stands in the way.
    world
        .campaign
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&three[OTHER])
        .unwrap()
        .skill = 0;
    opinion(&mut world, three[JUDGE], three[BEST], -100);
    let before = world.campaign().unwrap().events.len();
    fill(&mut world, three);
    fill(&mut world, three);
    assert_eq!(job(&world, three[BEST]).rank, 2);
    let events = &world.campaign().unwrap().events[before..];
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].actors[..], [three[BEST], three[JUDGE]]);
}

#[test]
fn nobody_rises_without_the_gates() {
    let (mut world, three) = guild(true, false);
    opinion(&mut world, three[JUDGE], three[OTHER], 100);
    world
        .campaign
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&three[OTHER])
        .unwrap()
        .skill = 179;
    fill(&mut world, three);
    assert_eq!(
        job(&world, three[OTHER]).rank,
        2,
        "rank 3 needs 180 of skill"
    );
    assert_eq!(job(&world, three[BEST]).rank, 3);
}

#[test]
fn the_outlook_names_who_decides_and_what_they_think() {
    let (mut world, three) = guild(true, false);
    opinion(&mut world, three[JUDGE], three[BEST], -40);
    let campaign = world.campaign().unwrap();
    let text = campaign.promotion_outlook(&world, three[BEST]).unwrap();
    let judge = world.people[three[JUDGE]].name(three[JUDGE]);
    assert!(
        text.contains(&judge) && text.contains("no se fía"),
        "{text}"
    );
    let (off, three) = guild(false, false);
    assert!(off
        .campaign()
        .unwrap()
        .promotion_outlook(&off, three[BEST])
        .is_none());
}

#[test]
fn months_of_study_are_remembered_and_fade() {
    let (mut world, three) = guild(true, false);
    let id = three[BEST];
    let campaign = world.campaign.as_mut().unwrap();
    for _ in 0..12 {
        campaign.remember_study(id, true);
    }
    let studied = campaign.promotions.study[&id];
    assert!(studied > 500, "{studied}");
    for _ in 0..60 {
        campaign.remember_study(id, false);
    }
    assert!(
        !campaign.promotions.study.contains_key(&id),
        "forgotten in time"
    );
}

/// The followed life has the seat above, or waits below for one.
fn asked(who: usize) -> (World, [usize; 3]) {
    let (mut world, three) = guild(true, true);
    world.follow(three[who]).unwrap();
    fill(&mut world, three);
    assert!(world.moment(three[who]).is_some(), "nobody was asked");
    assert_eq!(job(&world, three[BEST]).rank, 2, "nothing is settled yet");
    (world, three)
}

#[test]
fn a_followed_judge_chooses_who_rises() {
    let ranks = |option| {
        let (mut world, three) = asked(JUDGE);
        world.answer(three[JUDGE], option).unwrap();
        [BEST, OTHER].map(|who| job(&world, three[who]).rank)
    };
    assert_eq!(ranks(Some(0)), [3, 2]);
    assert_eq!(ranks(Some(1)), [2, 3]);
    assert_eq!(ranks(Some(2)), [2, 2]);
    assert_eq!(
        ranks(None),
        [3, 2],
        "their character would take the better one"
    );
}

#[test]
fn a_followed_judge_with_one_candidate_cannot_name_another() {
    let (mut world, three) = guild(true, true);
    world
        .campaign
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&three[OTHER])
        .unwrap()
        .skill = 0;
    world.follow(three[JUDGE]).unwrap();
    fill(&mut world, three);
    let card = world.moment(three[JUDGE]).unwrap();
    assert!(card.options[1].blocked.is_some());
    assert!(world.answer(three[JUDGE], Some(1)).is_err());
    world.answer(three[JUDGE], Some(0)).unwrap();
    assert_eq!(job(&world, three[BEST]).rank, 3);
}

#[test]
fn a_followed_candidate_takes_the_seat_or_gives_it_up_to_the_next() {
    let (mut world, three) = asked(BEST);
    let mut other = world.clone();
    world.answer(three[BEST], Some(0)).unwrap();
    assert_eq!(job(&world, three[BEST]).rank, 3);
    other.answer(three[BEST], Some(1)).unwrap();
    assert_eq!(job(&other, three[BEST]).rank, 2);
    assert_eq!(job(&other, three[OTHER]).rank, 3);
    let campaign = other.campaign().unwrap();
    let owed = campaign.lives[three[OTHER]].opinions.iter();
    assert!(owed
        .clone()
        .any(|&(peer, points)| peer == three[BEST] && points > 0));
    // Nobody is offered every month what they turned down.
    fill(&mut other, three);
    assert!(other.moment(three[BEST]).is_none());
    assert_eq!(job(&other, three[BEST]).rank, 2);
}

#[test]
fn a_moment_left_waiting_ends_as_character_would() {
    let (mut world, three) = asked(BEST);
    world.advance_day();
    assert_eq!(job(&world, three[BEST]).rank, 3);
}

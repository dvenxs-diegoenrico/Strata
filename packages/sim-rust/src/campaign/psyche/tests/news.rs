//! Whom the news of a day does not reach, and days with a great many of it.
use super::*;

#[test]
fn a_child_does_not_judge_its_own_birth() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let home = world.campaign().unwrap().lives[person].household;
    let members = world.campaign().unwrap().homes[home].members.clone();
    let [mother, father, child, _] = members[..] else {
        panic!("a home of four")
    };
    campaign(&mut world).lives[child].born_day = 0;
    let birth = tell(&mut world, EventKind::Birth, 0, &[mother, father, child]);
    assert_eq!(judged(&world, birth, mother).unwrap().amount, 120);
    assert_eq!(judged(&world, birth, father).unwrap().amount, 80);
    assert_eq!(judged(&world, birth, child), None);
}

/// An answered moment (`moments.rs`) acts between two days, and is judged at the end of the next:
/// whoever is born that day was not there.
#[test]
fn a_child_does_not_judge_what_came_the_day_before() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let home = world.campaign().unwrap().lives[person].household;
    let members = world.campaign().unwrap().homes[home].members.clone();
    let [mother, father, child, _] = members[..] else {
        panic!("a home of four")
    };
    let death = dies(&mut world, father, DeathCause::Illness, None);
    campaign(&mut world).lives[child].born_day = 1;
    campaign(&mut world).day = 1;
    day_ends(&mut world);
    assert!(judged(&world, death, mother).is_some());
    assert_eq!(judged(&world, death, child), None);
    assert!(feels(&world, mother, Feeling::Grief) > 0);
    assert_eq!(feels(&world, child, Feeling::Grief), 0);
}

#[test]
fn a_funeral_eases_the_grief_of_those_who_attend() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    for (&person, grief) in people.iter().zip([100, 30, 100]) {
        campaign(&mut world).psyche.minds[person].feelings[Feeling::Grief as usize] = grief;
    }
    tell(&mut world, EventKind::Funeral, 0, &people[..2]);
    day_ends(&mut world);
    let left = [people[0], people[1], people[2]].map(|p| feels(&world, p, Feeling::Grief));
    assert_eq!(left, [40, 0, 100]);
}

#[test]
fn a_plague_day_saturates_and_ends() {
    let mut world = island(3_000);
    let town: Vec<usize> = world
        .living
        .iter()
        .copied()
        .filter(|&id| world.people[id].town == 0)
        .collect();
    assert!(town.len() > 350);
    let (dead, survivors) = town.split_at(300);
    for &person in survivors {
        campaign(&mut world).lives[person].opinions = vec![(dead[0], 100), (dead[1], 100)];
    }
    for &person in dead {
        dies(&mut world, person, DeathCause::Illness, None);
    }
    let last = survivors[survivors.len() - 1];
    // Everyone who died had lived with one of the survivors.
    let widow = survivors[0];
    let home = world.campaign().unwrap().lives[widow].household;
    for &person in dead {
        campaign(&mut world).lives[person].household = home;
    }
    make(&mut world, widow, Disposition::Devotion, 254);
    day_ends(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.psyche.seen, campaign.events.len());
    assert_eq!(feels(&world, last, Feeling::Fear), 255);
    assert_eq!(feels(&world, widow, Feeling::Grief), 255);
    assert_eq!(is(&world, widow, Disposition::Devotion), 255);
    // And the week after: a load that has no more room stops at the top. Neither of them breaks.
    for (person, before, after) in [(widow, 995, 1_000), (last, 1_000, 1_000)] {
        make(&mut world, person, Disposition::Resilience, 255);
        make(&mut world, person, Disposition::Devotion, 0);
        let mind = &mut world.campaign.as_mut().unwrap().psyche.minds[person];
        mind.stress = before;
        mind.feelings[Feeling::Anger as usize] = 255;
        mind.feelings[Feeling::Guilt as usize] = 255;
        with(&mut world, |campaign, world| {
            campaign.psyche_week(world, person)
        });
        let stress = world.campaign().unwrap().mind(person).unwrap().stress;
        assert_eq!(stress, after, "{person}");
    }
}

/// Every row of `psyche.json` happens in one day, in the order of the data, and the last line asks for
/// some fear at the end of it. So a row that eases fear goes before one that frightens, as those of
/// `Custom` do, right after `Hunger`: at the end of the list, nothing would frighten them again. The order
/// of the rows matters to nothing else but which slot of the habits is whose.
#[test]
fn events_without_actors_or_town_do_not_panic() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (dead, victim) = (people[0], people[1]);
    dies(&mut world, dead, DeathCause::OldAge, None);
    let kinds: Vec<(EventKind, i8)> = rules::rules()
        .appraisals
        .iter()
        .map(|entry| (entry.kind, entry.tone))
        .chain([(EventKind::Era, 0), (EventKind::Weather, 0)])
        .collect();
    for (kind, tone) in kinds {
        for actors in [&[][..], &[dead], &[dead, victim], &[victim, dead]] {
            for town in [None, Some(0), Some(MAX_TOWNS - 1)] {
                let event = campaign(&mut world).event_add(kind, town, actors, None, String::new());
                campaign(&mut world).psyche_tone(event, tone);
            }
        }
    }
    day_ends(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.psyche.seen, campaign.events.len());
    assert_eq!(campaign.mind(dead).unwrap().feelings, [0; 10]);
    assert!(feels(&world, victim, Feeling::Fear) > 0);
}

#[test]
fn with_the_layer_off_nothing_is_kept() {
    let without = CampaignOptions {
        psyche: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, without);
    let event = tell(&mut world, EventKind::Career, 0, &[0]);
    campaign(&mut world).psyche_tone(event, 1);
    day_ends(&mut world);
    let psyche = &world.campaign().unwrap().psyche;
    assert!(psyche.tones.is_empty() && psyche.minds.is_empty() && psyche.seen == 0);
    let mut opinions = [(1, 60), (2, -60)];
    psyche.fade_opinions(0, &mut opinions, true);
    assert_eq!(opinions, [(1, 59), (2, -59)], "opinions wear away as ever");
    assert_eq!(world.campaign().unwrap().opinion_reason(0, 1), None);
}

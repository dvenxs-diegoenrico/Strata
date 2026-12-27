//! Appraisal, on situations built by hand: who an event reaches and what it stirs in them. Whom
//! they blame is in `tests/blame.rs`.
use super::appraise::Appraised;
use super::*;

mod blame;

const ON: CampaignOptions = CampaignOptions {
    psyche: true,
    ..CampaignOptions::GAME
};

/// Founders with no past: neutral characters, no opinions, nothing left to appraise.
fn island(founders: u32) -> World {
    let mut world = World::new_seeded_campaign(5, founders, Difficulty::Gentle, ON);
    let campaign = world.campaign.as_mut().unwrap();
    for life in &mut campaign.lives {
        life.traits = [50; 7];
        life.opinions.clear();
    }
    for mind in &mut campaign.psyche.minds {
        mind.character = [128; 12];
    }
    campaign.psyche.seen = campaign.events.len();
    world
}

fn campaign(world: &mut World) -> &mut Campaign {
    world.campaign.as_mut().unwrap()
}

/// Runs `act` with the campaign apart from its world, as a day does.
fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

fn day_ends(world: &mut World) {
    with(world, |campaign, world| campaign.psyche_day(world));
}

fn tell(world: &mut World, kind: EventKind, town: usize, actors: &[usize]) -> usize {
    campaign(world).event_add(kind, Some(town), actors, None, String::new())
}

fn dies(world: &mut World, person: usize, cause: DeathCause, event: Option<usize>) -> usize {
    with(world, |campaign, world| {
        campaign.die(world, person, cause, event);
        campaign.events.len() - 1
    })
}

fn judged(world: &World, event: usize, person: usize) -> Option<Appraised> {
    world
        .campaign()
        .unwrap()
        .appraise(world, event)
        .into_iter()
        .find(|judgement| judgement.person == person)
}

fn feels(world: &World, person: usize, feeling: Feeling) -> u8 {
    world.campaign().unwrap().mind(person).unwrap().feelings[feeling as usize]
}

fn is(world: &World, person: usize, disposition: Disposition) -> u8 {
    world.campaign().unwrap().mind(person).unwrap().character[disposition as usize]
}

fn make(world: &mut World, person: usize, disposition: Disposition, level: u8) {
    campaign(world).psyche.minds[person].character[disposition as usize] = level;
}

/// One person from each of `count` different households of a town.
fn neighbours(world: &World, town: usize, count: usize) -> Vec<usize> {
    let campaign = world.campaign().unwrap();
    let mut homes = std::collections::BTreeSet::new();
    let found: Vec<usize> = world
        .living
        .iter()
        .copied()
        .filter(|&id| world.people[id].town == town && homes.insert(campaign.lives[id].household))
        .take(count)
        .collect();
    assert_eq!(found.len(), count);
    found
}

fn housemate(world: &World, person: usize) -> usize {
    let campaign = world.campaign().unwrap();
    *campaign.homes[campaign.lives[person].household]
        .members
        .iter()
        .find(|&&member| member != person)
        .unwrap()
}

fn seat(world: &mut World, town: usize, ruler: usize) {
    with(world, |campaign, world| {
        campaign.install(world, town, ruler, 500, "", None);
        campaign.psyche.seen = campaign.events.len();
    });
}

#[test]
fn a_death_grieves_the_household_more_than_the_street() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 5);
    let [dead, child, friend, rival, stranger] = people[..] else {
        unreachable!()
    };
    let widow = housemate(&world, dead);
    let far = neighbours(&world, 1, 2);
    let (partner, foreigner) = (far[0], far[1]);
    campaign(&mut world).lives[dead].children.push(child);
    world.people[child].parents = Some([dead, widow]);
    world.people[dead].partner = Some(partner);
    campaign(&mut world).lives[friend].opinions = vec![(dead, 60)];
    campaign(&mut world).lives[rival].opinions = vec![(dead, -60)];
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, widow, Feeling::Grief), 160);
    assert_eq!(feels(&world, child, Feeling::Grief), 120);
    assert_eq!(feels(&world, partner, Feeling::Grief), 120, "in any town");
    assert_eq!(feels(&world, friend, Feeling::Grief), 80);
    assert_eq!(feels(&world, rival, Feeling::Joy), 30);
    assert_eq!(feels(&world, rival, Feeling::Grief), 0);
    assert_eq!(feels(&world, stranger, Feeling::Grief), 0);
    assert_eq!(feels(&world, stranger, Feeling::Fear), 3);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.mind(foreigner).unwrap().feelings, [0; 10]);
    assert_eq!(campaign.mind(dead).unwrap().feelings, [0; 10]);
}

#[test]
fn an_opinion_scales_the_grief_of_a_home_and_nerves_scale_every_feeling() {
    let mut world = island(1_100);
    let dead = neighbours(&world, 0, 1)[0];
    let home = world.campaign().unwrap().lives[dead].household;
    let members = world.campaign().unwrap().homes[home].members.clone();
    let [cold, anxious, calm] = members[1..] else {
        panic!("a home of four")
    };
    campaign(&mut world).lives[cold].opinions = vec![(dead, -75)];
    campaign(&mut world).lives[anxious].traits[4] = 80;
    campaign(&mut world).lives[calm].traits[4] = 20;
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, cold, Feeling::Grief), 40);
    assert_eq!(feels(&world, anxious, Feeling::Grief), 208);
    assert_eq!(feels(&world, calm, Feeling::Grief), 112);
}

#[test]
fn the_third_loss_is_duller_than_the_first() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let mate = housemate(&world, person);
    for (own, home) in [(60, 40), (48, 32), (36, 24), (24, 16), (24, 16)] {
        campaign(&mut world).psyche.minds[person].feelings = [0; 10];
        campaign(&mut world).psyche.minds[mate].feelings = [0; 10];
        tell(&mut world, EventKind::Illness, 0, &[person]);
        day_ends(&mut world);
        assert_eq!(feels(&world, person, Feeling::Fear), own);
        assert_eq!(feels(&world, mate, Feeling::Fear), home);
    }
    // Used to being ill oneself is not used to a sick home.
    campaign(&mut world).psyche.minds[person].feelings = [0; 10];
    tell(&mut world, EventKind::Illness, 0, &[mate]);
    day_ends(&mut world);
    assert_eq!(feels(&world, person, Feeling::Fear), 40);
}

#[test]
fn a_promotion_and_a_fall_feel_opposite() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [risen, fallen, retired] = people[..] else {
        unreachable!()
    };
    for (person, tone) in [(risen, 1), (fallen, -1)] {
        let event = tell(&mut world, EventKind::Career, 0, &[person]);
        campaign(&mut world).psyche_tone(event, tone);
    }
    let retirement = tell(&mut world, EventKind::Career, 0, &[retired]);
    assert!(world
        .campaign()
        .unwrap()
        .appraise(&world, retirement)
        .is_empty());
    day_ends(&mut world);
    assert_eq!(feels(&world, risen, Feeling::Joy), 110);
    assert_eq!(feels(&world, risen, Feeling::Shame), 0);
    assert_eq!(feels(&world, fallen, Feeling::Joy), 0);
    assert_eq!(feels(&world, fallen, Feeling::Shame), 120);
}

#[test]
fn both_sides_of_a_wedding_and_of_a_bond_are_reached() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (one, other) = (people[0], people[1]);
    let wedding = tell(&mut world, EventKind::Marriage, 0, &[one, other]);
    let quarrel = tell(&mut world, EventKind::Bond, 0, &[one, other]);
    campaign(&mut world).psyche_tone(quarrel, -1);
    for (person, peer) in [(one, other), (other, one)] {
        assert_eq!(judged(&world, wedding, person).unwrap().amount, 110);
        assert_eq!(
            judged(&world, wedding, housemate(&world, person))
                .unwrap()
                .amount,
            40
        );
        let judgement = judged(&world, quarrel, person).unwrap();
        assert_eq!(judgement.feeling, Feeling::Anger);
        assert_eq!(judgement.blame, Blame::Person(peer));
    }
}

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

/// Warnings, signs and false alarms carry no tone; the blow does.
#[test]
fn an_alarm_frightens_nobody_and_the_strike_does() {
    for kind in [
        EventKind::Flood,
        EventKind::Fire,
        EventKind::Volcano,
        EventKind::Epidemic,
    ] {
        let mut world = island(1_100);
        let (person, far) = (neighbours(&world, 0, 1)[0], neighbours(&world, 1, 1)[0]);
        for _ in 0..3 {
            tell(&mut world, kind, 0, &[]);
        }
        day_ends(&mut world);
        assert_eq!(feels(&world, person, Feeling::Fear), 0, "{kind:?}");
        let strike = tell(&mut world, kind, 0, &[]);
        campaign(&mut world).psyche_tone(strike, -1);
        day_ends(&mut world);
        assert_eq!(feels(&world, person, Feeling::Fear), 60, "{kind:?}");
        assert_eq!(feels(&world, far, Feeling::Fear), 0, "{kind:?}");
    }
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
    make(&mut world, widow, Disposition::Devotion, 250);
    day_ends(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.psyche.seen, campaign.events.len());
    assert_eq!(feels(&world, last, Feeling::Fear), 255);
    assert_eq!(feels(&world, widow, Feeling::Grief), 255);
    assert_eq!(is(&world, widow, Disposition::Devotion), 255);
    assert!(campaign
        .psyche
        .minds
        .iter()
        .all(|mind| mind.stress <= 1_000));
}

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

/// The kinds that can be good or bad news say which where they happen, and only they do.
#[test]
fn the_emit_sites_tell_good_news_from_bad() {
    let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Historical, ON);
    for _ in 0..40 * DAYS_PER_YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let mut seen = [0; 8];
    for event in campaign.events() {
        let tone = campaign.psyche.tones.get(&event.id).copied();
        let says = |words: &[&str]| words.iter().any(|word| event.text.contains(word));
        let expected = match event.kind {
            EventKind::Career if says(&["ascendió", "recuperó"]) => (Some(1), Some(0)),
            EventKind::Career if says(&["y bajó"]) => (Some(-1), Some(1)),
            EventKind::Bond if says(&["amistad"]) => (Some(1), Some(2)),
            EventKind::Bond => (Some(-1), None),
            EventKind::Justice => (Some(-1), Some(3)),
            // The blow alone, and not its warnings, its false alarms or its count of ruins.
            EventKind::Flood if says(&["golpea"]) => (Some(-1), Some(4)),
            EventKind::Fire if says(&["golpea"]) => (Some(-1), Some(5)),
            EventKind::Volcano if says(&["entra en erupción"]) => (Some(-1), Some(6)),
            EventKind::Epidemic if says(&["Brote"]) => (Some(-1), Some(7)),
            _ => (None, None),
        };
        assert_eq!(tone, expected.0, "{}", event.text);
        if let Some(index) = expected.1 {
            seen[index] += 1;
        }
    }
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}

#[test]
fn with_the_layer_off_nothing_is_kept() {
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let event = tell(&mut world, EventKind::Career, 0, &[0]);
    campaign(&mut world).psyche_tone(event, 1);
    day_ends(&mut world);
    let psyche = &world.campaign().unwrap().psyche;
    assert!(psyche.tones.is_empty() && psyche.minds.is_empty() && psyche.seen == 0);
}

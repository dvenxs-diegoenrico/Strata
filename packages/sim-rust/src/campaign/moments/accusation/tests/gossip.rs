//! Accusations as the week's gossip brings them.
use super::*;

/// A theft of the followed adult at the neighbour's, handed to the gossip of the day.
fn gossip(world: &mut World, thief: usize, victim: usize, noticed: bool) {
    let mut campaign = world.campaign.take().unwrap();
    let offence = campaign.steal(world, thief, victim, noticed, None).unwrap();
    assert_eq!(offence.taken == 0, noticed);
    campaign.weekly_rumors(world, vec![offence]);
    world.campaign = Some(campaign);
}

#[test]
fn a_caught_thief_is_not_asked() {
    let (mut world, thief, victim) = scenario();
    let before = surprise_stream(&mut world);
    gossip(&mut world, thief, victim, true);
    let campaign = world.campaign.as_ref().unwrap();
    assert_eq!(campaign.tales.last().unwrap().subject, thief);
    assert_eq!(world.moment_kind(thief), None);
    assert_eq!(campaign.choice_totals().asked, [0; MomentKind::COUNT]);
    assert_eq!(surprise_stream(&mut world), before);
}

#[test]
fn a_thief_nobody_saw_is_asked_once_suspected() {
    let (mut world, thief, victim) = scenario();
    let owner = world.campaign.as_ref().unwrap().homes[victim].members[0];
    for _ in 0..40 {
        let campaign = world.campaign.as_mut().unwrap();
        campaign.hearsay.clear();
        let tales = campaign.tales.len();
        let before = surprise_stream(&mut world);
        gossip(&mut world, thief, victim, false);
        let campaign = world.campaign.as_ref().unwrap();
        let born = campaign.tales.len() > tales;
        let named = born && campaign.tales[tales].subject == thief;
        assert_eq!(world.moment_kind(thief).is_some(), named);
        // Whoever is named, the same dice are thrown; and none when nobody is.
        let after = surprise_stream(&mut world);
        assert_eq!(after != before, born);
        if named {
            assert_eq!(world.moment_kind(thief), Some(MomentKind::Accusation));
            let campaign = world.campaign.as_ref().unwrap();
            assert_eq!(campaign.accuser(tales), owner);
            let kind = MomentKind::Accusation as usize;
            assert_eq!(campaign.choice_totals().asked[kind], 1);
            return;
        }
    }
    panic!("never suspected");
}

/// What came of an accusation, by the words told of it.
const ENDS: [(usize, &str); 4] = [
    (QUIET, ""),
    (DENY, "que le creyó"),
    (DENY, "que no le creyó"),
    (PAY_BACK, "pagó a"),
];

/// A day of gossip that is also the day beliefs fade: the followed adult robbed someone who talks
/// today and has one acquaintance. The streams of rumors and surprises are ahead by `skip`.
fn talk(skip: [u32; 2], followed: bool) -> (World, usize, usize) {
    let (mut world, thief, victim) = scenario();
    for (name, count) in ["campaign.rumor", "campaign.surprises"].iter().zip(skip) {
        let rng = world.rng.stream(name).unwrap();
        for _ in 0..count {
            roll(rng, 1_000);
        }
    }
    let campaign = world.campaign.as_mut().unwrap();
    campaign.day = DAYS_PER_WEEK;
    let owner = campaign.homes[victim].members[0];
    let mine = campaign.lives[thief].household;
    let friend = *world
        .living
        .iter()
        .find(|&&id| {
            let home = campaign.lives[id].household;
            world.people[id].town == world.people[thief].town && home != mine && home != victim
        })
        .unwrap();
    campaign.homes[mine].coins = 5_000;
    campaign.lives[owner].offset = 0;
    campaign.lives[owner].opinions = vec![(friend, 20)];
    // As ready to deny or to pay as anyone can be.
    campaign.lives[thief].traits = [255; 7];
    campaign.lives[thief].values = [255; 10];
    if !followed {
        campaign.followed = None;
    }
    gossip(&mut world, thief, victim, false);
    (world, thief, friend)
}

/// Everything a day of gossip and an answer can touch.
fn whole(world: &World, thief: usize) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign.as_ref().unwrap();
    let opinions: Vec<_> = campaign.lives.iter().map(|l| l.opinions.clone()).collect();
    let texts: Vec<_> = campaign.events().map(|e| e.text.clone()).collect();
    (
        state(world, thief),
        (opinions, texts),
        (campaign.hearsay.clone(), campaign.tales.clone()),
        campaign.rumor_totals(),
        crate::replay::state_digest(world),
    )
}

#[test]
fn an_answer_does_what_a_resident_did_in_the_gossip_of_that_day() {
    // Dice with which the owner suspects the thief and tells a friend, who believes it.
    let rumor = (0..200)
        .find(|&skip| {
            let (world, thief, friend) = talk([skip, 0], true);
            let campaign = world.campaign.as_ref().unwrap();
            world.moment_kind(thief) == Some(MomentKind::Accusation)
                && campaign.belief(friend, 0) > 0
        })
        .expect("a tale told on its first day");
    for (option, end) in ENDS {
        // And dice with which the resident, and the accuser, do this.
        let (dice, resident) = (0..400)
            .map(|dice| (dice, talk([rumor, dice], false).0))
            .find(|(_, world)| {
                let campaign = world.campaign.as_ref().unwrap();
                let last = campaign.events().next_back().unwrap();
                if option == QUIET {
                    last.kind != EventKind::Choice
                } else {
                    last.kind == EventKind::Choice && last.text.contains(end)
                }
            })
            .expect("a resident who does it");
        let (mut player, thief, _) = talk([rumor, dice], true);
        assert!(player.moment(thief).is_some());
        player.answer(thief, Some(option)).unwrap();
        assert_eq!(whole(&player, thief), whole(&resident, thief), "{end}");
    }
}

#[test]
fn the_tales_of_a_day_are_answered_in_the_order_they_were_born() {
    let (mut world, thief, victim) = scenario();
    let mut campaign = world.campaign.take().unwrap();
    let thefts: Vec<_> = (0..12)
        .filter_map(|_| campaign.steal(&world, thief, victim, false, None))
        .collect();
    campaign.weekly_rumors(&mut world, thefts);
    let born = campaign.tales.len();
    let asked: Vec<usize> = campaign
        .moments
        .waiting
        .iter()
        .map(|moment| match moment.about {
            About::Accusation { tale, .. } => tale,
            _ => panic!("only accusations"),
        })
        .collect();
    assert!(asked.len() > 1 && asked.is_sorted(), "{asked:?}");
    // Two dice for each tale, asked or not.
    let (mut fresh, ..) = scenario();
    for _ in 0..2 * born {
        roll(fresh.rng.stream("campaign.surprises").unwrap(), 1_000);
    }
    assert_eq!(surprise_stream(&mut world), surprise_stream(&mut fresh));
}

#[test]
fn the_dice_are_the_same_whoever_is_accused() {
    let thrown = [true, false].map(|named| {
        let mut case = case(true);
        if !named {
            // A child, who is not asked.
            case.world.people[case.suspect].born = case.world.month as i32 - 10 * 12;
        }
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.accused(&mut case.world, case.tale, TAKEN);
        case.world.campaign = Some(campaign);
        assert_eq!(case.world.moment(case.suspect).is_some(), named);
        surprise_stream(&mut case.world)
    });
    assert_eq!(thrown[0], thrown[1]);
}

#[test]
fn without_the_layer_nobody_is_accused() {
    let mut case = case(true);
    let before = surprise_stream(&mut case.world);
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.surprises_on = false;
    campaign.accused(&mut case.world, case.tale, TAKEN);
    case.world.campaign = Some(campaign);
    assert!(case.world.moment(case.suspect).is_none());
    assert_eq!(surprise_stream(&mut case.world), before);
}

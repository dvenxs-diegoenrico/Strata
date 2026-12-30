//! Every way a memory comes, changes or goes, one after another, with its counts right at each.
use super::super::crises::Over;
use super::breaks::burden;
use super::memory::{counts_agree, memory};
use super::mourning::{long_mourning, rises};
use super::*;

fn counts(world: &World, person: usize, when: &str) -> [u32; 2] {
    counts_agree(mind(world, person), when)
}

#[test]
fn every_way_a_memory_changes_keeps_the_counts() {
    let heavy = (Feeling::Grief, 200, Blame::Nobody, Role::Household);
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    let people = neighbours(&world, 0, 9);
    let (foe, rebel, friend) = (people[8], people[7], people[6]);
    let goes = |world: &mut World, crisis: Crisis, memory: usize, other: Option<usize>| {
        let event = mind(world, person).memories[memory].event;
        let over = Over {
            memory: Some(memory),
            event,
            other,
            mourned: None,
        };
        with(world, |campaign, world| {
            campaign.go_through(world, person, crisis, &over)
        });
    };
    campaign(&mut world).psyche.minds[person].memories.clear();
    burden(&mut world, person, EventKind::Death, &[], heavy);
    assert_eq!(counts(&world, person, "a wound"), [1, 0]);
    goes(&mut world, Crisis::SecondWind, 0, None);
    assert_eq!(counts(&world, person, "left behind"), [0, 0]);
    // It befalls them again, and they hear of a stranger's.
    let opinions = vec![(friend, 100)];
    campaign(&mut world).lives[person].opinions = opinions;
    campaign(&mut world).lives[person].traits[4] = 100;
    dies(&mut world, friend, DeathCause::OldAge, None);
    day_ends(&mut world);
    counts(&world, person, "back");
    assert!(!mind(&world, person).memories[0].settled);
    dies(&mut world, people[5], DeathCause::OldAge, None);
    day_ends(&mut world);
    counts(&world, person, "a stranger's");
    // It grows over the line, and wears away under it.
    let mind_ = &mut campaign(&mut world).psyche.minds[person];
    (mind_.memories[0].weight, mind_.memories[0].formative) = (150, false);
    mind_.tally();
    assert_eq!(counts(&world, person, "at the line"), [1, 0]);
    let mut weeks = 0;
    while mind(&world, person).memories[0].weight == 150 {
        campaign(&mut world).day += DAYS_PER_WEEK;
        campaign(&mut world).fade_memories(&[person]);
        weeks += 1;
        assert!(weeks <= rules().memory.fade_weeks);
    }
    assert_eq!(counts(&world, person, "faded"), [0, 0]);
    // A wrong, sworn over; another, forgiven; and a failure, given up.
    let wrong = |by: usize| (Feeling::Anger, 160, Blame::Person(by), Role::Other);
    let justice = EventKind::Justice;
    burden(&mut world, person, justice, &[foe, person], wrong(foe));
    burden(&mut world, person, justice, &[rebel, person], wrong(rebel));
    assert_eq!(counts(&world, person, "wrongs"), [1, 2]);
    goes(&mut world, Crisis::Vow, 1, Some(foe));
    goes(&mut world, Crisis::Reconciliation, 2, Some(rebel));
    assert_eq!(counts(&world, person, "sworn and forgiven"), [1, 2]);
    let shame = (Feeling::Shame, 170, Blame::Myself, Role::Subject);
    burden(&mut world, person, EventKind::Career, &[person], shame);
    assert_eq!(counts(&world, person, "a failure"), [2, 2]);
    goes(&mut world, Crisis::GivingUp, 3, None);
    assert_eq!(counts(&world, person, "given up"), [1, 2]);
    goes(&mut world, Crisis::Acceptance, 0, None);
    assert_eq!(counts(&world, person, "an end"), [0, 2]);
    // A death laid at somebody's door, and one that comes back to be, in the place of the faintest.
    let old = tell(&mut world, EventKind::Weather, 0, &[]);
    for full in [false, true] {
        let mut world = island(1_100);
        let (person, ..) = long_mourning(&mut world);
        make(&mut world, person, Disposition::Pride, 200);
        let death = mind(&world, person).griefs[0].event;
        let war = rises(&mut world, foe);
        campaign(&mut world).events[death].cause = Some(war);
        if full {
            let named = Memory {
                blame: Blame::Person(rebel),
                ..memory(old, 41, false)
            };
            let memories = vec![named; rules().memory.most];
            campaign(&mut world).psyche.minds[person].memories = memories.into();
        }
        let before = counts(&world, person, "before a vow");
        campaign(&mut world).day += DAYS_PER_YEAR;
        super::stress::week(&mut world, person);
        assert!(mind(&world, person).has_sworn(foe));
        let after = counts(&world, person, "after a vow");
        // One named goes for one named, or one more names somebody.
        assert_eq!(after[1], before[1] + u32::from(!full));
    }
    // A memory gives way to a heavier one, and the last of its weight goes.
    let mut memories = vec![memory(old, 40, false); rules().memory.most];
    memories[3].weight = 1;
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    campaign(&mut world).psyche.minds[person].memories = memories.into();
    let mate = housemate(&world, person);
    dies(&mut world, mate, DeathCause::OldAge, None);
    day_ends(&mut world);
    counts(&world, person, "one for another");
    let kept = &mind(&world, person).memories;
    assert_eq!(kept.len(), rules().memory.most);
    assert!(kept.iter().all(|memory| memory.weight >= 40));
}

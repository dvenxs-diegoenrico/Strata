//! All that a day of remembrance leaves as it was: whom they mourn and since when, whom they blame,
//! what they remember, and that they go on.
use super::super::extremes::Extreme;
use super::super::mourning::Course;
use super::anniversary::{case, famine_in, lived, Case};
use super::memory::memory;
use super::mourning::{born, long_mourning};
use super::stress::{carry, week};
use super::worst::at_the_edge;
use super::*;
use Feeling::{Grief, Joy};

/// Somebody in a long mourning of the famine and everybody else of the town, who lived it too.
pub(super) fn in_mourning() -> (Case, usize) {
    let mut world = island(1_100);
    let (person, other, _) = long_mourning(&mut world);
    let mut case = famine_in(world, &[person, other]);
    let holds: Vec<(usize, Held)> = (case.here.iter())
        .map(|&id| (id, lived(case.event, id == person)))
        .collect();
    case.hold(&holds);
    make(&mut case.world, person, Disposition::Belonging, 200);
    make(&mut case.world, person, Disposition::Pride, 100);
    make(&mut case.world, person, Disposition::Discipline, 100);
    (case, person)
}

/// It lifts no mourning, begins none, takes none further and is no new loss, whatever its course; it
/// changes nothing of what they remember, of whom they blame nor of who they are.
#[test]
fn it_is_no_loss_and_no_comfort() {
    for course in [Course::HoldsUp, Course::Recovers, Course::Long] {
        for years in [1, 2, 7] {
            let (mut case, person) = in_mourning();
            let event = case.event;
            let ruler = case.here[case.here.len() - 1];
            seat(&mut case.world, 0, ruler);
            let mind_ = &mut campaign(&mut case.world).psyche.minds[person];
            mind_.griefs[0].course = course;
            mind_.griefs[0].blame = Blame::Ruler;
            mind_.griefs[0].ruler = Some(ruler);
            mind_.griefs[0].most = 30;
            if course == Course::Long {
                // Whoever shuts themselves away is there that day all the same: the town says so.
                let extreme = Extreme::ALL[years as usize % 3];
                mind_.griefs[0].extreme = Some((extreme, event));
                mind_.griefs[0].guilty = Some(ruler);
            }
            // As nervous as can be: nobody feels it more.
            campaign(&mut case.world).lives[person].traits[4] = 100;
            let before = case.world.campaign().unwrap().clone();
            case.keep(years);
            let after = case.world.campaign().unwrap();
            assert_eq!(feels(&case.world, person, Grief), 60);
            assert_eq!(after.mourning_totals(), before.mourning_totals());
            for (id, mind) in after.psyche.minds.iter().enumerate() {
                let was = &before.psyche.minds[id];
                assert_eq!(mind.griefs, was.griefs, "{course:?} {years}");
                assert_eq!(mind.memories, was.memories);
                assert_eq!(mind.reasons, was.reasons);
                assert_eq!(mind.character, was.character);
                assert_eq!((mind.crisis, mind.told), (was.crisis, was.told));
            }
            let thinks = |of: &Campaign| of.opinion(person, ruler);
            assert_eq!(thinks(after), thinks(&before));
        }
    }
}

/// With every place taken, those for life included, the death they carry stays where it was; and it
/// is not made heavier, though it is the grief of that very death.
#[test]
fn it_takes_the_place_of_no_memory() {
    let (mut case, person) = in_mourning();
    let other = case.here[9];
    let death = tell(&mut case.world, EventKind::Death, 0, &[other]);
    let mut memories = vec![memory(death, 41, false)];
    (memories[0].kind, memories[0].feeling) = (EventKind::Death, Grief);
    for lasting in 1..rules().memory.most {
        memories.push(memory(death, 60, lasting <= 6));
    }
    campaign(&mut case.world).psyche.minds[person].memories = memories.into();
    campaign(&mut case.world).psyche.seen += 1;
    // Beside the same evening without the day, for memories fade.
    let mut plain = case.world.clone();
    let event = case.keep(1);
    campaign(&mut plain).day = case.world.campaign().unwrap().day;
    day_ends(&mut plain);
    assert!(feels(&case.world, person, Grief) > 0);
    let kept = &mind(&case.world, person).memories;
    assert_eq!(kept, &mind(&plain, person).memories);
    assert!(kept.iter().all(|memory| memory.latest.event != event));
}

/// Ten years of an ordinary life with nothing else in it.
#[test]
fn a_calm_mourner_keeps_ten_of_them_without_breaking() {
    for long in [false, true] {
        for kept in [false, true] {
            let (mut case, person) = in_mourning();
            let friend = case.here[10];
            let campaign_ = campaign(&mut case.world);
            campaign_.lives[person].opinions.push((friend, 60));
            if !long {
                campaign_.psyche.minds[person].griefs[0].course = Course::Recovers;
            }
            let seen = campaign_.events.len();
            for year in 1..=10 {
                if kept {
                    case.keep(year);
                }
                for passed in 1..48 {
                    campaign(&mut case.world).day =
                        case.about + year * DAYS_PER_YEAR + passed * DAYS_PER_WEEK;
                    campaign(&mut case.world).lives[person].activity = Activity::Work;
                    week(&mut case.world, person);
                    assert_eq!(mind(&case.world, person).extreme().map(|of| of.0), None);
                }
            }
            assert_eq!(mind(&case.world, person).crisis, None, "{long} {kept}");
            assert!(mind(&case.world, person).stress < rules().stress.cope_from);
            let events = &case.world.campaign().unwrap().events[seen..];
            let inner = events.iter().filter(|of| of.kind == EventKind::Feeling);
            assert_eq!(inner.count(), 0, "{long} {kept}");
        }
    }
}

/// It is no blow to break over: whoever carries nothing goes on, however near they are; whoever ended
/// their story of collapses is not struck by it; and it brings nobody to the rarest end.
#[test]
fn it_is_never_what_somebody_breaks_over() {
    let (mut case, person) = in_mourning();
    campaign(&mut case.world).psyche.minds[person]
        .griefs
        .clear();
    case.keep(1);
    carry(&mut case.world, person, 1_000);
    week(&mut case.world, person);
    assert_eq!(mind(&case.world, person).crisis, None);

    let mut world = island(1_100);
    let (person, death) = at_the_edge(&mut world);
    let mut case = famine_in(world, &[person]);
    let mind_ = &mut campaign(&mut case.world).psyche.minds[person];
    let mut loss = memory(death, 200, false);
    (loss.kind, loss.feeling, loss.latest.amount) = (EventKind::Death, Grief, 200);
    mind_.memories = vec![loss].into();
    mind_.fall.ended = true;
    let holds: Vec<(usize, Held)> = (case.here.iter())
        .map(|&id| (id, lived(case.event, true)))
        .collect();
    case.hold(&holds);
    case.keep(2);
    assert!(feels(&case.world, person, Grief) > 0);
    carry(&mut case.world, person, 1_000);
    let day = case.world.campaign().unwrap().day;
    assert!(!mind(&case.world, person).has_fresh_blow(day));
    assert_eq!(super::worst::weeks(&mut case.world, person), None);
}

/// Whoever dies that day, before it is kept or after, feels nothing of it; and whoever loses them
/// feels that loss whole and mourns it.
#[test]
fn a_death_the_same_day_is_a_death() {
    for before in [true, false] {
        let mut case = case();
        let (one, other) = (case.here[0], housemate(&case.world, case.here[0]));
        aged(&mut case.world, other, 40);
        born(&mut case.world, other, Disposition::Resilience, 60);
        let holds: Vec<(usize, Held)> = (case.here.iter())
            .map(|&id| (id, lived(case.event, true)))
            .collect();
        case.hold(&holds);
        case.world.people[other].partner = Some(one);
        campaign(&mut case.world).day = case.about + DAYS_PER_YEAR;
        if before {
            dies(&mut case.world, one, DeathCause::OldAge, None);
            case.comes(1);
        } else {
            case.comes(1);
            dies(&mut case.world, one, DeathCause::OldAge, None);
        }
        day_ends(&mut case.world);
        assert_eq!(case.felt(one), [], "{before}");
        assert_eq!(feels(&case.world, other, Grief), 160 + 40, "{before}");
        assert_eq!(mind(&case.world, other).griefs.len(), 1);
        assert_eq!(mind(&case.world, other).griefs[0].dead, one);
    }
}

/// A feast is no wedding: whoever mourns somebody else dances and mourns them still.
#[test]
fn a_feast_ends_no_mourning() {
    let (mut case, person) = in_mourning();
    let mut holds = case.hearsay(&[person]);
    holds.push((person, lived(case.event, false)));
    case.hold(&holds);
    let before = mind(&case.world, person).griefs.clone();
    assert!(before[0].is_long());
    case.keep(3);
    assert_eq!(feels(&case.world, person, Joy), 20);
    assert_eq!(mind(&case.world, person).griefs, before);
}

#[test]
fn without_the_layer_a_day_leaves_nothing() {
    let world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let mut case = famine_in(world, &[]);
    case.keep(1);
    let campaign = case.world.campaign().unwrap();
    assert_eq!(campaign.special_day(0).unwrap().day.times, 1);
    let psyche = &campaign.psyche;
    assert!(psyche.days.is_empty() && psyche.unnamed.is_empty() && psyche.tones.is_empty());
}

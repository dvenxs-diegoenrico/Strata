//! Each reason, which one wins, and how a theft is told.
use super::super::rules::minors;
use super::*;

#[test]
fn each_reason_is_found_and_the_strongest_wins() {
    let mut case = case();
    let (child, small, grown) = (case.child, case.small, case.grown);
    let [first, second] = case.friends;
    assert_eq!(case.reason(), Some(Reason::Wanting));

    // A dare: from a friend they think well of, and bold.
    case.campaign().lives[child].opinions = vec![(first, 30), (second, 30)];
    case.campaign().lives[second].traits[0] = 60;
    assert_eq!(case.reason(), Some(Reason::Dare(second)));
    case.campaign().lives[first].traits[0] = 60;
    assert_eq!(case.reason(), Some(Reason::Dare(first)), "the lowest id");
    case.campaign().lives[child].opinions = vec![(first, 30), (second, 31)];
    assert_eq!(case.reason(), Some(Reason::Dare(second)), "the best liked");
    case.campaign().lives[child].opinions = vec![(first, 29), (second, 29)];
    assert_eq!(case.reason(), Some(Reason::Wanting));
    case.campaign().lives[child].opinions = vec![(first, 30), (grown, 90)];
    case.campaign().lives[grown].traits[0] = 100;
    assert_eq!(case.reason(), Some(Reason::Dare(first)), "near their age");

    // An example: a sentence of somebody else at home, not one for robbing them.
    case.sentence(child, first);
    case.sentence(first, grown);
    assert_eq!(case.reason(), Some(Reason::Dare(first)));
    case.sentence(grown, first);
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    let lasts = minors().example_weeks * DAYS_PER_WEEK;
    case.campaign().day += lasts;
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    case.campaign().day += 1;
    assert_eq!(case.reason(), Some(Reason::Dare(first)));
    case.campaign().day -= 1;

    // Hunger: that of a small one at home, and above all their own.
    case.campaign().lives[grown].hunger = 90;
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    case.campaign().lives[small].hunger = 9;
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    case.campaign().lives[small].hunger = 10;
    assert_eq!(case.reason(), Some(Reason::Sibling(small)));
    case.campaign().lives[child].hunger = 9;
    assert_eq!(case.reason(), Some(Reason::Sibling(small)));
    case.campaign().lives[child].hunger = 10;
    assert_eq!(case.reason(), Some(Reason::Hunger));
}

/// Anger or grief is a reason with the inner life on: before a dare, after an example.
#[test]
fn a_bad_moment_is_a_reason_with_the_inner_life_on() {
    let mut world = island(CampaignOptions {
        psyche: true,
        ..CampaignOptions::NONE
    });
    let mut upset = None;
    for _ in 0..DAYS_PER_YEAR {
        world.advance_day();
        let campaign = world.campaign.as_mut().unwrap();
        for life in &mut campaign.lives {
            life.hunger = 0;
        }
        let campaign = world.campaign.as_ref().unwrap();
        let reason = |&&id: &&usize| campaign.reason_to_steal(&world, id) == Some(Reason::Upset);
        upset = world.living.iter().find(reason).copied();
        if upset.is_some() {
            break;
        }
    }
    let child = upset.expect("a year brings some child grief or anger");
    let campaign = world.campaign.as_ref().unwrap();
    let mind = campaign.mind(child).unwrap();
    let mut calm = mind.clone();
    assert!(thefts::is_upset(mind));
    for feeling in [psyche::Feeling::Anger, psyche::Feeling::Grief] {
        calm.feelings = [0; 10];
        calm.feelings[feeling as usize] = 99;
        assert!(!thefts::is_upset(&calm));
        calm.feelings[feeling as usize] = 100;
        assert!(thefts::is_upset(&calm));
    }
    calm.feelings = [255; 10];
    calm.feelings[psyche::Feeling::Anger as usize] = 0;
    calm.feelings[psyche::Feeling::Grief as usize] = 0;
    assert!(!thefts::is_upset(&calm));

    let home = &campaign.homes[campaign.lives[child].household];
    let other = home.members.iter().copied().find(|&id| id != child);
    let other = other.expect("somebody at home");
    let friend = (world.living.iter().copied())
        .find(|&id| {
            id != child
                && world.people[id].town == world.people[child].town
                && world.people[id].age(world.month) >= 7
                && world.people[id]
                    .age(world.month)
                    .abs_diff(world.people[child].age(world.month))
                    < 3
        })
        .unwrap();
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[child].opinions = vec![(friend, 100)];
    campaign.lives[friend].traits[0] = 100;
    let reason = |world: &World| world.campaign().unwrap().reason_to_steal(world, child);
    assert_eq!(reason(&world), Some(Reason::Upset));
    let text = "sentencia".to_owned();
    let campaign = world.campaign.as_mut().unwrap();
    campaign.event_add(EventKind::Justice, None, &[other, friend], None, text);
    assert_eq!(reason(&world), Some(Reason::Example(other)));
}

#[test]
fn only_a_living_child_of_these_ages_has_a_reason() {
    let mut case = case();
    let reason = |case: &Case, id: usize| {
        let campaign = case.world.campaign().unwrap();
        campaign.reason_to_steal(&case.world, id)
    };
    assert_eq!(reason(&case, case.child), Some(Reason::Wanting));
    assert_eq!(reason(&case, case.small), None);
    assert_eq!(reason(&case, case.grown), None);
    assert_eq!(reason(&case, usize::MAX), None);
    let child = case.child;
    case.world.people[child].died = Some(0);
    assert_eq!(reason(&case, child), None);
}

/// The words of a theft, its cause and what moves, for each reason, seen and unseen.
#[test]
fn a_theft_is_told_with_its_reason() {
    let mut case = case();
    let (child, small, grown) = (case.child, case.small, case.grown);
    let friend = case.friends[1];
    let hungry = |case: &mut Case, id: usize| {
        let text = "hambre".to_owned();
        let event = (case.campaign()).event_add(EventKind::Hunger, None, &[id], None, text);
        case.campaign().lives[id].hunger = 50;
        case.campaign().lives[id].hunger_cause = Some(event);
        event
    };
    let own = hungry(&mut case, child);
    let its = hungry(&mut case, small);
    let sentence = case.sentence(grown, friend);
    let name = |case: &Case, id: usize| case.world.people[id].name(id);
    let (who, fed, dared) = (name(&case, child), name(&case, small), name(&case, friend));
    let shown = name(&case, grown);
    let age = case.world.people[child].age(0);
    let take = u64::from(age) * 4;
    for (reason, why, cause) in [
        (
            Reason::Hunger,
            " porque pasaba hambre".to_owned(),
            Some(own),
        ),
        (
            Reason::Sibling(small),
            format!(" para dar de comer a {fed}"),
            Some(its),
        ),
        (
            Reason::Example(grown),
            format!(", siguiendo el ejemplo de {shown}"),
            Some(sentence),
        ),
        (Reason::Upset, " en un mal momento".to_owned(), None),
        (
            Reason::Dare(friend),
            format!(" por un reto de {dared}"),
            None,
        ),
        (Reason::Wanting, " porque se le antojó".to_owned(), None),
    ] {
        let before = case.campaign().minor_totals();
        let (offence, crime) = case.steal(reason, false);
        let offence = offence.unwrap();
        assert_eq!(
            crime.text,
            format!(
                "{who}, de {age} años, se llevó {take} monedas de un hogar vecino{why}. La guardia no lo vio."
            )
        );
        assert_eq!((crime.kind, crime.cause), (EventKind::Crime, cause));
        assert_eq!(crime.actors[0], child);
        assert_eq!((offence.thief, offence.taken), (child, take));

        let (offence, crime) = case.steal(reason, true);
        assert_eq!(
            crime.text,
            format!(
                "{who}, de {age} años, intentó llevarse {take} monedas de un hogar vecino{why}."
            )
        );
        assert_eq!(crime.cause, cause);
        assert_eq!(offence.unwrap().taken, 0);
        let after = case.campaign().minor_totals();
        assert_eq!(after.thefts, before.thefts + 2);
        assert_eq!(after.seen, before.seen + 1);
        let place = reason.place();
        assert_eq!(after.by_reason[place], before.by_reason[place] + 2);
        assert_eq!(after.by_reason.iter().sum::<u32>(), after.thefts);
    }
}

/// Whoever dares is old enough to take something themselves.
#[test]
fn a_small_friend_dares_nobody() {
    let mut case = case();
    let (child, friend) = (case.child, case.friends[0]);
    case.campaign().lives[child].opinions = vec![(friend, 50)];
    case.campaign().lives[friend].traits[0] = 100;
    case.world.people[child].born = -8 * 12;
    for (age, reason) in [(6, Reason::Wanting), (7, Reason::Dare(friend))] {
        case.world.people[friend].born = -age * 12;
        assert_eq!(case.reason(), Some(reason), "{age}");
    }
}

/// The hunger of a theft is one told lately. The last one told stays noted after they eat again.
#[test]
fn an_old_hunger_did_not_lead_to_this_theft() {
    for (days, late) in [(28, true), (29, false)] {
        let mut case = case();
        let (child, small) = (case.child, case.small);
        for (who, reason) in [(child, Reason::Hunger), (small, Reason::Sibling(small))] {
            let text = "hambre".to_owned();
            case.campaign().day = 100;
            let told = (case.campaign()).event_add(EventKind::Hunger, None, &[who], None, text);
            case.campaign().lives[who].hunger = 10;
            case.campaign().lives[who].hunger_cause = Some(told);
            case.campaign().day += days;
            let (_, crime) = case.steal(reason, false);
            assert_eq!(crime.cause, late.then_some(told), "{reason:?} after {days}");
        }
    }
}

/// Four coins for each year of age.
#[test]
fn what_a_child_takes_grows_with_them() {
    for (age, take) in [(7, 28), (12, 48), (15, 60)] {
        let mut case = case();
        let child = case.child;
        case.world.people[child].born = -age * 12;
        let (offence, _) = case.steal(Reason::Wanting, false);
        assert_eq!(offence.unwrap().taken, take, "{age}");
    }
    assert_eq!(minors().takes_at(40), 60, "never over the cap");
}

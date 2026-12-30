//! The rarest end: everything it takes, that somebody dear is enough, and what is said of it.
use super::super::extremes::Extreme;
use super::super::mourning::Course;
use super::mourning::{born, griefs, long_mourning, pair};
use super::stress::{carry, week};
use super::*;
use crate::campaign::ties::Act;

/// An adult with everything against them and nobody left, but for what `spare` takes away.
pub(super) fn at_the_edge(world: &mut World) -> (usize, usize) {
    let (person, _, death) = long_mourning(world);
    let rule = &rules().mourning.worst;
    let told = tell(world, EventKind::Feeling, 0, &[person]);
    let campaign = campaign(world);
    let blow = campaign.event_add(EventKind::Illness, Some(0), &[person], None, String::new());
    campaign.day += rule.after;
    let day = campaign.day;
    let mind = &mut campaign.psyche.minds[person];
    mind.griefs[0].extreme = Some((Extreme::Shut, told));
    mind.fall.times = rule.collapses;
    let mut fresh = mind.memories[0].clone();
    (fresh.kind, fresh.event, fresh.day) = (EventKind::Illness, blow, day);
    fresh.feeling = Feeling::Fear;
    fresh.latest.event = blow;
    fresh.latest.amount = 200;
    fresh.latest.day = day;
    mind.memories.push(fresh);
    campaign.lives[person].opinions.clear();
    campaign.psyche.seen = campaign.events.len();
    (person, death)
}

/// The weeks that follow, always at their breaking point. Says how many until they are gone.
pub(super) fn weeks(world: &mut World, person: usize) -> Option<u32> {
    for count in 0..20 {
        carry(world, person, 1_000);
        // Their feelings stay as they were.
        with(world, |campaign, world| {
            campaign.worst_days(world, person);
            campaign.psyche_partings(world);
        });
        if world.people[person].died.is_some() {
            return Some(count);
        }
        campaign(world).day += DAYS_PER_WEEK;
    }
    None
}

#[test]
fn everything_it_takes_has_to_be_there() {
    let mut world = island(1_100);
    let (person, death) = at_the_edge(&mut world);
    assert!(weeks(&mut world, person).is_some());
    let campaign_ = world.campaign().unwrap();
    let event = campaign_.events.iter().rev();
    let mut event = event.filter(|event| event.kind == EventKind::Death);
    let told = event.next().unwrap();
    let name = world.people[person].name(person);
    assert_eq!(told.text, format!("{name} se quitó la vida."));
    assert_eq!((told.cause, &told.actors[..]), (Some(death), &[person][..]));
    assert_eq!(campaign_.mourning_totals().lost, 1);

    type Take = fn(&mut World, usize);
    let without: [(&str, Take); 7] = [
        ("an extreme", |world, person| {
            campaign(world).psyche.minds[person].griefs[0].extreme = None;
        }),
        ("one that has lasted", |world, person| {
            let day = campaign(world).day;
            let told = griefs(world, person)[0].extreme.unwrap().1;
            campaign(world).events[told].day = day - DAYS_PER_YEAR;
        }),
        ("two collapses", |world, person| {
            campaign(world).psyche.minds[person].fall.times = 1;
        }),
        ("a fresh blow", |world, person| {
            campaign(world).psyche.minds[person].memories.pop();
        }),
        ("a heavy one", |world, person| {
            let mind = &mut campaign(world).psyche.minds[person];
            mind.memories.last_mut().unwrap().latest.amount = 60;
        }),
        ("eighteen years", |world, person| {
            // Ages are given as of the first day.
            let years = campaign(world).day / DAYS_PER_YEAR;
            aged(world, person, 17 - years as i32);
        }),
        ("the mourning itself", |world, person| {
            campaign(world).psyche.minds[person].griefs[0].lifted = Some((0, 0));
        }),
    ];
    for (what, take) in without {
        let mut world = island(1_100);
        let (person, _) = at_the_edge(&mut world);
        take(&mut world, person);
        assert_eq!(weeks(&mut world, person), None, "{what}");
    }
    // Nor under a load they can bear.
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    let point = mind(&world, person).breaking_point();
    carry(&mut world, person, point - 1);
    let worst = with(&mut world, |campaign, world| {
        campaign.worst_days(world, person)
    });
    assert!(!worst);
    assert_eq!(mind(&world, person).alone_since, None);
}

#[test]
fn nobody_under_eighteen_ever() {
    for age in 6..18 {
        let mut world = island(1_100);
        let (person, _) = at_the_edge(&mut world);
        let years = campaign(&mut world).day / DAYS_PER_YEAR;
        aged(&mut world, person, age - years as i32);
        assert_eq!(weeks(&mut world, person), None, "{age}");
    }
}

#[test]
fn their_page_says_it_weeks_before() {
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    let says = |world: &World| {
        let campaign = world.campaign().unwrap();
        let lines = campaign.mind_lines(world, person).unwrap();
        let words = ["No puede más y está solo.", "No puede más y está sola."];
        let word = words[usize::from(world.people[person].female)];
        lines.iter().any(|line| line.ends_with(word))
    };
    assert!(!says(&world));
    let mut before = 0;
    while world.people[person].died.is_none() {
        carry(&mut world, person, 1_000);
        with(&mut world, |campaign, world| {
            campaign.worst_days(world, person);
            campaign.psyche_partings(world);
        });
        if world.people[person].died.is_none() {
            assert!(says(&world), "{before}");
            before += 1;
        }
        campaign(&mut world).day += DAYS_PER_WEEK;
    }
    assert!(before >= 12, "{before}");
}

/// Somebody dear in town is enough, whoever it is: it is told, both keep it, and it begins to lift.
#[test]
fn somebody_dear_stays_with_them() {
    for (who, stays) in [
        ("friend", true),
        ("sibling", true),
        ("cold friend", false),
        ("far", false),
    ] {
        let mut world = island(1_100);
        let (person, _) = at_the_edge(&mut world);
        let town = if who == "far" { 1 } else { 0 };
        let other = neighbours(&world, town, 9)[8];
        aged(&mut world, other, 30);
        if who == "sibling" {
            let parents = Some([neighbours(&world, 1, 3)[1], neighbours(&world, 1, 3)[2]]);
            world.people[person].parents = parents;
            world.people[other].parents = parents;
        } else {
            campaign(&mut world).lives[person].opinions = vec![(other, 80)];
        }
        let theirs = if who == "cold friend" { 10 } else { 60 };
        campaign(&mut world).lives[other].opinions = vec![(person, theirs)];
        let gone = weeks(&mut world, person).is_some();
        assert_eq!(gone, !stays, "{who}");
        if !stays {
            continue;
        }
        let campaign_ = world.campaign().unwrap();
        assert_eq!(campaign_.mourning_totals().stayed, 1);
        let name = |id: usize| world.people[id].name(id);
        let text = format!(
            "{} no se apartó de {} en sus peores días.",
            name(other),
            name(person)
        );
        let told = campaign_.events.iter().find(|event| event.text == text);
        let told = told.unwrap().id;
        assert!(!griefs(&world, person)[0].is_long());
        day_ends(&mut world);
        for id in [person, other] {
            let kept = mind(&world, id).memories.iter();
            assert_eq!(
                kept.filter(|memory| memory.event == told).count(),
                1,
                "{who}"
            );
        }
    }
}

/// The page's warning can be acted on, by what a player can really order: an hour with a neighbour
/// each week makes a friend in time, and that friend stays.
#[test]
fn a_player_who_reads_the_warning_can_save_them() {
    let lives = |visits: bool| {
        let options = CampaignOptions {
            choices: true,
            ties: true,
            ..ON
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        campaign(&mut world).psyche.seen = campaign(&mut world).events.len();
        let (person, _) = at_the_edge(&mut world);
        let neighbour = neighbours(&world, 0, 9)[8];
        aged(&mut world, neighbour, 30);
        // Neither is a friend of the other yet.
        campaign(&mut world).lives[person].opinions = vec![(neighbour, 41)];
        campaign(&mut world).lives[neighbour].opinions = vec![(person, 32)];
        world.follow(person).unwrap();
        world.begin_year(person).unwrap();
        for _ in 0..20 {
            carry(&mut world, person, 1_000);
            with(&mut world, |campaign, world| {
                campaign.worst_days(world, person);
                campaign.psyche_partings(world);
            });
            if world.people[person].died.is_some() {
                return false;
            }
            if world.campaign().unwrap().mourning_totals().stayed > 0 {
                return true;
            }
            // They read it on the page, and only then do something about it.
            let page = world.campaign().unwrap().mind_view(&world, person).unwrap();
            assert!(page.alone);
            if visits {
                world.talk(person, neighbour, Act::Talk).unwrap();
            }
            campaign(&mut world).day += DAYS_PER_WEEK;
        }
        unreachable!("one or the other within weeks");
    };
    assert!(lives(true) && !lives(false));
}

/// Somebody with only small children breaks as anyone does; nothing worse happens.
#[test]
fn small_children_are_somebody() {
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    let child = neighbours(&world, 0, 9)[8];
    aged(&mut world, child, 4);
    world.people[child].parents = Some([person, person]);
    campaign(&mut world).lives[child].opinions = vec![(person, 50)];
    assert_eq!(weeks(&mut world, person), None);
    assert_eq!(world.campaign().unwrap().mourning_totals().stayed, 0);
}

/// For every other rule it is a death: heirs, burial and coins. Those left feel grief, or guilt, and
/// it weighs what any other death does.
#[test]
fn it_is_a_death_like_any_other_for_the_rest() {
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    let heir = neighbours(&world, 0, 9)[8];
    aged(&mut world, heir, 30);
    // A child who has gone to live in another town.
    world.people[heir].parents = Some([person, person]);
    world.people[heir].town = 1;
    let campaign_ = campaign(&mut world);
    campaign_.lives[person].children = vec![heir];
    let (home, theirs) = (
        campaign_.lives[person].household,
        campaign_.lives[heir].household,
    );
    campaign_.homes[home].coins = 500;
    let (coins, before) = (campaign_.total_coins(), campaign_.homes[theirs].coins);
    make(&mut world, heir, Disposition::SelfEsteem, 40);
    assert!(weeks(&mut world, person).is_some());
    let campaign_ = world.campaign().unwrap();
    assert_eq!(campaign_.total_coins(), coins);
    assert!(campaign_.homes[theirs].coins > before);
    assert_eq!(campaign_.lives[person].death, Some(DeathCause::Suicide));
    let death = campaign_
        .events
        .iter()
        .rposition(|event| event.kind == EventKind::Death);
    let ours = judged(&world, death.unwrap(), heir).unwrap();
    assert_eq!(ours.feeling, Feeling::Guilt);
    // The same as any other.
    campaign(&mut world).psyche.tones.clear();
    let any = judged(&world, death.unwrap(), heir).unwrap();
    assert_eq!((ours.amount, ours.weight), (any.amount, any.weight));
}

/// The week a person lives is where it is asked, and nowhere else: no card, no order.
#[test]
fn a_week_of_theirs_asks_it() {
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    carry(&mut world, person, 1_000);
    week(&mut world, person);
    assert!(mind(&world, person).alone_since.is_some());
    // And that week they do not break.
    assert_eq!(mind(&world, person).crisis, None);
}

/// Whoever is won over between the evening and the next day is in time, though they had never come:
/// a friend, or one of theirs who thought ill of them. Whoever still thinks ill is not.
#[test]
fn whoever_is_won_over_that_same_day_is_in_time() {
    for (family, thinks, age, saved) in [
        (false, 60, 30, true),
        (true, 0, 30, true),
        (true, 0, 9, true),
        (true, -60, 30, false),
        (false, 10, 30, false),
    ] {
        let mut world = island(1_100);
        let (person, _) = at_the_edge(&mut world);
        let other = neighbours(&world, 0, 9)[8];
        let years = campaign(&mut world).day / DAYS_PER_YEAR;
        aged(&mut world, other, age - years as i32);
        if family {
            world.people[other].parents = Some([person; 2]);
        } else {
            campaign(&mut world).lives[person].opinions = vec![(other, 80)];
        }
        campaign(&mut world).lives[other].opinions = vec![(person, -80)];
        while world.campaign().unwrap().psyche.partings.is_empty() {
            campaign(&mut world).day += DAYS_PER_WEEK;
            carry(&mut world, person, 1_000);
            with(&mut world, |campaign, world| {
                campaign.worst_days(world, person)
            });
        }
        campaign(&mut world).lives[other].opinions = vec![(person, thinks)];
        with(&mut world, |campaign, world| {
            campaign.psyche_partings(world)
        });
        let alive = world.people[person].died.is_none();
        assert_eq!(alive, saved, "{family} {thinks} {age}");
    }
}

/// What comes without a warning goes deeper: an accident, and whoever takes their own life.
#[test]
fn a_death_nobody_could_expect_goes_deeper() {
    for (cause, expected) in [
        (DeathCause::OldAge, Course::Recovers),
        (DeathCause::Accident, Course::Long),
        (DeathCause::Suicide, Course::Long),
    ] {
        let mut world = island(1_100);
        let (person, other) = pair(&mut world);
        // Just under a long one: it is the way they died that decides.
        born(&mut world, person, Disposition::Belonging, 128 + 5);
        let before = rules().mourning.long_from - 1;
        let sum = &rules().mourning.sum;
        let known = 40 * sum.opinion / 100 + sum.ties[0] + sum.alone + 5 * sum.belonging / 100;
        let left = before - known;
        assert!(left < sum.sudden, "{left}");
        dies(&mut world, other, cause, None);
        day_ends(&mut world);
        assert_eq!(griefs(&world, person)[0].course, expected, "{cause:?}");
    }
}

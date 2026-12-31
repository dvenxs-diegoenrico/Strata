//! Whoever works and whoever has the day cut in two by a meal go out for food too, and are seen
//! at it: the game counted part of their day for it (`survival`).
use strata_sim::campaign::{CampaignOptions, Difficulty, FendSeen};
use strata_sim::demo_world::World;
use strata_sim::routine::{
    daylight, faults, town_day, Because, Doing, Good, Paces, Place, Stop, TownDay,
};

/// The rules of a new game with the inner life, whether new games have it yet or not: it
/// changes who works each week, and so who has to leave their work for it.
const FELT: CampaignOptions = CampaignOptions {
    psyche: true,
    ..CampaignOptions::GAME
};

/// Every outing the game tells of in three years of island 5, with the day it was in.
fn outings(rules: CampaignOptions, mut each: impl FnMut(&World, &TownDay, &FendSeen, &[Stop])) {
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Historical, rules);
    for _ in 0..3 * 336 {
        world.advance_day();
        let campaign = world.campaign().expect("a campaign");
        for town in 0..world.town_count() {
            if !campaign.fend_seen().any(|seen| seen.town == town) {
                continue;
            }
            let plan = town_day(&world, town);
            let faults = faults(&world, &plan, &Paces);
            assert!(faults.is_empty(), "day {}: {faults:#?}", plan.day);
            for seen in campaign.fend_seen().filter(|seen| seen.town == town) {
                if let Some(stops) = plan.of(seen.person) {
                    each(&world, &plan, seen, stops);
                }
            }
        }
    }
}

fn out(stops: &[Stop]) -> Option<usize> {
    let fends = |stop: &Stop| matches!(stop.because, Because::Fends { .. });
    stops.iter().position(fends)
}

/// At work on the land, whatever sent them there.
fn on_the_land(stop: &Stop) -> bool {
    let work = matches!(
        stop.doing,
        Doing::Farm | Doing::Fell | Doing::Mine | Doing::Herd
    );
    let sent = matches!(
        stop.because,
        Because::Job { .. } | Because::Hands(_) | Because::Week(_)
    );
    work && sent
}

#[test]
fn whoever_works_the_land_leaves_it_for_a_while_to_find_food() {
    for rules in [CampaignOptions::GAME, FELT] {
        leave_the_land(rules);
    }
}

fn leave_the_land(rules: CampaignOptions) {
    let (mut went, mut seen_out, mut home_after) = (0, 0, 0);
    outings(rules, |world, _, seen, stops| {
        if !stops.iter().any(on_the_land) {
            return;
        }
        went += 1;
        let Some(at) = out(stops) else {
            return;
        };
        seen_out += 1;
        // They did go to work, and not for a moment, before they left it: from when they came
        // to where they were until they went (whoever stopped to talk there was still there).
        let place = stops[at - 1].place;
        let there = stops[..at].iter().rev();
        let there: Vec<&Stop> = there.take_while(|stop| stop.place == place).collect();
        if there.iter().any(|stop| on_the_land(stop)) {
            let worked = there[0].until - there[there.len() - 1].from;
            assert!(worked >= 60, "{worked} minutes of work: {stops:#?}");
        }
        // On the plaza there may still be people a little after sunset; in the wild, light.
        let (rise, set) = daylight(world.calendar().month as usize);
        let latest = if stops[at].place == Place::Plaza {
            set + 40
        } else {
            set
        };
        let at_a_door = seen.giver.is_some() && seen.won;
        assert!(at_a_door || rise <= stops[at].from && stops[at].until <= latest);
        home_after += usize::from(matches!(stops[at + 1].place, Place::Home(_)));
    });
    println!("{went} worked the land and went out, {seen_out} seen, {home_after} on the way home");
    assert!(went > 100, "few worked and went out: {went}");
    assert!(seen_out * 10 >= went * 9, "{seen_out} of {went}");
    assert!(home_after * 2 > seen_out, "{home_after} of {seen_out}");
}

#[test]
fn whoever_has_the_day_to_themselves_reaches_the_wild_past_the_midday_meal() {
    // The woods are far: neither the morning nor the afternoon alone has room to go and be back.
    let (mut went, mut seen_out, mut past_noon) = (0, 0, 0);
    outings(CampaignOptions::GAME, |world, _, seen, stops| {
        let campaign = world.campaign().expect("a campaign");
        let life = campaign.life(seen.person).expect("a life");
        let own = !life.activity.works() && life.condition.is_none();
        if seen.way > 1 || !own || stops.iter().any(|stop| stop.with.is_some()) {
            return;
        }
        went += 1;
        if let Some(at) = out(stops) {
            seen_out += 1;
            past_noon += usize::from(stops[at].from < 720 && stops[at + 1].from > 760);
        }
    });
    println!("{went} went to the wild, {seen_out} seen, {past_noon} through the midday meal");
    assert!(went > 100, "few went to the wild: {went}");
    assert!(seen_out * 10 >= went * 8, "{seen_out} of {went}");
    assert!(past_noon > 0);
}

#[test]
fn going_out_for_food_takes_nobody_from_an_open_door() {
    // Whoever keeps a place keeps its hours: no opening ends or begins because of an outing, and
    // what they find is carried home once.
    let mut checked = 0;
    outings(CampaignOptions::GAME, |_, plan, seen, stops| {
        let Some(at) = out(stops) else {
            return;
        };
        checked += 1;
        let (gone, back) = (stops[at - 1].until, stops[at + 1].from);
        for open in plan.openings.iter().filter(|o| o.keeper == seen.person) {
            assert!(
                open.until <= gone || back <= open.from,
                "{open:?} {stops:#?}"
            );
        }
        let found = stops.iter().filter(|s| s.carrying == Some(Good::Found));
        assert!(found.count() <= usize::from(seen.won));
    });
    assert!(checked > 1_000, "few outings to look at: {checked}");
}

#[test]
fn a_baby_goes_along_to_gather_when_nobody_else_can_mind_it() {
    // Whoever gathers can carry a baby on their back; whoever fells trees or mends nets at sea
    // cannot. So no baby is left alone because the only one at home went out for food.
    let rough = |stop: &Stop| match stop.place {
        Place::Sea | Place::Rounds | Place::Rock | Place::Graveyard => true,
        // (Whoever heads the woods fells too.)
        Place::Woods => stop.doing == Doing::Fell || on_the_land(stop),
        _ => stop.doing == Doing::Locked,
    };
    let (mut last, mut minded, mut in_the_woods) = (None, 0, 0);
    outings(CampaignOptions::GAME, |world, plan, _, _| {
        if last.replace((plan.day, plan.town)) == Some((plan.day, plan.town)) {
            return;
        }
        let campaign = world.campaign().expect("a campaign");
        let home = |id: usize| campaign.life(id).map(|life| life.household);
        let age = |id: usize| world.person(id).age(world.month());
        for (baby, stops) in &plan.people {
            let ill = campaign.life(*baby).is_some_and(|l| l.condition.is_some());
            if age(*baby) >= 3 || ill {
                continue;
            }
            let gathers = |(id, day): &(usize, Vec<Stop>)| {
                home(*id) == home(*baby)
                    && age(*id) >= 10
                    && !day.iter().any(rough)
                    && out(day).is_some_and(|at| day[at].place == Place::Woods)
            };
            if plan.people.iter().any(gathers) {
                minded += 1;
                let alone = stops.iter().find(|stop| stop.with.is_none());
                assert_eq!(alone, None, "baby {baby} on day {}", plan.day);
                in_the_woods += usize::from(stops.iter().any(|s| s.place == Place::Woods));
            }
        }
    });
    println!("{minded} babies whose people gather, {in_the_woods} taken along");
    assert!(in_the_woods > 20, "{in_the_woods} of {minded}");
}

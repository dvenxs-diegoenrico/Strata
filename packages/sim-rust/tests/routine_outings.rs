//! Whoever works and whoever has the day cut in two by a meal go out for food too, and are seen
//! at it: the game counted part of their day for it (`survival`).
use strata_sim::campaign::{CampaignOptions, Difficulty, FendSeen};
use strata_sim::demo_world::World;
use strata_sim::routine::{
    daylight, faults, town_day, Because, Doing, Good, Paces, Place, Stop, TownDay,
};

/// Every outing the game tells of in three years of island 5, with the day it was in.
fn outings(mut each: impl FnMut(&World, &TownDay, &FendSeen, &[Stop])) {
    let mut world =
        World::new_seeded_campaign(5, 1_100, Difficulty::Historical, CampaignOptions::GAME);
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
    let (mut went, mut seen_out, mut home_after) = (0, 0, 0);
    outings(|world, _, seen, stops| {
        if !stops.iter().any(on_the_land) {
            return;
        }
        went += 1;
        let Some(at) = out(stops) else {
            return;
        };
        seen_out += 1;
        // They did go to work, and not for a moment.
        let worked = stops.iter().filter(|stop| on_the_land(stop));
        let worked: u16 = worked.map(|stop| stop.until - stop.from).sum();
        assert!(worked >= 60, "{worked} minutes of work: {stops:#?}");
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
    outings(|world, _, seen, stops| {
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
    outings(|_, plan, seen, stops| {
        let Some(at) = out(stops) else {
            return;
        };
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
}

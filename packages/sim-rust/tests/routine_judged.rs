//! The day a child is judged, over a whole island: a day that can be lived, with whoever judged
//! and with nobody else.
use strata_sim::campaign::{CampaignOptions, Difficulty, Sentence};
use strata_sim::demo_world::World;
use strata_sim::routine::{faults, town_day, Because, Doing, Paces, Place, Stop};

#[test]
fn a_judged_child_is_seen_with_who_judged_or_with_nobody() {
    let options = CampaignOptions {
        minors: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Historical, options);
    let (mut cases, mut together, mut alone) = (0, 0, 0);
    for _ in 0..30 * 336 {
        world.advance_day();
        let campaign = world.campaign().expect("a campaign");
        let judged = campaign.case_files().filter_map(|(_, file)| {
            let judged = file.judged.as_ref()?;
            let event = campaign.event(judged.event)?;
            // Whoever is only warned is told on the spot.
            let shown = event.day == campaign.day()
                && campaign.young_sentence(event.id) != Some(Sentence::Warning);
            shown.then_some((file.town, file.child, judged.judge, event.id))
        });
        for (town, child, judge, event) in judged {
            let plan = town_day(&world, town);
            let faults = faults(&world, &plan, &Paces);
            assert!(faults.is_empty(), "day {}: {faults:#?}", plan.day);
            let Some(stops) = plan.of(child) else {
                continue;
            };
            cases += 1;
            let because = |stops: &[Stop]| {
                let mut stops = stops.iter();
                stops
                    .find(|stop| stop.because == Because::Event(event))
                    .copied()
            };
            let Some(stop) = because(stops) else {
                continue;
            };
            assert_eq!(stop.place, Place::Hall);
            if stop.with.is_none() {
                assert_eq!(stop.doing, Doing::Answer);
                alone += 1;
                continue;
            }
            assert_eq!((stop.with, stop.doing), (judge, Doing::Judge));
            let other = because(plan.of(judge.unwrap()).unwrap()).unwrap();
            assert_eq!((other.with, other.doing), (Some(child), Doing::Hear));
            assert_eq!((other.from, other.until), (stop.from, stop.until));
            together += 1;
        }
    }
    println!("{cases} cases: {together} with who judged, {alone} alone");
    assert!(cases >= 10, "{cases}");
    assert!((together + alone) * 10 >= cases * 7, "{together} {alone}");
    assert!(together > alone, "{together} {alone}");
}

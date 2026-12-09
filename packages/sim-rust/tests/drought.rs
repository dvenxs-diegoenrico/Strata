use strata_sim::campaign::{DeathCause, Difficulty, EventKind};
use strata_sim::demo_world::{Decree, World};
use strata_sim::replay;

mod common;

#[test]
fn sustained_drought_reduces_harvest_and_can_cause_starvation() {
    let seed = common::dry_seed(&[0]);
    let simulate = |difficulty, drought| {
        let mut world = World::new_seeded_campaign(seed, 1_100, difficulty, Default::default());
        if drought {
            world.decree(0, Decree::Drought).unwrap();
        }
        world.advance_day();
        let first_day = world.campaign().unwrap().food_report(0).unwrap();
        assert_eq!(first_day.drought_loss > 0, drought);
        world.advance();
        let harvest = world.towns()[0].last_market.unwrap().trade.produced;
        for _ in 1..12 {
            world.advance();
        }
        let campaign = world.campaign().unwrap();
        let starvation = world
            .people()
            .filter(|&(id, person)| {
                person.town == 0 && campaign.life(id).unwrap().death == Some(DeathCause::Hunger)
            })
            .count();
        assert_eq!(starvation as u32, campaign.town_deaths(0).hunger);
        assert_eq!(
            (0..5).map(|i| campaign.town_deaths(i).total).sum::<u32>(),
            world.deaths()
        );
        if drought {
            let first_death = campaign
                .events()
                .find(|event| {
                    event.kind == EventKind::Death
                        && event.town == Some(0)
                        && event
                            .actors
                            .first()
                            .and_then(|&id| campaign.life(id))
                            .is_some_and(|life| life.death == Some(DeathCause::Hunger))
                })
                .unwrap();
            let hunger = campaign.event(first_death.cause.unwrap()).unwrap();
            assert_eq!(hunger.kind, EventKind::Hunger);
            let restored = replay::restore(&replay::encode(&world)).unwrap();
            assert_eq!(
                restored.campaign().unwrap().town_deaths(0),
                campaign.town_deaths(0)
            );
        }
        (harvest, starvation, world.deaths())
    };
    for difficulty in [Difficulty::Gentle, Difficulty::Historical] {
        let baseline = simulate(difficulty, false);
        let drought = simulate(difficulty, true);
        println!("{difficulty:?}: baseline {baseline:?}; drought {drought:?}");
        assert!(drought.0 < baseline.0);
        assert!(drought.1 > baseline.1);
    }
}

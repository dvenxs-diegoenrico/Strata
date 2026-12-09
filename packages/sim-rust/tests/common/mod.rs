use strata_sim::{
    campaign::{Difficulty, DroughtProtection},
    demo_world::{World, TOWN_COUNT},
};

pub fn dry_seed(towns: &[usize]) -> u32 {
    (0..128)
        .find(|&seed| {
            let world = World::new_seeded_campaign(
                seed,
                TOWN_COUNT as u32,
                Difficulty::Gentle,
                Default::default(),
            );
            let campaign = world.campaign().unwrap();
            towns
                .iter()
                .all(|&town| campaign.drought_protection(town) == DroughtProtection::None)
                && (0..TOWN_COUNT).all(|town| campaign.drought_watch(town).is_none())
        })
        .expect("a seed with dry, unprotected towns")
}

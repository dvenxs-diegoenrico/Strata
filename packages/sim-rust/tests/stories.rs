use std::collections::BTreeSet;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::stories::{sift, PATTERNS};

const ALL: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
    council: true,
    rebellion: true,
    diplomacy: true,
    migration: true,
    funerals: true,
    floods: true,
    spoilage: true,
    epidemics: false,
    volcano: false,
    fire: false,
    damage: false,
    aftermath: false,
    economy: false,
    traits: false,
    era_rules: false,
    discoveries: false,
    land: false,
    offices: false,
    later_eras: false,
    letters: false,
    politics: false,
    learned_health: false,
    treasury: false,
    posito: false,
    hamlets: false,
    building: false,
    husbandry: false,
    wounds: false,
    largesse: false,
    charters: false,
    districts: false,
    empty_hamlets: false,
    indexation: false,
    ecology: false,
    mint: false,
    price_signal: false,
    diseases: false,
    climate: false,
    diet: false,
    credit: false,
    choices: false,
    necessity: false,
    psyche: false,
    codes: false,
};

fn run(seed: u32, years: u32) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, ALL);
    for _ in 0..years * 336 {
        world.advance_day();
    }
    world
}

#[test]
fn sifting_is_deterministic_ordered_and_grounded_in_real_events() {
    let world = run(3, 60);
    let stories = sift(&world, 40);
    assert_eq!(stories, sift(&world, 40));
    assert!(!stories.is_empty());
    let campaign = world.campaign().unwrap();
    for pair in stories.windows(2) {
        assert!(pair[0].drama >= pair[1].drama);
    }
    for story in &stories {
        assert!(PATTERNS.contains(&story.pattern), "{}", story.pattern);
        assert!(!story.title.is_empty() && !story.summary.is_empty());
        for &event in &story.events {
            assert!(campaign.event(event).is_some());
        }
        assert!(story.events.windows(2).all(|w| w[0] < w[1]));
        for &person in &story.cast {
            world.person(person);
        }
    }
}

#[test]
fn no_pattern_crowds_out_the_others_and_many_patterns_occur() {
    let mut seen = BTreeSet::new();
    for seed in [1u32, 2, 3, 4] {
        let world = run(seed, 80);
        let top = sift(&world, 15);
        let mut per = std::collections::BTreeMap::new();
        for story in &top {
            *per.entry(story.pattern).or_insert(0usize) += 1;
            seen.insert(story.pattern);
        }
        assert!(per.values().all(|&n| n <= 3), "{per:?}");
    }
    assert!(seen.len() >= 4, "{seen:?}");
}

#[test]
fn a_world_without_a_campaign_has_no_stories() {
    let world = World::new(1, 200);
    assert!(sift(&world, 10).is_empty());
}

#[test]
fn disaster_chains_link_trigger_relief_and_aftermath() {
    let mut options = CampaignOptions::ALL;
    options.economy = true;
    let mut found = 0;
    for seed in 1..=4 {
        let mut world =
            World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
        for _ in 0..60 * 336 {
            world.advance_day();
        }
        let stories = sift(&world, 400);
        assert_eq!(stories, sift(&world, 400));
        let campaign = world.campaign().unwrap();
        for story in stories
            .iter()
            .filter(|s| s.pattern == "Cadena del desastre")
        {
            found += 1;
            assert!(story.events.len() >= 2);
            assert!(story.events.windows(2).all(|w| w[0] < w[1]));
            use strata_sim::campaign::EventKind as K;
            let kinds: Vec<_> = story
                .events
                .iter()
                .map(|&id| campaign.event(id).unwrap().kind)
                .collect();
            assert!(kinds.contains(&K::Relief), "a chain ends in allied relief");
            assert!(
                kinds
                    .iter()
                    .any(|k| matches!(k, K::Fire | K::Volcano | K::Flood | K::Epidemic)),
                "a chain starts from a disaster"
            );
        }
    }
    assert!(found > 0, "no disaster chains in 4 centuries-lite worlds");
}

use strata_sim::{
    campaign::Difficulty,
    demo_world::{World, TOWN_COUNT},
    replay,
    terrain::{hex_distance, Climate, Freshwater, Terrain},
};

#[test]
fn themes_and_watersheds_follow_the_seed() {
    let first = Terrain::watersheds(0);
    assert_eq!(first, Terrain::watersheds(0));
    let mut climates = [false; 5];
    for seed in (0..160).chain([u32::MAX]) {
        let map = Terrain::watersheds(seed);
        let climate = map.climate.unwrap();
        climates[climate as usize] = true;
        let land = map.tiles.iter().filter(|tile| tile.biome != 0).count();
        let count = |biome| map.tiles.iter().filter(|tile| tile.biome == biome).count();
        match climate {
            Climate::Arid => assert!(count(4) * 2 > land, "seed {seed}"),
            Climate::Plains => assert!(count(9) * 2 > land, "seed {seed}"),
            _ => {}
        }
        let sources: Vec<_> = map
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| tile.freshwater != Freshwater::None)
            .map(|(index, _)| index)
            .collect();
        assert!(map
            .tiles
            .iter()
            .any(|tile| tile.freshwater == Freshwater::River));
        assert!(map
            .tiles
            .iter()
            .any(|tile| tile.freshwater == Freshwater::Lake));
        assert_eq!(map.towns.len(), TOWN_COUNT);
        for (index, tile) in map
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| tile.freshwater_distance.is_some())
        {
            let distance = tile.freshwater_distance.unwrap();
            assert!(distance <= 4 && !tile.is_sea());
            assert!(sources
                .iter()
                .any(|&source| hex_distance(index, source, map.width) <= i32::from(distance)));
        }
        assert!(map.towns.iter().any(|town| town.yields.fish > 0));
        assert!(
            map.towns.iter().any(|town| town.yields.freshwater_food > 0),
            "seed {seed}"
        );
    }
    assert!(climates.into_iter().all(|found| found));
}

#[test]
fn freshwater_strength_falls_with_distance_and_saltwater_does_not_irrigate() {
    let map = Terrain::watersheds(0);
    let mut grain = [0; 5];
    for (distance, bonus) in grain.iter_mut().enumerate() {
        let mut field = map
            .tiles
            .iter()
            .find(|tile| tile.biome == 9)
            .copied()
            .unwrap_or_else(|| {
                Terrain::world(0)
                    .tiles
                    .into_iter()
                    .find(|tile| tile.biome == 9)
                    .unwrap()
            });
        field.freshwater_distance = Some(distance as u8);
        *bonus = field.yields().freshwater_food;
    }
    assert!(grain.windows(2).all(|pair| pair[0] > pair[1]));
    assert!(map
        .tiles
        .iter()
        .filter(|tile| tile.is_sea())
        .all(|tile| tile.freshwater_distance.is_none()));
}

#[test]
fn fish_feeds_households_without_entering_the_grain_store() {
    let mut world = World::new_seeded_campaign(0, 1_100, Difficulty::Gentle, Default::default());
    let initial_coins = world.campaign().unwrap().total_coins();
    let opening: Vec<_> = world.towns().iter().map(|town| town.grain).collect();
    world.advance_day();
    let campaign = world.campaign().unwrap();
    assert!((0..TOWN_COUNT).any(|town| campaign.freshwater_bonus(town) > 0));
    let mut caught = 0;
    for (town, before) in opening.into_iter().enumerate() {
        let food = campaign.food_report(town).unwrap();
        assert!(food.fish_served <= food.fish_caught && food.fish_served <= food.covered());
        assert_eq!(
            world.towns()[town].grain,
            before + food.harvest - (food.covered() - food.fish_served)
        );
        caught += food.fish_served;
    }
    assert!(caught > 0);
    assert_eq!(campaign.total_coins(), initial_coins);
    let resumed = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(resumed.towns(), world.towns());
    let restored = resumed.campaign().unwrap();
    assert_eq!(restored.terrain(), campaign.terrain());
    for town in 0..TOWN_COUNT {
        assert_eq!(restored.food_report(town), campaign.food_report(town));
    }
}

use strata_sim::{
    campaign::{island_of, Difficulty},
    demo_world::{World, TOWN_COUNT},
    replay,
    terrain::{hex_distance, Geography, Terrain},
};

#[test]
fn seeds_make_distinct_playable_archipelagos() {
    let first = Terrain::archipelago(0);
    assert_eq!(first, Terrain::archipelago(0));
    assert_ne!(first, Terrain::archipelago(1));

    let seeds = (0..256u32).map(|seed| seed.wrapping_mul(2_654_435_761));
    for seed in seeds.chain([1, 6, 42, u32::MAX]) {
        let terrain = Terrain::archipelago(seed);
        let (islands, sizes) = terrain.land_components();
        assert!((6..=9).contains(&sizes.len()), "seed {seed}: {sizes:?}");
        let largest = *sizes.iter().max().unwrap();
        assert!(largest > sizes.iter().sum::<usize>() / 2, "seed {seed}");
        assert_eq!(terrain.towns.len(), TOWN_COUNT);
        for (town, site) in terrain.towns.iter().enumerate() {
            let island = islands[site.tile].unwrap();
            assert!(site.land_points > 0, "seed {seed}, town {town}");
            assert_eq!(sizes[island] == largest, island_of(town) == 0);
            for (other, peer) in terrain.towns.iter().enumerate().take(town) {
                assert_eq!(
                    islands[peer.tile] == Some(island),
                    island_of(other) == island_of(town)
                );
                assert!(hex_distance(site.tile, peer.tile, terrain.width) >= 9);
            }
            let owned: Vec<_> = terrain
                .tiles
                .iter()
                .enumerate()
                .filter(|(_, tile)| usize::from(tile.town) == town + 1)
                .collect();
            assert!(owned.iter().all(|(tile, _)| islands[*tile] == Some(island)));
            assert_eq!(
                site.land_points,
                owned
                    .iter()
                    .map(|(_, tile)| tile.yields().food)
                    .sum::<u32>()
            );
            assert_eq!(
                site.yields.wood,
                owned
                    .iter()
                    .map(|(_, tile)| tile.yields().wood)
                    .sum::<u32>()
            );
        }
        let tile_for = |biome| {
            terrain
                .tiles
                .iter()
                .find(|tile| tile.biome == biome)
                .unwrap()
        };
        let mountain = tile_for(1).yields();
        let desert = tile_for(4).yields();
        let forest = tile_for(8).yields();
        let plains = tile_for(9).yields();
        assert!(plains.food > desert.food && plains.food > mountain.food);
        assert!(forest.wood > plains.wood);
        assert!(mountain.stone > forest.stone && mountain.metal > forest.metal);
        assert_eq!(tile_for(0).yields(), Default::default());
    }
}

#[test]
fn bigger_worlds_vary_in_shape_and_keep_five_playable_towns() {
    let first = Terrain::world(0);
    assert_eq!(first, Terrain::world(0));
    assert_ne!(first, Terrain::world(1));
    let mut seen = [0; 4];
    let samples = (0..512u32).map(|seed| seed.wrapping_mul(2_654_435_761));
    for seed in samples.chain([1, 6, 42, u32::MAX]) {
        let terrain = Terrain::world(seed);
        assert_eq!((terrain.width, terrain.height), (128, 128));
        let (islands, mut sizes) = terrain.land_components();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        assert!(sizes.len() >= 6, "seed {seed}: {sizes:?}");
        let large = sizes.iter().filter(|size| **size >= 350).count();
        let geography = terrain.geography.unwrap();
        let expected = match geography {
            Geography::Dominant => 1,
            Geography::Twins => 2,
            Geography::Chain => 3,
            Geography::Scattered => 4,
        };
        assert_eq!(large, expected, "seed {seed}: {geography:?}, {sizes:?}");
        seen[expected - 1] += 1;
        assert!(terrain.tiles[..terrain.width]
            .iter()
            .all(|tile| tile.biome == 0));
        assert!(
            terrain.tiles.iter().any(|tile| tile.biome == 1),
            "seed {seed}"
        );
        assert_eq!(terrain.towns.len(), TOWN_COUNT);
        for (town, site) in terrain.towns.iter().enumerate() {
            let id = islands[site.tile].unwrap();
            assert!(site.land_points > 0, "seed {seed}, town {town}");
            for (other, peer) in terrain.towns.iter().enumerate().take(town) {
                let same_island = island_of(other) == island_of(town);
                assert_eq!(islands[peer.tile] == Some(id), same_island);
                if same_island {
                    assert!(hex_distance(site.tile, peer.tile, terrain.width) >= 16);
                }
            }
            assert!(terrain
                .tiles
                .iter()
                .zip(&islands)
                .all(|(tile, island)| usize::from(tile.town) != town + 1 || *island == Some(id)));
        }
    }
    assert!(seen.into_iter().all(|count| count >= 16), "{seen:?}");
}

#[test]
fn new_campaign_replays_its_map_and_harvest() {
    let mut world = World::new_seeded_campaign(0, 1_100, Difficulty::Gentle, Default::default());
    let _ = world.send_sea_grain(0, 3).unwrap();
    for _ in 0..31 {
        world.advance_day();
    }
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.towns(), world.towns());
    let actual = world.campaign().unwrap();
    let replayed = restored.campaign().unwrap();
    assert_eq!(actual.terrain(), &Terrain::watersheds(0));
    assert_eq!(replayed.terrain(), actual.terrain());
    assert!(actual.events().eq(replayed.events()));
    let factors = (0..TOWN_COUNT)
        .map(|town| actual.grain_percent(town))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(factors.len() > 1);
    assert!(factors.iter().any(|&percent| percent > 100));
}

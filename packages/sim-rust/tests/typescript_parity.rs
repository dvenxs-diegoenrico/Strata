use strata_sim::hash::Hasher;
use strata_sim::rng::{RngStreams, StreamSnapshot};

#[test]
fn matches_typescript_hash_vectors() {
    assert_eq!(Hasher::default().bytes(b"").digest(), "77fef811597f1dc3");
    assert_eq!(
        Hasher::default().bytes(b"strata").digest(),
        "2e9b77710969bedc"
    );
    assert_eq!(
        Hasher::default()
            .u32(42)
            .str("x")
            .f64(1.5)
            .unwrap()
            .digest(),
        "cb6e8827a883bee3"
    );
    assert_eq!(
        Hasher::default().str("Café 🦊").digest(),
        "55c0f42866715e7d"
    );
    assert_eq!(
        Hasher::default().f64(-0.0).unwrap().digest(),
        Hasher::default().f64(0.0).unwrap().digest()
    );
    assert!(Hasher::default().f64(f64::NAN).is_err());
}

#[test]
fn matches_typescript_over_30_000_draws() {
    // Digests and final states recorded from packages/sim/src/kernel on 27271b3.
    let cases = [
        (
            42,
            "world.terrain",
            "15a4593fd9d0acbc",
            [3582821880, 3453040834, 3042456310, 1969787428],
        ),
        (
            (1 << 40) + 7,
            "kernel.schedule_2",
            "4addbb9e5c60feee",
            [691538127, 4071140374, 940925789, 226013877],
        ),
        (
            (1 << 53) - 1,
            "z",
            "7602e9ce86880a47",
            [260416691, 625066669, 3783953805, 208916230],
        ),
    ];

    for (seed, name, digest, state) in cases {
        let mut streams = RngStreams::new(seed).unwrap();
        let rng = streams.stream(name).unwrap();
        let mut hash = Hasher::default();
        for _ in 0..10_000 {
            hash.u32(rng.next_u32());
        }
        assert_eq!(hash.digest(), digest, "seed {seed}, stream {name}");
        assert_eq!(rng.state(), state);
    }
}

#[test]
fn resumes_a_typescript_snapshot_and_matches_sampling() {
    let snapshot = StreamSnapshot {
        name: "world.terrain".into(),
        state: [3582821880, 3453040834, 3042456310, 1969787428],
    };
    let mut streams = RngStreams::new(42).unwrap();
    streams.import_states(&[snapshot]).unwrap();
    let rng = streams.stream("world.terrain").unwrap();

    assert_eq!(rng.next_int((1 << 31) + 1), Ok(251582006));
    assert_eq!(rng.next_int(1 << 32), Ok(1904230623));
    assert_eq!(rng.next_range(-5, 12), Ok(8));
    assert_eq!(rng.next_float(), 0.19271837593987584);
    assert_eq!(rng.chance(0.25), Ok(true));
    assert_eq!(rng.state(), [1166807618, 3170202833, 2586460996, 947717028]);
}

#[test]
fn stream_snapshots_are_ordered_and_failed_import_leaves_them_intact() {
    let mut streams = RngStreams::new(42).unwrap();
    streams.stream("z").unwrap().next_u32();
    streams.stream("a").unwrap().next_u32();
    let original = streams.export_states();
    assert_eq!(original[0].name, "a");
    assert_eq!(original[1].name, "z");

    let invalid = StreamSnapshot {
        name: "x".into(),
        state: [0; 4],
    };
    assert!(streams
        .import_states(&[original[0].clone(), invalid])
        .is_err());
    assert_eq!(streams.export_states(), original);
}

#[test]
fn generated_terrain_matches_original_worldgen_vectors() {
    use strata_sim::terrain::{Terrain, Tile};
    for (seed, sea, expected) in [
        (42, 90, 0x2d5ee2bd),
        (43, 89, 0xc8347856),
        (4_294_967_299, 99, 0x983db8da),
    ] {
        let terrain = Terrain::generate(seed);
        let mut hash = 0u32;
        let fields: [fn(&Tile) -> u8; 6] = [
            |tile| tile.elevation,
            |tile| tile.temperature,
            |tile| tile.rainfall,
            |tile| tile.biome,
            |tile| tile.fertility,
            |tile| tile.town,
        ];
        for field in fields {
            for tile in &terrain.tiles {
                hash = hash.wrapping_mul(31).wrapping_add(u32::from(field(tile)));
            }
        }
        for site in &terrain.towns {
            hash = hash
                .wrapping_mul(31)
                .wrapping_add(site.tile as u32 + site.land_points);
        }
        assert_eq!((terrain.sea_level, hash), (sea, expected), "seed {seed}");
    }
}

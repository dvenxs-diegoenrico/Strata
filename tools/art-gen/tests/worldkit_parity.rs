//! The world kit (buildings x3 states, props, terrain, crowd) must equal the Python line's committed PNGs.
use std::path::PathBuf;
use strata_art::{canvas::Canvas, kitgen, palette::Palette};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check(dir: &str, items: &[(String, Canvas)], min: usize) {
    let pal = Palette::load(&repo()).unwrap();
    assert!(items.len() >= min, "{dir}: only {} generated", items.len());
    let fx = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/world_kit")
        .join(dir);
    let mut failures = vec![];
    for (id, c) in items {
        let mine = pal.to_image(c).unwrap();
        let want = image::open(fx.join(format!("{id}.png")))
            .unwrap_or_else(|e| panic!("{id}: {e}"))
            .to_rgba8();
        let bad = mine
            .pixels()
            .zip(want.pixels())
            .filter(|(a, b)| a != b)
            .count();
        if mine.dimensions() != want.dimensions() || bad > 0 {
            failures.push(format!("{id}: {bad} pixels differ"));
        }
    }
    assert!(
        failures.is_empty(),
        "{dir}: {} of {} differ:\n{}",
        failures.len(),
        items.len(),
        failures.join("\n")
    );
}

#[test]
fn world_kit_matches_the_reference_pngs() {
    let r: kitgen::KitRecipe = serde_json::from_slice(
        &std::fs::read(repo().join("data/art/recipes/world_kit.json")).unwrap(),
    )
    .unwrap();
    let tiles: strata_art::tilegen::TileRecipe = serde_json::from_slice(
        &std::fs::read(repo().join("data/art/recipes/starter_tiles.json")).unwrap(),
    )
    .unwrap();
    let existing = strata_art::tilegen::tile_canvases(&tiles)
        .unwrap()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let k = kitgen::kit_canvases(&r, &existing).unwrap();
    check("sprites", &k.sprites, 71);
    check("sprites_tall", &k.tall, 12);
    check("portraits", &k.portraits, 12);
}

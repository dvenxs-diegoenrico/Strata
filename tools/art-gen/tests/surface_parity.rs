//! Surface maps generated from the packed sheets must equal the committed data maps byte for byte.
use std::path::PathBuf;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check(sheet: &str, map: &str, cw: u32, ch: u32) {
    let packed = repo().join("assets/packed");
    let src = image::open(packed.join(sheet)).unwrap().to_rgba8();
    let want = image::open(packed.join(map)).unwrap().to_rgba8();
    let mine = strata_art::surface::surface_sheet(&src, cw, ch);
    assert_eq!(mine.dimensions(), want.dimensions());
    let bad = mine
        .pixels()
        .zip(want.pixels())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(bad, 0, "{map}: {bad} pixels differ");
}

#[test]
fn sprites_surface_map_matches() {
    check("sprites.png", "sprites_surface.png", 24, 24);
}

#[test]
fn tall_surface_map_matches() {
    check("sprites_tall.png", "sprites_tall_surface.png", 32, 48);
}

//! UI frames, headers, corners, seals and dividers must equal the committed PNGs pixel for pixel.
use std::path::PathBuf;
use strata_art::{palette::Palette, ui};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn ui_assets_match_the_reference_png() {
    let pal = Palette::load(&repo()).unwrap();
    let spec: ui::UiSpec = serde_json::from_slice(
        &std::fs::read(repo().join("data/art/recipes/ui_frames.json")).unwrap(),
    )
    .unwrap();
    let all = ui::ui_canvases(&spec).unwrap();
    assert!(all.len() >= 25, "only {} ui assets", all.len());
    let mut failures = vec![];
    for (id, c) in &all {
        let mine = pal.to_image(c).unwrap();
        let want = image::open(repo().join(format!("assets/raw_generated/ui/{id}.png")))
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
        "{} of {} differ:\n{}",
        failures.len(),
        all.len(),
        failures.join("\n")
    );
}

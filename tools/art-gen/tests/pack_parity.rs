//! The whole build (sheets, data maps, LUTs, scenes, island layout, manifest, asset index) must reproduce the
//! committed `assets/packed` byte for byte.
use std::path::PathBuf;
use strata_art::{assemble, pack, palette::Palette, recipes::Recipes, specs};

#[test]
fn packed_output_matches_committed_files() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pal = Palette::load(&repo).unwrap();
    let rc = Recipes::load(&repo, false).unwrap();
    let list = specs::expand_specs(&rc).unwrap();
    let packed = pack::pack(&repo, &rc, &list, &pal).unwrap();
    let built = assemble::assemble(&rc, &pal, packed).unwrap();
    assert_eq!(
        built.images.len(),
        20,
        "6 sheets, 2 LUTs, 4 data maps, 8 scenes"
    );
    assemble::check_committed(&repo, &built).unwrap();
}

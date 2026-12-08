//! The packing stage must reproduce the committed `assets/packed` sheets, data maps and manifest.

use std::path::PathBuf;
use strata_art::{pack, palette::Palette, specs};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn packed_sheets_and_manifest_match_committed_files() {
    let repo = repo();
    let pal = Palette::load(&repo).unwrap();
    let rc = specs::Recipes::load(&repo, false).unwrap();
    let list = specs::expand_specs(&rc).unwrap();
    let packed = pack::pack(&repo, &rc, &list, &pal).unwrap();
    assert_eq!(packed.images.len(), 12, "6 sheets, 2 LUTs, 4 data maps");
    pack::check_committed(&repo, &packed).unwrap();
}

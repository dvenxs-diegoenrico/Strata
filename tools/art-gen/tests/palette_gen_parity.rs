//! `make_palette` ported: the generated palette file equals the committed one byte for byte.
#[test]
fn palette_file_matches_committed_json() {
    let repo = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let want = std::fs::read_to_string(repo.join("data/art/palettes/strata_core_v1.json")).unwrap();
    let mine = strata_art::palette_gen::palette_json();
    if mine != want {
        let at = mine
            .bytes()
            .zip(want.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(mine.len().min(want.len()));
        panic!(
            "palette differs at byte {at} (mine {} bytes, want {}):\nmine: {}\nwant: {}",
            mine.len(),
            want.len(),
            &mine[at.saturating_sub(60)..(at + 80).min(mine.len())],
            &want[at.saturating_sub(60)..(at + 80).min(want.len())]
        );
    }
}

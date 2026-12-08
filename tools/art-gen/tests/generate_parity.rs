//! Every procedurally generated asset must equal its committed PNG pixel for pixel. World-kit art has no committed
//! PNG yet; it is checked against the Python reference renders in `tests/fixtures/world_kit`.
use std::path::PathBuf;
use strata_art::{palette::Palette, pyjson::J, recipes::Recipes, specs};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn every_generated_asset_matches_its_reference_png() {
    let repo = repo();
    let pal = Palette::load(&repo).unwrap();
    let rc = Recipes::load(&repo, true).unwrap();
    let all = specs::expand_specs(&rc).unwrap();
    assert!(all.len() >= 540, "only {} assets generated", all.len());
    let (mut failures, mut kit_seen) = (vec![], 0);
    for s in &all {
        let committed = repo.join(format!("assets/raw_generated/{}/{}.png", s.dir(), s.id));
        let kit = matches!(s.meta.get("kit"), Some(J::Str(_)));
        let path = if committed.exists() {
            committed
        } else {
            assert!(kit, "{}: no committed PNG and not a world-kit asset", s.id);
            kit_seen += 1;
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "tests/fixtures/world_kit/{}/{}.png",
                s.dir(),
                s.id
            ))
        };
        let mine = pal.to_image(&s.canvas).unwrap();
        let want = image::open(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .to_rgba8();
        let bad = mine
            .pixels()
            .zip(want.pixels())
            .filter(|(a, b)| a != b)
            .count();
        if mine.dimensions() != want.dimensions() || bad > 0 {
            failures.push(format!("{}/{}: {bad} pixels differ", s.dir(), s.id));
        }
    }
    assert_eq!(kit_seen, 96, "world-kit assets checked against fixtures");
    assert!(
        failures.is_empty(),
        "{} of {} differ:\n{}",
        failures.len(),
        all.len(),
        failures.join("\n")
    );
}

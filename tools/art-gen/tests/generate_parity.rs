//! Every procedurally generated asset must equal its committed PNG pixel for pixel. World-kit art is also checked
//! against the Python reference renders in `tests/fixtures/world_kit`.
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
    assert!(all.len() >= 600, "only {} assets generated", all.len());
    let (mut failures, mut kit_seen) = (vec![], 0);
    let differs = |mine: &image::RgbaImage, path: &PathBuf| {
        let want = image::open(path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .to_rgba8();
        mine.dimensions() != want.dimensions()
            || mine.pixels().zip(want.pixels()).any(|(a, b)| a != b)
    };
    for s in &all {
        let mine = pal.to_image(&s.canvas).unwrap();
        let committed = repo.join(format!("assets/raw_generated/{}/{}.png", s.dir(), s.id));
        if differs(&mine, &committed) {
            failures.push(format!(
                "{}/{}: differs from the committed PNG",
                s.dir(),
                s.id
            ));
        }
        // World-kit art (civic-kit has no Python original) is also checked against the Python reference renders.
        if matches!(s.meta.get("kit"), Some(J::Str(k)) if k == "world-kit") {
            kit_seen += 1;
            let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "tests/fixtures/world_kit/{}/{}.png",
                s.dir(),
                s.id
            ));
            if differs(&mine, &fixture) {
                failures.push(format!(
                    "{}/{}: differs from the Python reference",
                    s.dir(),
                    s.id
                ));
            }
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

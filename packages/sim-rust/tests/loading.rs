//! A save loads a slice at a time, so a game can draw between slices; it must reach exactly the
//! world a whole load reaches, and refuse the same files.
use std::fs;
use std::path::PathBuf;

use strata_sim::replay::{self, Loading};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves")
}

/// Frozen with the inner life on trial, and refused since its rules changed (`save_fixtures.rs`):
/// a load in slices must refuse it for the same reason as a whole one.
const TRIAL: &str = "game_ties.save";

#[test]
fn every_frozen_save_loads_in_slices_into_the_same_world() {
    let mut files = 0;
    for entry in fs::read_dir(dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "save") {
            continue;
        }
        files += 1;
        let bytes = fs::read(&path).unwrap();
        if path.ends_with(TRIAL) {
            assert_eq!(Loading::new(&bytes).err(), replay::restore(&bytes).err());
            assert!(Loading::new(&bytes).is_err());
            continue;
        }
        let (whole, fidelity) = replay::restore_checked(&bytes).unwrap();
        let mut loading = Loading::new(&bytes).unwrap();
        let mut last = loading.progress().0;
        let target = loading.progress().1;
        assert_eq!(target, whole.tick(), "{path:?}");
        while !loading.step().unwrap() {
            let (now, end) = loading.progress();
            assert!(last <= now && now <= end && end == target, "{path:?}");
            last = now;
        }
        assert_eq!(loading.progress(), (target, target));
        // Asking again once it is done changes nothing.
        assert!(loading.step().unwrap());
        let (world, sliced) = loading.finish().unwrap();
        assert_eq!(sliced, fidelity, "{path:?}");
        assert_eq!(
            replay::state_digest(&world),
            replay::state_digest(&whole),
            "{path:?}"
        );
    }
    assert!(files >= 30, "{files} fixtures");
}

#[test]
fn an_unfinished_load_has_no_world_to_give() {
    let bytes = fs::read(dir().join("game_long.save")).unwrap();
    let mut loading = Loading::new(&bytes).unwrap();
    assert!(!loading.step().unwrap());
    assert!(loading.finish().is_err());
    assert!(Loading::new(&bytes[..bytes.len() - 1]).is_err());
}

//! What a capture of a story or of the closing page waits for: the days go by until an island
//! tells that story, or until the last day of the game. Nothing is staged.
use strata_sim::campaign::Difficulty;
use strata_sim::stories;

use crate::seats::tale::Scene;
use crate::sim::{first_adult, Sim};

/// How many islands are tried, how long each and how often it is asked for its stories.
const ISLANDS: u32 = 12;
const YEARS: u32 = 100;
const STEP: u32 = 336 * 5;

fn told(sim: &Sim, scene: Scene) -> bool {
    stories::sift(sim.world(), usize::MAX)
        .iter()
        .any(|story| story.pattern == scene.title())
}

/// Lives on until an island has a story of this kind, on the next islands if it never does on
/// this one. Says whether it came.
pub fn seek(sim: &mut Sim, scene: Scene) -> bool {
    if told(sim, scene) {
        return true;
    }
    let seed = sim.world().seed();
    (0..ISLANDS).any(|island| {
        if island > 0 {
            sim.start(seed + island, Difficulty::Gentle);
        }
        while sim.world().month() < YEARS * 12 {
            sim.skip_days(STEP);
            if told(sim, scene) {
                return true;
            }
        }
        false
    })
}

/// Lives to the last day, following a first adult and an heir of each one that dies, as a player
/// would.
pub fn finish(sim: &mut Sim) {
    if let Some(id) = first_adult(sim.world()) {
        // An island with nobody to follow ends as well.
        let _ = sim.world_mut().follow(id);
    }
    while !sim.world().finished() {
        sim.skip_days(1);
        let world = sim.world();
        let followed = world.campaign().and_then(|campaign| campaign.followed());
        let Some(id) = followed.filter(|&id| !world.alive(id)) else {
            continue;
        };
        let heir = world.lineage_candidates(id).first().map(|heir| heir.id);
        if let Some(heir) = heir {
            let _ = sim.world_mut().follow(heir);
        }
    }
}

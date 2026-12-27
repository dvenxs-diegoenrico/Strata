//! Who lives the repeats of an experiment beside the game: threads of the computer.
use std::sync::Arc;
use std::thread;

use strata_sim::lab::trial::Reading;
use strata_sim::lab::DAYS_PER_YEAR;

use super::run::Shared;

/// Starts the helpers. `false` when there can be none.
pub(super) fn start(shared: &Arc<Shared>) -> bool {
    // One core stays for the picture.
    let cores = thread::available_parallelism().map_or(2, usize::from);
    let mut any = false;
    for _ in 0..cores.saturating_sub(1).clamp(1, 6) {
        let shared = Arc::clone(shared);
        any |= thread::Builder::new()
            .name("laboratorio".into())
            .spawn(move || work(&shared))
            .is_ok();
    }
    any
}

/// The threads see that the experiment stopped by themselves.
pub(super) fn stop() {}

fn work(shared: &Shared) {
    while let Some(job) = shared.next() {
        let mut world = job.1.begin();
        for _ in 0..job.1.years {
            for _ in 0..DAYS_PER_YEAR {
                world.advance_day();
            }
            if shared.stopped() {
                return;
            }
        }
        shared.finish(job, Reading::of(&world));
    }
}

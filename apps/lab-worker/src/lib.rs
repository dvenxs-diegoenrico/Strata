//! One island of the lab living in a web worker, apart from the game's page: the simulation alone,
//! with no drawing. `apps/bevy/web/taller.js` loads it, and `apps/bevy/src/lab/helpers_web.rs`
//! gives it the islands to repeat. Its interface is plain numbers, so it needs no `wasm-bindgen`.
use std::sync::atomic::{AtomicU64, Ordering};

use strata_sim::campaign::Difficulty;
use strata_sim::lab::trial::{rules_from_bits, Measure, Trial};

const MEASURES: usize = Measure::ALL.len();
static READING: [AtomicU64; MEASURES] = [const { AtomicU64::new(0) }; MEASURES];

/// How many numbers a reading has.
#[no_mangle]
pub extern "C" fn medidas() -> usize {
    MEASURES
}

/// Lives an island to the end of its years and says where its reading is: `medidas()` numbers of
/// 64 bits. The rules come as two halves of `rule_bits`.
#[no_mangle]
pub extern "C" fn vivir(
    seed: u32,
    dice: u32,
    years: u32,
    historical: u32,
    low: u32,
    high: u32,
) -> *const AtomicU64 {
    let trial = Trial {
        seed,
        dice,
        years,
        difficulty: if historical == 1 {
            Difficulty::Historical
        } else {
            Difficulty::Gentle
        },
        options: rules_from_bits(u64::from(high) << 32 | u64::from(low)),
    };
    for (slot, value) in READING.iter().zip(trial.run().0) {
        slot.store(value, Ordering::Relaxed);
    }
    READING.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::CampaignOptions;
    use strata_sim::lab::trial::rule_bits;

    #[test]
    fn the_worker_lives_the_same_island_as_the_game() {
        let options = CampaignOptions::GAME.with("trade", false).unwrap();
        let bits = rule_bits(&options);
        vivir(42, 2, 3, 1, bits as u32, (bits >> 32) as u32);
        let trial = Trial {
            seed: 42,
            dice: 2,
            years: 3,
            difficulty: Difficulty::Historical,
            options,
        };
        let there: Vec<u64> = READING.iter().map(|n| n.load(Ordering::Relaxed)).collect();
        assert_eq!(there, trial.run().0);
        assert_eq!(medidas(), there.len());
    }
}

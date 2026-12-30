//! What a workshop is to those who work in it, run it or own it (`psyche.rs`). It only says what is good
//! or bad news, and for whom: no rule of the workshops reads it, and with the inner life off nothing here
//! does anything.
use super::*;

/// The tones of `EventKind::Work` (`data/people/psyche.json`).
pub(super) const KEPT: i8 = 1;
pub(super) const BEGINS: i8 = 2;
pub(super) const LEARNT: i8 = 3;
pub(super) const LOST: i8 = -1;
pub(super) const WALKED_OUT: i8 = -2;
/// Those of `EventKind::Goods`, besides a workshop that somebody opens.
pub(super) const LEFT_TO: i8 = 2;
const CLOSED: i8 = -1;

impl Campaign {
    /// A workshop closed: who worked there loses a wage, and whose it was loses it.
    pub(in super::super::super::super) fn shop_mourned(
        &mut self,
        event: usize,
        workers: &[usize],
        owners: Vec<usize>,
    ) {
        let workers = workers.iter().copied();
        let workers: Vec<usize> = workers.filter(|id| !owners.contains(id)).collect();
        if workers.is_empty() && owners.is_empty() {
            return;
        }
        self.psyche_tone(event, CLOSED);
        self.psyche_between(event, workers, owners);
    }
}

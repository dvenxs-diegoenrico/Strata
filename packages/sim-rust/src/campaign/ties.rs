//! Ties (`data/people/ties.json`, option `ties`): the people someone knows. Whom a visit goes to and
//! how warmth fades (`friends.rs`) hold for everyone.
use super::people::is_neighbour;
use super::*;
use crate::demo_world::related;

mod acts;
mod friends;
mod orders;
mod rules;
mod seeing;
#[cfg(test)]
mod tests;
mod view;

pub use acts::Act;
pub use view::Acquaintance;

/// What the layer keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ties {
    pub on: bool,
    /// Until when someone mourns, and whose death.
    grief: BTreeMap<usize, (u32, usize)>,
    /// Until when someone was comforted enough by the first of the two.
    comforted: BTreeMap<[usize; 2], u32>,
    /// Until when nobody of a pair comes to the other's door again: visitor, visited.
    rests: BTreeMap<[usize; 2], u32>,
    /// Who came today, to whom, and whether to argue (`moments/visit.rs`).
    door: Vec<([usize; 2], bool)>,
    pub seat: orders::Seat,
}

impl Ties {
    /// Whether the first of the two may come to the second's door.
    pub(super) fn may_come(&self, pair: [usize; 2], day: u32) -> bool {
        self.rests.get(&pair).is_none_or(|&until| day >= until)
    }

    pub(super) fn came(&mut self, pair: [usize; 2], until: u32, quarrel: bool) {
        self.rests.insert(pair, until);
        self.door.push((pair, quarrel));
    }

    pub(super) fn at_the_door(&mut self) -> Vec<([usize; 2], bool)> {
        std::mem::take(&mut self.door)
    }

    /// Another life starts with nobody seen and no week promised.
    pub(super) fn new_seat(&mut self) {
        self.seat = Default::default();
    }
}

impl Campaign {
    pub fn ties_enabled(&self) -> bool {
        self.ties.on
    }
}

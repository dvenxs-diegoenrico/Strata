//! Ties (`data/people/ties.json`, option `ties`): the people someone knows. Whom a visit goes to and
//! how warmth fades (`friends.rs`) hold for everyone.
use super::people::is_neighbour;
use super::*;
use crate::demo_world::related;

mod acts;
mod friends;
mod orders;
mod rules;
#[cfg(test)]
mod tests;

pub use acts::Act;

/// What the layer keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ties {
    pub on: bool,
    /// Until when someone mourns, and whose death.
    grief: BTreeMap<usize, (u32, usize)>,
    /// Until when someone was comforted enough by the first of the two.
    comforted: BTreeMap<[usize; 2], u32>,
    pub seat: orders::Seat,
}

impl Ties {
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

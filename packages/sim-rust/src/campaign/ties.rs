//! Ties (`data/people/ties.json`, option `ties`): the people someone knows. Whom a visit goes to and
//! how warmth fades (`friends.rs`) hold for everyone.
use super::*;

mod friends;
mod rules;
#[cfg(test)]
mod tests;

/// What the layer keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ties {
    pub on: bool,
}

impl Campaign {
    pub fn ties_enabled(&self) -> bool {
        self.ties.on
    }
}

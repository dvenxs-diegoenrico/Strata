//! What is at stake in a moment, and what residents did with theirs: read-only, for the measures of
//! `lives/rates.rs`. No rule reads any of it.
use super::*;

/// The coins a moment is about and what the home they would leave holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stakes {
    pub coins: u64,
    /// The purse and the savings of the followed home.
    pub means: u64,
    /// A day of bread for the followed home, at today's price.
    pub bread: u64,
}

/// What residents answered to each kind, in the order of its card; the fourth is for those who took no
/// side in a rising. A place for every kind: children's come through the same door.
pub type Answers = [[u32; 4]; MomentKind::COUNT];

impl Campaign {
    /// What residents answered so far, by `MomentKind`. Counted for suspicion, a hungry neighbour,
    /// a rising and the surprises of childhood, which come to everyone through the same door; 0 for the others.
    pub fn resident_answers(&self) -> &Answers {
        &self.moments.residents
    }
}

impl World {
    /// What the moment `moment` shows is worth: the levy due, what a neighbour asks for or what an
    /// accuser misses. `None` for the kinds that are not about an amount.
    pub fn moment_stakes(&self, person: usize) -> Option<Stakes> {
        let campaign = self.campaign.as_ref().filter(|_| !self.finished())?;
        let index = campaign.waiting_for(self, person)?;
        let coins = match campaign.moments.waiting[index].about {
            About::Levy(ref levy) => levy.due,
            About::Plea { amount, .. } => amount,
            About::Accusation { tale, .. } => campaign.tales[tale].taken,
            _ => return None,
        };
        let home = campaign.lives[person].household;
        Some(Stakes {
            coins,
            means: campaign.means(home),
            bread: campaign.day_cost(home, self),
        })
    }
}

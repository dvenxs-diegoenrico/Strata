//! What a moment is about, and which rule each kind answers to: a new kind is named here and has
//! its own file.
use super::*;

#[derive(Clone, PartialEq, Eq)]
pub(super) enum About {
    /// The home, and whether the watch will notice: decided already, and told to nobody.
    Theft { victim: usize, noticed: bool },
    /// Who would marry them.
    Match { other: usize },
    /// The tale that names them, the coins missed, and whether a denial would be believed:
    /// decided already, and told to nobody.
    Accusation {
        tale: usize,
        taken: u64,
        believed: bool,
    },
}

/// Printing a game must not tell the player what no card does: whether the watch will notice, or
/// the accuser believe them.
impl std::fmt::Debug for About {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Theft { victim, .. } => f
                .debug_struct("Theft")
                .field("victim", victim)
                .finish_non_exhaustive(),
            Self::Match { other } => f.debug_struct("Match").field("other", other).finish(),
            Self::Accusation { tale, taken, .. } => f
                .debug_struct("Accusation")
                .field("tale", tale)
                .field("taken", taken)
                .finish_non_exhaustive(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Moment {
    pub person: usize,
    /// The option character takes.
    pub usual: usize,
    pub about: About,
}

impl Moment {
    pub(super) fn kind(&self) -> MomentKind {
        match self.about {
            About::Theft { .. } => MomentKind::Temptation,
            About::Match { .. } => MomentKind::Match,
            About::Accusation { .. } => MomentKind::Accusation,
        }
    }
}

impl Campaign {
    /// Whether what the moment is about can still happen.
    pub(super) fn stands(&self, world: &World, moment: &Moment) -> bool {
        world.people[moment.person].died.is_none()
            && match moment.about {
                About::Theft { victim, .. } => self.theft_stands(world, moment.person, victim),
                About::Match { other } => self.match_stands(world, moment.person, other),
                About::Accusation { tale, .. } => {
                    self.accusation_stands(world, moment.person, tale)
                }
            }
    }

    /// Does what was decided. `chosen` when the player said so, not character.
    pub(super) fn act(&mut self, world: &mut World, moment: &Moment, option: usize, chosen: bool) {
        match moment.about {
            About::Theft { victim, noticed } => {
                self.act_theft(world, moment.person, victim, noticed, option, chosen);
            }
            About::Match { other } => {
                self.act_match(world, moment.person, other, option, chosen);
            }
            About::Accusation {
                tale,
                taken,
                believed,
            } => self.act_accusation(world, moment.person, tale, taken, believed, option),
        }
    }

    pub(super) fn face(&self, world: &World, moment: &Moment) -> Face {
        let face = match moment.about {
            About::Theft { victim, .. } => self.theft_face(world, moment.person, victim),
            About::Match { other } => self.match_face(world, moment.person, other),
            About::Accusation { tale, taken, .. } => {
                self.accusation_face(world, moment.person, tale, taken)
            }
        };
        debug_assert_eq!(face.costs.len(), face.choices.len());
        debug_assert_eq!(face.blocked.len(), face.choices.len());
        face
    }
}

//! What can be on the stage: a scene of the life that is followed, of the
//! family it plays for, or of the town that is ruled.
use super::{life, line, rule};

/// Who the stage is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// The person followed.
    Life(usize),
    /// Everyone who comes from this person.
    Line(usize),
    /// The town whose government is looked at.
    Town(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Life(life::Scene),
    Line(line::Scene),
    Rule(rule::Scene),
}

impl From<life::Scene> for Act {
    fn from(scene: life::Scene) -> Self {
        Self::Life(scene)
    }
}

impl From<line::Scene> for Act {
    fn from(scene: line::Scene) -> Self {
        Self::Line(scene)
    }
}

impl From<rule::Scene> for Act {
    fn from(scene: rule::Scene) -> Self {
        Self::Rule(scene)
    }
}

impl Act {
    /// What the button that goes to it says.
    pub fn title(self) -> &'static str {
        match self {
            Self::Life(scene) => scene.title(),
            Self::Line(scene) => scene.title(),
            Self::Rule(scene) => scene.title(),
        }
    }

    /// The scene with this name on the command line (`--escena`), of a life, a family or a
    /// government.
    pub fn from_key(key: &str) -> Option<Self> {
        let life = life::Scene::from_key(key).map(Self::Life);
        life.or_else(|| line::Scene::from_key(key).map(Self::Line))
            .or_else(|| rule::Scene::from_key(key).map(Self::Rule))
    }

    /// Whether it takes the stage as soon as it begins. In a family something happens every
    /// week, so its news wait for their turn.
    pub fn presses(self) -> bool {
        match self {
            Self::Life(scene) => scene != life::Scene::Home,
            Self::Line(_) => false,
            Self::Rule(scene) => scene.presses(),
        }
    }
}

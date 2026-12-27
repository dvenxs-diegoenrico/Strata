//! What can be on the stage: a scene of the life that is followed, or of the family it plays for.
use super::{life, line};

/// Who the stage is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// The person followed.
    Life(usize),
    /// Everyone who comes from this person.
    Line(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Life(life::Scene),
    Line(line::Scene),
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

impl Act {
    /// What the button that goes to it says.
    pub fn title(self) -> &'static str {
        match self {
            Self::Life(scene) => scene.title(),
            Self::Line(scene) => scene.title(),
        }
    }

    /// The scene with this name on the command line (`--escena`), of a life or of a family.
    pub fn from_key(key: &str) -> Option<Self> {
        let life = life::Scene::from_key(key).map(Self::Life);
        life.or_else(|| line::Scene::from_key(key).map(Self::Line))
    }

    /// Whether it takes the stage as soon as it begins. In a family something happens every
    /// week, so its news wait for their turn.
    pub fn presses(self) -> bool {
        matches!(self, Self::Life(scene) if scene != life::Scene::Home)
    }
}

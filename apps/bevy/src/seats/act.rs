//! What can be on the stage: a scene of the life that is followed, of what it has to decide, of
//! the family it plays for, of the town that is ruled, of a story the island tells or of the last day.
use super::{choice, company, farewell, life, line, rule, tale};

/// Who the stage is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// The person followed.
    Life(usize),
    /// Everyone who comes from this person.
    Line(usize),
    /// The town whose government is looked at.
    Town(usize),
    /// The stories of this page of the panel.
    Tales(usize),
    /// The island on the last day of the game.
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Life(life::Scene),
    /// The followed life at this minute of its day (`hour`).
    Hour,
    /// What the followed person has to decide.
    Choice(choice::Scene),
    /// The followed person with someone they know, and who that is (nobody in particular for a capture).
    Company(company::Scene, usize),
    Line(line::Scene),
    Rule(rule::Scene),
    /// A story, and the number that tells it from the others (`strata_panels::stories::number`).
    Tale(tale::Scene, usize),
    End(farewell::Scene),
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
            Self::Hour => "Ahora mismo",
            Self::Choice(scene) => scene.title(),
            Self::Company(scene, _) => scene.title(),
            Self::Line(scene) => scene.title(),
            Self::Rule(scene) => scene.title(),
            Self::Tale(scene, _) => scene.title(),
            Self::End(scene) => scene.title(),
        }
    }

    /// The scene with this name on the command line (`--escena`), of a life, a family, a
    /// government, a story or the last day.
    pub fn from_key(key: &str) -> Option<Self> {
        let life = life::Scene::from_key(key).map(Self::Life);
        life.or_else(|| (key == "ahora").then_some(Self::Hour))
            .or_else(|| choice::Scene::from_key(key).map(Self::Choice))
            .or_else(|| company::Scene::from_key(key).map(|scene| Self::Company(scene, 0)))
            .or_else(|| line::Scene::from_key(key).map(Self::Line))
            .or_else(|| rule::Scene::from_key(key).map(Self::Rule))
            .or_else(|| tale::Scene::from_key(key).map(|scene| Self::Tale(scene, 0)))
            .or_else(|| farewell::Scene::from_key(key).map(Self::End))
    }

    /// Whether it takes the stage as soon as it begins. In a family something happens every
    /// week, so its news wait for their turn.
    pub fn presses(self) -> bool {
        match self {
            Self::Life(scene) => scene != life::Scene::Home,
            Self::Hour => false,
            // The situation goes first and each option waits for its turn.
            Self::Choice(scene) => scene.option.is_none(),
            // Whom the page is on goes first, and each thing to do waits for its turn.
            Self::Company(scene, _) => scene.0.is_none(),
            Self::Line(_) | Self::Tale(..) | Self::End(_) => false,
            Self::Rule(scene) => scene.presses(),
        }
    }
}

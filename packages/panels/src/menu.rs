//! El menú de inicio: nueva partida con su semilla y su dificultad, cargar, volver a la isla y la
//! guía. Aquí solo vive el estado del menú; cada juego lo dibuja y hace lo que le pide.
use strata_sim::campaign::Difficulty;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    New,
    Load,
    Back,
    Save,
    Seed,
    RandomSeed,
    Difficulty,
    Beginning,
    Guide,
    Lab,
}

/// How old the first life of a new game is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beginning {
    #[default]
    Grown,
    /// A few years before their first trade.
    Young,
    /// Not born yet: the player picks where.
    Birth,
}

impl Beginning {
    pub fn name(self) -> &'static str {
        match self {
            Self::Grown => "Con una persona adulta",
            Self::Young => "Con alguien joven",
            Self::Birth => "Al nacer",
        }
    }
}

/// What the game has to do after a choice in the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Start {
        seed: u32,
        difficulty: Difficulty,
    },
    Load,
    Save,
    Resume,
    Guide,
    /// Open the lab over the menu.
    Lab,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title {
    pub open: bool,
    /// A game has been started or loaded, so there is an island to go back to.
    pub started: bool,
    pub seed_text: String,
    /// The seed field takes digits.
    pub editing: bool,
    /// The first digit typed replaces the whole seed.
    replace: bool,
    pub difficulty: Difficulty,
    /// The rules let a life begin young or at birth (`childhood`).
    pub births: bool,
    beginning: Beginning,
    pub notice: Option<String>,
}

pub const HEADING: &str = "C R Ó N I C A   D E   L A   I S L A";
pub const LINES: [&str; 2] = [
    "Guía cinco pueblos durante doscientos años.",
    "Sigue una vida y descubre qué deja atrás.",
];
pub const MAX_DIGITS: usize = 10;

impl Title {
    pub fn new(seed: u32) -> Self {
        Self {
            open: true,
            started: false,
            seed_text: seed.to_string(),
            editing: false,
            replace: false,
            difficulty: Difficulty::Gentle,
            births: false,
            beginning: Beginning::default(),
            notice: None,
        }
    }

    /// How the first life of a new game begins.
    pub fn beginning(&self) -> Beginning {
        if self.births {
            self.beginning
        } else {
            Beginning::Grown
        }
    }

    /// The menu's buttons, in order, with whether each is the main one.
    pub fn buttons(&self) -> Vec<(&'static str, Choice, bool)> {
        let mut out = vec![
            ("Nueva partida", Choice::New, true),
            ("Cargar partida", Choice::Load, false),
        ];
        if self.started {
            out.push(("Volver a la isla", Choice::Back, false));
            out.push(("Guardar partida", Choice::Save, false));
        }
        out.push(("Laboratorio", Choice::Lab, false));
        out
    }

    pub fn seed(&self) -> Result<u32, &'static str> {
        self.seed_text
            .parse()
            .map_err(|_| "Introduce una semilla entre 0 y 4294967295.")
    }

    /// Follow a button. `entropy` picks the random seed; the menu itself has no clock.
    pub fn press(&mut self, choice: Choice, entropy: u32) -> Option<Order> {
        self.editing = choice == Choice::Seed;
        self.replace = self.editing;
        self.notice = None;
        match choice {
            Choice::New => match self.seed() {
                Ok(seed) => Some(Order::Start {
                    seed,
                    difficulty: self.difficulty,
                }),
                Err(message) => {
                    self.notice = Some(message.into());
                    None
                }
            },
            Choice::Load => Some(Order::Load),
            Choice::Back => self.started.then_some(Order::Resume),
            Choice::Save => self.started.then_some(Order::Save),
            Choice::Seed => None,
            Choice::RandomSeed => {
                self.seed_text = entropy.to_string();
                None
            }
            Choice::Difficulty => {
                self.difficulty = match self.difficulty {
                    Difficulty::Gentle => Difficulty::Historical,
                    Difficulty::Historical => Difficulty::Gentle,
                };
                None
            }
            Choice::Beginning => {
                self.beginning = match self.beginning() {
                    _ if !self.births => Beginning::Grown,
                    Beginning::Grown => Beginning::Young,
                    Beginning::Young => Beginning::Birth,
                    Beginning::Birth => Beginning::Grown,
                };
                None
            }
            Choice::Guide => Some(Order::Guide),
            Choice::Lab => Some(Order::Lab),
        }
    }

    /// A key typed while the seed field is open.
    pub fn type_char(&mut self, character: char) {
        if !self.editing || !character.is_ascii_digit() {
            return;
        }
        if self.replace {
            self.seed_text.clear();
            self.replace = false;
        }
        if self.seed_text.len() < MAX_DIGITS {
            self.seed_text.push(character);
        }
    }

    pub fn backspace(&mut self) {
        if !self.editing {
            return;
        }
        if self.replace {
            self.seed_text.clear();
            self.replace = false;
        } else {
            self.seed_text.pop();
        }
    }

    /// Enter closes the seed field, or starts a game, or goes back to the one under way.
    pub fn enter(&mut self) -> Option<Order> {
        if self.editing {
            self.editing = false;
            return None;
        }
        if self.started {
            Some(Order::Resume)
        } else {
            self.press(Choice::New, 0)
        }
    }

    /// Escape closes the seed field, or the menu itself when there is a game to go back to.
    pub fn escape(&mut self) -> Option<Order> {
        if self.editing {
            self.editing = false;
            None
        } else {
            self.started.then_some(Order::Resume)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_replaces_the_seed_then_adds_to_it() {
        let mut title = Title::new(42);
        title.type_char('7');
        assert_eq!(title.seed_text, "42", "the field is closed");
        title.press(Choice::Seed, 0);
        for c in "90x1".chars() {
            title.type_char(c);
        }
        assert_eq!(title.seed_text, "901");
        title.backspace();
        assert_eq!(title.seed_text, "90");
        for c in "123456789999".chars() {
            title.type_char(c);
        }
        assert_eq!(title.seed_text.len(), MAX_DIGITS);
        assert_eq!(title.enter(), None, "Enter first closes the field");
        assert!(!title.editing);
    }

    #[test]
    fn a_new_game_takes_the_seed_and_the_difficulty() {
        let mut title = Title::new(42);
        title.press(Choice::Difficulty, 0);
        title.press(Choice::RandomSeed, 1234);
        assert_eq!(
            title.press(Choice::New, 0),
            Some(Order::Start {
                seed: 1234,
                difficulty: Difficulty::Historical
            })
        );
        title.seed_text = "99999999999".into();
        assert_eq!(title.press(Choice::New, 0), None);
        assert!(title.notice.is_some());
    }

    #[test]
    fn a_life_can_begin_grown_young_or_at_birth_only_where_the_rules_allow_it() {
        let mut title = Title::new(1);
        assert_eq!(title.beginning(), Beginning::Grown);
        title.press(Choice::Beginning, 0);
        assert_eq!(title.beginning(), Beginning::Grown, "the layer is off");
        title.births = true;
        let seen: Vec<_> = (0..3)
            .map(|_| {
                assert_eq!(title.press(Choice::Beginning, 0), None);
                title.beginning()
            })
            .collect();
        assert_eq!(seen, [Beginning::Young, Beginning::Birth, Beginning::Grown]);
    }

    #[test]
    fn there_is_no_island_to_go_back_to_before_a_game() {
        let mut title = Title::new(1);
        assert_eq!(title.buttons().len(), 3);
        assert_eq!(title.press(Choice::Back, 0), None);
        assert_eq!(title.escape(), None);
        title.started = true;
        assert_eq!(title.buttons().len(), 5);
        assert_eq!(title.escape(), Some(Order::Resume));
        assert_eq!(title.enter(), Some(Order::Resume));
    }
}

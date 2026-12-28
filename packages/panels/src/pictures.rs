//! Las imágenes del menú de inicio: la isla y una escena viva de cada manera de jugarla. Aquí
//! viven sus nombres y lo que dice cada una; el juego las dibuja y las cambia.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// The island itself, behind the menu.
    Island,
    Life,
    Line,
    Rule,
    Lab,
}

impl Picture {
    /// In the order they take their turn.
    pub const ALL: [Picture; 5] = [Self::Island, Self::Life, Self::Line, Self::Rule, Self::Lab];

    pub fn title(self) -> &'static str {
        match self {
            Self::Island => "La isla",
            Self::Life => "Vida",
            Self::Line => "Generaciones",
            Self::Rule => "Gobierno",
            Self::Lab => "Laboratorio",
        }
    }

    /// What the player does there.
    pub fn line(self) -> &'static str {
        match self {
            Self::Island => "Cada semilla levanta otra tierra, y en ella cinco pueblos.",
            Self::Life => "Sigue a una persona: su trabajo, su casa, sus amores y sus penas.",
            Self::Line => "Mira cómo una familia crece, se reparte y recuerda a los suyos.",
            Self::Rule => "Decide por un pueblo: el grano, los impuestos, las leyes y la calle.",
            Self::Lab => "Cambia una regla y compara dos islas que solo se distinguen en eso.",
        }
    }

    /// The name on the command line (`--modo`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Island => "isla",
            Self::Life => "vida",
            Self::Line => "linaje",
            Self::Rule => "gobierno",
            Self::Lab => "laboratorio",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|picture| picture.key() == key)
    }

    /// The one `steps` further on, round and round.
    pub fn step(self, steps: isize) -> Self {
        let count = Self::ALL.len() as isize;
        Self::ALL[(self as isize + steps).rem_euclid(count) as usize]
    }
}

/// Whose island the picture is taken from, and in which year.
pub fn source(own: bool, year: u32) -> String {
    let whose = if own { "Tu isla" } else { "Isla de muestra" };
    format!("{whose} · año {year}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_take_turns_and_have_their_words() {
        let mut picture = Picture::Island;
        for expected in Picture::ALL {
            assert_eq!(picture, expected);
            assert_eq!(Picture::from_key(picture.key()), Some(picture));
            assert!(!picture.title().is_empty() && picture.line().ends_with('.'));
            picture = picture.step(1);
        }
        assert_eq!(picture, Picture::Island);
        assert_eq!(picture.step(-1), Picture::Lab);
    }
}

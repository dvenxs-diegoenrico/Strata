//! The stories the island tells (`strata_sim::stories`), one scene for each kind. A story is
//! shown on the day it happened: its people at the age they had and in the clothes of their
//! era, the season and the houses of that year. Nothing is made up: who is in it, what they won
//! or lost and what became of them are read from the story's own events.
//! A story is told and not explained: no scene shows a motive.
use strata_sim::stories::Story;

use super::set::Set;

mod blood;
mod grudge;
mod one;
mod power;
pub(super) mod told;
mod town;

pub use told::Told;

macro_rules! scenes {
    ($($scene:ident $pattern:literal $key:literal $set:path;)*) => {
        /// A kind of story.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Scene {
            $($scene,)*
        }

        impl Scene {
            pub const ALL: &'static [Self] = &[$(Self::$scene,)*];

            /// The name the sifter gives it, which is what its button says.
            pub fn title(self) -> &'static str {
                match self {
                    $(Self::$scene => $pattern,)*
                }
            }

            /// The name on the command line (`--escena`).
            pub fn key(self) -> &'static str {
                match self {
                    $(Self::$scene => $key,)*
                }
            }
        }

        pub fn set(told: &Told, scene: Scene) -> Set {
            match scene {
                $(Scene::$scene => $set(told),)*
            }
        }
    };
}

scenes! {
    Dynasty "Dinastía" "dinastia" power::dynasty;
    Risen "Del pueblo al trono" "trono" power::risen;
    Fallen "Caída del gobernante" "caida" power::fallen;
    Orphan "Huérfano en el trono" "huerfano" power::orphan;
    Rivals "Rivalidad" "rivales" grudge::rivals;
    Magnate "Magnate del mar" "magnate" town::magnate;
    Broke "Ruina en el mar" "quiebra" town::broke;
    Crowd "Funeral multitudinario" "funeral" town::funeral;
    Victory "Guerra decisiva" "victoria" town::victory;
    Dikes "Diques salvadores" "diques" town::dikes;
    Chain "Cadena del desastre" "desastre" town::chain;
    Summit "Del hambre a la cumbre" "cumbre" one::summit;
    Disgrace "Caída en desgracia" "desgracia" one::disgrace;
    Tough "Contra todo pronóstico" "aguante" one::tough;
    Anew "Empezar de nuevo" "empezar" one::anew;
    Together "Hasta el final" "juntos" blood::together;
    Enemies "Amor entre enemigos" "enemigos" blood::enemies;
    Dark "La familia que se apagó" "apagada" blood::dark;
    Buried "Enterró a sus hijos" "hijos" blood::buried;
    Trunk "Un solo tronco" "tronco" blood::trunk;
    Betrayal "Traición" "traicion" grudge::betrayal;
    Swapped "Robo de ida y vuelta" "robos" grudge::swapped;
    Innocent "El inocente señalado" "inocente" grudge::innocent;
    Thief "Ladrón en el trono" "ladron" one::thief;
    Thrones "Una sangre, varios tronos" "tronos" power::thrones;
    Books "Libros en llamas" "libros" town::books;
}

impl Scene {
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|scene| scene.key() == key)
    }

    /// The scene of a pattern of the sifter.
    pub fn of(pattern: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|scene| scene.title() == pattern)
    }
}

/// What is to be seen, in a line or two.
pub fn caption(story: &Story) -> String {
    /// Longer than this it would cover the scene; the panel has it whole.
    const MOST: usize = 215;
    let when = strata_panels::date(story.day);
    if story.summary.chars().count() <= MOST {
        return format!("{when}. {}", story.summary);
    }
    // As many whole sentences as fit.
    let ends = story.summary.match_indices(". ").map(|(at, _)| at + 1);
    let fits = ends.filter(|&end| story.summary[..end].chars().count() <= MOST);
    match fits.last() {
        Some(end) => format!("{when}. {}", &story.summary[..end]),
        None => format!("{when}. {}.", story.title),
    }
}

#[cfg(test)]
mod tests;

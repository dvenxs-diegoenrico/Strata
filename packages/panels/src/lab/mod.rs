//! El laboratorio: de una a cinco preguntas («¿y si no hubiera comercio?»), cada una en su isla,
//! junto a otra isla con las reglas de siempre. Aquí viven las preguntas, el estado de la pantalla
//! y las palabras de los veredictos; el juego hace vivir las islas y las dibuja.
mod questions;
pub mod verdict;

pub use questions::{Question, PRESETS};
pub use verdict::{Level, Verdict};

use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::lab::trial::{Reading, Trial};

/// An experiment asks at least one question and at most this many.
pub const MAX_QUESTIONS: usize = 5;
/// Islands with each rule set: the one on the table and its repeats with other luck.
pub const DICE: u32 = 4;
/// How long the islands can live, in years.
pub const LENGTHS: [u32; 3] = [25, 50, 100];
/// Question cards on one page.
pub const PAGE: usize = 12;

pub const HEADING: &str = "LABORATORIO";
pub const INTRO: &str = "Elige de 1 a 5 preguntas. Cada una vive en su isla, junto a una isla con las reglas de siempre.";

const LUCK_NOTE: &str = "Cada isla se repite tres veces más con otra suerte: así se sabe cuánto es la regla y cuánto es azar.";

/// How far the experiment got: islands that lived all their years, of the table and repeats.
pub fn progress(done: usize, all: usize) -> String {
    if done == all {
        format!("Vivieron las {all} islas")
    } else {
        format!("{done} de {all} islas listas")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Choosing the questions.
    Asking,
    /// The islands live, or have lived, side by side.
    Living,
}

/// A press on the lab's screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Ask(Question),
    Page,
    Years(u32),
    Seed,
    Start,
    /// Show the verdicts of this question (from 0).
    Show(usize),
    /// Look at an island up close, or at all of them again. Island 0 has the usual rules.
    Look(usize),
    Pause,
    /// Go and live on an island, from the day it is on.
    Land(usize),
    /// Back to the questions.
    Questions,
    Close,
}

/// What the game has to do after a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Start,
    Land(usize),
    /// The islands of the last experiment can go.
    Drop,
    Close,
}

/// What the lab's screen shows, besides the islands themselves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lab {
    pub stage: Stage,
    pub asked: Vec<Question>,
    pub page: usize,
    pub years: u32,
    pub seed: u32,
    pub difficulty: Difficulty,
    /// The question whose verdicts are on screen.
    pub shown: usize,
    /// The island seen up close.
    pub looking: Option<usize>,
    pub paused: bool,
    /// A game is under way: landing drops what it did not save, so it asks once more.
    pub playing: bool,
    pub confirm: Option<usize>,
    pub notice: Option<&'static str>,
}

impl Lab {
    pub fn new(seed: u32, difficulty: Difficulty, playing: bool) -> Self {
        Self {
            stage: Stage::Asking,
            asked: Vec::new(),
            page: 0,
            years: LENGTHS[1],
            seed,
            difficulty,
            shown: 0,
            looking: None,
            paused: false,
            playing,
            confirm: None,
            notice: None,
        }
    }

    /// Every rule set of the experiment: island 0 plays by the usual rules, each other island
    /// changes the one rule its question is about.
    pub fn rules(&self) -> Vec<CampaignOptions> {
        std::iter::once(CampaignOptions::GAME)
            .chain(self.asked.iter().map(Question::rules))
            .collect()
    }

    /// The islands on the table, which can be lived on, and then their repeats with other luck,
    /// each with the number of the island it repeats.
    pub fn trials(&self) -> Vec<(usize, Trial)> {
        let rules = self.rules();
        (0..DICE)
            .flat_map(|dice| {
                rules
                    .iter()
                    .copied()
                    .enumerate()
                    .map(move |(island, options)| (island, dice, options))
            })
            .map(|(island, dice, options)| {
                let trial = Trial {
                    seed: self.seed,
                    dice,
                    years: self.years,
                    difficulty: self.difficulty,
                    options,
                };
                (island, trial)
            })
            .collect()
    }

    pub fn island_name(&self, island: usize) -> &'static str {
        match island.checked_sub(1).and_then(|at| self.asked.get(at)) {
            Some(question) => question.island(),
            None => "Reglas de siempre",
        }
    }

    /// The verdicts of question `at`, from the islands that already lived all their years:
    /// `lived[island]` are their readings.
    pub fn verdicts(&self, at: usize, lived: &[Vec<Reading>]) -> Vec<Verdict> {
        let Some(question) = self.asked.get(at) else {
            return Vec::new();
        };
        let none = Vec::new();
        let changed = lived.get(at + 1).unwrap_or(&none);
        let usual = lived.first().unwrap_or(&none);
        question
            .measures()
            .iter()
            .map(|&measure| Verdict::new(measure, changed, usual, DICE as usize))
            .collect()
    }

    /// The questions on this page.
    pub fn cards(&self) -> Vec<Question> {
        Question::all()
            .into_iter()
            .skip(self.page * PAGE)
            .take(PAGE)
            .collect()
    }

    pub fn pages() -> usize {
        Question::all().len().div_ceil(PAGE)
    }

    /// How many questions are chosen, as the start button's neighbour says it.
    pub fn count(&self) -> String {
        match self.asked.len() {
            0 => "Ninguna pregunta todavía".into(),
            1 => "1 pregunta: 2 islas en la mesa".into(),
            n => format!("{n} preguntas: {} islas en la mesa", n + 1),
        }
    }

    /// The small print under the count: what the repeats are for, or how long a century takes.
    pub fn note(&self) -> &'static str {
        if self.years == LENGTHS[2] {
            "Cien años con cinco preguntas tardan varios minutos en una tableta. Puedes pausar y volver."
        } else {
            LUCK_NOTE
        }
    }

    /// Follow a press. `entropy` picks the random seed.
    pub fn press(&mut self, press: Press, entropy: u32) -> Option<Order> {
        self.notice = None;
        let confirm = self.confirm.take();
        match press {
            Press::Ask(question) => {
                if let Some(at) = self.asked.iter().position(|&asked| asked == question) {
                    self.asked.remove(at);
                } else if self.asked.len() == MAX_QUESTIONS {
                    self.notice = Some("Como mucho cinco preguntas: quita una para cambiarla.");
                } else {
                    self.asked.push(question);
                }
                None
            }
            Press::Page => {
                self.page = (self.page + 1) % Self::pages();
                None
            }
            Press::Years(years) => {
                self.years = years;
                None
            }
            Press::Seed => {
                self.seed = entropy;
                None
            }
            Press::Start if self.asked.is_empty() => {
                self.notice = Some("Elige al menos una pregunta.");
                None
            }
            Press::Start => {
                self.stage = Stage::Living;
                self.shown = 0;
                self.looking = None;
                self.paused = false;
                Some(Order::Start)
            }
            Press::Show(at) => {
                self.shown = at.min(self.asked.len().saturating_sub(1));
                // Up close, the view goes with the question.
                self.looking = self.looking.map(|_| self.shown + 1);
                None
            }
            Press::Look(island) => {
                self.looking = (self.looking != Some(island)).then_some(island);
                if island > 0 {
                    self.shown = island - 1;
                }
                None
            }
            Press::Pause => {
                self.paused = !self.paused;
                None
            }
            Press::Land(island) if self.playing && confirm != Some(island) => {
                self.confirm = Some(island);
                self.notice = Some("Tienes una partida abierta: se pierde lo que no guardaste. Pulsa otra vez para ir.");
                None
            }
            Press::Land(island) => Some(Order::Land(island)),
            Press::Questions => {
                self.stage = Stage::Asking;
                self.looking = None;
                Some(Order::Drop)
            }
            Press::Close => Some(Order::Close),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> Lab {
        Lab::new(42, Difficulty::Gentle, false)
    }

    #[test]
    fn an_experiment_takes_one_to_five_questions() {
        let mut lab = lab();
        assert_eq!(lab.press(Press::Start, 0), None);
        assert!(lab.notice.is_some());
        let all = Question::all();
        for &question in &all[..7] {
            lab.press(Press::Ask(question), 0);
        }
        assert_eq!(lab.asked, all[..MAX_QUESTIONS]);
        lab.press(Press::Ask(all[2]), 0);
        assert_eq!(lab.asked.len(), 4, "a second press takes it back");
        assert_eq!(lab.press(Press::Start, 0), Some(Order::Start));
        assert_eq!(lab.stage, Stage::Living);
    }

    #[test]
    fn every_island_changes_one_rule_and_the_first_changes_none() {
        let mut lab = lab();
        for &question in &Question::all()[..3] {
            lab.press(Press::Ask(question), 0);
        }
        let trials = lab.trials();
        assert_eq!(trials.len(), 4 * DICE as usize);
        let (island, first) = trials[0];
        assert_eq!((island, first.dice), (0, 0));
        assert_eq!(first.options, CampaignOptions::GAME);
        // The islands on the table come first: they are the ones to look at and to land on.
        assert!(trials[..4].iter().all(|(_, trial)| trial.dice == 0));
        assert!(trials[4..].iter().all(|(_, trial)| trial.dice > 0));
        let rules = lab.rules();
        assert!(rules[1..].iter().all(|r| *r != rules[0]));
    }

    #[test]
    fn landing_asks_once_more_when_a_game_is_under_way() {
        let mut lab = Lab::new(1, Difficulty::Gentle, true);
        assert_eq!(lab.press(Press::Land(1), 0), None);
        assert_eq!(
            lab.press(Press::Land(2), 0),
            None,
            "another island asks again"
        );
        assert_eq!(lab.press(Press::Land(2), 0), Some(Order::Land(2)));
        lab.playing = false;
        assert_eq!(lab.press(Press::Land(0), 0), Some(Order::Land(0)));
    }

    #[test]
    fn looking_at_an_island_shows_its_question() {
        let mut lab = lab();
        for &question in &Question::all()[..3] {
            lab.press(Press::Ask(question), 0);
        }
        lab.press(Press::Look(3), 0);
        assert_eq!((lab.looking, lab.shown), (Some(3), 2));
        lab.press(Press::Show(0), 0);
        assert_eq!(lab.looking, Some(1));
        lab.press(Press::Look(1), 0);
        assert_eq!(lab.looking, None);
    }

    #[test]
    fn the_pages_hold_every_question_once() {
        let mut lab = lab();
        let mut seen = Vec::new();
        for _ in 0..Lab::pages() {
            seen.extend(lab.cards());
            lab.press(Press::Page, 0);
        }
        assert_eq!(lab.page, 0);
        assert_eq!(seen, Question::all());
    }
}

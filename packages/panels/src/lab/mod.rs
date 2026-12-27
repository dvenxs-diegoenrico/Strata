//! El laboratorio: de una a cinco preguntas («¿y si no hubiera comercio?»), cada una en su isla,
//! junto a otra isla con las reglas de siempre. Aquí viven las preguntas, el estado de la pantalla
//! y las palabras de los veredictos; el juego hace vivir las islas y las dibuja.
pub mod news;
mod questions;
pub mod verdict;
mod view;

pub use questions::{Question, PRESETS};
pub use verdict::{Level, Verdict};
pub use view::{Director, Speed, View};

use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::lab::trial::{Reading, Trial};

/// An experiment asks at least one question and at most this many.
pub const MAX_QUESTIONS: usize = 5;
/// Islands with each rule set: the one on the table and its repeats with other luck.
pub const DICE: u32 = 4;
/// How long the islands can live, in years.
pub const LENGTHS: [u32; 4] = [10, 25, 50, 100];
/// Question cards on one page.
pub const PAGE: usize = 12;

pub const HEADING: &str = "LABORATORIO";
pub const INTRO: &str = "Elige de 1 a 5 preguntas. Cada una vive en su isla, junto a una isla con las reglas de siempre.";

const LUCK_NOTE: &str = "Cada isla se repite tres veces más con otra suerte: así se sabe cuánto es la regla y cuánto es azar.";

/// How far the experiment got: islands that lived all their years, of the table and repeats.
pub fn progress(done: usize, all: usize, years: u32) -> String {
    if done == all {
        format!("Vivieron las {all} islas")
    } else {
        format!("de {years} · {done} de {all} islas listas")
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
    /// Look at something on the table; a second press goes back to all the islands.
    Look(View),
    /// Whether the camera goes by itself to see the news.
    Follow,
    Pause,
    Speed(Speed),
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
    pub view: View,
    pub follow: bool,
    pub paused: bool,
    pub speed: Speed,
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
            view: View::All,
            follow: true,
            paused: false,
            speed: Speed::Slow,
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
        let mut trials = Vec::with_capacity(rules.len() * DICE as usize);
        for dice in 0..DICE {
            for (island, &options) in rules.iter().enumerate() {
                let question = island.checked_sub(1).map(|at| self.asked[at]);
                let trial = Trial {
                    seed: self.seed,
                    dice,
                    years: self.years,
                    difficulty: question.map_or(self.difficulty, |question| {
                        question.difficulty(self.difficulty)
                    }),
                    options,
                };
                trials.push((island, trial));
            }
        }
        trials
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
            // On an island that is already hard, asking for hardship changes nothing.
            .filter(|q| !q.is_about_hardship() || self.difficulty != Difficulty::Historical)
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
        if self.years == LENGTHS[3] {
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
                self.view = View::All;
                self.paused = false;
                self.speed = Speed::Slow;
                Some(Order::Start)
            }
            Press::Show(at) => {
                self.shown = at.min(self.asked.len().saturating_sub(1));
                // The view goes with the question.
                match self.view {
                    View::One(_) => self.view = View::One(self.shown + 1),
                    View::All => self.view = View::Pair,
                    View::Pair | View::Town(_) => {}
                }
                None
            }
            Press::Look(view) => {
                self.view = if self.view == view { View::All } else { view };
                if let View::One(island @ 1..) = view {
                    self.shown = island - 1;
                }
                None
            }
            Press::Follow => {
                self.follow = !self.follow;
                None
            }
            Press::Pause => {
                self.paused = !self.paused;
                None
            }
            Press::Speed(speed) => {
                self.speed = speed;
                self.paused = false;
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
                self.view = View::All;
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
        for (_, trial) in &trials[1..4] {
            assert_ne!(
                (trial.options, trial.difficulty),
                (first.options, first.difficulty)
            );
        }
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
        lab.press(Press::Look(View::One(3)), 0);
        assert_eq!((lab.view, lab.shown), (View::One(3), 2));
        assert_eq!(lab.on_show(), [3]);
        lab.press(Press::Show(0), 0);
        assert_eq!(lab.view, View::One(1));
        lab.press(Press::Look(View::One(1)), 0);
        assert_eq!(lab.on_show(), [0, 1, 2, 3]);
        lab.press(Press::Show(1), 0);
        assert_eq!(lab.on_show(), [0, 2], "a question shows its two islands");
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

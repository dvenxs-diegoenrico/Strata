//! Las preguntas del laboratorio. Las primeras están escritas; detrás va el resto de las reglas del
//! juego, para apagar o encender cualquiera de ellas.
use strata_sim::campaign::CampaignOptions;
use strata_sim::lab::trial::Measure;
use strata_sim::lab::{Layer, LAYERS};

/// A question that was written by hand.
#[derive(Debug, PartialEq, Eq)]
pub struct Preset {
    /// The rule that changes, by its name in `lab::LAYERS`.
    pub rule: &'static str,
    pub ask: &'static str,
    /// What the change takes away or brings.
    pub note: &'static str,
    /// The island's name on the table.
    pub island: &'static str,
    /// What its verdicts are about. They are fixed before the islands live, so a verdict is never
    /// the luckiest number of many.
    pub measures: [Measure; 3],
}

use Measure::{Epidemics, Hunger, Inequality, Migrants, Population, Riots, Wealth};

pub const PRESETS: [Preset; 12] = [
    Preset {
        rule: "trade",
        ask: "¿Y si no hubiera comercio?",
        note: "Ningún barco lleva grano de un pueblo a otro.",
        island: "Sin comercio",
        measures: [Hunger, Wealth, Riots],
    },
    Preset {
        rule: "diplomacy",
        ask: "¿Y si los pueblos no trataran entre sí?",
        note: "Ni guerras, ni pactos, ni socorro entre pueblos.",
        island: "Sin trato entre pueblos",
        measures: [Population, Hunger, Wealth],
    },
    Preset {
        rule: "epidemics",
        ask: "¿Y si nadie enfermara?",
        note: "No llega ninguna epidemia.",
        island: "Sin epidemias",
        measures: [Population, Hunger, Wealth],
    },
    Preset {
        rule: "letters",
        ask: "¿Y si nadie supiera leer?",
        note: "Sin letras no hay gacetas ni saber escrito.",
        island: "Sin letras",
        measures: [Measure::Thefts, Riots, Population],
    },
    Preset {
        rule: "justice",
        ask: "¿Y si no hubiera justicia?",
        note: "Sin hurtos, guardia, multas ni rumores.",
        island: "Sin justicia",
        measures: [Wealth, Inequality, Riots],
    },
    Preset {
        rule: "state",
        ask: "¿Y si no hubiera gobierno?",
        note: "Sin gravámenes, obras, leyes, motines ni guerras.",
        island: "Sin gobierno",
        measures: [Hunger, Inequality, Population],
    },
    Preset {
        rule: "posito",
        ask: "¿Y si nadie guardara grano?",
        note: "Los pueblos no tienen pósito para los años malos.",
        island: "Sin pósitos",
        measures: [Hunger, Riots, Population],
    },
    Preset {
        rule: "mint",
        ask: "¿Y si se pudiera acuñar moneda?",
        note: "Un gobierno sin fondos acuña para dar socorro.",
        island: "Con acuñación",
        measures: [Wealth, Riots, Hunger],
    },
    Preset {
        rule: "climate",
        ask: "¿Y si no hubiera rachas de años secos?",
        note: "Cada año tiene su tiempo, sin ciclos.",
        island: "Sin rachas secas",
        measures: [Hunger, Population, Riots],
    },
    Preset {
        rule: "ecology",
        ask: "¿Y si el monte y el mar no se agotaran?",
        note: "La pesca y la leña no se gastan.",
        island: "Naturaleza sin fin",
        measures: [Population, Hunger, Wealth],
    },
    Preset {
        rule: "charters",
        ask: "¿Y si una aldea pudiera hacerse pueblo?",
        note: "Las aldeas crecidas se separan. Mejor con 100 años.",
        island: "Aldeas que se separan",
        measures: [Population, Hunger, Migrants],
    },
    Preset {
        rule: "careers",
        ask: "¿Y si nadie tuviera oficio?",
        note: "Sin oficios no hay rangos, comercio ni inventos.",
        island: "Sin oficios",
        measures: [Wealth, Epidemics, Population],
    },
];

/// One question: a rule of the game turned the other way round, by its place in `LAYERS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Question(usize);

impl Question {
    /// Every question: the written ones first, then one for each of the other rules.
    pub fn all() -> Vec<Self> {
        let written = PRESETS.iter().filter_map(|preset| {
            LAYERS
                .iter()
                .position(|layer| layer.name == preset.rule)
                .map(Self)
        });
        let rest = (0..LAYERS.len())
            .map(Self)
            .filter(|question| question.preset().is_none());
        written.chain(rest).collect()
    }

    fn layer(&self) -> &'static Layer {
        &LAYERS[self.0]
    }

    fn preset(&self) -> Option<&'static Preset> {
        PRESETS
            .iter()
            .find(|preset| preset.rule == self.layer().name)
    }

    /// The game plays by this rule, so the question takes it away.
    pub fn takes_away(&self) -> bool {
        CampaignOptions::GAME.has(self.layer().name)
    }

    /// The game's rules with this one turned round, and with it the rules that cannot stand
    /// without it (or that it needs).
    pub fn rules(&self) -> CampaignOptions {
        CampaignOptions::GAME
            .with(self.layer().name, !self.takes_away())
            .expect("the name comes from the list of rules")
    }

    /// How many other rules change with this one.
    pub fn dragged(&self) -> usize {
        let (game, now) = (CampaignOptions::GAME, self.rules());
        LAYERS
            .iter()
            .filter(|layer| layer.name != self.layer().name)
            .filter(|layer| game.has(layer.name) != now.has(layer.name))
            .count()
    }

    /// The rule in a few words: its summary up to the first pause.
    fn rule(&self) -> &'static str {
        let summary = self.layer().summary;
        summary
            .split([':', ';', ',', '('])
            .next()
            .unwrap_or(summary)
            .trim_end()
    }

    pub fn ask(&self) -> String {
        match self.preset() {
            Some(preset) => preset.ask.into(),
            None if self.takes_away() => format!("Quitar: {}", lower_first(self.rule())),
            None => format!("Añadir: {}", lower_first(self.rule())),
        }
    }

    pub fn note(&self) -> String {
        let note = match self.preset() {
            Some(preset) => return preset.note.into(),
            None => match self.layer().summary.split_once("; fuera de") {
                Some((summary, _)) => summary,
                None => self.layer().summary,
            },
        };
        match self.dragged() {
            0 => note.into(),
            1 => format!("{note}. Cambia otra regla con ella."),
            n => format!("{note}. Cambian otras {n} reglas con ella."),
        }
    }

    pub fn island(&self) -> &'static str {
        self.preset().map_or(self.rule(), |preset| preset.island)
    }

    pub fn measures(&self) -> [Measure; 3] {
        self.preset()
            .map_or([Population, Hunger, Wealth], |preset| preset.measures)
    }
}

fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_lowercase().chain(letters).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_one_question_for_every_rule() {
        let all = Question::all();
        assert_eq!(all.len(), LAYERS.len());
        let mut places: Vec<usize> = all.iter().map(|q| q.0).collect();
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), LAYERS.len());
        for (question, preset) in all.iter().zip(&PRESETS) {
            assert_eq!(question.ask(), preset.ask);
        }
    }

    #[test]
    fn every_question_changes_its_rule() {
        for question in Question::all() {
            let name = question.layer().name;
            assert_ne!(question.rules().has(name), CampaignOptions::GAME.has(name));
            assert!(!question.ask().is_empty() && !question.note().is_empty());
            let measures = question.measures();
            assert!(measures[0] != measures[1] && measures[1] != measures[2]);
        }
    }

    #[test]
    fn unwritten_questions_say_what_goes_with_them() {
        let unrest = Question::all()
            .into_iter()
            .find(|q| q.layer().name == "unrest")
            .unwrap();
        assert_eq!(unrest.ask(), "Quitar: descontento");
        assert!(unrest.dragged() > 1);
        assert!(unrest.note().contains("otras"));
    }
}

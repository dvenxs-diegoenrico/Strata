//! Las preguntas del laboratorio. Las primeras están escritas y cambian una regla o varias a la
//! vez; están las que de verdad cambian la vida de la isla en 25 y 50 años (medido con cuatro
//! suertes cada una, `docs/PROGRESS.md`). Detrás va cada regla del juego por separado.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::lab::trial::Measure;
use strata_sim::lab::{Layer, LAYERS};

/// A question that was written by hand.
#[derive(Debug, PartialEq, Eq)]
pub struct Preset {
    /// The rules that change, by their names in `lab::LAYERS`.
    pub rules: &'static [&'static str],
    /// The island plays by the hard rules of hunger and harvests.
    pub hard: bool,
    pub ask: &'static str,
    /// What the change takes away or brings.
    pub note: &'static str,
    /// Where on the island it is seen.
    pub watch: &'static str,
    /// The island's name on the table.
    pub island: &'static str,
    /// What its verdicts are about. They are fixed before the islands live, so a verdict is never
    /// the luckiest number of many.
    pub measures: [Measure; 3],
}

use Measure::{Hunger, Inequality, Population, Riots, Thefts, WarDead, Wealth};

pub const PRESETS: [Preset; 11] = [
    Preset {
        rules: &["posito", "aftermath", "largesse", "treasury"],
        hard: false,
        ask: "¿Y si nadie ayudara a nadie?",
        note: "Sin pósitos ni socorro, y la calle se rebela por cada impuesto.",
        watch: "Mira los ayuntamientos: aquí las barricadas no paran.",
        island: "Sin ayuda",
        measures: [Riots, WarDead, Population],
    },
    Preset {
        rules: &[],
        hard: true,
        ask: "¿Y si la vida fuera mucho más dura?",
        note: "Las cosechas dan menos y el hambre mata antes.",
        watch: "Mira los cementerios y las casas que se vacían.",
        island: "Vida dura",
        measures: [Population, Hunger, Riots],
    },
    Preset {
        rules: &["floods", "fire", "volcano", "epidemics", "climate"],
        hard: false,
        ask: "¿Y si no hubiera desastres?",
        note: "Ni crecidas, ni incendios, ni volcán, ni epidemias, ni rachas secas.",
        watch: "Mira cómo crecen los pueblos que nunca se queman.",
        island: "Sin desastres",
        measures: [Population, Hunger, Wealth],
    },
    Preset {
        rules: &["spoilage", "economy", "ecology", "climate"],
        hard: false,
        ask: "¿Y si nunca faltara nada?",
        note: "El grano no se pudre, la cosecha no tiene tope y el mar no se agota.",
        watch: "Mira la fila del pan delante del ayuntamiento: aquí es corta.",
        island: "Abundancia",
        measures: [Hunger, Population, Riots],
    },
    Preset {
        rules: &["traits", "careers"],
        hard: false,
        ask: "¿Y si nadie tuviera oficio?",
        note: "Sin oficios no hay rangos, comercio ni inventos, y todos los pueblos son iguales.",
        watch: "Mira los puertos y los talleres: no hay.",
        island: "Sin oficios",
        measures: [Hunger, Population, Wealth],
    },
    Preset {
        rules: &["trade"],
        hard: false,
        ask: "¿Y si no hubiera comercio?",
        note: "Ningún barco lleva grano de un pueblo a otro.",
        watch: "Mira el mar entre las islas: no sale ningún barco.",
        island: "Sin comercio",
        measures: [Hunger, Population, Wealth],
    },
    Preset {
        rules: &["trade", "diplomacy", "migration"],
        hard: false,
        ask: "¿Y si cada pueblo viviera solo?",
        note: "Ni barcos, ni guerras, ni pactos, ni gente que se muda.",
        watch: "Mira los caminos: nadie pasa de un pueblo a otro.",
        island: "Cada uno solo",
        measures: [Hunger, WarDead, Wealth],
    },
    Preset {
        rules: &["state", "justice"],
        hard: false,
        ask: "¿Y si nadie mandara?",
        note: "Sin gobierno, impuestos, guardia ni leyes.",
        watch: "Mira el centro de cada pueblo: una hoguera en vez del ayuntamiento.",
        island: "Sin gobierno",
        measures: [WarDead, Riots, Hunger],
    },
    Preset {
        rules: &["diplomacy", "rebellion", "unrest"],
        hard: false,
        ask: "¿Y si todos vivieran en paz?",
        note: "Ni guerras, ni rebeliones, ni motines.",
        watch: "Mira las plazas: nunca hay soldados ni barricadas.",
        island: "En paz",
        measures: [WarDead, Population, Hunger],
    },
    Preset {
        rules: &["epidemics"],
        hard: false,
        ask: "¿Y si nadie enfermara?",
        note: "No llega ninguna epidemia.",
        watch: "Mira los pueblos cuando en la otra isla hay hogueras de enfermos.",
        island: "Sin epidemias",
        measures: [Population, Hunger, Wealth],
    },
    Preset {
        rules: &["discoveries"],
        hard: false,
        ask: "¿Y si nadie inventara nada?",
        note: "Sin técnicas, escuelas ni eras nuevas.",
        watch: "Mira las casas: siguen como el primer día.",
        island: "Sin inventos",
        measures: [Thefts, Inequality, Population],
    },
];

/// Rules that did nothing at all in fifty years, whatever the luck.
const SLOW: [&str; 5] = [
    "later_eras",
    "hamlets",
    "charters",
    "districts",
    "empty_hamlets",
];

/// One question: a written one, or a rule of the game turned the other way round. Its number
/// counts the written ones first and then the rules of `LAYERS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Question(usize);

impl Question {
    /// Every question: the written ones first, then one for each rule that none of them changes
    /// alone.
    pub fn all() -> Vec<Self> {
        let alone = |name: &str| PRESETS.iter().any(|preset| preset.rules == [name]);
        (0..PRESETS.len())
            .chain(
                LAYERS
                    .iter()
                    .enumerate()
                    .filter(|(_, layer)| !alone(layer.name))
                    .map(|(at, _)| PRESETS.len() + at),
            )
            .map(Self)
            .collect()
    }

    /// The rule, when the question is about only one that nobody wrote a question for.
    fn layer(&self) -> Option<&'static Layer> {
        self.0.checked_sub(PRESETS.len()).map(|at| &LAYERS[at])
    }

    fn preset(&self) -> Option<&'static Preset> {
        PRESETS.get(self.0)
    }

    /// The rules it turns round, by their names in `LAYERS`.
    pub fn names(&self) -> Vec<&'static str> {
        match (self.preset(), self.layer()) {
            (Some(preset), _) => preset.rules.to_vec(),
            (_, Some(layer)) => vec![layer.name],
            _ => Vec::new(),
        }
    }

    /// Asks for the hard rules, which an island that already has them cannot show.
    pub fn is_about_hardship(&self) -> bool {
        self.preset().is_some_and(|preset| preset.hard)
    }

    pub fn difficulty(&self, usual: Difficulty) -> Difficulty {
        if self.is_about_hardship() {
            Difficulty::Historical
        } else {
            usual
        }
    }

    /// The game's rules with these turned round, and with them the rules that cannot stand
    /// without them (or that they need).
    pub fn rules(&self) -> CampaignOptions {
        self.names()
            .into_iter()
            .fold(CampaignOptions::GAME, |rules, name| {
                rules
                    .with(name, !CampaignOptions::GAME.has(name))
                    .expect("the name comes from the list of rules")
            })
    }

    /// How many other rules change with the ones it names.
    pub fn dragged(&self) -> usize {
        let (game, now, names) = (CampaignOptions::GAME, self.rules(), self.names());
        LAYERS
            .iter()
            .filter(|layer| !names.contains(&layer.name))
            .filter(|layer| game.has(layer.name) != now.has(layer.name))
            .count()
    }

    /// The rule in a few words: its summary up to the first pause.
    fn rule(&self) -> &'static str {
        let summary = self.layer().map_or("", |layer| layer.summary);
        summary
            .split([':', ';', ',', '('])
            .next()
            .unwrap_or(summary)
            .trim_end()
    }

    pub fn ask(&self) -> String {
        match (self.preset(), self.layer()) {
            (Some(preset), _) => preset.ask.into(),
            (_, Some(layer)) if CampaignOptions::GAME.has(layer.name) => {
                format!("Quitar: {}", lower_first(self.rule()))
            }
            _ => format!("Añadir: {}", lower_first(self.rule())),
        }
    }

    pub fn note(&self) -> String {
        if let Some(preset) = self.preset() {
            return preset.note.into();
        }
        let Some(layer) = self.layer() else {
            return String::new();
        };
        let note = match layer.summary.split_once("; fuera de") {
            Some((summary, _)) => summary,
            None => layer.summary,
        };
        if SLOW.contains(&layer.name) {
            return format!("{note}. En 50 años no se nota.");
        }
        match self.dragged() {
            0 => note.into(),
            1 => format!("{note}. Cambia otra regla con ella."),
            n => format!("{note}. Cambian otras {n} reglas con ella."),
        }
    }

    /// Where to look to see the change.
    pub fn watch(&self) -> &'static str {
        self.preset()
            .map_or("Compara los dos pueblos de cerca.", |preset| preset.watch)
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
    fn every_rule_has_a_question_and_no_two_questions_are_the_same() {
        let all = Question::all();
        for (question, preset) in all.iter().zip(&PRESETS) {
            assert_eq!(question.ask(), preset.ask);
        }
        for layer in LAYERS.iter() {
            assert!(
                all.iter().any(|q| q.names() == [layer.name]),
                "{}",
                layer.name
            );
        }
        for (n, a) in all.iter().enumerate() {
            assert!(all[..n]
                .iter()
                .all(|b| a.ask() != b.ask() || a.names() != b.names()));
        }
    }

    #[test]
    fn every_question_changes_its_rules() {
        for question in Question::all() {
            for name in question.names() {
                assert_ne!(question.rules().has(name), CampaignOptions::GAME.has(name));
            }
            let hard = question.difficulty(Difficulty::Gentle) != Difficulty::Gentle;
            assert!(hard || question.rules() != CampaignOptions::GAME);
            assert!(!question.ask().is_empty() && !question.note().is_empty());
            assert!(!question.watch().is_empty() && !question.island().is_empty());
            let measures = question.measures();
            assert!(measures[0] != measures[1] && measures[1] != measures[2]);
        }
    }

    #[test]
    fn unwritten_questions_say_what_goes_with_them() {
        let find = |name: &str| {
            Question::all()
                .into_iter()
                .find(|q| q.layer().is_some_and(|layer| layer.name == name))
                .unwrap()
        };
        let unrest = find("unrest");
        assert_eq!(unrest.ask(), "Quitar: descontento");
        assert!(unrest.dragged() > 1);
        assert!(unrest.note().contains("otras"));
        assert!(find("charters").note().contains("no se nota"));
    }
}

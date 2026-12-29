//! The words of a card that comes back (`data/people/wordings.json`). They are only read: the choice
//! is a pure function of the person and of how often they were asked before, which their own history
//! tells, so nothing here has dice, state or a flag.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// What the chronicle says of each answer, in the order of its card. The events are written with these
/// words and found again by them.
pub(super) const GAVE: &str = " dio ";
pub(super) const LENT: &str = " prestó ";
pub(super) const REFUSED: &str = " no ayudó a ";
pub(super) const NO_BREAD: &str = ", que no podía pagar el pan";
pub(super) const CARED: &str = " se quedó a cuidar de ";
pub(super) const WENT_ON: &str = " siguió con lo suyo mientras ";
pub(super) const TOLD: &str = " contó en casa que quien se peleó con ";
pub(super) const KEPT_QUIET: &str = " calló cuando le culparon de la pelea de ";
pub(super) const TOOK_IT: &str = " cargó con la culpa de la pelea de ";
pub(super) const ACCEPTED: &str = " aceptó un reto de ";
pub(super) const LAUGHED: &str = " se tomó a risa un reto de ";
pub(super) const DECIDED: &str = " decidió: «";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Wordings {
    note: String,
    pub plea: Wording,
    #[serde(rename = "sickParent")]
    pub sick_parent: Wording,
    pub blamed: Wording,
    pub dare: Wording,
    pub hunger: Wording,
    pub illness: Wording,
}

/// The ways to say one card. The rules bring the first of all.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Wording {
    first: Vec<String>,
    #[serde(default)]
    again: Vec<String>,
    #[serde(default)]
    often: Vec<String>,
    /// The same illness as last time.
    #[serde(default)]
    still: Vec<String>,
    /// How the last one ended, by its answer.
    #[serde(default)]
    pub last: Vec<String>,
    #[serde(default)]
    pub owed: String,
}

pub(super) fn wordings() -> &'static Wordings {
    static WORDINGS: OnceLock<Wordings> = OnceLock::new();
    WORDINGS.get_or_init(|| {
        let text = include_str!("../../../../data/people/wordings.json");
        let words: Wordings = serde_json::from_str(text).expect("Strata card wordings");
        assert!(words.note.len() < 2_000);
        for (card, answers) in [
            (&words.plea, 3),
            (&words.sick_parent, 2),
            (&words.blamed, 3),
            (&words.hunger, 1),
            (&words.illness, 1),
        ] {
            // Two in a row never read alike.
            assert!(card.again.len() > 1 && card.often.len() != 1 && card.still.len() != 1);
            assert_eq!(card.last.len(), answers);
        }
        assert!(words.dare.first.len() > 1 && !words.plea.owed.is_empty());
        assert!(!words.illness.still.is_empty());
        words
    })
}

/// What someone's own history tells of the times they were asked the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Before {
    pub times: usize,
    /// The last answer and its event.
    pub last: Option<(usize, usize)>,
}

impl Wording {
    /// How this card reads today, `usual` being the words of the rules.
    pub(super) fn pick<'a>(&'a self, usual: &'a str, person: usize, before: Before) -> &'a str {
        let turn = person + before.times;
        let list = match before.times {
            0 => &self.first,
            2.. if !self.often.is_empty() => &self.often,
            _ if !self.again.is_empty() => &self.again,
            _ => &self.first,
        };
        // The words of the rules are one more way to say it when the list is the first one.
        if !std::ptr::eq(list, &self.first) {
            return &list[turn % list.len()];
        }
        match turn % (list.len() + 1) {
            0 => usual,
            place => &list[place - 1],
        }
    }

    /// How it reads when it is still the same illness.
    pub(super) fn pick_still(&self, person: usize, before: Before) -> &str {
        &self.still[(person + before.times) % self.still.len()]
    }

    /// How the last one ended, or nothing.
    pub(super) fn ending(&self, before: Before) -> &str {
        before.last.map_or("", |(answer, _)| &self.last[answer])
    }
}

/// How many times, today's included, in words while they are few.
pub(super) fn times(before: Before) -> String {
    const WORDS: [&str; 9] = [
        "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez",
    ];
    let now = before.times + 1;
    now.checked_sub(2)
        .and_then(|place| WORDS.get(place))
        .map_or_else(|| now.to_string(), |word| (*word).to_owned())
}

/// Puts each word in its place. A text without its last sentence leaves no gap behind.
pub(super) fn fill(text: &str, words: &[(&str, String)]) -> String {
    let full = words
        .iter()
        .fold(text.to_owned(), |text, (key, word)| text.replace(key, word));
    full.replace("  ", " ").trim_end().to_owned()
}

impl Campaign {
    /// The choices of this person that `answer` recognises, with whom each was about.
    fn asked_before(&self, person: usize, answer: impl Fn(&Event) -> Option<usize>) -> Before {
        let mut before = Before::default();
        for &id in &self.lives[person].history {
            let event = &self.events[id];
            if event.kind != EventKind::Choice || event.actors.first() != Some(&person) {
                continue;
            }
            if let Some(answer) = answer(event) {
                before.times += 1;
                before.last = Some((answer, id));
            }
        }
        before
    }

    /// Of a moment, by the words of its answers; about `other`, or about anyone.
    pub(super) fn answered_before(
        &self,
        person: usize,
        other: Option<usize>,
        answers: &[&str],
    ) -> Before {
        self.asked_before(person, |event| {
            let same = other.is_none_or(|other| event.actors.get(1) == Some(&other));
            let said = |words: &&str| event.text.contains(*words);
            same.then(|| answers.iter().position(said))?
        })
    }

    pub(super) fn pleas_before(&self, person: usize, asker: usize) -> Before {
        self.asked_before(person, |event| {
            let same = event.actors.get(1) == Some(&asker) && event.text.contains(NO_BREAD);
            let said = |words: &&str| event.text.contains(*words);
            same.then(|| [GAVE, LENT, REFUSED].iter().position(said))?
        })
    }

    /// Of a decision card, by the labels of its options.
    pub(super) fn chosen_before(&self, person: usize, labels: &[&str]) -> Before {
        self.asked_before(person, |event| {
            let (_, chosen) = event.text.split_once(DECIDED)?;
            let chosen = chosen.strip_suffix("».")?;
            labels.iter().position(|label| *label == chosen)
        })
    }
}

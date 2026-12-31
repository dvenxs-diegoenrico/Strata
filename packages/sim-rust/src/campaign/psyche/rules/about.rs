//! The words for what a feeling is about (`view.about` in the data).
use super::sight::{has, not_empty};
use crate::campaign::EventKind;
use serde::Deserialize;
use std::collections::BTreeMap;

/// What a feeling is about, by the kind of event behind it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct About {
    /// For whoever is in the event, and for everyone when there is no `other`.
    pub(in super::super) own: String,
    pub(in super::super) other: Option<String>,
    /// For any feeling but grief, when grief says it otherwise.
    pub(in super::super) fact: Option<String>,
    /// For whoever blames themselves.
    pub(in super::super) fault: Option<String>,
    /// What everyone but the first of its people remembers, when the chronicle says more than they
    /// know.
    pub(in super::super) unseen: Option<String>,
    /// The same for a child's case (`Campaign::may_know`), where `unseen` is only for the home robbed.
    pub(in super::super) unseen_case: Option<UnseenCase>,
    /// For whoever is in the event and it did not happen to: the robbed, of the thief's sentence.
    pub(in super::super) wronged: Option<String>,
    /// By tone (`Psyche::tones`), when what the event was changes the words: a post lost is not one
    /// won.
    #[serde(default)]
    pub(in super::super) tones: BTreeMap<i8, Toned>,
    /// When it came to nothing.
    pub(in super::super) foiled: Option<Foiled>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct UnseenCase {
    /// The theft, for whoever does not live in the home robbed.
    pub(in super::super) elsewhere: String,
    /// What came of it, which is no other robbery: for the home robbed, and for anybody else.
    pub(in super::super) step: String,
    pub(in super::super) step_elsewhere: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Toned {
    pub(in super::super) own: String,
    pub(in super::super) other: String,
    /// For whoever is in the event and it befell somebody else: the brother who stays with whoever
    /// wants to live alone.
    pub(in super::super) wronged: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Foiled {
    pub(in super::super) own: String,
    /// For whoever blames themselves.
    pub(in super::super) fault: String,
}

impl About {
    /// Whom the words name, to whoever is in the event and to everyone else: what happens to someone
    /// is said with their name, but for whoever a theft hides.
    pub(super) fn check(&self, field: &str, kind: EventKind) -> Result<(), String> {
        use EventKind::{Birth, Bond, Career, Death, Hunger, Illness, Justice, Marriage};
        const ONE: &[&str] = &["{nombre}"];
        const LAST: &[&str] = &["{otro}"];
        let (own, other): (&[&str], &[&str]) = match kind {
            Death => (ONE, ONE),
            Birth => (LAST, LAST),
            Marriage | Bond => (ONE, &["{nombre}", "{otro}"]),
            Hunger | Illness | EventKind::Recovery | Justice | Career => (&[], ONE),
            EventKind::Rumor => (&[], LAST),
            EventKind::Default => (&[], ONE),
            _ => (&[], &[]),
        };
        // Money can be owed to a treasury or a bank, which are nobody.
        if let Some(words) = &self.wronged {
            not_empty(&format!("{field}.wronged"), words)?;
        }
        // Without them a page would say who it was.
        if kind == EventKind::Crime && (self.unseen.is_none() || self.unseen_case.is_none()) {
            return Err(format!("{field}: unseen and unseenCase are needed"));
        }
        if let Some(case) = &self.unseen_case {
            for words in [&case.elsewhere, &case.step, &case.step_elsewhere] {
                not_empty(&format!("{field}.unseenCase"), words)?;
            }
        }
        let fault: &[&str] = if kind == EventKind::Default { &[] } else { ONE };
        let foiled = self.foiled.as_ref().map(|foiled| &foiled.fault);
        // A day of remembrance says what it is for, in one form or the other.
        for (tone, words) in self.tones.iter().filter(|_| kind == EventKind::Remembrance) {
            if ![&words.own, &words.other]
                .iter()
                .all(|said| said.contains("calamidad}"))
            {
                return Err(format!("{field}.tones.{tone}: {{calamidad}} missing"));
            }
        }
        for (tone, words) in &self.tones {
            // Whoever a falling-out is with is named as the one it is against.
            has(&format!("{field}.tones.{tone}.other"), &words.other, other)?;
            if let Some(words) = &words.wronged {
                not_empty(&format!("{field}.tones.{tone}.wronged"), words)?;
            }
        }
        for (name, words, gaps) in [
            ("own", Some(&self.own), own),
            ("other", self.other.as_ref(), other),
            ("fact", self.fact.as_ref(), ONE),
            ("fault", self.fault.as_ref(), fault),
            ("foiled.fault", foiled, ONE),
        ] {
            if let Some(words) = words {
                has(&format!("{field}.{name}"), words, gaps)?;
            }
        }
        Ok(())
    }
}

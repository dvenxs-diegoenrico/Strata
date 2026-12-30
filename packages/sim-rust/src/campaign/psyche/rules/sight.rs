//! What the page of a mind shows, and in what words (`view` in the data).
use super::super::crises::Crisis;
use super::super::stress::{Coping, MOST};
use super::super::ties::Tie;
use super::super::{Disposition, Feeling};
use super::appraisals::{candidates, event_kind, feeling, Candidate, Entry};
use super::by_key;
use super::strain::{level, Level};
use crate::campaign::EventKind;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawSight {
    feel_from: u8,
    most: usize,
    load: [u16; 2],
    trait_from: u8,
    change_from: u8,
    pull_from: u8,
    remember_from: u32,
    character_from: u32,
    built_from: u8,
    reworded: Vec<(String, String)>,
    pulls: Vec<[String; 2]>,
    strengths: Vec<(u8, String)>,
    loads: [String; 3],
    coping: BTreeMap<String, String>,
    crises: BTreeMap<String, String>,
    weighs: BTreeMap<String, String>,
    traits: BTreeMap<String, RawTrait>,
    blamed: BTreeMap<String, BTreeMap<String, String>>,
    ties: BTreeMap<String, [String; 2]>,
    about: BTreeMap<String, About>,
    lines: Map<String, Value>,
    gone: Map<String, Value>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawTrait {
    high: [String; 2],
    low: [String; 2],
}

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

/// The lines of the page, with their gaps, and the words that go in them. What a line says before
/// its gap is the name of that part of the page (`MindPart::name`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Lines {
    pub(in super::super) now: String,
    pub(in super::super) calm: String,
    pub(in super::super) load: String,
    pub(in super::super) coping: String,
    pub(in super::super) character: String,
    pub(in super::super) plain: String,
    /// The character of whoever is too young to have one.
    pub(in super::super) young: String,
    pub(in super::super) change: String,
    /// What brought a change.
    pub(in super::super) since: String,
    /// A mourning: whom it is for in its first year, after one, after more, and once it lifts; and
    /// that they can bear no more and have nobody, of a man and of a woman.
    pub(in super::super) grief: String,
    pub(in super::super) mourns: [String; 3],
    pub(in super::super) lifting: String,
    /// What lifts it when nothing else has.
    pub(in super::super) by_years: String,
    pub(in super::super) worst: [String; 2],
    pub(in super::super) extremes: Extremes,
    pub(in super::super) pull: String,
    pub(in super::super) sides: String,
    pub(in super::super) memory: String,
    /// For what marked them before they could remember.
    pub(in super::super) early: String,
    /// What is remembered, and with its year.
    pub(in super::super) event: String,
    pub(in super::super) recalled: String,
    /// After what is remembered, who did it, when they were dear.
    pub(in super::super) betrayed: String,
    /// The year of a memory; of one that came back; of one that stays for life.
    pub(in super::super) when: String,
    pub(in super::super) again: String,
    /// When it came back to their family, and to a friend.
    pub(in super::super) again_family: String,
    pub(in super::super) again_friend: String,
    pub(in super::super) for_life: String,
    /// Of a great feeling with nothing they remember behind it.
    pub(in super::super) built: String,
    /// A feeling towards someone, or a change, and the reason.
    pub(in super::super) why: String,
    /// Beside a crisis, what weighed on them; and two things together.
    pub(in super::super) lately: String,
    pub(in super::super) and: String,
    /// How whoever rules is said, and whoever ruled then, when it is somebody else.
    pub(in super::super) former: [String; 2],
}

/// What a mourning has come to: with nobody to blame and with somebody, and the other two.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Extremes {
    pub(in super::super) blame: String,
    pub(in super::super) guilty: String,
    pub(in super::super) toil: String,
    pub(in super::super) shut: String,
}

#[derive(Debug)]
pub(in super::super) struct Sight {
    /// The least level of a feeling that is shown, and how many are.
    pub(in super::super) feel_from: u8,
    pub(in super::super) most: usize,
    /// The stress from which the load is middling, and high.
    pub(in super::super) load: [u16; 2],
    /// How far from ordinary a disposition is named, and how far from birth it has changed.
    pub(in super::super) trait_from: u8,
    pub(in super::super) change_from: u8,
    /// The least of both sides of a pair that pulls someone apart.
    pub(in super::super) pull_from: u8,
    /// The age from which people remember.
    pub(in super::super) remember_from: u32,
    /// The age from which there is a character to speak of.
    pub(in super::super) character_from: u32,
    /// The level from which a feeling is never left without words.
    pub(in super::super) built_from: u8,
    /// What the chronicle says and how someone remembers it instead, in order.
    pub(in super::super) reworded: Vec<(String, String)>,
    pub(in super::super) pulls: Vec<[Level; 2]>,
    /// (from this level, the word), rising from 0.
    pub(in super::super) strengths: Vec<(u8, String)>,
    /// By `Load`, `Coping` and `Crisis`.
    pub(in super::super) loads: [String; 3],
    pub(in super::super) coping: [String; Coping::ALL.len()],
    pub(in super::super) crises: [String; Crisis::ALL.len()],
    /// By feeling, what weighs on someone: «el duelo».
    pub(in super::super) weighs: [String; 10],
    /// By disposition: [low, high], each [of a man, of a woman].
    pub(in super::super) traits: [[[String; 2]; 2]; 12],
    /// By feeling, whom it is about when someone is answerable.
    pub(in super::super) blamed: [Vec<(Candidate, String)>; 10],
    /// By `Tie`, what somebody dear was, of a man and of a woman.
    pub(in super::super) ties: [[String; 2]; Tie::ALL.len()],
    pub(in super::super) about: Vec<(EventKind, About)>,
    pub(in super::super) lines: Lines,
    /// The lines of whoever has died, who no longer does any of it.
    pub(in super::super) gone: Lines,
}

impl Sight {
    pub(in super::super) fn lines(&self, alive: bool) -> &Lines {
        if alive {
            &self.lines
        } else {
            &self.gone
        }
    }
}

pub(super) fn sight(raw: RawSight, appraisals: &[Entry]) -> Result<Sight, String> {
    if raw.load[0] > raw.load[1] || raw.load[1] > MOST {
        return Err("view.load: two levels of stress, rising".into());
    }
    if raw.strengths.first().is_none_or(|(from, _)| *from != 0)
        || raw.strengths.windows(2).any(|pair| pair[0].0 >= pair[1].0)
    {
        return Err("view.strengths: levels must rise from 0".into());
    }
    if raw.reworded.iter().any(|(from, _)| from.is_empty()) {
        return Err("view.reworded: nothing to reword".into());
    }
    let side = |name: &String| {
        level(name).ok_or(format!(
            "view.pulls: {name} is neither a disposition nor a feeling"
        ))
    };
    let pulls = raw.pulls.iter();
    let pulls = pulls.map(|[one, other]| Ok([side(one)?, side(other)?]));
    let mut blamed = [const { Vec::new() }; 10];
    for (name, row) in raw.blamed {
        let whom = &mut blamed[feeling("view.blamed", &name)? as usize];
        for (who, words) in row {
            let who = candidates(&format!("view.blamed.{name}"), &[who])?;
            if who[0] == Candidate::Person {
                let field = format!("view.blamed.{name}.person");
                has(&field, &words, &["{nombre}"])?;
                // Why is said after a name, never inside its words (`Campaign::about`).
                if words.contains("{motivo}") {
                    return Err(format!("{field}: {{motivo}} has no place here"));
                }
            }
            whom.push((who[0], words));
        }
    }
    let about = raw.about.into_iter().map(|(name, about)| {
        let kind = event_kind(&name).ok_or(format!("view.about.{name}: no such kind of event"))?;
        let field = format!("view.about.{name}");
        about.check(&field, kind)?;
        let told = |tone: i8| {
            let mut entries = appraisals.iter();
            entries.any(|entry| (entry.kind, entry.tone) == (kind, tone))
        };
        if let Some(tone) = about.tones.keys().find(|&&tone| !told(tone)) {
            return Err(format!(
                "{field}.tones.{tone}: nothing is told in that tone"
            ));
        }
        Ok((kind, about))
    });
    let about = about.collect::<Result<Vec<_>, String>>()?;
    // Whatever can be felt can be asked about.
    let mut felt = appraisals
        .iter()
        .filter(|entry| entry.reach.iter().flatten().any(|to| to.blow.is_some()));
    if let Some(entry) = felt.find(|entry| about.iter().all(|(kind, _)| *kind != entry.kind)) {
        return Err(format!("view.about.{:?}: missing", entry.kind));
    }
    // The dead have the lines of the living, but for those that say it otherwise.
    let mut gone = raw.lines.clone();
    gone.extend(raw.gone);
    let dispositions = Disposition::ALL.map(Disposition::key);
    Ok(Sight {
        feel_from: raw.feel_from,
        most: raw.most,
        load: raw.load,
        trait_from: raw.trait_from,
        change_from: raw.change_from,
        pull_from: raw.pull_from,
        remember_from: raw.remember_from,
        character_from: raw.character_from,
        built_from: raw.built_from,
        reworded: raw.reworded,
        pulls: pulls.collect::<Result<_, String>>()?,
        strengths: raw.strengths,
        loads: raw.loads,
        coping: by_key("view.coping", &Coping::ALL.map(Coping::key), raw.coping)?,
        crises: by_key("view.crises", &Crisis::ALL.map(Crisis::key), raw.crises)?,
        weighs: by_key("view.weighs", &Feeling::ALL.map(Feeling::key), raw.weighs)?,
        traits: by_key("view.traits", &dispositions, raw.traits)?
            .map(|words| [words.low, words.high]),
        blamed,
        ties: by_key("view.ties", &Tie::ALL.map(Tie::key), raw.ties)?,
        about,
        lines: Lines::read("lines", raw.lines)?,
        gone: Lines::read("gone", gone)?,
    })
}

/// Refuses words without one of their gaps: what goes there would not be said.
fn has(field: &str, words: &str, gaps: &[&str]) -> Result<(), String> {
    match gaps.iter().find(|gap| !words.contains(**gap)) {
        Some(gap) => Err(format!("{field}: {gap} missing")),
        None => Ok(()),
    }
}

fn not_empty(field: &str, words: &str) -> Result<(), String> {
    if words.trim().is_empty() {
        return Err(format!("{field}: empty"));
    }
    Ok(())
}

impl Lines {
    fn read(field: &str, raw: Map<String, Value>) -> Result<Self, String> {
        let lines: Self = serde_json::from_value(Value::Object(raw))
            .map_err(|error| format!("view.{field}: {error}"))?;
        lines.check(field)?;
        Ok(lines)
    }

    fn check(&self, of: &str) -> Result<(), String> {
        not_empty(&format!("view.{of}.built"), &self.built)?;
        not_empty(&format!("view.{of}.byYears"), &self.by_years)?;
        not_empty(&format!("view.{of}.former"), &self.former[0])?;
        for (field, words, gaps) in [
            ("now", &self.now, &["{texto}"][..]),
            ("load", &self.load, &["{texto}"]),
            ("coping", &self.coping, &["{carga}", "{texto}"]),
            ("character", &self.character, &["{texto}"]),
            ("change", &self.change, &["{texto}"]),
            ("since", &self.since, &["{texto}"]),
            ("grief", &self.grief, &["{texto}"]),
            ("mourns", &self.mourns[0], &["{otro}"]),
            ("mourns", &self.mourns[1], &["{otro}"]),
            ("mourns", &self.mourns[2], &["{otro}", "{n}"]),
            ("lifting", &self.lifting, &["{otro}"]),
            ("extremes.blame", &self.extremes.blame, &["{otro}"]),
            (
                "extremes.guilty",
                &self.extremes.guilty,
                &["{culpable}", "{otro}"],
            ),
            ("extremes.toil", &self.extremes.toil, &[]),
            ("extremes.shut", &self.extremes.shut, &[]),
            ("pull", &self.pull, &["{texto}"]),
            ("sides", &self.sides, &["{uno}", "{otro}", "{gana}"]),
            ("memory", &self.memory, &["{texto}"]),
            ("early", &self.early, &["{texto}"]),
            ("event", &self.event, &["{suceso}"]),
            ("recalled", &self.recalled, &["{texto}", "{cuando}"]),
            ("betrayed", &self.betrayed, &["{nombre}", "{lazo}"]),
            ("when", &self.when, &["{año}"]),
            ("again", &self.again, &["{cuando}", "{luego}"]),
            ("againFamily", &self.again_family, &["{cuando}", "{luego}"]),
            ("againFriend", &self.again_friend, &["{cuando}", "{luego}"]),
            ("forLife", &self.for_life, &["{cuando}"]),
            ("why", &self.why, &["{texto}", "{motivo}"]),
            ("lately", &self.lately, &["{texto}"]),
            ("and", &self.and, &["{uno}", "{otro}"]),
        ] {
            has(&format!("view.{of}.{field}"), words, gaps)?;
        }
        Ok(())
    }
}

impl About {
    /// Whom the words name, to whoever is in the event and to everyone else: what happens to someone
    /// is said with their name, but for whoever a theft hides.
    fn check(&self, field: &str, kind: EventKind) -> Result<(), String> {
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

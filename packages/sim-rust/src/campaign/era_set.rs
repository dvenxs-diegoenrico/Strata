//! The set of era rule bundles (DESIGN §9.4, eras as labels that change the rules): one bundle per
//! era, merged into one `EraRules` whose laws, events and modifiers carry the index of their era.
//! The layer offers an item only once the island has reached its era (`Campaign::era_index`), so
//! the rules follow the discovery layer; laws already passed stay in force if the era falls back.
//!
//! The save's era fingerprint stays the first bundle's: a game without discoveries never leaves
//! the first era, so later bundles cannot act on it, and a change to any bundle file still shows
//! on load through the rules fingerprint of save layout 2 (`rule_files`).
use super::discoveries::era_ids;
use super::era_rules::{compile, Condition, EraRules, MAX_LAWS};

/// Every embedded bundle; `rule_files.rs` lists them too.
pub(super) const EMBEDDED: [&str; 7] = [
    include_str!("../../../../data/era_rules/origins-frontier.json"),
    include_str!("../../../../data/era_rules/agrarian-civic.json"),
    include_str!("../../../../data/era_rules/mercantile-industrial.json"),
    include_str!("../../../../data/era_rules/grid-broadcast.json"),
    include_str!("../../../../data/era_rules/internet-network.json"),
    include_str!("../../../../data/era_rules/automated-bio.json"),
    include_str!("../../../../data/era_rules/strata-horizon.json"),
];

/// Earlier texts of the first era's bundle, oldest first. A save records the fingerprint of the
/// first bundle it was played with; one made under an older text replays with that text, so it
/// rebuilds the world it saved (CLAUDE.md rule 6). New games always use `EMBEDDED`.
pub(super) const ARCHIVE: [&str; 1] = [include_str!(
    "../../../../data/era_rules/archive/origins-frontier.v1.json"
)];

/// The set a save with this era fingerprint was played under: today's, or one whose first bundle
/// is an archived text. `None` if no embedded or archived text has that fingerprint.
pub(super) fn set_for(fingerprint: u32) -> Option<EraRules> {
    let first = std::iter::once(EMBEDDED[0])
        .chain(ARCHIVE)
        .find(|text| compile(text).is_ok_and(|r| r.fingerprint == fingerprint))?;
    let mut texts = vec![first];
    texts.extend_from_slice(&EMBEDDED[1..]);
    compile_set(&texts).ok()
}

/// Compiles bundles into one set, ordered by era. The first era must have a bundle.
pub fn compile_set(texts: &[&str]) -> Result<EraRules, String> {
    let eras = era_ids();
    let mut bundles = Vec::new();
    for text in texts {
        let rules = compile(text)?;
        let era = eras
            .iter()
            .position(|&e| e == rules.era_id)
            .ok_or_else(|| format!("era bundle: unknown era {}", rules.era_id))?;
        if bundles.iter().any(|(e, _)| *e == era) {
            return Err(format!("era bundle: two bundles for {}", rules.era_id));
        }
        bundles.push((era, rules));
    }
    bundles.sort_by_key(|(era, _)| *era);
    let mut iter = bundles.into_iter();
    let Some((0, mut set)) = iter.next() else {
        return Err(format!("era bundle: the set must start with {}", eras[0]));
    };
    for (era, bundle) in iter {
        let offset = set.laws.len();
        if offset + bundle.laws.len() > MAX_LAWS {
            return Err(format!("era bundles: at most {MAX_LAWS} laws in all"));
        }
        let shift = |list: &mut Vec<Condition>| {
            for c in list.iter_mut() {
                if let Condition::Law(i, known) = *c {
                    *c = Condition::Law(i + offset, known);
                }
            }
        };
        for mut law in bundle.laws {
            shift(&mut law.conditions);
            law.excludes <<= offset;
            law.era = era;
            set.laws.push(law);
        }
        for mut event in bundle.events {
            shift(&mut event.trigger);
            event.era = era;
            set.events.push(event);
        }
        for mut modifier in bundle.modifiers {
            shift(&mut modifier.requires);
            modifier.era = era;
            set.modifiers.push(modifier);
        }
    }
    let mut ids: Vec<&str> = set.laws.iter().map(|l| l.id.as_str()).collect();
    ids.extend(set.events.iter().map(|e| e.id.as_str()));
    ids.extend(set.modifiers.iter().map(|m| m.id.as_str()));
    ids.sort_unstable();
    if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
        return Err(format!("era bundles: {} is defined twice", w[0]));
    }
    Ok(set)
}

/// The embedded set with `candidate` in place of the bundle for its era (or added, if none).
pub fn compile_with(candidate: &str) -> Result<EraRules, String> {
    let era = compile(candidate)?.era_id;
    let mut texts: Vec<&str> = EMBEDDED
        .iter()
        .copied()
        .filter(|t| compile(t).map_or(true, |r| r.era_id != era))
        .collect();
    texts.push(candidate);
    compile_set(&texts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_set_follows_the_era_order_and_keeps_the_first_fingerprint() {
        let set = compile_set(&EMBEDDED).unwrap();
        let first = compile(EMBEDDED[0]).unwrap();
        assert_eq!(set.era_id, first.era_id);
        assert_eq!(
            set.fingerprint, first.fingerprint,
            "saves keep the first bundle's"
        );
        // Each bundle's laws come in era order and carry the index of their bundle's era.
        let mut start = 0;
        for text in EMBEDDED {
            let bundle = compile(text).unwrap();
            let era = era_ids().iter().position(|&e| e == bundle.era_id).unwrap();
            let laws = &set.laws[start..start + bundle.laws.len()];
            assert!(laws.iter().all(|l| l.era == era), "{}", bundle.era_id);
            let events = set.events.iter().filter(|e| e.era == era).count();
            assert_eq!(events, bundle.events.len(), "{}", bundle.era_id);
            start += bundle.laws.len();
        }
        assert_eq!(start, set.laws.len());
        // The same set whatever order the files come in.
        let mut texts = EMBEDDED;
        texts.reverse();
        let reversed = compile_set(&texts).unwrap();
        let ids = |r: &EraRules| r.laws.iter().map(|l| l.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&set), ids(&reversed));
    }

    #[test]
    fn laws_of_a_later_bundle_keep_their_own_exclusions() {
        let set = compile_set(&EMBEDDED).unwrap();
        let at = |id: &str| set.laws.iter().position(|l| l.id == id).unwrap();
        let (commons, enclosures) = (at("law_common_fields"), at("law_enclosures"));
        assert_eq!(set.laws[commons].excludes, 1 << enclosures);
        assert_eq!(set.laws[enclosures].excludes, 1 << commons);
        let (council_mill, toll) = (at("law_council_mill"), at("law_mill_toll"));
        assert_eq!(set.laws[council_mill].excludes, 1 << toll);
        assert_eq!(set.laws[toll].excludes, 1 << council_mill);
    }

    #[test]
    fn a_broken_set_is_refused() {
        assert!(compile_set(&[EMBEDDED[1]]).is_err(), "no first-era bundle");
        assert!(
            compile_set(&[EMBEDDED[0], EMBEDDED[0]]).is_err(),
            "two for one era"
        );
        let unknown = EMBEDDED[1].replacen("\"agrarian-civic\"", "\"bronze-age\"", 1);
        assert!(compile_set(&[EMBEDDED[0], &unknown]).is_err());
        let twice = EMBEDDED[1].replacen("law_weekly_market", "law_night_watch", 1);
        assert!(
            compile_set(&[EMBEDDED[0], &twice]).is_err(),
            "an id defined twice"
        );
    }

    #[test]
    fn a_candidate_takes_the_place_of_its_era() {
        let candidate = EMBEDDED[1].replacen("Mercado semanal", "Feria semanal", 1);
        let set = compile_with(&candidate).unwrap();
        assert!(set.laws.iter().any(|l| l.name == "Feria semanal"));
        assert!(!set.laws.iter().any(|l| l.name == "Mercado semanal"));
        assert_eq!(set.laws.len(), compile_set(&EMBEDDED).unwrap().laws.len());
    }
}

#[cfg(test)]
mod archive_tests {
    use super::*;

    #[test]
    fn an_archived_first_bundle_is_found_by_its_fingerprint() {
        let today = compile_set(&EMBEDDED).unwrap();
        let old = compile(ARCHIVE[0]).unwrap();
        assert_ne!(
            old.fingerprint, today.fingerprint,
            "the archive holds another text"
        );
        let replayed = set_for(old.fingerprint).expect("archived text found");
        assert_eq!(replayed.fingerprint, old.fingerprint);
        assert_eq!(
            replayed.laws.len(),
            today.laws.len(),
            "later eras are today's"
        );
        assert_eq!(
            set_for(today.fingerprint).unwrap().fingerprint,
            today.fingerprint
        );
        let unknown = (0..1 << super::super::era_rules::FINGERPRINT_BITS)
            .find(|f| *f != old.fingerprint && *f != today.fingerprint)
            .unwrap();
        assert!(set_for(unknown).is_none());
    }
}

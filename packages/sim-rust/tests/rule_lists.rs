//! A new rule is one more switch in `CampaignOptions`. Written out whole, a set of rules has to be
//! touched by every new switch, so two branches that each add one clash in every place that lists
//! them all. A set names the rules it turns on and leaves the rest to `CampaignOptions::NONE`.
use std::fs;
use std::path::{Path, PathBuf};

use strata_sim::campaign::CampaignOptions;
use strata_sim::lab::LAYERS;

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("source folder")
        .map(|entry| entry.expect("source entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The sets of rules written in a source text, from the brace to its match, with their line.
fn sets(text: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    for opening in ["CampaignOptions {", ": Self = Self {"] {
        for (at, _) in text.match_indices(opening) {
            let start = at + opening.len();
            let mut depth = 1;
            let end = text[start..]
                .char_indices()
                .find(|(_, c)| {
                    depth += i32::from(*c == '{') - i32::from(*c == '}');
                    depth == 0
                })
                .map_or(text.len(), |(end, _)| start + end);
            let before = text[..at].trim_end();
            if !["impl", "struct", "->"]
                .iter()
                .any(|word| before.ends_with(word))
            {
                found.push((text[..at].lines().count(), &text[start..end]));
            }
        }
    }
    found
}

#[test]
fn a_set_of_rules_names_only_what_it_turns_on() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["packages", "apps", "tools"] {
        rust_files(&root.join(dir), &mut files);
    }
    let mut long = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).expect("source text");
        for (line, body) in sets(&text) {
            // Rules from the start, the middle and the end of the list, whether on or off.
            let whole = ["epidemics", "diet", "credit"].iter().all(|rule| {
                body.lines()
                    .any(|l| l.trim_start().starts_with(&format!("{rule}: ")))
            });
            if whole && !body.contains("..") {
                long.push(format!("{}:{line}", path.display()));
            }
        }
    }
    // `NONE` is the one place that must name every rule.
    long.retain(|place| !place.contains("lab.rs"));
    assert!(
        long.is_empty(),
        "name the rules that are on and end with `..CampaignOptions::NONE` \
         (`node scripts/shorten_rule_lists.mjs` does it): {long:#?}"
    );
}

#[test]
fn none_turns_nothing_on_and_every_rule_can_be_switched_by_name() {
    assert!(CampaignOptions::NONE.names().is_empty());
    assert_eq!(CampaignOptions::NONE, CampaignOptions::default());
    for layer in LAYERS {
        let mut options = CampaignOptions::NONE;
        layer.switch(&mut options, true);
        assert_eq!(options.names(), [layer.name]);
    }
}

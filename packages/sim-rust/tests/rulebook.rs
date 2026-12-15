//! La huella de las reglas (`strata_sim::rulebook`) debe cubrir cada archivo de datos que la
//! simulación incrusta. Un `include_str!` nuevo que no esté en `RULE_FILES` hace fallar esta prueba.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use strata_sim::rulebook::{fingerprint, fingerprint_of, RULE_FILES};

/// Quita los `..` de una ruta sin tocar el disco.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "bin") {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn the_fingerprint_covers_every_embedded_rule_file() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = normalize(&crate_dir.join("../.."));
    let mut files = Vec::new();
    sources(&crate_dir.join("src"), &mut files);
    let mut embedded = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        // What a test module embeds is not a rule of the game.
        let code = text.split("#[cfg(test)]").next().unwrap();
        for piece in code.split("include_str!(").skip(1) {
            let quoted = piece.trim_start().strip_prefix('"').unwrap();
            let relative = &quoted[..quoted.find('"').unwrap()];
            let path = normalize(&file.parent().unwrap().join(relative));
            let path = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            embedded.insert(path);
        }
    }
    let listed: BTreeSet<String> = RULE_FILES
        .iter()
        .map(|(path, _)| path.to_string())
        .collect();
    assert_eq!(
        listed.len(),
        RULE_FILES.len(),
        "archivo repetido en RULE_FILES"
    );
    assert_eq!(
        embedded, listed,
        "RULE_FILES no coincide con los include_str! de la simulación"
    );
}

#[test]
fn the_fingerprint_is_stable_and_ignores_windows_line_endings() {
    assert_eq!(fingerprint(), fingerprint());
    for (path, text) in RULE_FILES {
        assert!(!text.is_empty(), "{path} vacío");
    }
    let unix = [("data/a.json", "{\n  \"x\": 1\n}\n")];
    let windows = [("data/a.json", "{\r\n  \"x\": 1\r\n}\r\n")];
    let edited = [("data/a.json", "{\n  \"x\": 2\n}\n")];
    assert_eq!(fingerprint_of(&unix), fingerprint_of(&windows));
    assert_ne!(fingerprint_of(&unix), fingerprint_of(&edited));
}

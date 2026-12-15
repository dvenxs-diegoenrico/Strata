//! Las partidas de referencia de `tests/fixtures/saves` (una por formato y tipo de partida) deben
//! seguir cargando y rehacerse al mismo mundo. Si esta prueba falla, un cambio alteró partidas ya
//! guardadas: o se conserva la regla vieja detrás de una revisión, o se acepta el cambio a
//! propósito y se reescriben las referencias (ver `src/reference_saves.rs`).

use std::collections::BTreeSet;
use std::path::Path;

use strata_sim::replay;

fn hex([a, b]: [u32; 2]) -> String {
    format!("{a:08x}{b:08x}")
}

#[test]
fn every_reference_save_replays_to_the_world_it_was_saved_in() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves");
    let digests = std::fs::read_to_string(dir.join("digests.txt")).unwrap();
    let mut names = BTreeSet::new();
    for line in digests.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, expected) = line.split_once(' ').unwrap();
        let bytes = std::fs::read(dir.join(format!("{name}.strata"))).unwrap();
        let world =
            replay::restore(&bytes).unwrap_or_else(|error| panic!("{name} ya no carga: {error}"));
        assert_eq!(
            hex(world.state_digest()),
            expected.trim(),
            "{name} se rehízo en otro mundo"
        );
        let again = if name.starts_with("v2_") {
            replay::encode(&world)
        } else {
            replay::encode_v1(&world)
        };
        assert_eq!(again, bytes, "{name} no se vuelve a escribir igual");
        assert!(names.insert(name.to_owned()), "{name} repetida");
    }
    let files: BTreeSet<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".strata").map(str::to_owned)
        })
        .collect();
    assert_eq!(
        files, names,
        "cada partida de referencia necesita su resumen"
    );
    for kind in ["v1_mensual", "v1_juego", "v2_juego", "v2_eras"] {
        assert!(names.contains(kind), "falta la referencia {kind}");
    }
}

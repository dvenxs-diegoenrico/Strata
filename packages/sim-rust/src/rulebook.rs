//! La huella de las reglas: un resumen de todos los datos de `data/` que la simulación incrusta.
//!
//! Un guardado es semilla más órdenes, así que solo se rehace igual con las mismas reglas. El
//! guardado v2 escribe esta huella; al cargar, si el mundo rehecho no coincide con el que se guardó,
//! la huella dice si fue porque cambiaron los datos o por otra causa.
//!
//! La prueba `tests/rulebook.rs` revisa que esta lista tenga cada `include_str!` de la simulación:
//! un archivo de reglas nuevo que falte aquí la hace fallar.

use crate::hash::Hasher;

/// Cada archivo de reglas incrustado, con su ruta desde la raíz del repositorio.
pub const RULE_FILES: &[(&str, &str)] = &[
    (
        "data/era_rules/origins-frontier.json",
        include_str!("../../../data/era_rules/origins-frontier.json"),
    ),
    (
        "data/people/cards.json",
        include_str!("../../../data/people/cards.json"),
    ),
    (
        "data/people/lifecycle.json",
        include_str!("../../../data/people/lifecycle.json"),
    ),
    (
        "data/people/lineage.json",
        include_str!("../../../data/people/lineage.json"),
    ),
    (
        "data/people/medicine.json",
        include_str!("../../../data/people/medicine.json"),
    ),
    (
        "data/people/mortality.json",
        include_str!("../../../data/people/mortality.json"),
    ),
    (
        "data/people/quirks.json",
        include_str!("../../../data/people/quirks.json"),
    ),
    (
        "data/people/verbs.lineage.json",
        include_str!("../../../data/people/verbs.lineage.json"),
    ),
    (
        "data/world/aftermath.json",
        include_str!("../../../data/world/aftermath.json"),
    ),
    (
        "data/world/balance.json",
        include_str!("../../../data/world/balance.json"),
    ),
    (
        "data/world/careers.json",
        include_str!("../../../data/world/careers.json"),
    ),
    (
        "data/world/climates.json",
        include_str!("../../../data/world/climates.json"),
    ),
    (
        "data/world/codes.json",
        include_str!("../../../data/world/codes.json"),
    ),
    (
        "data/world/damage.json",
        include_str!("../../../data/world/damage.json"),
    ),
    (
        "data/world/diplomacy.json",
        include_str!("../../../data/world/diplomacy.json"),
    ),
    (
        "data/world/discoveries.json",
        include_str!("../../../data/world/discoveries.json"),
    ),
    (
        "data/world/economy.json",
        include_str!("../../../data/world/economy.json"),
    ),
    (
        "data/world/epidemics.json",
        include_str!("../../../data/world/epidemics.json"),
    ),
    (
        "data/world/fire.json",
        include_str!("../../../data/world/fire.json"),
    ),
    (
        "data/world/floods.json",
        include_str!("../../../data/world/floods.json"),
    ),
    (
        "data/world/funerals.json",
        include_str!("../../../data/world/funerals.json"),
    ),
    (
        "data/world/geography.json",
        include_str!("../../../data/world/geography.json"),
    ),
    (
        "data/world/laws.json",
        include_str!("../../../data/world/laws.json"),
    ),
    (
        "data/world/migration.json",
        include_str!("../../../data/world/migration.json"),
    ),
    (
        "data/world/polity.json",
        include_str!("../../../data/world/polity.json"),
    ),
    (
        "data/world/rebellion.json",
        include_str!("../../../data/world/rebellion.json"),
    ),
    (
        "data/world/rumors.json",
        include_str!("../../../data/world/rumors.json"),
    ),
    (
        "data/world/settlement.json",
        include_str!("../../../data/world/settlement.json"),
    ),
    (
        "data/world/spoilage.json",
        include_str!("../../../data/world/spoilage.json"),
    ),
    (
        "data/world/state.json",
        include_str!("../../../data/world/state.json"),
    ),
    (
        "data/world/statutes.json",
        include_str!("../../../data/world/statutes.json"),
    ),
    (
        "data/world/terrain.json",
        include_str!("../../../data/world/terrain.json"),
    ),
    (
        "data/world/trade.json",
        include_str!("../../../data/world/trade.json"),
    ),
    (
        "data/world/traits.json",
        include_str!("../../../data/world/traits.json"),
    ),
    (
        "data/world/unrest.json",
        include_str!("../../../data/world/unrest.json"),
    ),
    (
        "data/world/volcano.json",
        include_str!("../../../data/world/volcano.json"),
    ),
    (
        "data/world/world.json",
        include_str!("../../../data/world/world.json"),
    ),
];

/// La huella de todas las reglas incrustadas, en el orden de `RULE_FILES`. Los saltos de línea
/// `\r\n` cuentan como `\n`, para que una copia de Windows dé la misma huella que una de Linux.
pub fn fingerprint() -> [u32; 2] {
    fingerprint_of(RULE_FILES)
}

/// La huella de una lista de archivos de reglas; [`fingerprint`] la usa con `RULE_FILES`.
pub fn fingerprint_of(files: &[(&str, &str)]) -> [u32; 2] {
    let mut hasher = Hasher::default();
    for (path, text) in files {
        hasher.str(path);
        let mut words = 0;
        let mut word = [0_u8; 4];
        let mut filled = 0;
        for &byte in text.as_bytes().iter().filter(|&&byte| byte != b'\r') {
            word[filled] = byte;
            filled += 1;
            if filled == 4 {
                hasher.u32(u32::from_le_bytes(word));
                words += 1;
                filled = 0;
            }
        }
        if filled > 0 {
            word[filled..].fill(0);
            hasher.u32(u32::from_le_bytes(word));
        }
        hasher.u32(words).u32(filled as u32);
    }
    hasher.digest_parts()
}

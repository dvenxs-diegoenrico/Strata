//! Era signifiers (`era_signifiers.json` -> manifest): each of the seven eras names an emblem icon, accent colours and
//! world effects. Every reference is validated against the built assets, palette and flipbooks.

use crate::palette::Palette;
use crate::pyjson::{Ordered, J};
use serde_json::Value;

fn names(v: Option<&Value>) -> Vec<String> {
    v.and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

pub fn era_signifiers(
    eras: &[Ordered<Value>],
    pal: &Palette,
    entries: &[J],
    flipbooks: Option<&J>,
) -> Result<J, String> {
    let find = |id: &str| {
        entries
            .iter()
            .find(|e| e.get("id").map(|i| i.str()) == Some(id))
    };
    let get =
        |e: &Ordered<Value>, k: &str| e.0.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let fb = |k: &str| {
        flipbooks
            .and_then(|f| f.get(k))
            .map(|v| v.str().to_string())
    };
    let (mut errs, mut out) = (vec![], vec![]);
    for (i, e) in eras.iter().enumerate() {
        let index = get(e, "index").and_then(|v| v.as_i64()).unwrap_or(0);
        let icon = get(e, "icon")
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        let (accent, tint, fx) = (
            names(get(e, "accent").as_ref()),
            names(get(e, "building_tint").as_ref()),
            names(get(e, "world_fx").as_ref()),
        );
        if find(&icon).is_none() {
            errs.push(format!("era {index}: unknown icon {icon}"));
        }
        errs.extend(
            accent
                .iter()
                .chain(&tint)
                .filter(|n| !pal.colors.contains_key(*n))
                .map(|n| format!("era {index}: unknown colour {n}")),
        );
        errs.extend(
            fx.iter()
                .filter(|k| fb(k).is_none())
                .map(|k| format!("era {index}: unknown flipbook {k}")),
        );
        if index != i as i64 + 1 {
            errs.push("era indices must be 1..N in order".to_string());
        }
        let mut j = J::Obj(e.0.iter().map(|(k, v)| (k.clone(), J::from(v))).collect());
        if let Some(uv) = find(&icon).and_then(|a| a.get("uv")) {
            j.set("icon_uv", uv.clone());
        }
        let hex: Result<Vec<String>, String> = accent.iter().map(|n| pal.hex_of(n)).collect();
        j.set("accent_hex", J::strs(&hex.unwrap_or_default()));
        j.set(
            "world_fx_ids",
            J::strs(&fx.iter().filter_map(|k| fb(k)).collect::<Vec<_>>()),
        );
        out.push(j);
    }
    errs.dedup();
    if !errs.is_empty() {
        return Err(format!("era_signifiers.json: {}", errs.join("; ")));
    }
    Ok(J::Arr(out))
}

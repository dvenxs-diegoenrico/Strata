//! Named animation sequences (port of `pipeline.annotate_animations`).

use crate::pyjson::J;
use crate::recipes::Recipes;

const WALK_CYCLE: [&str; 4] = ["walking-a", "walking-c", "walking-b", "walking-d"];
const WALK_STRIDE_TILES: f64 = 0.6;
const WALK_SPEED_TILES: f64 = 1.9;

/// `annotate_animations`: fills each entry's `animation` block and returns the named sequences.
pub fn annotate_animations(entries: &mut [J], rc: &Recipes) -> Result<J, String> {
    let mut seqs: Vec<J> = vec![];
    let mut seq = |entries: &mut [J],
                   name: &str,
                   ids: Vec<String>,
                   fps: J,
                   drive: &str,
                   extra: Vec<(&str, J)>| {
        let ids: Vec<String> = ids
            .into_iter()
            .filter(|i| {
                entries
                    .iter()
                    .any(|e| matches!(e.get("id"), Some(J::Str(s)) if s == i))
            })
            .collect();
        if ids.len() < 2 {
            return;
        }
        let mut s = J::Obj(vec![
            ("name".into(), J::s(name)),
            ("frames".into(), J::strs(&ids)),
            ("fps".into(), fps.clone()),
            ("drive".into(), J::s(drive)),
        ]);
        for (k, v) in &extra {
            s.set(k, v.clone());
        }
        seqs.push(s);
        for (k, id) in ids.iter().enumerate() {
            if let Some(e) = entries
                .iter_mut()
                .find(|e| matches!(e.get("id"), Some(J::Str(s)) if s == id))
            {
                let mut a = J::Obj(vec![
                    ("frames".into(), J::Int(ids.len() as i64)),
                    ("fps".into(), fps.clone()),
                    ("sequence".into(), J::s(name)),
                    ("index".into(), J::Int(k as i64)),
                    ("drive".into(), J::s(drive)),
                ]);
                for (k2, v) in &extra {
                    a.set(k2, v.clone());
                }
                e.set("animation", a);
            }
        }
    };
    for an in &rc.tiles.animated {
        let pre = an.base.rsplit_once('_').ok_or("bad base")?.0.to_string();
        let mut ids = vec![an.base.clone()];
        ids.extend((1..=3).map(|k| format!("{pre}_flow-{k}")));
        seq(entries, &an.base, ids, J::Int(an.fps), "time", vec![]);
    }
    let walk_fps = format!("{:.2}", 4.0 * WALK_SPEED_TILES / WALK_STRIDE_TILES)
        .parse::<f64>()
        .unwrap_or(0.0);
    for c in &rc.cast.characters {
        let pre = format!("character_{}_{}_{}-adult", c.culture, c.era, c.id);
        seq(
            entries,
            &format!("{pre}_walk"),
            WALK_CYCLE.iter().map(|s| format!("{pre}_{s}")).collect(),
            J::Float(walk_fps),
            "distance",
            vec![
                ("stride_tiles", J::Float(WALK_STRIDE_TILES)),
                ("speed_tiles", J::Float(WALK_SPEED_TILES)),
                ("rest", J::Str(format!("{pre}_idle"))),
            ],
        );
    }
    for (p, v) in &rc.profs.professions.0 {
        let c = rc
            .cast
            .characters
            .iter()
            .find(|c| c.id == v.showcase)
            .ok_or("showcase")?;
        let pre = format!("profession_{}_{}_{}-{}", c.culture, c.era, p, c.id);
        seq(
            entries,
            &format!("{pre}_work"),
            vec![format!("{pre}_idle"), format!("{pre}_working")],
            J::Int(2),
            "time",
            vec![],
        );
    }
    for ea in &rc.tiles.element_animations {
        let ids: Vec<String> = ea
            .get("sequence")
            .and_then(|s| s.as_array())
            .ok_or("element animation without sequence")?
            .iter()
            .filter_map(|s| s.as_str().map(String::from))
            .collect();
        let name = ids
            .first()
            .and_then(|s| s.rsplit_once('_'))
            .ok_or("empty sequence")?
            .0
            .to_string();
        let fps = J::from(ea.get("fps").ok_or("element animation without fps")?);
        let drive = if ea.get("mode").and_then(|m| m.as_str()) == Some("lifetime") {
            "lifetime"
        } else {
            "time"
        };
        seq(entries, &name, ids, fps, drive, vec![]);
    }
    Ok(J::Arr(seqs))
}

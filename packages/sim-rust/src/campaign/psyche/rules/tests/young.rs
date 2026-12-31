//! The rows of children and the law, which no game looks up without that layer.
use super::super::appraisals::Wears;
use super::*;
use crate::campaign::EventKind;

/// Children and the law brought four rows of `Justice`, which has a place already: habits are counted
/// in the same places without them, so the digest of a game that never looks them up is the same. A
/// row that took a place of its own would change it (`Habits`).
#[test]
fn the_rows_for_the_young_take_no_place() {
    let young = |kind: &str, tone: i64| kind == "Justice" && [-2, -3, -4, 1].contains(&tone);
    let mut data: serde_json::Value = serde_json::from_str(TEXT).unwrap();
    let rows = data["appraisals"].as_array_mut().unwrap();
    let all = rows.len();
    rows.retain(|row| {
        !young(
            row["kind"].as_str().unwrap(),
            row["tone"].as_i64().unwrap_or(0),
        )
    });
    assert_eq!(all - rows.len(), 4);
    let words = data["view"]["about"]["Justice"].as_object_mut().unwrap();
    assert!(words.remove("tones").is_some());
    let places = |rules: &Rules| -> Vec<(EventKind, i8, Wears)> {
        let rows = rules.appraisals.iter();
        rows.map(|row| (row.kind, row.tone, row.wears)).collect()
    };
    let (now, before) = (
        places(&parse(TEXT).unwrap()),
        places(&parse(&data.to_string()).unwrap()),
    );
    let (added, kept): (Vec<_>, Vec<_>) = (now.iter().copied())
        .partition(|&(kind, tone, _)| kind == EventKind::Justice && tone != -1);
    assert_eq!(kept, before);
    let law = before.iter().find(|row| row.0 == EventKind::Justice);
    assert!(added.iter().all(|row| row.2 == law.unwrap().2));
    // Places are given in order, so the last one says how many there are.
    let place = |row: &(EventKind, i8, Wears)| match row.2 {
        Wears::Kind(place) | Wears::Whole(place) => Some(place),
        Wears::Day | Wears::Never => None,
    };
    assert_eq!(now.iter().filter_map(place).max(), Some(44 - 1));
    assert_eq!(MOST_KINDS, 44);
}

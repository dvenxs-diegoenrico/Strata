//! Loves, betrayals and achievements weigh more by weighing more, not by illness weighing less.
use serde_json::Value;

const DATA: &str = include_str!("../../../../../../data/people/psyche.json");
/// What illness, recovery, epidemics, hunger and death were worth at d4afb47f, with the bends and
/// the rules of memory that apply to them.
const BEFORE: &str = include_str!("illness.json");

fn list(value: &Value) -> &Vec<Value> {
    value.as_array().unwrap()
}

#[test]
fn nothing_about_illness_was_lowered() {
    let [data, before]: [Value; 2] = [DATA, BEFORE].map(|text| serde_json::from_str(text).unwrap());
    for entry in list(&before["appraisals"]) {
        let same = |now: &&Value| now["kind"] == entry["kind"] && now["tone"] == entry["tone"];
        let now = list(&data["appraisals"]).iter().find(same).unwrap();
        for (field, value) in entry.as_object().unwrap() {
            if field != "reach" {
                assert_eq!(&now[field], value, "{} {field}", entry["kind"]);
                continue;
            }
            for (role, effect) in value.as_object().unwrap() {
                assert_eq!(&now["reach"][role], effect, "{} {role}", entry["kind"]);
            }
        }
    }
    for row in list(&before["rows"]) {
        assert!(list(&data["bends"]["rows"]).contains(row), "{row}");
    }
    for field in ["proudFrom", "hardenedAfter"] {
        assert_eq!(data["bends"][field], before[field]);
    }
    for field in ["step", "floor"] {
        assert_eq!(data["appraisal"][field], before[field]);
    }
    for (field, value) in before["memory"].as_object().unwrap() {
        assert_eq!(&data["memory"][field], value, "{field}");
    }
    for (feeling, value) in before["fadePerWeek"].as_object().unwrap() {
        assert_eq!(&data["stress"]["fadePerWeek"][feeling], value, "{feeling}");
    }
}

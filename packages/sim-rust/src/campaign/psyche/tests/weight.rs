//! Loves, betrayals and achievements weigh more by weighing more, not by illness weighing less.
use serde_json::Value;

const DATA: &str = include_str!("../../../../../../data/people/psyche.json");
/// What illness, recovery, epidemics, hunger and death were worth at d4afb47f, with the bends and
/// the rules of memory that apply to them.
const BEFORE: &str = r#"{
  "appraisals": [
    {"kind": "Death", "ifCause": {"Hunger": ["ruler", "god", "nobody"], "War": ["ruler", "group"], "Fire": ["god", "ruler", "nobody"], "Flood": ["god", "ruler", "nobody"], "Volcano": ["god", "ruler", "nobody"], "Epidemic": ["god", "ruler", "nobody"]}, "reach": {"household": {"feel": "grief", "amount": 160, "blame": ["nobody", "god"]}, "kin": {"feel": "grief", "amount": 120, "blame": ["nobody", "god"]}, "friend": {"feel": "grief", "amount": 50, "blame": ["nobody", "god"]}, "rival": {"feel": "joy", "amount": 30, "blame": []}, "town": {"feel": "fear", "amount": 3, "blame": ["nobody", "god"]}}},
    {"kind": "Hunger", "reach": {"subject": {"feel": "fear", "amount": 90, "blame": ["ruler", "myself", "god", "nobody"]}, "household": {"feel": "fear", "amount": 60, "blame": ["ruler", "myself", "god", "nobody"]}, "kin": {"feel": "fear", "amount": 20, "blame": ["ruler", "myself", "god", "nobody"]}, "town": {"feel": "fear", "amount": 2, "blame": ["ruler", "myself", "god", "nobody"]}}},
    {"kind": "Illness", "reach": {"subject": {"feel": "fear", "amount": 60, "blame": ["nobody", "god"]}, "household": {"feel": "fear", "amount": 40, "blame": ["nobody", "god"]}, "kin": {"feel": "fear", "amount": 15, "blame": ["nobody", "god"]}}},
    {"kind": "Recovery", "thanks": true, "reach": {"subject": {"feel": "hope", "amount": 70, "blame": ["god", "nobody"]}, "household": {"feel": "hope", "amount": 40, "blame": ["god", "nobody"]}, "kin": {"feel": "hope", "amount": 15, "blame": ["god", "nobody"]}}},
    {"kind": "Epidemic", "tone": -1, "reach": {"town": {"feel": "fear", "amount": 60, "blame": ["god", "ruler", "nobody"]}}}
  ],
  "memory": {"keepFrom": 40, "most": 12, "fadeWeeks": 8, "formativeBefore": 13, "formativeFrom": 100, "againPercent": 50, "woundFrom": 150, "woundPercent": 50, "opinionPer": 8},
  "proudFrom": 160,
  "hardenedAfter": 3,
  "rows": [
    {"feel": ["grief"], "blame": ["nobody"], "bend": {"resilience": 16}},
    {"feel": ["grief", "fear"], "blame": ["god"], "bend": {"devotion": 3}},
    {"feel": ["anger"], "blame": ["god"], "bend": {"doubt": 5, "devotion": -3}},
    {"feel": ["anger"], "blame": ["ruler"], "bend": {"trust": -5, "belonging": -9, "courage": 5}},
    {"feel": ["anger"], "blame": ["person"], "bend": {"trust": -3, "pride": 7, "empathy": -7}},
    {"feel": ["guilt"], "bend": {"selfEsteem": -3, "pride": -6}},
    {"feel": ["fear"], "bend": {"courage": -8}, "hardened": {"courage": 23}},
    {"feel": ["joy", "hope"], "blame": ["god"], "bend": {"doubt": -10}},
    {"kind": "Illness", "bend": {"resilience": -20}},
    {"kind": "Illness", "who": ["subject", "household"], "bend": {"discipline": -9}},
    {"kind": "Recovery", "who": ["subject"], "bend": {"courage": 23}},
    {"kind": "Hunger", "before": 13, "bend": {"trust": -4}},
    {"kind": "Hunger", "who": ["subject", "household"], "before": 13, "bend": {"discipline": 14, "ambition": 8}},
    {"feel": ["grief"], "before": 13, "bend": {"discipline": -6}}
  ],
  "fadePerWeek": {"grief": 3, "fear": 8, "anger": 5, "guilt": 4, "hope": 6},
  "step": 20,
  "floor": 40
}"#;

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

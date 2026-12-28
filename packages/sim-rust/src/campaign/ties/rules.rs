//! The data of the ties (`data/people/ties.json`).
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Rules {
    #[serde(default)]
    note: String,
    /// What someone must think of a person for that person to turn to the next.
    pub enough: i8,
    pub familiar_percent: u32,
    /// Weeks it takes a good opinion to lose a point.
    pub warm_fade_weeks: u32,
    pub friend_opinion: i8,
    pub rival_opinion: i8,
}

pub(in super::super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/people/ties.json"))
                .expect("Strata ties data");
        assert!(rules.familiar_percent <= 100 && rules.warm_fade_weeks > 0);
        assert!(rules.rival_opinion < 0 && rules.friend_opinion <= rules.enough);
        let _ = &rules.note;
        rules
    })
}

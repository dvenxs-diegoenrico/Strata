//! The timings of a day (`data/people/routines.json`). Only read: nothing here is a rule of the game.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rules {
    #[allow(dead_code)]
    note: String,
    pub hours: Hours,
}

/// Minutes of the day.
#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Hours {
    pub wake: u16,
    /// Leaving home after the morning meal.
    pub out: u16,
    /// Back home for the evening meal.
    pub back: u16,
    pub bed: u16,
    /// A walk inside the town.
    pub walk: u16,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/people/routines.json"))
                .expect("Strata routines data");
        let h = rules.hours;
        assert!(h.wake < h.out && h.out + 2 * h.walk < h.back && h.back < h.bed);
        assert!(h.bed < super::DAY_MINUTES);
        rules
    })
}

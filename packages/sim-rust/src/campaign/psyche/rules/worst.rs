//! The rarest end (`mourning.worst` in the data): the limits here are the least that is asked of it.
use super::mourning::both_named;
use crate::calendar::DAYS_PER_WEEK;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawWorst {
    from_age: u32,
    after_days: u32,
    collapses: u8,
    warn_days: u32,
    stays_from: u32,
    good_from: i8,
    load: u32,
    company: RawCompany,
    stayed: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawCompany {
    visits: u32,
    within_days: u32,
}

/// What it takes to reach the rarest end, and what keeps almost everyone from it.
#[derive(Debug)]
pub(in super::super) struct Worst {
    pub(in super::super) from_age: u32,
    pub(in super::super) after: u32,
    pub(in super::super) collapses: u8,
    /// How long their page says it beforehand.
    pub(in super::super) warn_days: u32,
    /// The age from which somebody can stay with them.
    pub(in super::super) stays_from: u32,
    /// Whoever thinks less of them than this does not stay, whatever they are to them.
    pub(in super::super) good_from: i8,
    /// In how many weeks somebody has to have been with them to be enough, and the most days there
    /// can be from one time to the next.
    pub(in super::super) visits: u32,
    pub(in super::super) visits_within: u32,
    /// The percent left of what they carried when somebody stays.
    pub(in super::super) load: u32,
    pub(in super::super) stayed: String,
    pub(in super::super) text: String,
}

pub(super) fn worst(worst: RawWorst) -> Result<Worst, String> {
    both_named("mourning.worst.stayed", &worst.stayed)?;
    if !worst.text.contains("{nombre}") {
        return Err("mourning.worst.text: says nobody's name".into());
    }
    if worst.from_age < 18 || worst.warn_days < 84 || worst.load > 100 {
        return Err(
            "mourning.worst: only adults, twelve weeks beforehand, and a load up to 100".into(),
        );
    }
    let company = &worst.company;
    if company.visits < 2 || company.visits * DAYS_PER_WEEK > worst.warn_days / 2 {
        return Err("mourning.worst.company: more than once, and in half of those weeks".into());
    }
    if company.within_days < DAYS_PER_WEEK {
        return Err("mourning.worst.company: a week at least from one time to the next".into());
    }
    Ok(Worst {
        from_age: worst.from_age,
        after: worst.after_days,
        collapses: worst.collapses,
        warn_days: worst.warn_days,
        visits: worst.company.visits,
        visits_within: worst.company.within_days,
        stays_from: worst.stays_from,
        good_from: worst.good_from,
        load: worst.load,
        stayed: worst.stayed,
        text: worst.text,
    })
}

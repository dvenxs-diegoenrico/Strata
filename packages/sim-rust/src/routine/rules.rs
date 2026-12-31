//! The timings of a day (`data/people/routines.json`). Only read: nothing here is a rule of the game.
use serde::Deserialize;
use std::sync::OnceLock;

use super::DAY_MINUTES;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rules {
    #[allow(dead_code)]
    note: String,
    pub sun: Sun,
    pub frames: Vec<FrameRule>,
    pub hours: Hours,
    pub ages: Ages,
    pub limits: Limits,
    pub walks: Walks,
    #[serde(rename = "lockIn")]
    pub lock_in: Vec<String>,
}

/// Sunrise and sunset by month.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Sun {
    pub rise: [u16; 12],
    pub set: [u16; 12],
}

/// The working day of an era.
#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct FrameRule {
    #[serde(rename = "bySun")]
    pub by_sun: bool,
    pub wake: i32,
    pub start: i32,
    pub end: i32,
    pub bed: i32,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Hours {
    /// The latest bed of a town without electric light, and how long after dark at most.
    #[serde(rename = "latestBed")]
    pub latest_bed: u16,
    #[serde(rename = "darkBed")]
    pub dark_bed: u16,
    /// Length of the morning meal and of supper.
    pub meal: u16,
    pub supper: u16,
    pub midday: [u16; 2],
    #[serde(rename = "hallMidday")]
    pub hall_midday: [u16; 2],
    /// When the bakers light the oven, and from when until when bread is handed over the counter
    /// (the first is counted from waking).
    pub bakers: u16,
    pub bakery: [u16; 2],
    /// When the boats leave, never earlier than this long before sunrise.
    pub boats: u16,
    #[serde(rename = "boatsBeforeDawn")]
    pub boats_before_dawn: u16,
    pub landing: u16,
    pub landed: u16,
    pub school: [u16; 2],
    pub service: u16,
    /// How long before the working day the granary opens, and how long a stallholder takes there.
    #[serde(rename = "granaryEarly")]
    pub granary_early: u16,
    pub stock: u16,
    pub visit: u16,
    pub call: u16,
    pub chat: u16,
    /// The longest anybody comes early to a shut door.
    pub wait: u16,
    /// What a walk takes of its usual time when whoever makes it is late, in percent.
    pub hurry: u16,
    /// The longest a keeper is away from their door for the midday meal: when neither home nor
    /// the plaza is nearer than that, there and back, they eat at their post and it stays open.
    #[serde(rename = "lunchAway")]
    pub lunch_away: u16,
    /// The least and the most somebody out for food stays out at it.
    pub fend: [u16; 2],
    /// How many times that most they may be out when it is the next thing of their day that says
    /// when they are back.
    #[serde(rename = "fendLonger")]
    pub fend_longer: u16,
    /// The least of a stretch of work done before leaving it for food: they did go to work.
    #[serde(rename = "fendWorked")]
    pub fend_worked: u16,
    /// How long after sunset there is still light to see who asks on the plaza.
    #[serde(rename = "fendDusk")]
    pub fend_dusk: u16,
    /// The longest sleep by day that is only a nap, and can be missed.
    #[serde(rename = "napMost")]
    pub nap_most: u16,
    #[serde(rename = "lateWake")]
    pub late_wake: u16,
    pub nap: [u16; 2],
    /// How much earlier than the grown a child and a small child go to bed.
    #[serde(rename = "childBed")]
    pub child_bed: u16,
    #[serde(rename = "smallBed")]
    pub small_bed: u16,
    pub burial: [u16; 2],
    /// When a town gathers on a day it keeps for its dead.
    pub remembrance: [u16; 2],
    /// A stallholder who goes to another town for fish: when they take the road and when they
    /// are back on it at their own town's edge (`fish_road`).
    pub road: [u16; 2],
    pub gathering: [u16; 2],
    pub calling: [u16; 2],
    pub crowd: [u16; 2],
    pub healer: u16,
    /// Where the shifts of a town with engines change: morning, afternoon, night.
    pub shift: [u16; 3],
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Ages {
    pub small: u32,
    pub child: u32,
    pub youth: u32,
    pub grown: u32,
    pub elder: u32,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Limits {
    #[serde(rename = "stallPer")]
    pub stall_per: usize,
    #[serde(rename = "stallMax")]
    pub stall_max: usize,
    #[serde(rename = "gapDays")]
    pub gap_days: u32,
    #[serde(rename = "mournDays")]
    pub mourn_days: u32,
    pub friend: i8,
    pub rival: i8,
    pub callers: usize,
    pub guests: usize,
    pub patients: usize,
    #[serde(rename = "crowdPermille")]
    pub crowd_permille: usize,
    #[serde(rename = "crowdMax")]
    pub crowd_max: usize,
    #[serde(rename = "levyDoors")]
    pub levy_doors: usize,
    #[serde(rename = "fetchAge")]
    pub fetch_age: u32,
}

/// Walks when nobody measured the ground (`Paces`), in minutes.
#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Walks {
    pub plaza: u16,
    #[serde(rename = "homePlaza")]
    pub home_plaza: u16,
    #[serde(rename = "homeHome")]
    pub home_home: u16,
    pub shop: u16,
    pub land: u16,
    pub sea: u16,
    pub hamlet: u16,
    pub away: u16,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/people/routines.json"))
                .expect("Strata routines data");
        assert_eq!(rules.frames.len(), 7, "one working day for each era");
        for month in 0..12 {
            assert!(rules.sun.rise[month] + 480 < rules.sun.set[month]);
            assert!(rules.sun.set[month] + 120 < DAY_MINUTES);
        }
        let h = rules.hours;
        for pair in [
            h.midday,
            h.hall_midday,
            h.bakery,
            h.school,
            h.nap,
            h.burial,
            h.gathering,
            h.calling,
            h.crowd,
            h.remembrance,
            h.road,
        ] {
            assert!(pair[0] < pair[1] && pair[1] < DAY_MINUTES);
        }
        assert!(h.bakers < h.boats && h.landing + h.landed < h.midday[1]);
        assert!((50..=100).contains(&h.hurry));
        assert!(h.remembrance[0] + 30 <= h.remembrance[1]);
        // Out before the other town's boats are in, and back after them.
        assert!(h.road[0] + 60 <= h.landing && h.landing + h.landed + 60 <= h.road[1]);
        assert!(0 < h.fend[0] && h.fend[0] <= h.fend[1] && h.fend[1] < DAY_MINUTES);
        assert!((1..=4).contains(&h.fend_longer) && h.fend[1] * h.fend_longer < DAY_MINUTES);
        assert!(0 < h.fend_worked && h.fend_worked < DAY_MINUTES);
        assert!(h.fend_dusk <= 60 && h.nap[1] - h.nap[0] <= h.nap_most);
        assert!(h.lunch_away < DAY_MINUTES);
        assert!(h.shift[0] < h.shift[1] && h.shift[1] < h.shift[2]);
        assert!(h.shift[2] < DAY_MINUTES);
        let a = rules.ages;
        assert!(a.small < a.child && a.child < a.youth && a.youth <= a.grown && a.grown < a.elder);
        assert!(rules.limits.rival < 0 && rules.limits.friend > 0);
        rules
    })
}

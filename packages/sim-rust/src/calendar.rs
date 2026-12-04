//! Fixed 336-day calendar from the original Strata engine.

pub const HOURS_PER_DAY: u32 = 24;
pub const DAYS_PER_WEEK: u32 = 7;
pub const DAYS_PER_MONTH: u32 = DAYS_PER_WEEK * 4;
pub const MONTHS_PER_YEAR: u32 = 12;
pub const HOURS_PER_WEEK: u32 = HOURS_PER_DAY * DAYS_PER_WEEK;
pub const HOURS_PER_MONTH: u32 = HOURS_PER_DAY * DAYS_PER_MONTH;
pub const HOURS_PER_YEAR: u32 = HOURS_PER_MONTH * MONTHS_PER_YEAR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl Cadence {
    pub const fn begins_at(self, tick: u32) -> bool {
        let period = match self {
            Self::Hour => 1,
            Self::Day => HOURS_PER_DAY,
            Self::Week => HOURS_PER_WEEK,
            Self::Month => HOURS_PER_MONTH,
            Self::Year => HOURS_PER_YEAR,
        };
        tick.is_multiple_of(period)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub year: u32,
    pub month: u32,
    pub day_of_month: u32,
    pub day_of_week: u32,
    pub hour: u32,
    pub day_index: u32,
}

impl Calendar {
    pub const fn at(tick: u32) -> Self {
        let day_index = tick / HOURS_PER_DAY;
        Self {
            year: tick / HOURS_PER_YEAR,
            month: (tick % HOURS_PER_YEAR) / HOURS_PER_MONTH,
            day_of_month: day_index % DAYS_PER_MONTH,
            day_of_week: day_index % DAYS_PER_WEEK,
            hour: tick % HOURS_PER_DAY,
            day_index,
        }
    }

    pub const fn is_agent_day(tick: u32, offset: u8) -> bool {
        Cadence::Day.begins_at(tick) && Self::at(tick).day_of_week == offset as u32
    }
}

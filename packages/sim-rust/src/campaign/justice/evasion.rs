//! Tax evasion: what comes of a levy a home hides, by its own choice or by an answer.
use super::*;

/// What happened to one household's levy this month.
pub(in super::super) enum Filing {
    Honest,
    Hidden,
    Caught {
        fine: u64,
    },
    /// The followed home is asked: its answer files it.
    Asked,
}

impl Filing {
    /// What the home pays of the levy it owes, and the fine.
    pub(in super::super) fn takes(&self, due: u64) -> (u64, u64) {
        match *self {
            Self::Honest => (due, 0),
            Self::Hidden | Self::Asked => (0, 0),
            Self::Caught { fine } => (due, fine),
        }
    }
}

impl Campaign {
    /// Chance, in permille, that a home hiding its levy is found out.
    pub(in super::super) fn evader_catch(&self, town: usize) -> u64 {
        self.treasury_catch(town, self.office_catch(town, self.watch[town]))
    }

    /// What a home would be fined now for hiding this levy.
    pub(in super::super) fn evasion_fine(&self, levy: &Levy) -> u64 {
        let spare = self.homes[levy.home].coins.saturating_sub(levy.due);
        (levy.due * rules().evasion.penalty_multiple).min(spare)
    }

    /// A home hides its levy: found out, it owes a fine too.
    pub(in super::super) fn hide_levy(&mut self, levy: &Levy) -> Filing {
        self.justice_totals.evasions += 1;
        if !levy.noticed {
            self.justice_totals.evaded += levy.due;
            return Filing::Hidden;
        }
        self.justice_totals.evaders_caught += 1;
        let fine = self.evasion_fine(levy);
        self.justice_totals.fines += fine;
        Filing::Caught { fine }
    }
}

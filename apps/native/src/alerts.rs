use strata_sim::{calendar::DAYS_PER_MONTH, demo_world::TOWN_COUNT};

pub use strata_panels::supply::SHORTAGE;
const SUSTAINED: u8 = 3;
const RECOVERED: u8 = 7;

#[derive(Default)]
struct Incident {
    severe: u8,
    recovered: u8,
    active: bool,
    shortage: u32,
}

impl Incident {
    fn update(&mut self, shortage: u32) -> bool {
        self.shortage = shortage;
        if self.active {
            self.recovered = if shortage < 8 { self.recovered + 1 } else { 0 };
            if self.recovered == RECOVERED {
                *self = Self {
                    shortage,
                    ..Self::default()
                };
            }
            return false;
        }
        self.severe = if shortage >= SHORTAGE {
            self.severe + 1
        } else {
            0
        };
        self.active = self.severe == SUSTAINED;
        self.active
    }
}

pub struct Alerts {
    pub auto_pause: bool,
    incidents: [Incident; TOWN_COUNT],
    last_pause: Option<u32>,
    paused_this_wave: bool,
}

impl Default for Alerts {
    fn default() -> Self {
        Self {
            auto_pause: true,
            incidents: Default::default(),
            last_pause: None,
            paused_this_wave: false,
        }
    }
}

impl Alerts {
    pub fn reset(&mut self, shortages: [u32; TOWN_COUNT]) {
        self.last_pause = None;
        self.incidents = shortages.map(|shortage| Incident {
            active: shortage >= SHORTAGE,
            shortage,
            ..Incident::default()
        });
        self.paused_this_wave = self.count() > 0;
    }

    pub fn active(&self, town: usize) -> bool {
        self.incidents[town].active
    }

    pub fn count(&self) -> usize {
        self.incidents
            .iter()
            .filter(|incident| incident.active)
            .count()
    }

    pub fn worst(&self) -> Option<usize> {
        self.incidents
            .iter()
            .enumerate()
            .filter(|(_, incident)| incident.active)
            .max_by_key(|(_, incident)| incident.shortage)
            .map(|(town, _)| town)
    }

    pub fn update(
        &mut self,
        day: u32,
        shortages: [u32; TOWN_COUNT],
        can_pause: bool,
    ) -> Option<usize> {
        let mut new = None;
        for (town, (incident, shortage)) in self.incidents.iter_mut().zip(shortages).enumerate() {
            if incident.update(shortage) {
                new = new.max(Some((shortage, town)));
            }
        }
        if self.count() == 0 {
            self.paused_this_wave = false;
        }
        if can_pause
            && self.auto_pause
            && !self.paused_this_wave
            && self
                .last_pause
                .is_none_or(|last| day.saturating_sub(last) >= DAYS_PER_MONTH)
        {
            if let Some((_, town)) = new {
                self.last_pause = Some(day);
                self.paused_this_wave = true;
                return Some(town);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fluctuating_crisis_does_not_chain_pauses() {
        let mut alerts = Alerts::default();
        assert_eq!(alerts.update(1, [50, 0, 0, 0, 0], true), None);
        assert_eq!(alerts.update(2, [0; 5], true), None);
        for day in 3..5 {
            assert_eq!(alerts.update(day, [30, 0, 0, 0, 0], true), None);
        }
        assert_eq!(alerts.update(5, [30, 40, 0, 0, 0], true), Some(0));
        for day in 6..38 {
            let local = if day % 2 == 0 { 10 } else { 25 };
            let later = if day >= 33 { 40 } else { 0 };
            assert_eq!(alerts.update(day, [local, 40, later, 0, 0], true), None);
            assert!(alerts.active(0));
        }
        assert_eq!(alerts.count(), 3);
        for day in 38..45 {
            assert_eq!(alerts.update(day, [0; 5], true), None);
        }
        assert_eq!(alerts.count(), 0);
        assert_eq!(alerts.update(45, [30; 5], false), None);
        assert_eq!(alerts.update(46, [30; 5], false), None);
        assert_eq!(alerts.update(47, [30; 5], false), None);
        assert_eq!(alerts.count(), 5);
        assert_eq!(alerts.update(48, [30; 5], true), None);
    }
}

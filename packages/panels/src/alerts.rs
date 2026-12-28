//! The warnings over the island: every danger the towns know of, the pressing ones first, so nobody
//! has to open the government panel to learn that a flood is coming. The same dangers as that panel
//! ([`crate::government::dangers`]), worded by the days that are left.
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::government::{dangers, Threat};

/// How many fit under each other; the rest are counted in one line.
pub const ROWS: usize = 4;
/// How long a warning stays once its danger is gone, in real seconds: at full speed a flood is
/// announced and over in less than one.
pub const LINGER: f64 = 5.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    pub town: usize,
    pub threat: Threat,
    pub text: String,
    pub urgent: bool,
}

/// Every danger on the island now: the certain ones first, then those of the followed life's town.
pub fn alerts(world: &World) -> Vec<Alert> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let when = |day: u32, near: bool| match day.saturating_sub(campaign.day()) {
        0 => "hoy".to_owned(),
        1 => "mañana".to_owned(),
        left if near => format!("en unos {left} días"),
        left => format!("en {left} días"),
    };
    let home = campaign.followed().map(|id| world.person(id).town);
    let mut out: Vec<Alert> = (0..world.town_count())
        .flat_map(|town| {
            let found = dangers(campaign, town, when);
            found.into_iter().map(move |danger| Alert {
                town,
                threat: danger.threat,
                text: format!("{} · {}", TOWN_NAMES[town], danger.text),
                urgent: danger.urgent,
            })
        })
        .collect();
    out.sort_by_key(|alert| (!alert.urgent, Some(alert.town) != home));
    out
}

/// A warning on the screen, and whether its danger still stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub alert: Alert,
    pub live: bool,
    until: f64,
}

/// What the player sees: the warnings of today, and those just gone, long enough to be read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub rows: Vec<Row>,
}

impl Board {
    /// Takes in the warnings of today; `now` is real time in seconds.
    pub fn read(&mut self, alerts: Vec<Alert>, now: f64) {
        let same = |a: &Alert, b: &Alert| a.town == b.town && a.threat == b.threat;
        let mut rows: Vec<Row> = alerts
            .into_iter()
            .map(|alert| {
                let since = self.rows.iter().find(|row| same(&row.alert, &alert));
                let until = since.map_or(now + LINGER, |row| row.until);
                Row {
                    alert,
                    live: true,
                    until,
                }
            })
            .collect();
        let gone = std::mem::take(&mut self.rows).into_iter().filter(|row| {
            now < row.until && !rows.iter().any(|kept| same(&kept.alert, &row.alert))
        });
        let gone: Vec<Row> = gone.map(|row| Row { live: false, ..row }).collect();
        rows.extend(gone);
        self.rows = rows;
    }

    /// The rows to draw and how many did not fit.
    pub fn shown(&self) -> (&[Row], usize) {
        let fit = self.rows.len().min(ROWS);
        (&self.rows[..fit], self.rows.len() - fit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::government::watches;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn alert(town: usize, threat: Threat, text: &str) -> Alert {
        Alert {
            town,
            threat,
            text: text.into(),
            urgent: false,
        }
    }

    /// Every day of four decades: what the government panel warns of is on the screen, no more and
    /// no less, the pressing dangers first and each with the days left.
    #[test]
    fn the_screen_warns_of_what_the_government_panel_does() {
        let options = CampaignOptions::GAME;
        let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
        let mut threats = Vec::new();
        for _ in 0..40 * 336 {
            world.advance_day();
            let campaign = world.campaign().unwrap();
            let shown = alerts(&world);
            for town in 0..world.town_count() {
                let panel = watches(campaign, town);
                let screen: Vec<_> = shown.iter().filter(|alert| alert.town == town).collect();
                assert_eq!(panel.len(), screen.len());
                assert_eq!(
                    panel.iter().filter(|(_, urgent)| *urgent).count(),
                    screen.iter().filter(|alert| alert.urgent).count()
                );
            }
            assert!(
                shown
                    .windows(2)
                    .all(|pair| pair[0].urgent >= pair[1].urgent),
                "{shown:?}"
            );
            for alert in shown {
                assert!(alert.text.starts_with(TOWN_NAMES[alert.town]));
                assert!(!alert.text.contains("el día"), "{}", alert.text);
                if !threats.contains(&alert.threat) {
                    threats.push(alert.threat);
                }
            }
        }
        assert_eq!(threats.len(), 4, "a danger never seen: {threats:?}");
    }

    #[test]
    fn a_warning_can_be_read_even_when_its_danger_is_gone_in_a_blink() {
        let flood = alert(0, Threat::Flood, "Puerto · crecida mañana");
        let mut board = Board::default();
        board.read(vec![flood.clone()], 10.0);
        assert!(board.rows[0].live);
        board.read(Vec::new(), 10.1);
        assert_eq!(board.rows.len(), 1);
        assert_eq!(board.rows[0].alert, flood);
        assert!(!board.rows[0].live);
        board.read(Vec::new(), 10.0 + LINGER);
        assert!(board.rows.is_empty());
        // One that was up for longer has been read: it goes with its danger.
        board.read(vec![flood.clone()], 20.0);
        board.read(vec![flood], 40.0);
        board.read(Vec::new(), 40.1);
        assert!(board.rows.is_empty());
    }

    #[test]
    fn a_danger_keeps_one_row_while_its_days_run_out() {
        let mut board = Board::default();
        board.read(vec![alert(1, Threat::Fire, "en 9 días")], 0.0);
        board.read(vec![alert(1, Threat::Fire, "en 8 días")], 0.5);
        assert_eq!(board.rows.len(), 1);
        assert_eq!(board.rows[0].alert.text, "en 8 días");
    }

    #[test]
    fn what_does_not_fit_is_counted() {
        let mut board = Board::default();
        board.read(
            (0..6).map(|town| alert(town, Threat::Fire, "")).collect(),
            0.0,
        );
        let (rows, more) = board.shown();
        assert_eq!((rows.len(), more), (ROWS, 2));
    }
}

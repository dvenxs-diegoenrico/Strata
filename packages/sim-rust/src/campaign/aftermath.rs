//! Aftermath: how a town, and the towns around it, react to a disaster (DESIGN §3.5 and §8).
//! A disaster is never only its own damage. With this layer every blow leaves **grievance** in the
//! town, in proportion to the dead, the houses and fields lost and the grain burnt or drowned
//! (less if the town was defended: dikes, firebreak, evacuation, quarantine). The grievance then
//! spreads through the other layers while it fades by 40 % a month:
//!
//! - **Unrest**: half of it is added to the town's unrest pressure each month (protests, riots).
//! - **Legitimacy**: the ruler loses standing for it, and gains it back for having defended the
//!   town or for relief that arrived.
//! - **Crime**: desperate neighbours steal more while it lasts.
//! - **Flight**: households leave a town with many homes missing or deep grievance (migration).
//! - **Relief**: towns that have a pact with the stricken one send part of their grain.
//! - **Contagion**: ships that dock from a town with an outbreak can carry it to the new port,
//!   unless the port is under quarantine.
//!
//! The layer rolls dice only for contagion (its own stream, `campaign.contagion`), and only when
//! it is on, so earlier games replay exactly as they did.
use super::epidemics::Outbreak;
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    per_death: u32,
    per_home_lost: u32,
    per_field_percent: u32,
    per_grain_day: u32,
    protected_percent: u32,
    pressure_percent: i64,
    fade_percent: u32,
    legitimacy_percent: i64,
    credit_defended: i64,
    credit_relief: i64,
    credit_fade_percent: i64,
    crime_permille_per_100: u64,
    crime_cap_permille: u64,
    flight_homes_percent: u32,
    flight_grievance: u32,
    relief_at: u32,
    relief_percent: u32,
    contagion_permille: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/aftermath.json"))
                .expect("Strata aftermath data");
        assert!(rules.protected_percent <= 100 && rules.fade_percent <= 100);
        assert!(rules.relief_percent <= 100 && rules.credit_fade_percent <= 100);
        rules
    })
}

/// What a disaster cost a town.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Harm {
    pub deaths: u32,
    pub homes: u32,
    pub fields_percent: u32,
    pub grain_days: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AftermathTotals {
    pub disasters: u32,
    pub grievance: u64,
    pub relief_sent: u32,
    pub relief_grain: u64,
    pub imported_outbreaks: u32,
    pub fled: u32,
}

impl Campaign {
    pub fn aftermath_enabled(&self) -> bool {
        self.aftermath_on
    }

    pub fn aftermath_totals(&self) -> AftermathTotals {
        self.aftermath_totals
    }

    /// Resentment a town still carries from recent disasters.
    pub fn grievance(&self, town: usize) -> u32 {
        self.grievance[town]
    }

    /// Unrest pressure the town's grievance adds this month.
    pub(super) fn grievance_pressure(&self, town: usize) -> i64 {
        if !self.aftermath_on {
            return 0;
        }
        i64::from(self.grievance[town]) * rules().pressure_percent / 100
    }

    /// Change to a ruler's legitimacy this month because of disasters and how they were met.
    pub(super) fn aftermath_legitimacy(&self, town: usize) -> i64 {
        if !self.aftermath_on {
            return 0;
        }
        let rule = rules();
        self.credit[town] - i64::from(self.grievance[town]) * rule.legitimacy_percent / 100
    }

    /// Extra theft chance (per mille) from need and disorder after a disaster.
    pub(super) fn crime_bonus(&self, town: usize) -> u64 {
        if !self.aftermath_on {
            return 0;
        }
        let rule = rules();
        (u64::from(self.grievance[town]) * rule.crime_permille_per_100 / 100)
            .min(rule.crime_cap_permille)
    }

    /// True when so many homes are missing, or the grievance is so deep, that people leave.
    pub(super) fn displaced(&self, world: &World, town: usize) -> bool {
        self.uprooting(world, town).contains(&true)
    }

    /// Whether people leave because so many homes are missing, and because of the grievance.
    pub(super) fn uprooting(&self, world: &World, town: usize) -> [bool; 2] {
        if !self.aftermath_on {
            return [false; 2];
        }
        let rule = rules();
        let missing = self.damage[town].homes_missing;
        let capacity = world.towns[town].capacity + missing;
        [
            missing * 100 >= capacity.max(1) * rule.flight_homes_percent,
            self.grievance[town] >= rule.flight_grievance,
        ]
    }

    /// A disaster has just struck `town`: record the grievance it leaves.
    pub(super) fn register_disaster(
        &mut self,
        town: usize,
        harm: Harm,
        defended: bool,
        cause: Option<usize>,
    ) {
        if !self.aftermath_on {
            return;
        }
        let rule = rules();
        let mut points = harm.deaths * rule.per_death
            + harm.homes * rule.per_home_lost
            + harm.fields_percent * rule.per_field_percent
            + harm.grain_days * rule.per_grain_day;
        if defended {
            points = points * rule.protected_percent / 100;
            self.credit[town] += rule.credit_defended;
        }
        self.grievance[town] += points;
        self.disaster_cause[town] = cause;
        self.fresh_disaster[town] = true;
        self.aftermath_totals.disasters += 1;
        self.aftermath_totals.grievance += u64::from(points);
    }

    /// Month's end: allies send relief to the stricken, then grievance and credit fade.
    pub(super) fn monthly_aftermath(&mut self, world: &mut World) {
        if !self.aftermath_on {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            if std::mem::take(&mut self.fresh_disaster[town])
                && self.grievance[town] >= rule.relief_at
            {
                self.send_relief(world, town);
            }
        }
        for town in 0..self.town_count {
            self.grievance[town] = self.grievance[town] * rule.fade_percent / 100;
            self.credit[town] = self.credit[town] * rule.credit_fade_percent / 100;
        }
    }

    fn send_relief(&mut self, world: &mut World, town: usize) {
        if !self.diplomacy_on {
            return;
        }
        let rule = rules();
        for partner in 0..self.town_count {
            if partner == town || !self.has_pact(partner, town) || self.at_war(partner, town) {
                continue;
            }
            if self.grievance[partner] >= rule.relief_at {
                continue;
            }
            let room = (world.towns[town].capacity * 2_800)
                .saturating_sub(self.markets[town].grain + self.grain_in_transit()[town]);
            let amount = (self.markets[partner].grain * rule.relief_percent / 100).min(room);
            if amount == 0 {
                continue;
            }
            self.markets[partner].grain -= amount;
            self.markets[town].grain += amount;
            self.markets[town].month.received += amount;
            self.credit[town] += rule.credit_relief;
            self.aftermath_totals.relief_sent += 1;
            self.aftermath_totals.relief_grain += u64::from(amount);
            let text = format!(
                "{} envía {amount} de grano de socorro a {}, su aliado en la desgracia.",
                TOWN_NAMES[partner], TOWN_NAMES[town]
            );
            self.event_add(
                EventKind::Relief,
                Some(town),
                &[],
                self.disaster_cause[town],
                text.clone(),
            );
            world.log(text);
        }
    }

    /// A ship has docked at `to`: it may bring an outbreak from `from`.
    pub(super) fn ship_contagion(
        &mut self,
        world: &mut World,
        from: usize,
        to: usize,
        cause: usize,
    ) {
        if !self.aftermath_on || !self.epidemics_on || from == to {
            return;
        }
        let rule = rules();
        if !self.outbreak_raging(from)
            || self.outbreak_raging(to)
            || self.outbreak_pending(to)
            || self.quarantined(to)
        {
            return;
        }
        let rng = world
            .rng
            .stream("campaign.contagion")
            .expect("contagion stream");
        if u64::from(roll(rng, 1_000)) >= rule.contagion_permille {
            return;
        }
        // Marsh fever and the like stay where their cause is; only some diseases sail.
        let Some(disease) = self.carried_disease(from) else {
            return;
        };
        let event = self.event_add(
            EventKind::Epidemic,
            Some(to),
            &[],
            Some(cause),
            format!(
                "Un barco de {} trae la {} a {}.",
                TOWN_NAMES[from],
                disease.map_or("enfermedad", Self::disease_name),
                TOWN_NAMES[to]
            ),
        );
        self.outbreaks
            .push(Outbreak::imported(to, self.day, event, disease));
        self.aftermath_totals.imported_outbreaks += 1;
    }
}

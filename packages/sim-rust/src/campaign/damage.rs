//! Physical consequences of disasters (DESIGN §3.5: "tiles destroyed, resources affected").
//! Without this layer a disaster only kills people and spoils stored grain; with it the world
//! itself is hurt:
//!
//! - **Fields.** A fire, a flood or an eruption wipes out a share of the standing crop for some
//!   days: the daily harvest of that town is cut by that share until the fields are replanted.
//! - **Houses.** The same events destroy a share of the town's housing (`capacity`). Fewer houses
//!   means fewer births and no room for newcomers (and less room to store grain) until the town
//!   rebuilds: every week the town firm pays labourers a fixed price per rebuilt place (the coins
//!   move to the town's households, none vanish) as long as the firm can afford it.
//! - **Labour.** Sick workers cannot work, and a quarantine keeps healthy ones at home too: both
//!   cut the daily harvest while the outbreak lasts. Quarantine now has a price in grain.
//!
//! A defence (dikes, firebreak) protects houses and fields too. The layer draws no random numbers;
//! it only reads what the disasters already rolled, so older rule sets replay exactly.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    fire_fields_percent_per_severity: u32,
    fire_field_days: u32,
    fire_homes_percent_per_severity: u32,
    flood_fields_percent_per_severity: u32,
    flood_field_days: u32,
    flood_homes_percent_per_severity: u32,
    volcano_fields_percent: u32,
    volcano_field_days: u32,
    volcano_homes_percent: u32,
    protection_cut_percent: u32,
    sick_labour_percent: u32,
    quarantine_labour_percent: u32,
    rebuild_slots_per_week: u32,
    rebuild_cost_per_slot: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/damage.json"))
            .expect("Strata damage data");
        assert!(rules.protection_cut_percent <= 100 && rules.rebuild_slots_per_week > 0);
        rules
    })
}

/// What hit the town.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Blow {
    Fire { severity: u32 },
    Flood { severity: u32 },
    Eruption,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DamageTotals {
    pub fields_hit: u32,
    pub homes_destroyed: u32,
    pub homes_rebuilt: u32,
    pub rebuild_coins: u64,
    /// Grain not harvested because of ruined fields or sick/quarantined workers.
    pub harvest_lost: u64,
}

/// Fields and houses of one town that are still hurt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TownDamage {
    /// Share of the standing crop lost, in percent, until `fields_until`.
    pub fields_lost: u32,
    pub fields_until: u32,
    /// Housing places destroyed and not yet rebuilt.
    pub homes_missing: u32,
}

impl Campaign {
    pub fn damage_enabled(&self) -> bool {
        self.damage_on
    }

    pub fn damage_totals(&self) -> DamageTotals {
        self.damage_totals
    }

    pub fn town_damage(&self, town: usize) -> TownDamage {
        self.damage[town]
    }

    /// Percent of the daily harvest lost today to ruined fields and missing labour.
    pub(super) fn harvest_cut(&self, town: usize, population: u32) -> u32 {
        if !self.damage_on {
            return 0;
        }
        let rule = rules();
        let d = self.damage[town];
        let fields = if self.day < d.fields_until {
            d.fields_lost
        } else {
            0
        };
        let labour = self
            .outbreaks
            .iter()
            .find(|o| o.strikes(town))
            .map_or(0, |o| {
                let sick = o.sick_count() * rule.sick_labour_percent / population.max(1);
                sick + if o.is_quarantined() {
                    rule.quarantine_labour_percent
                } else {
                    0
                }
            });
        let kept = (100 - fields.min(100)) * (100 - labour.min(100)) / 100;
        (100 - kept).min(95)
    }

    pub(super) fn note_harvest_lost(&mut self, grain: u64) {
        self.damage_totals.harvest_lost += grain;
    }

    /// A disaster has just struck: ruin fields and houses.
    pub(super) fn apply_damage(
        &mut self,
        world: &mut World,
        town: usize,
        blow: Blow,
        protected: bool,
        cause: Option<usize>,
    ) -> (u32, u32) {
        if !self.damage_on {
            return (0, 0);
        }
        let rule = rules();
        let (fields, days, homes, kind, what) = match blow {
            Blow::Fire { severity } => (
                rule.fire_fields_percent_per_severity * severity,
                rule.fire_field_days,
                rule.fire_homes_percent_per_severity * severity,
                EventKind::Fire,
                "el fuego",
            ),
            Blow::Flood { severity } => (
                rule.flood_fields_percent_per_severity * severity,
                rule.flood_field_days,
                rule.flood_homes_percent_per_severity * severity,
                EventKind::Flood,
                "la crecida",
            ),
            Blow::Eruption => (
                rule.volcano_fields_percent,
                rule.volcano_field_days,
                rule.volcano_homes_percent,
                EventKind::Volcano,
                "la erupción",
            ),
        };
        let keep = if protected {
            100 - rule.protection_cut_percent
        } else {
            100
        };
        let fields = (fields * keep / 100).min(100);
        let homes = (homes * keep / 100).min(100);
        let capacity = world.towns[town].capacity;
        let destroyed = (capacity * homes / 100).min(capacity);
        world.towns[town].capacity -= destroyed;
        self.burn_ovens(town, homes);
        let d = &mut self.damage[town];
        d.fields_lost = d.fields_lost.max(fields);
        d.fields_until = d.fields_until.max(self.day + days);
        d.homes_missing += destroyed;
        self.damage_totals.fields_hit += 1;
        self.damage_totals.homes_destroyed += destroyed;
        let told = self.event_add(
            kind,
            Some(town),
            &[],
            cause,
            format!(
                "{} destruye {} plazas de vivienda de {} y arrasa el {} % de los campos durante {} días.",
                what[..1].to_uppercase() + &what[1..],
                destroyed,
                TOWN_NAMES[town],
                fields,
                days
            ),
        );
        self.note_wrecked(town, destroyed, cause.unwrap_or(told));
        (destroyed, fields)
    }

    /// Every week the town firm pays to rebuild what was destroyed, as long as it can afford it.
    pub(super) fn weekly_rebuild(&mut self, world: &mut World) {
        if !self.damage_on {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            let missing = self.damage[town].homes_missing;
            if missing == 0 {
                continue;
            }
            let weekly = (rule.rebuild_slots_per_week * self.rebuild_percent(town) / 100).max(1);
            let slots = missing.min(weekly);
            let cost = self.indexed(u64::from(slots) * rule.rebuild_cost_per_slot);
            if self.markets[town].firm < cost {
                continue;
            }
            self.markets[town].firm -= cost;
            let homes: Vec<usize> = self
                .active_homes
                .iter()
                .copied()
                .filter(|&h| self.homes[h].town == town)
                .collect();
            let each = cost / homes.len().max(1) as u64;
            let mut paid = 0;
            for &home in &homes {
                self.homes[home].coins += each;
                paid += each;
            }
            self.markets[town].firm += cost - paid;
            world.towns[town].capacity += slots;
            self.damage[town].homes_missing -= slots;
            self.damage_totals.homes_rebuilt += slots;
            self.damage_totals.rebuild_coins += paid;
            if self.damage[town].homes_missing == 0 {
                self.event_add(
                    EventKind::Rebuild,
                    Some(town),
                    &[],
                    None,
                    format!("{} termina de reconstruir sus casas.", TOWN_NAMES[town]),
                );
            }
        }
    }
}

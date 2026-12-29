//! Autonomous migration (DESIGN §3.5 and §5.2). A town that stays in crisis for several months
//! (hunger above a threshold, or drought) sends households away gradually, poorest first. Each
//! picks the neighbouring town on the same island that is best on food, water, space and
//! ties (positive opinions toward people already living there). Nobody moves between islands
//! (no ships for households yet), nobody moves into a crisis, and a household that has just
//! moved stays put for two years. No coins change: a household takes its purse with it.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    crisis_months: u32,
    push_shortage_percent: u32,
    pull_shortage_percent: u32,
    min_water: u32,
    per_month: usize,
    residents_per_extra: u32,
    cooldown_months: u32,
    shortage_weight: i64,
    space_divisor: i64,
    kin_weight: i64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/migration.json"))
                .expect("Strata migration data");
        assert!(rules.space_divisor > 0 && rules.residents_per_extra > 0);
        rules
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MigrationTotals {
    pub households: u32,
    pub people: u32,
}

impl Campaign {
    pub fn migration_enabled(&self) -> bool {
        self.migration_on
    }

    pub fn migration_totals(&self) -> MigrationTotals {
        self.migration_totals
    }

    /// Months in a row this town has been in crisis.
    pub fn crisis_months(&self, town: usize) -> u32 {
        self.crisis[town]
    }

    fn in_crisis(&self, world: &World, town: usize) -> bool {
        world.towns[town].drought()
            || self.shortage(town) >= rules().push_shortage_percent
            || self.displaced(world, town)
    }

    /// What a home about to leave can see is wrong in the town it leaves (every reason a town is
    /// in crisis, and low wells) or in the one it would go to: drought, food, wells, houses lost
    /// to a disaster and people who have not forgiven it.
    pub(super) fn troubles(&self, world: &World, town: usize, leaving: bool) -> [bool; 5] {
        let [drought, short, low] = self.shortfalls(world, town);
        let hungry = self.shortage(town) >= rules().push_shortage_percent;
        let [homes, grievance] = self.uprooting(world, town);
        let food = if leaving { hungry } else { short };
        [drought, food, low, homes, grievance]
    }

    /// What a town lacks for anyone to move there: rain, food, water in its wells.
    fn shortfalls(&self, world: &World, town: usize) -> [bool; 3] {
        let short = self.shortage(town) >= rules().pull_shortage_percent;
        let well = self.well(town);
        let low = well.is_some_and(|well| u32::from(well.water) < rules().min_water);
        [world.towns[town].drought(), short, low]
    }

    fn shortage(&self, town: usize) -> u32 {
        self.food_report(town)
            .map_or(0, |report| report.shortage_percent())
    }

    /// The people of a town someone of this home thinks well of, once for each who does.
    pub(super) fn friends_in<'a>(
        &'a self,
        world: &'a World,
        town: usize,
        home: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        let members = self.homes[home].members.iter();
        members
            .flat_map(|&id| self.lives[id].opinions.iter())
            .filter(move |&&(other, opinion)| {
                opinion > 0
                    && world.people[other].died.is_none()
                    && self.bound_town(world, other, home) == town
            })
            .map(|&(other, _)| other)
    }

    /// How attractive a town is for a household, or None when it cannot take them.
    pub(super) fn pull(&self, world: &World, town: usize, home: usize) -> Option<i64> {
        let rule = rules();
        let members = self.homes[home].members.len() as u32;
        let room = self.room_for(world, town, home);
        if self.shortfalls(world, town).contains(&true) || members > room {
            return None;
        }
        let kin = self.friends_in(world, town, home).count() as i64;
        Some(
            -i64::from(self.shortage(town)) * rule.shortage_weight
                + i64::from(room) / rule.space_divisor
                + kin * rule.kin_weight,
        )
    }

    pub(super) fn monthly_migration(&mut self, world: &mut World) {
        if !self.migration_on {
            return;
        }
        for town in 0..self.town_count {
            if self.in_crisis(world, town) {
                self.crisis[town] += 1;
            } else {
                self.crisis[town] = 0;
            }
        }
        self.note_crises(world);
        // With `surprises` they leave as the day ends (`moments/leaving.rs`).
        if !self.surprises_on {
            self.departures(world);
        }
    }

    /// The homes that leave the towns in crisis this month.
    pub(super) fn departures(&mut self, world: &mut World) {
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        for town in 0..self.town_count {
            if self.crisis[town] < rule.crisis_months {
                continue;
            }
            let quota = 1.max(rule.per_month)
                + (self.headcount(world, town, None) / rule.residents_per_extra) as usize;
            let mut homes: Vec<usize> = (0..self.homes.len())
                .filter(|&h| {
                    self.homes[h].town == town
                        && !self.homes[h].members.is_empty()
                        && self
                            .moved
                            .get(&h)
                            .is_none_or(|m| month >= m + rule.cooldown_months)
                        && !self.moments.stays_home(h, month)
                })
                .collect();
            homes.sort_by_key(|&h| (!self.sleeps_rough(h), self.purse(h), h));
            let mut sent = 0;
            for home in homes {
                if sent == quota {
                    break;
                }
                let best = (0..self.town_count)
                    .filter(|&t| t != town && self.island(t) == self.island(town))
                    .filter_map(|t| self.pull(world, t, home).map(|score| (score, t)))
                    .max_by_key(|&(score, t)| (score, std::cmp::Reverse(t)));
                let Some((_, destination)) = best else {
                    continue;
                };
                if self.surprises_on {
                    self.think_of_leaving(world, home, destination, month);
                } else {
                    self.migrate(world, home, destination, month);
                }
                sent += 1;
            }
        }
    }

    pub(super) fn migrate(
        &mut self,
        world: &mut World,
        home: usize,
        destination: usize,
        month: u32,
    ) {
        let origin = self.homes[home].town;
        let members = self.homes[home].members.clone();
        self.homes[home].town = destination;
        self.home_moved(home, origin);
        world.towns[origin].population -= members.len() as u32;
        world.towns[destination].population += members.len() as u32;
        for &id in &members {
            world.people[id].town = destination;
            self.leave_field(id);
            if self.lives[id].practitioner {
                self.practitioners[origin] -= 1;
                self.practitioners[destination] += 1;
            }
        }
        self.moved.insert(home, month);
        self.moments.left_town(home);
        self.young_left(&members, origin, destination);
        self.migration_totals.households += 1;
        self.migration_totals.people += members.len() as u32;
        let head = members[0];
        let text = format!(
            "El hogar de {} ({} personas) emigra de {} a {}: la crisis lleva {} meses.",
            world.people[head].name(head),
            members.len(),
            TOWN_NAMES[origin],
            TOWN_NAMES[destination],
            self.crisis[origin]
        );
        let cause = self.weather_causes[origin];
        self.event_add(
            EventKind::Relocation,
            Some(destination),
            &members,
            cause,
            text,
        );
    }
}

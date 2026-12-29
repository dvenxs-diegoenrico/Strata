//! Funerals and family reputation (DESIGN §5.4 and §12.4). A few days after a death the
//! family holds a funeral. The host is the surviving partner or else the eldest living child;
//! the mourners are the living kin and friends in the same town (people whom the deceased
//! counted as friends or who counted the deceased as one, up to a limit). The host pays a fee
//! to the town firm (coins move, none vanish). Mourners grow closer to one another and to the
//! host, and the host's household earns standing. A short biography is written from the
//! recorded events of the life, and the funeral event links back to the death it follows.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::moments::coins;
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    delay_days: u32,
    cost: u64,
    max_mourners: usize,
    friend_opinion: i8,
    bond_change: i8,
    host_change: i8,
    reputation_per_mourner: i32,
    reputation_paid: i32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/world/funerals.json"))
            .expect("Strata funeral data")
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FuneralTotals {
    pub held: u32,
    pub unattended: u32,
    pub mourners: u32,
    pub bonds: u32,
    pub fees: u64,
}

impl Campaign {
    pub fn funerals_enabled(&self) -> bool {
        self.funerals_on
    }

    pub fn funeral_totals(&self) -> FuneralTotals {
        self.funeral_totals
    }

    /// Standing earned by a household through the funerals it has hosted.
    pub fn family_repute(&self, household: usize) -> i32 {
        self.repute.get(&household).copied().unwrap_or(0)
    }

    pub(super) fn schedule_funeral(&mut self, id: usize, death: usize) {
        if self.funerals_on {
            self.funerals
                .push((self.day + rules().delay_days, id, death));
        }
    }

    /// The short life story, from the events recorded in the person's history.
    pub fn biography(&self, world: &World, id: usize) -> String {
        let life = &self.lives[id];
        let years = life
            .died_day
            .map_or(0, |died| (i64::from(died) - i64::from(life.born_day)) / 336);
        let count = |kind: EventKind| {
            life.history
                .iter()
                .filter_map(|&e| self.event(e))
                .filter(|e| e.kind == kind)
                .count()
        };
        let married = count(EventKind::Marriage) > 0;
        format!(
            "{} vivió {} en {}; {}, tuvo {} y pasó {}.",
            world.people[id].name(id),
            counted(years.unsigned_abs(), "año", "años"),
            TOWN_NAMES[world.people[id].town],
            if married { "se casó" } else { "no se casó" },
            counted(life.children.len() as u64, "hijo", "hijos"),
            counted(
                count(EventKind::Illness) as u64,
                "enfermedad",
                "enfermedades"
            )
        )
    }

    pub(super) fn daily_funerals(&mut self, world: &mut World) {
        while let Some(&(due, id, death)) = self.funerals.first() {
            if due > self.day {
                break;
            }
            self.funerals.remove(0);
            self.hold_funeral(world, id, death);
        }
    }

    fn hold_funeral(&mut self, world: &mut World, id: usize, death: usize) {
        let rule = rules();
        let town = world.people[id].town;
        let alive = |world: &World, p: usize| world.people[p].died.is_none();
        let host = world.people[id]
            .partner
            .filter(|&p| alive(world, p))
            .or_else(|| {
                self.lives[id]
                    .children
                    .iter()
                    .copied()
                    .find(|&c| alive(world, c))
            })
            .or_else(|| {
                world.people[id]
                    .parents
                    .and_then(|pair| pair.into_iter().find(|&p| alive(world, p)))
            });
        let mut mourners: Vec<usize> = Vec::new();
        let push = |p: usize, mourners: &mut Vec<usize>| {
            if p != id && !mourners.contains(&p) {
                mourners.push(p);
            }
        };
        if let Some(h) = host {
            push(h, &mut mourners);
        }
        for &child in &self.lives[id].children {
            if alive(world, child) {
                push(child, &mut mourners);
            }
        }
        for parent in world.people[id].parents.into_iter().flatten() {
            if alive(world, parent) {
                push(parent, &mut mourners);
            }
        }
        for &(friend, opinion) in &self.lives[id].opinions {
            if opinion >= rule.friend_opinion && alive(world, friend) {
                push(friend, &mut mourners);
            }
        }
        let mut others: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&p| {
                self.lives[p]
                    .opinions
                    .iter()
                    .any(|&(q, o)| q == id && o >= rule.friend_opinion)
            })
            .collect();
        others.sort_unstable();
        for p in others {
            push(p, &mut mourners);
        }
        mourners.retain(|&p| world.people[p].town == town);
        mourners.truncate(rule.max_mourners);
        let biography = self.biography(world, id);
        let Some(host) = host.filter(|h| mourners.contains(h)) else {
            self.funeral_totals.unattended += 1;
            let text = if mourners.is_empty() {
                format!(
                    "Entierro sin deudos de {}. {biography}",
                    world.people[id].name(id)
                )
            } else {
                format!(
                    "Sin familia que lo costee, {} despide a {}. {biography}",
                    mourners.len(),
                    world.people[id].name(id)
                )
            };
            self.funeral_totals.mourners += mourners.len() as u32;
            self.event_add(EventKind::Funeral, Some(town), &mourners, Some(death), text);
            return;
        };
        let home = self.lives[host].household;
        let cost = self.indexed(rule.cost);
        let fee = cost.min(self.homes[home].coins);
        self.homes[home].coins -= fee;
        self.markets[town].firm += fee;
        let mut bonds = 0;
        for (i, &a) in mourners.iter().enumerate() {
            for &b in &mourners[i + 1..] {
                self.move_opinion(a, b, rule.bond_change);
                self.move_opinion(b, a, rule.bond_change);
                bonds += 2;
            }
            if a != host {
                self.move_opinion(a, host, rule.host_change);
                bonds += 1;
            }
        }
        let gain = rule.reputation_per_mourner * mourners.len() as i32
            + if fee == cost { rule.reputation_paid } else { 0 };
        *self.repute.entry(home).or_insert(0) += gain;
        let totals = &mut self.funeral_totals;
        totals.held += 1;
        totals.mourners += mourners.len() as u32;
        totals.bonds += bonds;
        totals.fees += fee;
        let name = world.people[id].name(id);
        let text = format!(
            "Funeral de {name}: {} a {}, que paga {}; {} y la familia gana {gain} de renombre. {biography}",
            match mourners.len() {
                1 => "1 persona acompaña".to_owned(),
                many => format!("{many} deudos acompañan"),
            },
            world.people[host].name(host),
            coins(fee),
            match bonds {
                0 => "ningún lazo cambia".to_owned(),
                1 => "1 lazo se refuerza".to_owned(),
                _ => format!("{bonds} lazos se refuerzan"),
            }
        );
        let mut actors = vec![host];
        actors.extend(mourners.iter().copied().filter(|&p| p != host));
        self.event_add(EventKind::Funeral, Some(town), &actors, Some(death), text);
    }
}

/// An amount with its noun.
fn counted(amount: u64, one: &str, many: &str) -> String {
    format!("{amount} {}", if amount == 1 { one } else { many })
}

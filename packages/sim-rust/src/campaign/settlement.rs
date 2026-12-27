use super::{Campaign, EventKind, Input, MAX_INPUTS};
use crate::{demo_world::World, terrain::MapRules};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WorkKind {
    Farm,
    Fishery,
}

impl WorkKind {
    pub const ALL: [Self; 2] = [Self::Farm, Self::Fishery];

    pub fn name(self) -> &'static str {
        match self {
            Self::Farm => "Huerto",
            Self::Fishery => "Pesquería",
        }
    }

    pub fn days(self) -> u32 {
        self.rules().days
    }

    fn rules(self) -> &'static WorkRules {
        match self {
            Self::Farm => &rules().farm,
            Self::Fishery => &rules().fishery,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkRules {
    days: u32,
    base_bonus: u32,
    yield_divisor: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettlementRules {
    crew_percent: u32,
    farm: WorkRules,
    fishery: WorkRules,
}

fn rules() -> &'static SettlementRules {
    static RULES: OnceLock<SettlementRules> = OnceLock::new();
    RULES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/world/settlement.json"))
            .expect("settlement rules")
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Work {
    pub kind: WorkKind,
    pub tile: usize,
    pub bonus: u32,
    pub ready_day: u32,
    event: usize,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Settlement {
    founding: Option<usize>,
    works: Vec<Work>,
}

impl Campaign {
    pub fn can_found_puerto(&self) -> bool {
        self.map_rules == MapRules::Settlement && self.day == 0 && self.inputs.is_empty()
    }

    pub fn founding_sites(&self) -> Vec<bool> {
        if !self.can_found_puerto() {
            return Vec::new();
        }
        let (labels, _) = self.terrain.land_components();
        self.terrain.puerto_candidates(&labels)
    }

    pub fn has_puerto_works(&self) -> bool {
        self.settlement.founding.is_some()
    }

    pub fn works(&self) -> &[Work] {
        &self.settlement.works
    }

    pub fn crew_percent(&self) -> u32 {
        rules().crew_percent
    }

    pub fn work_bonus(&self, index: usize, kind: WorkKind) -> Result<u32, &'static str> {
        if !self.has_puerto_works() {
            return Err("Funda Puerto primero.");
        }
        let tile = self
            .terrain
            .tiles
            .get(index)
            .ok_or("Casilla desconocida.")?;
        if tile.town != 1
            || index == self.terrain.towns[0].tile
            || tile.freshwater != crate::terrain::Freshwater::None
            || tile.biome <= 2
        {
            return Err("Elige tierra habitable del territorio de Puerto.");
        }
        if self.works().iter().any(|work| work.tile == index) {
            return Err("Esta casilla ya tiene una obra.");
        }
        let potential = match kind {
            WorkKind::Farm if tile.yields().freshwater_food > 0 => {
                let soil = tile.yields();
                soil.food + soil.freshwater_food
            }
            WorkKind::Farm => return Err("El huerto necesita agua dulce a 4 casillas o menos."),
            WorkKind::Fishery => self
                .terrain
                .adjacent_fish(index)
                .filter(|&fish| fish > 0)
                .ok_or("La pesquería necesita agua con peces al lado.")?,
        };
        let work = kind.rules();
        Ok(work.base_bonus + potential / work.yield_divisor)
    }

    pub(super) fn crew_busy(&self) -> bool {
        self.works().iter().any(|work| self.day <= work.ready_day)
    }

    pub(super) fn finished_work_bonus(&self, kind: WorkKind) -> u32 {
        self.works()
            .iter()
            .find(|work| work.kind == kind && self.day >= work.ready_day)
            .map_or(0, |work| work.bonus)
    }

    pub(super) fn finish_works(&mut self) {
        if let Some(work) = self
            .works()
            .iter()
            .find(|work| work.ready_day == self.day)
            .copied()
        {
            self.event_add(
                EventKind::WorkFinished,
                Some(0),
                &[],
                Some(work.event),
                format!("Puerto terminó la obra · {}.", work.kind.name()),
            );
        }
    }
}

impl World {
    pub fn found_puerto(&mut self, tile: usize) -> Result<(), &'static str> {
        let seed = self.seed;
        let campaign = self
            .campaign
            .as_mut()
            .ok_or("Esta partida no admite fundación.")?;
        if !campaign.can_found_puerto() {
            return Err("Puerto solo se puede fundar al inicio de la partida.");
        }
        campaign.terrain.move_puerto(tile)?;
        campaign.weather = super::weather::Weather::new(seed, &campaign.terrain);
        let event = campaign.event_add(
            EventKind::Founding,
            Some(0),
            &[],
            None,
            format!(
                "Puerto se fundó en la casilla {}, {}.",
                tile % campaign.terrain.width + 1,
                tile / campaign.terrain.width + 1
            ),
        );
        campaign.settlement.founding = Some(event);
        campaign.inputs.push(Input::Found { tile });
        Ok(())
    }

    pub fn build_puerto(&mut self, tile: usize, kind: WorkKind) -> Result<(), &'static str> {
        let tick = self.tick();
        if self.finished() {
            return Err("La partida terminó.");
        }
        let campaign = self
            .campaign
            .as_mut()
            .ok_or("Esta partida no admite obras.")?;
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("La partida alcanzó el límite de órdenes.");
        }
        if campaign.works().iter().any(|work| work.kind == kind) {
            return Err("Puerto ya tiene una obra de este tipo.");
        }
        if campaign
            .works()
            .iter()
            .any(|work| work.ready_day > campaign.day)
        {
            return Err("La cuadrilla está ocupada.");
        }
        let bonus = campaign.work_bonus(tile, kind)?;
        let event = campaign.event_add(
            EventKind::WorkStarted,
            Some(0),
            &[],
            campaign.settlement.founding,
            format!("Puerto inició la obra · {}.", kind.name()),
        );
        campaign.settlement.works.push(Work {
            kind,
            tile,
            bonus,
            event,
            ready_day: campaign.day + kind.days(),
        });
        campaign.inputs.push(Input::Build { tick, tile, kind });
        Ok(())
    }
}

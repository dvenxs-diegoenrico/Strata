use super::{Campaign, EventKind, Input, World, MAX_INPUTS, MAX_TOWNS, TOWN_COUNT, TOWN_NAMES};

pub const ISLAND_NAMES: [&str; 3] = [
    "Isla de la Caldera",
    "Isla de la Cumbre",
    "Isla de la Ribera",
];
const TOWN_ISLAND: [usize; TOWN_COUNT] = [0, 0, 2, 1, 0];
const VOYAGE_DAYS: [[u32; ISLAND_NAMES.len()]; ISLAND_NAMES.len()] =
    [[0, 3, 2], [3, 0, 2], [2, 2, 0]];

pub const fn island_of(town: usize) -> usize {
    TOWN_ISLAND[town]
}

pub fn sea_travel_days(from: usize, to: usize) -> Option<u32> {
    let days = VOYAGE_DAYS[*TOWN_ISLAND.get(from)?][*TOWN_ISLAND.get(to)?];
    (days > 0).then_some(days)
}

/// The islands of the founding towns; the slots after them wait for a promoted town.
pub(super) fn founding_islands() -> [usize; MAX_TOWNS] {
    std::array::from_fn(|town| TOWN_ISLAND.get(town).copied().unwrap_or(0))
}

impl Campaign {
    /// The island a town stands on. A promoted town stands on its parent's.
    pub fn island(&self, town: usize) -> usize {
        self.town_island[town]
    }

    /// Days by sea between two towns in use, `None` on the same island.
    pub fn sea_days(&self, from: usize, to: usize) -> Option<u32> {
        if from >= self.town_count || to >= self.town_count {
            return None;
        }
        let days = VOYAGE_DAYS[self.town_island[from]][self.town_island[to]];
        (days > 0).then_some(days)
    }
}

/// A merchant's stake in a cargo: who sails, whose household is paid and what it cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MerchantTrip {
    pub person: usize,
    pub home: usize,
    pub cost: u64,
    pub freight: u64,
    /// Highest price per ration the merchant will sell at.
    pub ceiling: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeaCargo {
    pub from: usize,
    pub to: usize,
    pub grain: u32,
    pub departure: u32,
    pub arrival: u32,
    pub(super) cause: usize,
    /// `None` for the player's own shipments.
    pub merchant: Option<MerchantTrip>,
    /// Grain of it that the town's pósito will hand out free (`provision.rs`).
    pub for_poor: u32,
}

impl World {
    pub fn send_sea_grain(&mut self, from: usize, to: usize) -> Result<SeaCargo, &'static str> {
        let days = self
            .campaign()
            .and_then(|campaign| campaign.sea_days(from, to))
            .ok_or("La ruta debe conectar dos islas.")?;
        let grain = self.grain_offer(from, to);
        if grain == 0 {
            return Err("No hay grano disponible para ese envío.");
        }
        let tick = self.tick();
        let campaign = self.campaign.as_mut().expect("campaign grain offer");
        let departure = campaign.day();
        let arrival = departure + days;
        if arrival > campaign.end_day() {
            return Err("El barco llegaría después del fin de la campaña.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        campaign.markets[from].grain -= grain;
        campaign.markets[from].month.sent += grain;
        campaign.sent_on[from] = Some(departure);
        self.towns[from].grain -= grain;
        campaign.inputs.push(Input::Sail { tick, from, to });
        let text = format!(
            "Zarpó un barco de {} a {} con {grain} de grano. Llega en {days} días.",
            TOWN_NAMES[from], TOWN_NAMES[to]
        );
        let cause =
            campaign.event_add(EventKind::SeaDeparture, Some(from), &[], None, text.clone());
        let cargo = SeaCargo {
            from,
            to,
            grain,
            departure,
            arrival,
            cause,
            merchant: None,
            for_poor: 0,
        };
        campaign.sea_cargo.push(cargo);
        self.log(text);
        Ok(cargo)
    }
}

impl Campaign {
    pub fn sea_cargo(&self) -> &[SeaCargo] {
        &self.sea_cargo
    }

    pub(super) fn grain_in_transit(&self) -> [u32; MAX_TOWNS] {
        let mut reserved = [0; MAX_TOWNS];
        for cargo in &self.sea_cargo {
            reserved[cargo.to] += cargo.grain;
        }
        reserved
    }

    pub(super) fn unload_ships(&mut self, world: &mut World) {
        let mut index = 0;
        while index < self.sea_cargo.len() {
            if self.sea_cargo[index].arrival > self.day() {
                index += 1;
                continue;
            }
            let cargo = self.sea_cargo.remove(index);
            let market = &mut self.markets[cargo.to];
            market.grain += cargo.grain;
            market.month.received += cargo.grain;
            self.feed_the_poor(cargo.to, cargo.for_poor);
            self.ship_contagion(world, cargo.from, cargo.to, cargo.cause);
            if let Some(trip) = cargo.merchant {
                let text = self.settle_merchant(world, &cargo, trip);
                self.event_add(
                    EventKind::SeaArrival,
                    Some(cargo.to),
                    &[trip.person],
                    Some(cargo.cause),
                    text,
                );
                continue;
            }
            let text = format!(
                "{} recibió {} de grano por mar desde {}.",
                TOWN_NAMES[cargo.to], cargo.grain, TOWN_NAMES[cargo.from]
            );
            self.event_add(
                EventKind::SeaArrival,
                Some(cargo.to),
                &[],
                Some(cargo.cause),
                text.clone(),
            );
            world.log(text);
        }
    }
}

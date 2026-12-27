//! What a ruler does with a town's hands: asks for other shares, hires the extra ones the woods, the
//! works and the watch need, or forces them. Shares move slowly, a little each month, and the hands
//! that the treasury cannot pay go back to the fields the same day.
use super::*;

/// Areas the town itself pays for when they take more hands than they always did, in the order it
/// lets them go when the coin runs out.
const PUBLIC: [Area; 3] = [Area::Works, Area::Woods, Area::Watch];
/// Orders are given in steps of 1 % of the town.
const STEP: u32 = 10;

/// What a town's ruler has asked for, and what it takes this month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandOrders {
    pub targets: [u32; 5],
    pub forced: bool,
    /// Extra public hands, in people, and what they were paid.
    pub hired: u32,
    pub cost: u64,
}

impl Campaign {
    pub fn hand_orders(&self, town: usize) -> HandOrders {
        HandOrders {
            targets: self.hands.targets[town].unwrap_or_else(|| self.shares(town)),
            forced: self.hands.forced[town],
            hired: self.hands.extra[town].people,
            cost: self.hands.extra[town].cost,
        }
    }

    /// Who gives the forced labour of the month.
    pub fn drafted(&self, town: usize) -> &[usize] {
        &self.hands.drafted[town]
    }

    /// The extra public hands these shares would take, in people, and their pay for a month.
    pub fn hire(&self, world: &World, town: usize, shares: [u32; 5]) -> (u32, u64) {
        let people = self.workers(world, town).len() as u64;
        let extra = (people * u64::from(self.extra_permille(town, shares))).div_ceil(1_000);
        let bread = u64::from(self.markets[town].price);
        (
            extra as u32,
            extra * rules().orders.hire_bread_days * bread.max(1),
        )
    }

    /// Months until a town's hands are at these shares.
    pub fn hand_months(&self, town: usize, targets: [u32; 5]) -> u32 {
        let moved: u32 = self
            .shares(town)
            .iter()
            .zip(targets)
            .map(|(now, then)| then.saturating_sub(*now))
            .sum();
        moved.div_ceil(rules().orders.moved_permille_a_month)
    }

    /// Permille of the town in public areas above what they always took.
    fn extra_permille(&self, town: usize, shares: [u32; 5]) -> u32 {
        let default = self.default_shares(town);
        PUBLIC
            .iter()
            .map(|&area| shares[area as usize].saturating_sub(default[area as usize]))
            .sum()
    }

    /// What forced labour adds to a town's unrest this month.
    pub(in super::super) fn labour_pressure(&self, town: usize) -> i64 {
        if self.hands.drafted[town].is_empty() {
            return 0;
        }
        i64::from(self.hands.extra[town].permille / rules().orders.forced_per_unrest)
    }

    /// The month opens: hands move towards what was asked, and the extra ones are paid or forced.
    pub(super) fn open_month(&mut self, world: &World, town: usize) {
        self.hands.drafted[town].clear();
        self.hands.extra[town] = Extra::default();
        if let Some(targets) = self.hands.targets[town] {
            let shares = approach(
                self.shares(town),
                targets,
                rules().orders.moved_permille_a_month,
            );
            self.hands.shares[town] = Some(shares);
            if shares == targets {
                self.hands.targets[town] = None;
            }
        }
        if self.hands.shares[town].is_none() {
            return;
        }
        let shares = self.shares(town);
        let permille = self.extra_permille(town, shares);
        if permille == 0 {
            return;
        }
        if self.hands.forced[town] {
            self.force_month(world, town, shares, permille);
        } else {
            self.pay_month(world, town, shares);
        }
    }

    fn pay_month(&mut self, world: &World, town: usize, mut shares: [u32; 5]) {
        let default = self.default_shares(town);
        let (wanted, _) = self.hire(world, town, shares);
        let (people, cost) = loop {
            let (people, cost) = self.hire(world, town, shares);
            if cost <= self.treasury[town] {
                break (people, cost);
            }
            let Some(area) = PUBLIC
                .into_iter()
                .find(|&area| shares[area as usize] > default[area as usize])
            else {
                break (0, 0);
            };
            let less = STEP.min(shares[area as usize] - default[area as usize]);
            shares[area as usize] -= less;
            shares[0] += less;
        };
        self.treasury[town] -= cost;
        self.markets[town].firm += cost;
        if people < wanted {
            self.hands.shares[town] = Some(shares);
            self.hands.targets[town] = None;
            let text = format!(
                "Con la tesorería vacía, {} despide a {} jornaleros: vuelven al campo.",
                TOWN_NAMES[town],
                wanted - people
            );
            let cause = self.hands.order_event[town];
            let actor: Vec<usize> = self.seat(town).map(|seat| seat.ruler).into_iter().collect();
            self.event_add(EventKind::Politics, Some(town), &actor, cause, text);
        }
        self.hands.extra[town] = Extra {
            people,
            permille: self.extra_permille(town, shares),
            cost,
        };
    }

    fn force_month(&mut self, world: &World, town: usize, shares: [u32; 5], permille: u32) {
        let (people, _) = self.hire(world, town, shares);
        // The poorest homes give the hands, home by home.
        let mut workers = self.workers(world, town);
        workers.sort_by_key(|&id| {
            let home = self.lives[id].household;
            (self.homes[home].coins, home, id)
        });
        workers.truncate(people as usize);
        workers.sort_unstable();
        self.hands.extra[town] = Extra {
            people: workers.len() as u32,
            permille,
            cost: 0,
        };
        self.hands.drafted[town] = workers;
        if let Some(seat) = self.seats[town].as_mut() {
            seat.legitimacy = seat
                .legitimacy
                .saturating_sub(permille / rules().orders.forced_per_legitimacy);
        }
    }

    /// A ruler asks for other shares. The hands move from next month on.
    pub(in super::super) fn aim_hands(&mut self, town: usize, targets: [u32; 5]) {
        let before = self.shares(town);
        self.hands.targets[town] = Some(targets).filter(|&targets| targets != before);
        let names = ["el campo", "la mar", "el monte", "las obras", "la guardia"];
        let changes: Vec<String> = (0..5)
            .filter(|&area| targets[area] != before[area])
            .map(|area| {
                let more = targets[area] > before[area];
                let sign = if more { "más" } else { "menos" };
                format!("{sign} brazos en {}", names[area])
            })
            .collect();
        let what = if changes.is_empty() {
            "que cada cual siga donde está".to_owned()
        } else {
            changes.join(", ")
        };
        let ruler = self.seat(town).map(|seat| seat.ruler);
        let text = format!("Se ordena en {}: {what}.", TOWN_NAMES[town]);
        let actors: Vec<usize> = ruler.into_iter().collect();
        let cause = self.shortage_causes[town];
        let event = self.event_add(EventKind::Politics, Some(town), &actors, cause, text);
        self.hands.order_event[town] = Some(event);
    }

    /// Forced labour begins and ends with a month: whoever was taken for this one serves it, and
    /// it is resented like the rest.
    pub(in super::super) fn force_hands(&mut self, town: usize, on: bool) {
        self.hands.forced[town] = on;
        let name = TOWN_NAMES[town];
        let text = if on {
            format!(
                "{name} obligará a los más pobres a trabajar sin paga en lo que mande el pueblo."
            )
        } else {
            format!("El trabajo forzado acaba en {name} con este mes: luego se vuelve a pagar.")
        };
        let actors: Vec<usize> = self.seat(town).map(|seat| seat.ruler).into_iter().collect();
        let cause = self.hands.order_event[town];
        let event = self.event_add(EventKind::Politics, Some(town), &actors, cause, text);
        self.hands.order_event[town] = Some(event);
    }
}

/// `from` moved towards `to` by at most `most` permille of the town in all.
pub(in super::super) fn approach(from: [u32; 5], to: [u32; 5], most: u32) -> [u32; 5] {
    let mut now = from;
    let mut left = most;
    for area in 0..5 {
        let mut spare = now[area].saturating_sub(to[area]).min(left);
        for other in 0..5 {
            let moved = to[other].saturating_sub(now[other]).min(spare);
            now[area] -= moved;
            now[other] += moved;
            spare -= moved;
            left -= moved;
        }
    }
    now
}

impl World {
    /// The campaign, when whoever rules this town can give orders about its hands.
    fn ruled_hands(&self, town: usize) -> Result<&Campaign, &'static str> {
        let campaign = self
            .campaign()
            .filter(|campaign| campaign.hands_enabled())
            .ok_or("En esta partida no se reparten los brazos.")?;
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        if self.finished() || place.population == 0 {
            return Err("En este pueblo ya no hay a quién mandar.");
        }
        if campaign.seat(town).is_none() {
            return Err("Nadie gobierna este pueblo todavía.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(campaign)
    }

    /// Whether these shares can be asked of a town.
    pub fn can_set_hands(&self, town: usize, targets: [u32; 5]) -> Result<(), &'static str> {
        let campaign = self.ruled_hands(town)?;
        if targets
            .iter()
            .any(|share| share % STEP != 0 || *share > 1_000)
            || targets.iter().sum::<u32>() != 1_000
        {
            return Err("El reparto de brazos no suma el pueblo entero.");
        }
        if targets[Area::Fields as usize] < rules().orders.least_fields {
            return Err("El campo no puede quedarse con tan pocos brazos.");
        }
        let sea = Area::Sea as usize;
        if targets[sea] > 0 && campaign.default_shares(town)[sea] == 0 {
            return Err("Este pueblo no tiene mar donde pescar.");
        }
        Ok(())
    }

    /// Orders a town's hands towards these shares (fields, sea, woods, works, watch).
    pub fn set_hands(&mut self, town: usize, targets: [u32; 5]) -> Result<(), &'static str> {
        self.can_set_hands(town, targets)?;
        let tick = self.tick();
        let campaign = self.campaign.as_mut().expect("validated hands");
        campaign.aim_hands(town, targets);
        campaign.note_player_order(town);
        campaign.inputs.push(Input::Hands {
            tick,
            town,
            targets,
        });
        Ok(())
    }

    /// Whether forced labour can be ordered, or ended, now.
    pub fn can_force_labour(&self, town: usize, on: bool) -> Result<(), &'static str> {
        if self.ruled_hands(town)?.hands.forced[town] == on {
            return Err("Ya es así.");
        }
        Ok(())
    }

    /// Orders extra public hands to work without pay, or ends it.
    pub fn force_labour(&mut self, town: usize, on: bool) -> Result<(), &'static str> {
        self.can_force_labour(town, on)?;
        let tick = self.tick();
        let campaign = self.campaign.as_mut().expect("validated hands");
        campaign.force_hands(town, on);
        campaign.note_player_order(town);
        campaign.inputs.push(Input::ForceLabour { tick, town, on });
        Ok(())
    }
}

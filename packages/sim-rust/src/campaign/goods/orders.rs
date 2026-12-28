//! What whoever rules a town can order of its workshops: open one, close one, and forbid brewing. An
//! order skips what the town asks for, never what it knows nor what the thing costs. No dice.
use super::*;

#[cfg(test)]
mod tests;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Orders {
    /// What a ban does to unrest its first month and to legitimacy, with this many days of grain.
    ban_unrest: i64,
    ban_legitimacy: u32,
    ban_resented_days: u32,
    /// Resident rulers forbid brewing under so many days of grain and allow it again over others.
    ban_under_days: u32,
    lift_over_days: u32,
    open: String,
    close: String,
    ban: String,
    lift: String,
}

impl Orders {
    pub fn valid(&self) -> bool {
        self.ban_under_days < self.lift_over_days && self.ban_unrest >= 0
    }
}

/// Which towns may not brew.
#[derive(Debug, Clone, Default)]
pub(super) struct Bans {
    on: [bool; MAX_TOWNS],
    /// Banned in plenty, and not yet felt.
    resented: [bool; MAX_TOWNS],
}

/// Why a workshop cannot be started, for whoever ordered it.
fn refusal(what: Missing) -> &'static str {
    match what {
        Missing::Knowledge => "El pueblo no sabe todavía lo que hace falta.",
        Missing::Banned => "En este pueblo está prohibido hacer cerveza.",
        Missing::Room => "Ya hay uno, o se está levantando.",
        Missing::Time => "Cerró hace menos de un año.",
        Missing::Oven => "Antes hace falta un horno del pueblo.",
        Missing::Hands => "No hay brazos de sobra para otro taller.",
        Missing::Customers => "Nadie lo pide todavía.",
        Missing::Grain => "Falta grano en el almacén.",
        Missing::Builder => "Nadie sabe levantarlo.",
        Missing::Baker => "Nadie sabe hornear para tantos.",
        Missing::Coin => "No hay monedas para pagarlo.",
    }
}

impl Campaign {
    pub fn brewing_banned(&self, town: usize) -> bool {
        self.goods.bans.on[town]
    }

    /// What a workshop ordered today would cost, or why it cannot be.
    pub fn can_open(
        &self,
        world: &World,
        town: usize,
        kind: WorkshopKind,
    ) -> Result<u64, &'static str> {
        let mut needs = Missing::ALL.into_iter();
        needs
            .find(|&what| match what {
                Missing::Customers => false,
                // Plenty is not asked for, only what it takes to stay open.
                Missing::Grain => self.too_hungry_for_shops(world, town),
                _ => self.lacks(world, town, kind, what),
            })
            .map_or_else(|| Ok(self.site_cost(town, kind)), |what| Err(refusal(what)))
    }

    /// What a ban in plenty adds to a town's unrest this month.
    pub(in super::super) fn ban_pressure(&self, town: usize) -> i64 {
        if self.goods.bans.resented[town] {
            rules().orders.ban_unrest
        } else {
            0
        }
    }

    pub(in super::super) fn ban_felt(&mut self, town: usize) {
        self.goods.bans.resented[town] = false;
    }

    /// Tells an order of whoever rules, and what it answers to.
    fn tell_order(&mut self, town: usize, text: &str, cause: Option<usize>) -> usize {
        let text = text.replace("{town}", TOWN_NAMES[town]);
        let ruler: Vec<usize> = self.seat(town).map(|seat| seat.ruler).into_iter().collect();
        self.event_add(EventKind::Goods, Some(town), &ruler, cause, text)
    }

    fn set_ban(&mut self, world: &World, town: usize, on: bool) {
        let rule = &rules().orders;
        let days = self.grain_days(world, town);
        let dearth = self.weather_causes[town].filter(|_| days < rule.ban_resented_days);
        let text = if on { &rule.ban } else { &rule.lift };
        self.tell_order(town, text, dearth);
        self.goods.bans.on[town] = on;
        if !on {
            return;
        }
        self.rest_brewers(town);
        self.drop_site(town, WorkshopKind::Brewery);
        if days >= rule.ban_resented_days {
            self.goods.bans.resented[town] = true;
            if let Some(seat) = self.seats[town].as_mut() {
                seat.legitimacy = seat.legitimacy.saturating_sub(rule.ban_legitimacy);
            }
        }
    }

    /// Resident rulers keep the grain for bread when there is little, and let it be drunk again.
    pub(super) fn rule_brewing(&mut self, world: &World) {
        if self.quiet_rulers {
            return;
        }
        let rule = &rules().orders;
        for town in 0..self.town_count {
            let Some(ruler) = self.seat(town).map(|seat| seat.ruler) else {
                continue;
            };
            let player = self.choices_on && self.followed == Some(ruler);
            if player || self.day < self.player_until[town] || world.towns[town].population == 0 {
                continue;
            }
            let days = self.grain_days(world, town);
            let banned = self.brewing_banned(town);
            if banned && days > rule.lift_over_days {
                self.set_ban(world, town, false);
            } else if !banned
                && days < rule.ban_under_days
                && self.has_shop(town, WorkshopKind::Brewery)
            {
                self.set_ban(world, town, true);
            }
        }
    }
}

impl World {
    /// The campaign, when whoever rules this town can give orders about what it makes.
    fn ruled_goods(&self, town: usize) -> Result<&Campaign, &'static str> {
        let campaign = self
            .campaign()
            .filter(|campaign| campaign.goods_enabled())
            .ok_or("En esta partida no hay talleres.")?;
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

    /// Whether a workshop can be ordered open, or closed, now.
    pub fn can_order_workshop(
        &self,
        town: usize,
        kind: WorkshopKind,
        open: bool,
    ) -> Result<(), &'static str> {
        let campaign = self.ruled_goods(town)?;
        if open {
            return campaign.can_open(self, town, kind).map(|_| ());
        }
        if campaign.has_shop(town, kind) {
            Ok(())
        } else {
            Err("No hay nada que cerrar.")
        }
    }

    /// Orders a town to build a workshop, or to close the one it has or is building.
    pub fn order_workshop(
        &mut self,
        town: usize,
        kind: WorkshopKind,
        open: bool,
    ) -> Result<(), &'static str> {
        self.can_order_workshop(town, kind, open)?;
        let tick = self.tick();
        let mut campaign = self.campaign.take().expect("validated goods");
        let rule = &rules().orders;
        let text = if open { &rule.open } else { &rule.close };
        let order = campaign.tell_order(town, &text.replace("{shop}", kind.name()), None);
        if open {
            campaign.begin_site(self, town, kind, Some(order));
        } else {
            campaign.drop_site(town, kind);
            campaign.close_shop(self, town, kind, Some(order));
        }
        campaign.note_player_order(town);
        campaign.inputs.push(Input::Workshop {
            tick,
            town,
            kind,
            open,
        });
        self.campaign = Some(campaign);
        Ok(())
    }

    /// Whether brewing can be forbidden, or allowed again, now.
    pub fn can_ban_brewing(&self, town: usize, on: bool) -> Result<(), &'static str> {
        let campaign = self.ruled_goods(town)?;
        if campaign.brewing_banned(town) == on {
            return Err("Ya es así.");
        }
        if on && campaign.goods_step(town) < GoodsStep::Workshops {
            return Err("Nadie vende cerveza en este pueblo.");
        }
        Ok(())
    }

    /// Forbids a town to brew, or allows it again.
    pub fn ban_brewing(&mut self, town: usize, on: bool) -> Result<(), &'static str> {
        self.can_ban_brewing(town, on)?;
        let tick = self.tick();
        let mut campaign = self.campaign.take().expect("validated goods");
        campaign.set_ban(self, town, on);
        campaign.note_player_order(town);
        campaign.inputs.push(Input::BanBrewing { tick, town, on });
        self.campaign = Some(campaign);
        Ok(())
    }
}

use super::{EventKind, Input, RationOrder, World, MAX_INPUTS, TOWN_NAMES};
use crate::calendar::DAYS_PER_WEEK;

pub const RATIONS_COST: u8 = 1;
pub(super) const GRAIN_PER_DAY: u32 = 8;

impl World {
    /// Every shipment leaves a week's reserve in the origin and supplies at
    /// most four days of estimated demand in the destination.
    pub fn grain_offer(&self, from: usize, to: usize) -> u32 {
        let Some(campaign) = self.campaign() else {
            return 0;
        };
        if self.finished()
            || from >= campaign.town_count()
            || to >= campaign.town_count()
            || from == to
            || campaign.shipped_today(from)
        {
            return 0;
        }
        let origin = &self.towns[from];
        let target = &self.towns[to];
        let available = origin
            .grain
            .saturating_sub(origin.population * GRAIN_PER_DAY * DAYS_PER_WEEK);
        available.min(target.population * GRAIN_PER_DAY * 4).min(
            campaign
                .granary_cap(target)
                .saturating_sub(target.grain + campaign.grain_in_transit()[to]),
        )
    }

    pub fn send_grain(&mut self, from: usize, to: usize) -> Result<u32, &'static str> {
        if self.campaign().is_some_and(|campaign| {
            from < campaign.town_count()
                && to < campaign.town_count()
                && campaign.island(from) != campaign.island(to)
        }) {
            return Err("Entre islas el grano viaja por mar.");
        }
        let amount = self.grain_offer(from, to);
        if amount == 0 {
            return Err("No hay grano disponible para ese envío.");
        }
        let tick = self.tick();
        let campaign = self.campaign.as_mut().expect("campaign grain offer");
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        campaign.markets[from].grain -= amount;
        campaign.markets[from].month.sent += amount;
        campaign.markets[to].grain += amount;
        campaign.markets[to].month.received += amount;
        campaign.sent_on[from] = Some(campaign.day);
        self.towns[from].grain -= amount;
        self.towns[to].grain += amount;
        campaign.inputs.push(Input::Grain { tick, from, to });
        let text = format!(
            "{} envió {amount} unidades de grano a {}.",
            TOWN_NAMES[from], TOWN_NAMES[to],
        );
        campaign.event_add(EventKind::GrainTransfer, Some(to), &[], None, text.clone());
        self.log(text);
        Ok(amount)
    }

    pub fn open_rations(&mut self, town: usize) -> Result<(), &'static str> {
        if self.finished() || town >= self.town_count() || self.towns[town].population == 0 {
            return Err("Este pueblo no puede abrir un reparto.");
        }
        let tick = self.tick();
        let campaign = self
            .campaign
            .as_mut()
            .ok_or("El reparto requiere una campaña diaria.")?;
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        if campaign.ration_days(town) > 0 {
            return Err("Ya hay un reparto activo en este pueblo.");
        }
        if self.providence < RATIONS_COST {
            return Err("Te falta providencia.");
        }
        self.providence -= RATIONS_COST;
        campaign.inputs.push(Input::Rations { tick, town });
        let text = format!(
            "{} abrió un reparto de raciones durante siete días.",
            TOWN_NAMES[town]
        );
        let event = campaign.event_add(EventKind::Rations, Some(town), &[], None, text.clone());
        campaign.ration_orders[town] = Some(RationOrder {
            until: campaign.day + DAYS_PER_WEEK,
            distributed: 0,
            event,
        });
        self.log(text);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::Difficulty;

    #[test]
    fn rations_feed_a_household_without_debiting_its_coins() {
        let scenario = || {
            let mut world = World::new_campaign(42, 100, Difficulty::Gentle);
            let campaign = world.campaign.as_mut().unwrap();
            let home = campaign.lives[0].household;
            campaign.markets[0].firm = 0;
            for home in &mut campaign.homes {
                if home.town == 0 {
                    home.coins = 0;
                }
            }
            for &id in &campaign.homes[home].members {
                campaign.lives[id].hunger = 60;
            }
            (world, home)
        };
        let (mut aided, home) = scenario();
        let (mut baseline, _) = scenario();
        let expected_coins = aided.campaign().unwrap().total_coins();
        aided.open_rations(0).unwrap();
        aided.advance_day();
        baseline.advance_day();
        let campaign = aided.campaign().unwrap();
        let member = campaign.household(home).unwrap().members[0];
        let daily = campaign.food_report(0).unwrap();
        let without_aid = baseline.campaign().unwrap().food_report(0).unwrap();
        assert!(daily.distributed > 0);
        assert_eq!(daily.covered() - without_aid.covered(), daily.distributed);
        assert_eq!(
            baseline.towns()[0].grain - aided.towns()[0].grain,
            daily.distributed
        );
        assert!(campaign.life(member).unwrap().received_ration);
        assert!(
            campaign.life(member).unwrap().hunger
                < baseline.campaign().unwrap().life(member).unwrap().hunger
        );
        assert_eq!(campaign.total_coins(), expected_coins);
        assert_eq!(campaign.household(home).unwrap().coins, 0);
    }
}

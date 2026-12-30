//! A save being loaded. Loading plays the game again from its first day, which takes about a minute
//! for one of 200 years, so it goes in steps of a day or an order: a game can draw between them and
//! say how far it got. A whole load (`restore`) is the same steps without a pause.
use super::*;

/// The orders of a save and what reading them depends on.
pub(super) struct Orders {
    pub version: u32,
    pub daily: bool,
    /// The layout tags founding and building as 202 and 203.
    pub map_tags: bool,
    pub land: bool,
    pub offices: bool,
    pub pair_base: usize,
    pub cadence: u32,
    pub record_bytes: usize,
    pub records: Vec<u8>,
}

pub struct Loading {
    world: World,
    orders: Orders,
    /// Where the next order starts in the records.
    next: usize,
    target_tick: u32,
    expected: Option<format2::Expected>,
}

impl Loading {
    /// Reads a save of either layout. The world stands on its first day.
    pub fn new(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.starts_with(format2::MAGIC) {
            let (save, expected) = format2::read(bytes)?;
            begin(save, Some(expected))
        } else {
            begin(read_legacy(bytes)?, None)
        }
    }

    pub(super) fn at_start(
        world: World,
        orders: Orders,
        target_tick: u32,
        expected: Option<format2::Expected>,
    ) -> Self {
        Self {
            world,
            orders,
            next: 0,
            target_tick,
            expected,
        }
    }

    /// The hour the replay has reached and the hour it was saved at.
    pub fn progress(&self) -> (u32, u32) {
        (self.world.tick(), self.target_tick)
    }

    fn done(&self) -> bool {
        self.next >= self.orders.records.len() && self.world.tick() == self.target_tick
    }

    /// Plays one more day, or the next order when its day has come. `true` once the world is the
    /// one that was saved.
    pub fn step(&mut self) -> Result<bool, &'static str> {
        let order = self.next_order()?;
        let goal = order.map_or(self.target_tick, |(tick, ..)| tick);
        if self.world.tick() < goal && !self.world.finished() {
            self.world.advance_day();
        } else if self.world.tick() != goal {
            return Err("La partida terminó antes de la fecha guardada.");
        } else if let Some((tick, tag, target)) = order {
            self.orders.give(&mut self.world, tick, tag, target)?;
            self.next += self.orders.record_bytes;
        }
        Ok(self.done())
    }

    /// The world, once `step` said it is done, and whether it is the one that was saved.
    pub fn finish(self) -> Result<(World, Fidelity), &'static str> {
        if !self.done() {
            return Err("La partida no terminó de cargarse.");
        }
        let fidelity = self
            .expected
            .as_ref()
            .map_or(Fidelity::Unverified, |expected| expected.judge(&self.world));
        Ok((self.world, fidelity))
    }

    /// Date, kind and target of the next order.
    fn next_order(&self) -> Result<Option<(u32, u8, usize)>, &'static str> {
        let size = self.orders.record_bytes;
        let Some(encoded) = self.orders.records.get(self.next..self.next + size) else {
            return Ok(None);
        };
        let tick = word(encoded);
        if !valid_tick(tick, self.target_tick, self.orders.cadence) || tick < self.world.tick() {
            return Err("Fecha de orden inválida.");
        }
        Ok(Some(if size == LEGACY_ORDER_BYTES {
            (tick, encoded[5], usize::from(encoded[4]))
        } else {
            (tick, encoded[4], word(&encoded[5..]) as usize)
        }))
    }
}

/// The post in the last three bits of a record.
fn post(target: usize) -> Result<Post, &'static str> {
    Post::ALL
        .get(target & 7)
        .copied()
        .ok_or("Cargo desconocido.")
}

impl Orders {
    fn give(
        &self,
        world: &mut World,
        tick: u32,
        tag: u8,
        target: usize,
    ) -> Result<(), &'static str> {
        let &Self {
            version,
            daily,
            map_tags,
            land,
            offices,
            pair_base,
            record_bytes,
            ..
        } = self;
        let tag = if !map_tags && version == SETTLEMENT_RULESET {
            match tag {
                11 => FOUNDING_TAG,
                12 => BUILD_TAG,
                _ => tag,
            }
        } else {
            tag
        };
        match tag {
            0 => world.decree(target, Decree::Bless)?,
            1 => world.decree(target, Decree::Drought)?,
            2 if !daily && record_bytes == ORDER_BYTES => {
                world.choose_life(target, LifeAction::Help)?
            }
            3 if !daily && record_bytes == ORDER_BYTES => {
                world.choose_life(target, LifeAction::Rest)?
            }
            4 if version >= MONTHLY_RULESET => world.decree(target, Decree::Shelter)?,
            5 if version >= MONTHLY_RULESET => world.decree(target, Decree::Families)?,
            6 if version >= SUPPLY_RULESET => {
                world.send_grain(target / pair_base, target % pair_base)?;
            }
            7 if version >= SUPPLY_RULESET => world.open_rations(target)?,
            8 if version >= WELL_RULESET => world.irrigate(target)?,
            13 if version >= FLOOD_RULESET => world.build_dikes(target)?,
            14 if version >= EPIDEMIC_RULESET => world.quarantine(target)?,
            15 if version >= VOLCANO_RULESET => world.evacuate(target)?,
            200 if version >= FIRE_RULESET => world.cut_firebreak(target)?,
            POSITO_ORDER_TAG => world.open_posito(target)?,
            MINT_ORDER_TAG => world.order_mint(target)?,
            CHARTER_ORDER_TAG => world.grant_charter(target)?,
            HANDS_TAG => {
                let share = |place: usize| (target >> (7 * place) & 127) as u32 * 10;
                let public = [share(3), share(2), share(1), share(0)];
                let fields = 1_000_u32
                    .checked_sub(public.iter().sum())
                    .ok_or("Orden desconocida.")?;
                let [sea, woods, works, watch] = public;
                world.set_hands(target >> 28, [fields, sea, woods, works, watch])?;
            }
            FORCE_TAG => world.force_labour(target >> 1, target & 1 == 1)?,
            WORKSHOP_TAG => {
                let kind = crate::campaign::WorkshopKind::ALL.get(target >> 1 & 3);
                let kind = *kind.ok_or("Archivo de partida inválido.")?;
                world.order_workshop(target >> 3, kind, target & 1 == 1)?;
            }
            BAN_TAG => world.ban_brewing(target >> 1, target & 1 == 1)?,
            NAME_TAG => world.name_to_post(target >> 3 & 15, post(target)?, target >> 7)?,
            DISMISS_TAG => world.dismiss(target >> 3, post(target)?)?,
            LEAN_TAG => world.lean(target >> 7, target >> 1 & 63, target & 1 == 1)?,
            SELL_TAG => world.sell_holding(target >> 16, target & 0xffff)?,
            BUY_TAG => world.buy_holding(target >> 16, target & 0xffff)?,
            RENT_TAG => world.set_rent(target >> 16, (target & 0xffff) as u16)?,
            ARREARS_TAG => {
                use crate::campaign::Mercy;
                let answer = [Mercy::Wait, Mercy::Forgive, Mercy::PutOut];
                let answer = *answer.get(target & 3).ok_or("Orden desconocida.")?;
                world.answer_arrears(target >> 2, answer)?;
            }
            EXPECT_TAG => world.expect(target)?,
            EXPECT_NEXT_TAG => world.expect_next(target)?,
            CARRY_ON_TAG => world.carry_on()?,
            BEGIN_TAG => world.begin_year(target)?,
            ANSWER_TAG => {
                let option = Some(target & 7).filter(|&option| option != BY_CHARACTER);
                world.answer(target >> 3, option)?;
            }
            DELEGATE_TAG => {
                let kind = crate::campaign::MomentKind::ALL[target >> 1 & 1];
                world.delegate(target >> 2, kind, target & 1 == 1)?;
            }
            TALK_TAG => {
                let act = crate::campaign::Act::ALL.get(target & 15);
                let act = *act.ok_or("Orden desconocida.")?;
                let person = world.campaign().and_then(|campaign| campaign.followed());
                world.talk(person.ok_or("Orden desconocida.")?, target >> 4, act)?;
            }
            FEND_TAG => {
                let choice = crate::campaign::Fend::ALL.get(target);
                let choice = *choice.ok_or("Orden desconocida.")?;
                let person = world.campaign().and_then(|campaign| campaign.followed());
                world.fend(person.ok_or("Orden desconocida.")?, choice)?;
            }
            SEE_TAG => {
                let person = world.campaign().and_then(|campaign| campaign.followed());
                world.see(
                    person.ok_or("Orden desconocida.")?,
                    target >> 1,
                    target & 1 == 1,
                )?;
            }
            DELEGATE_VISIT_TAG => {
                let kind = crate::campaign::MomentKind::Visit;
                world.delegate(target >> 1, kind, target & 1 == 1)?;
            }
            DELEGATE_DEAL_TAG => {
                // One way to write each order: three bits of place, three places in use.
                let kind = DEAL_KINDS.get(target >> 1 & 7);
                let kind = *kind.ok_or("Orden desconocida.")?;
                world.delegate(target >> 4, kind, target & 1 == 1)?;
            }
            DELEGATE_SHOP_TAG => {
                // Three bits that must be empty: each order is written one way only.
                if target >> 1 & 7 != 0 {
                    return Err("Orden desconocida.");
                }
                let kind = crate::campaign::MomentKind::Shop;
                world.delegate(target >> 4, kind, target & 1 == 1)?;
            }
            DELEGATE_WIDE_TAG => {
                let kind = target >> 1 & 7;
                // The first two kinds have the tag above, so each order is written one way only.
                if kind < 2 {
                    return Err("Orden desconocida.");
                }
                let kind = crate::campaign::MomentKind::ALL[kind];
                world.delegate(target >> 4, kind, target & 1 == 1)?;
            }
            DELEGATE_YOUNG_TAG => {
                let kinds = crate::campaign::MomentKind::YOUNG;
                let kind = *kinds.get(target >> 1 & 7).ok_or("Orden desconocida.")?;
                world.delegate(target >> 4, kind, target & 1 == 1)?;
            }
            12 if version >= CAREER_RULESET => world.choose_track(target >> 3, target & 7)?,
            LAND_CAREER_TAG if land && !offices => world.choose_track(target >> 4, target & 15)?,
            OFFICE_CAREER_TAG if offices => world.choose_track(target >> 5, target & 31)?,
            CHOICE_TAG if version >= CARD_RULESET => world.choose_card(target >> 3, target & 7)?,
            9 if version >= RELOCATION_RULESET => {
                world.relocate_household(target / pair_base, target % pair_base)?;
            }
            10 if version >= SHIPPING_RULESET => {
                world.send_sea_grain(target / pair_base, target % pair_base)?;
            }
            201 if daily && version >= LINEAGE_RULESET => world.follow(target)?,
            FOUNDING_TAG if version >= SETTLEMENT_RULESET && tick == 0 => {
                world.found_puerto(target)?
            }
            BUILD_TAG if version >= SETTLEMENT_RULESET => {
                world.build_puerto(target / 2, WorkKind::ALL[target % 2])?;
            }
            16.. if daily => world.decide(
                target,
                *Activity::ALL
                    .get((tag - 16) as usize)
                    .ok_or("Actividad desconocida.")?,
            )?,
            _ => return Err("Orden desconocida."),
        }
        Ok(())
    }
}

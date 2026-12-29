//! The followed person and those around them, as the scenes ask for them.
use std::cmp::Reverse;

use strata_sim::campaign::{track_name, BreadWay, Campaign, EventKind, Life};
use strata_sim::demo_world::World;

use super::super::set::{Actor, Gesture};
use super::FRESH;
use crate::kit::ailments::Ailment;
use crate::kit::figures::Trade;
use crate::people::Kit;
use crate::scenery::{self, Point};
use crate::seasons::Season;

/// The followed person and what the scenes ask about them.
pub struct Seen<'a> {
    pub world: &'a World,
    pub campaign: &'a Campaign,
    pub life: &'a Life,
    pub id: usize,
    pub season: Season,
    /// How the island builds: the look of the houses and of what is in them.
    pub look: u8,
}

impl<'a> Seen<'a> {
    pub fn of(world: &'a World, id: usize) -> Option<Self> {
        let campaign = world.campaign()?;
        world.try_person(id)?;
        Some(Self {
            world,
            campaign,
            life: campaign.life(id)?,
            id,
            season: Season::at(world.month()),
            look: scenery::look_shown(campaign.era_index()),
        })
    }

    pub fn age(&self, id: usize) -> u32 {
        self.world.person(id).age(self.world.month())
    }

    pub fn alive(&self, id: usize) -> bool {
        self.world.person(id).died.is_none()
    }

    pub fn town(&self) -> usize {
        self.world.person(self.id).town
    }

    pub fn trade(&self, id: usize) -> Trade {
        self.campaign.job(id).map_or(Trade::None, |job| {
            Trade::of_track(track_name(usize::from(job.track)))
        })
    }

    /// Someone in the scene, with the tool of their trade in hand.
    pub fn actor(&self, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
        Actor::new(
            id,
            Kit::of(self.world, id).villager(false),
            gesture,
            at,
            yaw,
        )
    }

    /// The same with nothing in their hands.
    pub fn plain(&self, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
        self.actor(id, gesture, at, yaw).bare()
    }

    pub fn partner(&self) -> Option<usize> {
        self.world
            .person(self.id)
            .partner
            .filter(|&id| self.alive(id))
    }

    /// Who lives under the same roof, without the person: their partner first, then the rest
    /// from the oldest to the youngest.
    pub fn household(&self) -> Vec<usize> {
        let partner = self.partner();
        let mut home: Vec<usize> = self
            .campaign
            .household(self.life.household)
            .map(|home| home.members.clone())
            .unwrap_or_default();
        home.retain(|&id| id != self.id && self.alive(id));
        home.sort_by_key(|&id| (Some(id) != partner, self.world.person(id).born, id));
        home
    }

    /// Parents, partner and children, alive or not.
    pub fn close(&self) -> Vec<usize> {
        let person = self.world.person(self.id);
        let mut kin: Vec<usize> = person.parents.into_iter().flatten().collect();
        kin.extend(person.partner);
        kin.extend(&self.life.children);
        kin.retain(|&id| id != self.id);
        kin.dedup();
        kin
    }

    /// Who of the close family died in the last days, the latest first.
    pub fn lost(&self) -> Option<usize> {
        let today = self.campaign.day();
        self.close()
            .into_iter()
            .filter_map(|id| Some((self.campaign.life(id)?.died_day?, id)))
            .filter(|(day, _)| today.saturating_sub(*day) <= FRESH)
            .max()
            .map(|(_, id)| id)
    }

    /// Their child born in the last days.
    pub fn newborn(&self) -> Option<usize> {
        let today = self.campaign.day() as i32;
        self.life
            .children
            .iter()
            .copied()
            .filter(|&id| self.alive(id))
            .filter(|&id| {
                self.campaign
                    .life(id)
                    .is_some_and(|life| today - life.born_day <= FRESH as i32)
            })
            .max()
    }

    pub fn just_married(&self) -> bool {
        let today = self.campaign.day();
        self.partner().is_some()
            && self
                .life
                .history
                .iter()
                .rev()
                .filter_map(|&event| self.campaign.event(event))
                .take_while(|event| today.saturating_sub(event.day) <= FRESH)
                .any(|event| event.kind == EventKind::Marriage)
    }

    /// Whoever they get on with best in town, or worst: real neighbours, by what they think of
    /// them. With nobody known, somebody of about their age.
    pub fn neighbours(&self, best: bool, count: usize) -> Vec<usize> {
        let town = self.town();
        let mut known: Vec<(i8, usize)> = self
            .life
            .opinions
            .iter()
            .map(|&(id, opinion)| (opinion, id))
            .filter(|&(opinion, id)| {
                id != self.id
                    && self.alive(id)
                    && self.world.person(id).town == town
                    && self.age(id) >= 14
                    && (opinion >= 0) == best
            })
            .collect();
        known.sort_by_key(|&(opinion, id)| {
            let rank = i32::from(opinion);
            (Reverse(if best { rank } else { -rank }), id)
        });
        let mut out: Vec<usize> = known.into_iter().map(|(_, id)| id).take(count).collect();
        if out.len() < count {
            let more = self.others(count + out.len(), |age| age >= 16);
            out.extend(
                more.into_iter()
                    .filter(|id| !out.contains(id))
                    .collect::<Vec<_>>(),
            );
            out.truncate(count);
        }
        out
    }

    /// Others of the town whose age fits, the closest in age first, from outside the home.
    pub fn others(&self, count: usize, fits: impl Fn(u32) -> bool) -> Vec<usize> {
        let (mine, home) = (self.world.person(self.id).born, self.household());
        let mut found: Vec<(u32, usize)> = self
            .world
            .residents(self.town())
            .filter(|&id| id != self.id && fits(self.age(id)) && !home.contains(&id))
            .map(|id| (self.world.person(id).born.abs_diff(mine), id))
            .collect();
        found.sort_unstable();
        found.into_iter().map(|(_, id)| id).take(count).collect()
    }

    /// Others of the town on the same career.
    pub fn workmates(&self, count: usize) -> Vec<usize> {
        let trade = self.trade(self.id);
        self.others(usize::MAX, |age| age >= 14)
            .into_iter()
            .filter(|&id| self.trade(id) == trade)
            .take(count)
            .collect()
    }

    /// What someone is ill of: something of their own or what goes about the town.
    pub fn ill(&self, id: usize) -> Option<Ailment> {
        Ailment::of(self.campaign, id)
    }

    /// Someone of the town who is ill, their own first.
    pub fn patient(&self) -> Option<usize> {
        let hurt = |id: usize| {
            let life = self.campaign.life(id);
            life.is_some_and(|life| life.condition.is_some())
        };
        let ill = |id: &usize| self.ill(*id).is_some() || hurt(*id);
        self.household()
            .into_iter()
            .find(ill)
            .or_else(|| self.others(usize::MAX, |_| true).into_iter().find(ill))
    }

    /// Someone of the town in the trade that heals or teaches the faith.
    pub fn professional(&self, trade: Trade) -> Option<usize> {
        self.others(usize::MAX, |age| age >= 16)
            .into_iter()
            .find(|&id| self.trade(id) == trade)
    }

    /// The home's coins a head against what each of the island would have if all had the same,
    /// in hundredths.
    fn means(&self) -> u64 {
        let Some(home) = self.campaign.household(self.life.household) else {
            return 0;
        };
        let each = home.coins / home.members.len().max(1) as u64;
        let fair = self.campaign.circulating_coins() / self.world.population().max(1) as u64;
        each * 100 / fair.max(1)
    }

    /// How full the chest is, 0 to 3.
    pub fn chest(&self) -> u8 {
        match self.means() {
            0 => 0,
            1..=24 => 1,
            25..=119 => 2,
            _ => 3,
        }
    }

    /// What is on the table, 0 to 3: hunger empties it whatever is in the chest.
    pub fn food(&self) -> u8 {
        match (self.life.hunger, self.means()) {
            (40.., _) => 0,
            (12.., _) => 1,
            (_, 0..=9) => 1,
            (_, 150..) => 3,
            _ => 2,
        }
    }

    /// Whether the home eats its grain boiled, for want of an oven (the `goods` rules).
    pub fn boils(&self) -> bool {
        self.campaign.goods_enabled()
            && self.campaign.bread_way(self.life.household) == BreadWay::Boiled
    }

    pub fn hungry(&self) -> bool {
        self.life.hunger >= 40
    }

    pub fn sad(&self) -> bool {
        self.life.mood < 60
    }
}

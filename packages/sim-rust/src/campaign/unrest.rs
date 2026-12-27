//! Unrest (DESIGN §8.3), first slice. Each town has an unrest level from 0 to 1000 that rises
//! with hunger, the tax burden and the gap between rich and poor, and falls with the relief the
//! treasury hands out (alms and works). It fades a little every month. Past the first threshold
//! a protest is recorded; past the second a riot breaks out and the poor loot the well-off.
//! The looting moves coins between households, so `total_coins` never changes. Nothing here is
//! random.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    hunger_weight: i64,
    tax_weight: i64,
    gap_weight: i64,
    gap_floor: i64,
    relief_weight: i64,
    fade_percent: i64,
    protest_at: i64,
    riot_at: i64,
    after_riot: i64,
    loot: Loot,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Loot {
    from_permille: u64,
    exempt: u64,
    poor_below: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/unrest.json"))
            .expect("Strata unrest data");
        assert!((0..=100).contains(&rules.fade_percent));
        assert!(rules.protest_at < rules.riot_at && rules.riot_at <= 1_000);
        assert!(rules.after_riot < rules.riot_at && rules.loot.from_permille <= 1_000);
        rules
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnrestTotals {
    pub protests: u32,
    pub riots: u32,
    pub looted: u64,
}

/// Percent of last month's unrest that carries over.
pub(super) fn fade_percent() -> i64 {
    rules().fade_percent
}

/// The monthly pushes on a town's unrest, summed over `months`: hunger, the levy the street
/// felt, the gap between the richest tenth and the rest, resentment after disasters and era
/// rules; `relief` is what alms took away. A reading for reports: no rule uses the sums.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnrestParts {
    pub months: u32,
    pub hunger: i64,
    pub levy: i64,
    pub gap: i64,
    pub grievance: i64,
    pub era: i64,
    /// Households under garnishment (credit rules).
    pub debt: i64,
    /// Forced labour (hands rules).
    pub labour: i64,
    pub relief: i64,
}

impl UnrestParts {
    fn add(&mut self, other: Self) {
        self.months += other.months;
        self.hunger += other.hunger;
        self.levy += other.levy;
        self.gap += other.gap;
        self.grievance += other.grievance;
        self.era += other.era;
        self.debt += other.debt;
        self.labour += other.labour;
        self.relief += other.relief;
    }
}

impl Campaign {
    pub fn unrest_enabled(&self) -> bool {
        self.unrest_on
    }

    pub fn unrest(&self, town: usize) -> u32 {
        self.unrest.get(town).copied().unwrap_or(0)
    }

    /// Riots in a town since the start of the game.
    pub fn town_riots(&self, town: usize) -> u32 {
        self.riots_by_town[town]
    }

    pub fn unrest_totals(&self) -> UnrestTotals {
        self.unrest_totals
    }

    /// Month's end: update each town's unrest from what the month did to it.
    /// What has pushed and eased the town's unrest, summed over the game (read-only).
    pub fn unrest_parts(&self, town: usize) -> UnrestParts {
        self.unrest_parts[town]
    }

    pub(super) fn monthly_unrest(&mut self, world: &World) {
        if !self.unrest_on {
            return;
        }
        let rule = rules();
        let mut hungry = [0i64; MAX_TOWNS];
        for &id in &world.living {
            if self.lives[id].hunger >= 40 {
                hungry[world.people[id].town] += 1;
            }
        }
        for town in 0..self.town_count {
            let people = i64::from(world.towns[town].population).max(1);
            let mut coins: Vec<u64> = self
                .active_homes
                .iter()
                .filter(|&&id| self.homes[id].town == town)
                .map(|&id| self.homes[id].coins)
                .collect();
            coins.sort_unstable();
            let all: u64 = coins.iter().sum();
            let top = coins.len().div_ceil(10);
            let rich: u64 = coins.iter().rev().take(top).sum();
            let share = (rich * 1_000)
                .checked_div(all)
                .map_or(0, |share| share as i64);
            let parts = UnrestParts {
                months: 1,
                hunger: hungry[town] * 1_000 / people * rule.hunger_weight,
                levy: self.levied[town] as i64 * rule.tax_weight / people,
                gap: (share - rule.gap_floor).max(0) * rule.gap_weight / 10,
                grievance: self.grievance_pressure(town),
                era: self.era_unrest_pressure(town),
                debt: self.credit_pressure(town),
                labour: self.labour_pressure(town),
                relief: self.relief[town] as i64 * rule.relief_weight / people,
            };
            let pressure = parts.hunger
                + parts.levy
                + parts.gap
                + parts.grievance
                + parts.era
                + parts.debt
                + parts.labour;
            let relief = parts.relief;
            self.unrest_parts[town].add(parts);
            self.levied[town] = 0;
            self.relief[town] = 0;
            let level = (i64::from(self.unrest[town]) * rule.fade_percent / 100 + pressure
                - relief)
                .clamp(0, 1_000);
            self.unrest[town] = level as u32;
            // Chronicle only (no rule reads a cause): an episode that starts while disaster
            // resentment is at least half the pressure names that disaster as its cause.
            let grief = self.grievance_pressure(town);
            let opener =
                if self.unrest_episode[town].is_none() && grief > 0 && grief * 2 >= pressure {
                    self.disaster_cause[town]
                } else {
                    None
                };
            if level >= rule.riot_at {
                self.unrest_episode[town] = self.unrest_episode[town].or(opener);
                self.riot(world, town);
            } else if level >= rule.protest_at && !self.protesting[town] {
                self.unrest_totals.protests += 1;
                let event = self.event_add(
                    EventKind::Unrest,
                    Some(town),
                    &[],
                    self.unrest_episode[town].or(opener),
                    format!(
                        "Protestas en {}: el descontento llega a {level}.",
                        TOWN_NAMES[town]
                    ),
                );
                self.last_unrest[town] = Some(event);
                self.unrest_episode[town] = Some(event);
            }
            self.protesting[town] = level >= rule.protest_at;
            // Once unrest falls below where a riot leaves it, the episode is over: the next
            // protest starts a thread of its own instead of extending a century-long chain.
            if level < rule.after_riot {
                self.unrest_episode[town] = None;
            }
        }
    }

    /// The poor take a share of what the well-off hold above the exemption.
    fn riot(&mut self, world: &World, town: usize) {
        self.posito_concede(town);
        let rule = &rules().loot;
        let mut taken = 0;
        let mut poor = Vec::new();
        let homes: Vec<usize> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&id| self.homes[id].town == town)
            .collect();
        let mut levies = Vec::new();
        let (poor_below, exempt) = (self.indexed(rule.poor_below), self.indexed(rule.exempt));
        for id in homes {
            let coins = self.homes[id].coins;
            if coins < poor_below {
                poor.push(id);
            } else if coins > exempt {
                let loot = (coins - exempt) * rule.from_permille / 1_000;
                levies.push((id, loot));
                taken += loot;
            }
        }
        if poor.is_empty() || taken == 0 {
            // Nobody to give it to or nothing to take: it ends in shouting.
            self.unrest[town] = rules().after_riot as u32;
            return;
        }
        for (id, loot) in levies {
            self.homes[id].coins -= loot;
        }
        let share = taken / poor.len() as u64;
        let mut left = taken;
        for &id in &poor {
            self.homes[id].coins += share;
            left -= share;
        }
        self.homes[poor[0]].coins += left;
        self.unrest_totals.riots += 1;
        self.riots_month[town] += 1;
        self.riots_by_town[town] += 1;
        self.unrest_totals.looted += taken;
        self.unrest[town] = rules().after_riot as u32;
        let event = self.event_add(
            EventKind::Unrest,
            Some(town),
            &[],
            self.unrest_episode[town],
            format!(
                "Motín en {}: {} hogares pobres se reparten {taken} monedas de los acomodados.",
                TOWN_NAMES[town],
                poor.len()
            ),
        );
        self.last_unrest[town] = Some(event);
        self.unrest_episode[town] = Some(event);
        self.credit_riot(town, &poor, event);
        let _ = world;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled() -> (World, Campaign) {
        let options = CampaignOptions {
            careers: false,
            trade: false,
            state: true,
            justice: false,
            rumors: false,
            unrest: true,
            polity: false,
            council: false,
            rebellion: false,
            diplomacy: false,
            migration: false,
            funerals: false,
            floods: false,
            spoilage: false,
            epidemics: false,
            volcano: false,
            fire: false,
            damage: false,
            aftermath: false,
            economy: false,
            traits: false,
            era_rules: false,
            discoveries: false,
            land: false,
            offices: false,
            later_eras: false,
            letters: false,
            politics: false,
            learned_health: false,
            treasury: false,
            posito: false,
            hamlets: false,
            building: false,
            husbandry: false,
            wounds: false,
            largesse: false,
            charters: false,
            districts: false,
            empty_hamlets: false,
            indexation: false,
            ecology: false,
            mint: false,
            price_signal: false,
            diseases: false,
            climate: false,
            diet: false,
            credit: false,
            choices: false,
            hands: false,
            posts: false,
            codes: false,
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        for _ in 0..DAYS_PER_MONTH * 2 {
            world.advance_day();
        }
        let campaign = world.campaign.take().unwrap();
        (world, campaign)
    }

    #[test]
    fn a_riot_moves_coins_from_the_comfortable_to_the_poor_and_makes_none() {
        let (world, mut campaign) = settled();
        let town = 0;
        let homes: Vec<usize> = campaign
            .active_homes
            .iter()
            .copied()
            .filter(|&id| campaign.homes[id].town == town)
            .collect();
        let (rich, poor) = (homes[0], homes[1]);
        campaign.homes[rich].coins = 60_000;
        campaign.homes[poor].coins = 10;
        let (coins, before_poor) = (campaign.total_coins(), campaign.homes[poor].coins);
        campaign.unrest[town] = 1_000;
        campaign.relief[town] = 0;
        campaign.monthly_unrest(&world);
        assert_eq!(campaign.total_coins(), coins);
        assert!(campaign.homes[rich].coins < 60_000);
        assert!(campaign.homes[poor].coins > before_poor);
        assert_eq!(campaign.unrest_totals().riots, 1);
        assert_eq!(campaign.unrest(town), rules().after_riot as u32);
    }

    #[test]
    fn relief_calms_a_town_and_hunger_inflames_it() {
        let (world, mut campaign) = settled();
        campaign.unrest = [300; MAX_TOWNS];
        campaign.relief[0] = 40 * u64::from(world.towns[0].population);
        campaign.monthly_unrest(&world);
        let calmed = campaign.unrest(0);
        campaign.unrest = [300; MAX_TOWNS];
        for (i, &id) in world
            .living
            .iter()
            .filter(|&&id| world.people[id].town == 0)
            .enumerate()
        {
            campaign.lives[id].hunger = if i % 10 == 0 { 90 } else { 0 };
        }
        campaign.relief[0] = 0;
        campaign.monthly_unrest(&world);
        let faded = 300 * rules().fade_percent as u32 / 100;
        assert!(calmed < faded);
        assert!(campaign.unrest(0) > faded, "{}", campaign.unrest(0));
    }

    #[test]
    fn a_riot_with_nobody_poor_takes_nothing_from_the_rich() {
        let (world, mut campaign) = settled();
        for &id in &campaign.active_homes.clone() {
            campaign.homes[id].coins = 50_000; // plenty to take, nobody to give it to
        }
        let coins = campaign.total_coins();
        campaign.unrest[0] = 1_000;
        campaign.monthly_unrest(&world);
        assert_eq!(campaign.total_coins(), coins);
        assert_eq!(campaign.unrest_totals().looted, 0);
    }

    fn last_unrest_event(campaign: &Campaign) -> &Event {
        campaign
            .events()
            .rfind(|e| e.kind == EventKind::Unrest)
            .expect("an unrest event")
    }

    #[test]
    fn a_calm_month_ends_the_episode_so_the_next_protest_starts_a_new_thread() {
        let (world, mut campaign) = settled();
        let old = campaign.event_add(EventKind::Unrest, Some(0), &[], None, "motín".into());
        campaign.last_unrest[0] = Some(old);
        campaign.unrest_episode[0] = Some(old);
        campaign.unrest[0] = 0;
        campaign.relief[0] = 40 * u64::from(world.towns[0].population);
        campaign.monthly_unrest(&world);
        assert!(campaign.unrest(0) < rules().after_riot as u32);
        assert_eq!(campaign.unrest_episode[0], None, "calm closes the episode");
        assert_eq!(
            campaign.last_unrest[0],
            Some(old),
            "depositions still see the last unrest"
        );
        campaign.unrest[0] = 500;
        campaign.protesting[0] = false;
        campaign.monthly_unrest(&world);
        assert!(campaign.unrest_totals().protests >= 1);
        assert_eq!(last_unrest_event(&campaign).cause, None);
    }

    #[test]
    fn a_protest_driven_by_disaster_resentment_names_the_disaster() {
        let (world, mut campaign) = settled();
        campaign.aftermath_on = true;
        let flood = campaign.event_add(EventKind::Flood, Some(0), &[], None, "crecida".into());
        campaign.disaster_cause[0] = Some(flood);
        campaign.grievance[0] = 900;
        campaign.unrest[0] = 0;
        campaign.monthly_unrest(&world);
        assert!(campaign.unrest(0) >= rules().protest_at as u32);
        let protest = last_unrest_event(&campaign);
        assert_eq!(protest.cause, Some(flood));
        assert_eq!(campaign.unrest_episode[0], Some(protest.id));
        assert_eq!(campaign.last_unrest[0], Some(protest.id));
    }

    #[test]
    fn an_ongoing_episode_keeps_its_own_chain_even_after_a_disaster() {
        let (world, mut campaign) = settled();
        campaign.aftermath_on = true;
        let riot = campaign.event_add(EventKind::Unrest, Some(0), &[], None, "motín".into());
        let flood = campaign.event_add(EventKind::Flood, Some(0), &[], None, "crecida".into());
        campaign.unrest_episode[0] = Some(riot);
        campaign.disaster_cause[0] = Some(flood);
        campaign.grievance[0] = 900;
        campaign.unrest[0] = 0;
        campaign.monthly_unrest(&world);
        assert_eq!(last_unrest_event(&campaign).cause, Some(riot));
    }

    #[test]
    fn a_riot_with_nothing_to_share_changes_no_balance() {
        let (world, mut campaign) = settled();
        for &id in &campaign.active_homes.clone() {
            campaign.homes[id].coins = 5_000; // nobody poor, nobody above the exemption
        }
        let before: Vec<u64> = campaign.homes.iter().map(|h| h.coins).collect();
        campaign.unrest[0] = 1_000;
        campaign.monthly_unrest(&world);
        let after: Vec<u64> = campaign.homes.iter().map(|h| h.coins).collect();
        assert_eq!(before, after);
        assert_eq!(campaign.unrest_totals().riots, 0);
    }
}

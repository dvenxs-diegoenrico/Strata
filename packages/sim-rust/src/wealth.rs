//! Read-only view of how money is spread over households (DESIGN §6.5 mobility charts).
//! Integer maths only; nothing here writes simulation state.
use crate::campaign::Campaign;
use crate::demo_world::World;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WealthStats {
    pub households: u32,
    /// Coins the households hold, in the purse and in the bank.
    pub household_coins: u64,
    /// Coins held by town treasuries.
    pub treasury_coins: u64,
    pub median: u64,
    pub richest: u64,
    /// Percent of household coins held by the richest 1 % and 10 % of households.
    pub top1_percent: u32,
    pub top10_percent: u32,
    /// Gini coefficient in permille (0 = equal, 1000 = one household owns everything).
    pub gini_permille: u32,
}

pub fn wealth(world: &World) -> WealthStats {
    let Some(campaign) = world.campaign() else {
        return WealthStats::default();
    };
    wealth_of(world, campaign)
}

pub(crate) fn wealth_of(world: &World, campaign: &Campaign) -> WealthStats {
    let mut seen = BTreeSet::new();
    let mut coins: Vec<u64> = Vec::new();
    for (id, person) in world.people() {
        if person.died.is_some() {
            continue;
        }
        let Some(home) = campaign.life(id).map(|life| life.household) else {
            continue;
        };
        if seen.insert(home) {
            // What a household has in the bank is its own too (credit rules; 0 without banks).
            let purse = campaign.household(home).map_or(0, |home| home.coins);
            let owned = campaign.holdings_worth(home);
            coins.push(purse + campaign.household_deposit(home) + owned);
        }
    }
    coins.sort_unstable();
    let n = coins.len();
    let total: u64 = coins.iter().sum();
    let treasury_coins = (0..crate::demo_world::TOWN_COUNT)
        .map(|town| campaign.treasury(town))
        .sum();
    if n == 0 || total == 0 {
        return WealthStats {
            households: n as u32,
            treasury_coins,
            ..Default::default()
        };
    }
    let top = |count: usize| {
        (coins
            .iter()
            .rev()
            .take(count)
            .map(|&c| u128::from(c))
            .sum::<u128>()
            * 100
            / u128::from(total)) as u32
    };
    // G = sum((2i - n - 1) * x_i) / (n * sum x) over ascending x, i from 1.
    let weighted: i128 = coins
        .iter()
        .enumerate()
        .map(|(i, &c)| (2 * (i as i128 + 1) - n as i128 - 1) * i128::from(c))
        .sum();
    WealthStats {
        households: n as u32,
        household_coins: total,
        treasury_coins,
        median: coins[n / 2],
        richest: coins[n - 1],
        top1_percent: top((n / 100).max(1)),
        top10_percent: top((n / 10).max(1)),
        gini_permille: (weighted.max(0) * 1_000 / (n as i128 * i128::from(total))) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::Difficulty;

    #[test]
    fn a_fresh_world_is_nearly_equal() {
        let world = World::new_campaign(42, 1_100, Difficulty::Gentle);
        let stats = wealth(&world);
        assert!(stats.households > 100);
        assert!(stats.gini_permille < 50, "{stats:?}");
        assert_eq!(stats.treasury_coins, 0);
    }
}

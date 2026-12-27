//! What resident rulers do with a town's hands and posts (`data/world/govern.json`): one decision a
//! month, with the same acts a player has. They know people only by what is said of them. No dice.
//!
//! A town whose ruler the player is (`choices`) is left to the player, and one the player gave an
//! order to is left as ordered for a year.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

const FAMILY: usize = 2;
const ORDER: usize = 5;
const FAIRNESS: usize = 6;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    heard_ability: [u32; 3],
    kin_weight: u32,
    dismiss_at: i8,
    hungry_days: u64,
    hungry_step: u32,
    unseen_thefts: u32,
    watch_step: u32,
    reserve_times: u64,
    works_step: u32,
    back_step: u32,
    most_permille: u32,
    order_over: u32,
    fairness_under: u32,
    player_days: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/govern.json"))
            .expect("Strata govern data");
        let _ = &rules.note;
        // Orders go in steps of 1 % of the town.
        for step in [
            rules.hungry_step,
            rules.watch_step,
            rules.works_step,
            rules.back_step,
        ] {
            assert!(step > 0 && step % 10 == 0, "steps of 10 permille");
        }
        assert!(rules.most_permille >= 1_000 && rules.player_days <= 100 * DAYS_PER_YEAR);
        rules
    })
}

/// A value as a share of 100.
fn percent(value: u8) -> u32 {
    u32::from(value) * 100 / 255
}

/// Up to `most` permille moved from one area to another, never taking `from` under `floor`.
fn shift(shares: &mut [u32; 5], from: Area, to: Area, most: u32, floor: u32) -> u32 {
    let moved = shares[from as usize].saturating_sub(floor).min(most) / 10 * 10;
    shares[from as usize] -= moved;
    shares[to as usize] += moved;
    moved
}

impl Campaign {
    /// Remembers that the player ordered this town, so its ruler lets the order stand.
    pub(super) fn note_player_order(&mut self, town: usize) {
        self.player_until[town] = self.day + rules().player_days;
    }

    /// Each resident ruler's decision of the month.
    pub(super) fn monthly_rulers(&mut self, world: &World) {
        if !self.hands_on {
            return;
        }
        let unseen = std::mem::take(&mut self.unseen_thefts);
        if self.quiet_rulers {
            return;
        }
        for (town, unseen) in unseen.into_iter().enumerate().take(self.town_count) {
            let Some(ruler) = self.seat(town).map(|seat| seat.ruler) else {
                continue;
            };
            let player = self.choices_on && self.followed == Some(ruler);
            if player || self.day < self.player_until[town] || world.towns[town].population == 0 {
                continue;
            }
            if self.posts_on
                && (self.fill_post(world, town, ruler) || self.drop_post(world, town, ruler))
            {
                continue;
            }
            self.rule_hands(world, town, ruler, unseen);
        }
    }

    /// Fills the first empty post there is someone for.
    fn fill_post(&mut self, world: &World, town: usize, ruler: usize) -> bool {
        let Some(post) = Post::ALL
            .into_iter()
            .find(|&post| self.has_place_for(town, post) && self.holder(town, post).is_none())
        else {
            return false;
        };
        let rule = rules();
        let kin = percent(self.lives[ruler].values[FAMILY]) * rule.kin_weight;
        let best = self
            .eligible(world, town)
            .into_iter()
            .map(|id| {
                let heard = rule.heard_ability[self.heard_of(id, post)[0]];
                let family = self.kinship(world, ruler, id).map_or(0, |_| kin);
                (heard + family, self.suits(id, post), std::cmp::Reverse(id))
            })
            .max();
        let Some((_, _, std::cmp::Reverse(person))) = best else {
            return false;
        };
        self.take_post(world, town, post, person);
        true
    }

    /// Takes a post from the first holder who thinks badly enough of the ruler.
    fn drop_post(&mut self, world: &World, town: usize, ruler: usize) -> bool {
        let hostile = Post::ALL.into_iter().find(|&post| {
            self.holder(town, post).is_some_and(|holder| {
                self.lives[holder.person]
                    .opinions
                    .iter()
                    .any(|&(id, value)| id == ruler && value <= rules().dismiss_at)
            })
        });
        if let Some(post) = hostile {
            self.leave_post(world, town, post);
        }
        hostile.is_some()
    }

    fn rule_hands(&mut self, world: &World, town: usize, ruler: usize, unseen: u32) {
        let rule = rules();
        let people = u64::from(world.towns[town].population);
        let eaten = people * u64::from(intervention::GRAIN_PER_DAY);
        let hungry = u64::from(self.markets[town].grain) < eaten * rule.hungry_days;
        let targets = self.hand_orders(town).targets;
        let (extra, pay) = self.hire(world, town, targets);
        let values = &self.lives[ruler].values;
        let hard = percent(values[ORDER]) > rule.order_over
            && percent(values[FAIRNESS]) < rule.fairness_under;
        if self.hand_orders(town).forced {
            if !hungry || self.treasury[town] >= 2 * pay {
                self.force_hands(town, false);
                return;
            }
        } else if hard && hungry && extra > 0 && self.treasury[town] < pay {
            self.force_hands(town, true);
            return;
        }
        let default = self.default_shares(town);
        let mut wanted = targets;
        let most = |area: Area| {
            (default[area as usize] * rule.most_permille / 1_000)
                .saturating_sub(targets[area as usize])
        };
        if hungry {
            let mut left = rule.hungry_step;
            for (area, part) in [(Area::Works, 2), (Area::Watch, 1), (Area::Woods, 1)] {
                let floor = default[area as usize] / part;
                left -= shift(&mut wanted, area, Area::Fields, left, floor);
            }
        } else if unseen >= rule.unseen_thefts {
            let step = rule.watch_step.min(most(Area::Watch));
            shift(&mut wanted, Area::Fields, Area::Watch, step, 0);
        } else if self.treasury[town] > self.works_reserve(world, town) * rule.reserve_times {
            let step = rule.works_step.min(most(Area::Works));
            shift(&mut wanted, Area::Fields, Area::Works, step, 0);
        } else {
            wanted = hands::approach(targets, default, rule.back_step);
        }
        if wanted != targets {
            self.aim_hands(town, wanted);
        }
    }
}

impl World {
    /// Leaves every town as it is, for tests that compare games with and without rulers.
    #[doc(hidden)]
    pub fn quiet_rulers(&mut self, quiet: bool) {
        if let Some(campaign) = self.campaign.as_mut() {
            campaign.quiet_rulers = quiet;
        }
    }
}

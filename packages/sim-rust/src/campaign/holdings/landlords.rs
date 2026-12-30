//! How a very old rent debt ends (`data/world/landlords.json`). An owner who neither forgave nor put
//! anybody out after three months waited for ever, and some families came to owe twenty years.
//! Now whoever waited ends it in their own way, which comes from who they are and from what they
//! have lived: the patient wait longer; the severe put the family out, the kind write it all off,
//! and those between them agree on a part. A debt lost hardens; having been put out or forgiven
//! oneself softens. No dice. Switched on per game (`CampaignOptions::landlords`, needs `holdings`;
//! bit 17 of the save's second flag word), so earlier saves replay as they did.
use super::felt::{FORGIVEN, SETTLED};
use super::*;

/// The place of patience in `Life::traits` (`rules.rs`).
const PATIENT: usize = 6;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Waits {
    quick: u64,
    usual: u64,
    slow: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Ways {
    #[serde(default)]
    note: String,
    /// Months of rent owed at which a debt is very old, by the owner's patience.
    rents: Waits,
    quick_below: u8,
    slow_from: u8,
    /// Severity from which an owner puts out, and below which they write it off.
    hard_from: i64,
    soft_below: i64,
    dislike_at: i8,
    dislike: i64,
    like_at: i8,
    like: i64,
    /// Months of rent still owed after an agreement.
    keep_rents: u64,
    /// What life with rents teaches, in points of severity.
    lost: i32,
    repaid: i32,
    spared: i32,
    put_out: i32,
    lived_max: i32,
    fade_months: u32,
    thanks_all: i8,
    thanks_part: i8,
    writes_off: String,
    settles: String,
    puts_out: String,
}

fn ways() -> &'static Ways {
    static WAYS: OnceLock<Ways> = OnceLock::new();
    WAYS.get_or_init(|| {
        let ways: Ways =
            serde_json::from_str(include_str!("../../../../../data/world/landlords.json"))
                .expect("Strata landlords data");
        let waits = &ways.rents;
        assert!(
            ways.keep_rents < waits.quick
                && waits.quick <= waits.usual
                && waits.usual <= waits.slow
                && ways.soft_below <= ways.hard_from
                && ways.lived_max >= 0
                && ways.fade_months > 0,
            "landlords data out of range"
        );
        let _ = &ways.note;
        ways
    })
}

/// How somebody ends a very old debt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    WritesOff,
    Settles,
    PutsOut,
}

/// What a person has lived with rents, in points of severity, and how debts have ended.
#[derive(Debug, Clone, Default)]
pub(super) struct Landlords {
    pub(super) on: bool,
    lived: BTreeMap<usize, i32>,
    ended: [u32; 3],
}

impl Campaign {
    pub(in super::super) fn landlords_turn_on(&mut self) {
        ways();
        self.holdings.landlords.on = true;
    }

    pub fn landlords_enabled(&self) -> bool {
        self.holdings.landlords.on
    }

    /// Very old debts so far: written off, settled and ended by putting a family out.
    pub fn old_debts_ended(&self) -> [u32; 3] {
        self.holdings.landlords.ended
    }

    /// What life with rents has made of somebody: over 0 harder, under it softer.
    pub fn lived_with_rents(&self, person: usize) -> i32 {
        let lived = &self.holdings.landlords.lived;
        lived.get(&person).copied().unwrap_or(0)
    }

    /// Months of rent that somebody lets a debt grow to.
    pub fn waits_for_rents(&self, person: usize) -> u64 {
        let way = ways();
        match self.lives[person].traits[PATIENT] {
            patience if patience < way.quick_below => way.rents.quick,
            patience if patience >= way.slow_from => way.rents.slow,
            _ => way.rents.usual,
        }
    }

    /// How somebody would end the very old debt of a family led by `debtor`; without one, how they
    /// treat people they have no opinion of.
    pub fn ending_by(&self, owner: usize, debtor: Option<usize>) -> Ending {
        let way = ways();
        let opinion = debtor.map_or(0, |id| self.opinion_of(owner, id));
        let mut severity = self.greed(owner) as i64 + i64::from(self.lived_with_rents(owner));
        if opinion <= way.dislike_at {
            severity += way.dislike;
        } else if opinion >= way.like_at {
            severity -= way.like;
        }
        if severity >= way.hard_from {
            Ending::PutsOut
        } else if severity < way.soft_below {
            Ending::WritesOff
        } else {
            Ending::Settles
        }
    }

    fn live_rents(&mut self, person: usize, points: i32) {
        if self.holdings.landlords.on {
            let most = ways().lived_max;
            let lived = self.holdings.landlords.lived.entry(person).or_insert(0);
            *lived = (*lived + points).clamp(-most, most);
        }
    }

    /// A tenant was forgiven or put out: the grown members keep it.
    pub(super) fn tenant_learns(&mut self, world: &World, home: usize, out: bool) {
        if !self.holdings.landlords.on {
            return;
        }
        let points = if out { ways().put_out } else { ways().spared };
        for id in self.homes[home].members.clone() {
            if world.people[id].age(world.month) >= 16 {
                self.live_rents(id, points);
            }
        }
    }

    /// An owner was paid what had been owed for months.
    pub(super) fn owner_was_repaid(&mut self, house: usize) {
        if let Some(owner) = self.landlord(house) {
            self.live_rents(owner, ways().repaid);
        }
    }

    /// Time wears off what was lived.
    pub(super) fn landlords_month(&mut self) {
        let month = self.day / DAYS_PER_MONTH;
        if self.holdings.landlords.on && month.is_multiple_of(ways().fade_months) {
            self.holdings.landlords.lived.retain(|_, lived| {
                *lived -= lived.signum();
                *lived != 0
            });
        }
    }

    /// Whoever would go on waiting ends a very old debt their own way. Says whether they did.
    pub(super) fn end_old_debt(&mut self, world: &World, home: usize, house: usize) -> bool {
        let Some(owner) = self.landlord(house).filter(|_| self.landlords_enabled()) else {
            return false;
        };
        let way = ways();
        let rent = self.holdings.all[house].rent.max(1);
        let rents = self.owed(home) / rent;
        if rents < self.waits_for_rents(owner) {
            return false;
        }
        let ending = self.ending_by(owner, self.head_of(world, home));
        self.holdings.landlords.ended[ending as usize] += 1;
        let (line, thanks, tone) = match ending {
            Ending::WritesOff => (&way.writes_off, way.thanks_all, Some(FORGIVEN)),
            Ending::Settles => (&way.settles, way.thanks_part, Some(SETTLED)),
            Ending::PutsOut => (&way.puts_out, 0, None),
        };
        let line = line
            .replace("{rents}", &rents.to_string())
            .replace("{kept}", &way.keep_rents.to_string());
        let cause = self.holdings.arrears.get(&home).and_then(|owed| owed.event);
        if ending == Ending::PutsOut {
            self.put_out(world, home, house, cause, &line);
        } else {
            self.tell_rent(world, home, house, &line, cause, tone);
            let left = if ending == Ending::Settles {
                rent * way.keep_rents
            } else {
                0
            };
            self.agree_on(home, left);
            self.tenant_learns(world, home, false);
            if let Some(head) = self.head_of(world, home) {
                self.move_opinion(head, owner, thanks);
            }
        }
        self.live_rents(owner, way.lost);
        true
    }
}

#[cfg(test)]
mod tests;

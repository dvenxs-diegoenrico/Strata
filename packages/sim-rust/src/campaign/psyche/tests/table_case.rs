//! A town with a table for the hungry, for the tests of what it is to people.
use super::super::super::customs::Asked;
use super::anniversary::{famine_in, lived};
use super::*;

pub(super) const TOWN: usize = 0;
pub(super) const YES: usize = 0;
pub(super) const NO: usize = 1;
pub(super) const NOBODY: [usize; 0] = [];

/// The first town, where nobody is hungry or known to anybody and every home has bread for a year.
pub(super) struct Case {
    pub(super) world: World,
    /// Adults of the town, each of a different home.
    pub(super) adults: Vec<usize>,
}

pub(super) fn case() -> Case {
    let world = island(1_100);
    let adults = neighbours(&world, TOWN, 12);
    Case { world, adults }.fed()
}

/// The same town after a famine whose day of remembrance is that of the first catch, and the famine.
pub(super) fn case_after_a_famine() -> (Case, usize) {
    let mut world = island(1_100);
    campaign(&mut world).day = DAYS_PER_YEAR + 60;
    let famine = famine_in(world, &[]);
    assert_eq!(famine.about % DAYS_PER_YEAR, 60);
    let adults = neighbours(&famine.world, TOWN, 12);
    let world = famine.world;
    (Case { world, adults }.fed(), famine.event)
}

impl Case {
    /// These lost somebody in a calamity. Every other of the town lived it too, and lost nobody.
    pub(super) fn mourn(&mut self, event: usize, who: &[usize]) {
        let all = self.world.residents(TOWN);
        let holds: Vec<_> = all
            .map(|id| (id, lived(event, who.contains(&id))))
            .collect();
        with(&mut self.world, |campaign, world| {
            campaign.test_holds(world, &holds)
        });
    }

    pub(super) fn fed(mut self) -> Self {
        for &id in &self.adults {
            aged(&mut self.world, id, 40);
        }
        let campaign = campaign(&mut self.world);
        for life in &mut campaign.lives {
            life.hunger = 0;
            life.traits[3] = 0;
        }
        for home in campaign.active_homes.clone() {
            campaign.homes[home].coins = 365 * campaign.bread_cost(home);
        }
        campaign.markets[TOWN].grain = 100_000;
        self
    }

    pub(super) fn campaign(&self) -> &Campaign {
        self.world.campaign().unwrap()
    }

    /// Somebody went hungry, and it has been judged. Nobody feels anything of it any more.
    pub(super) fn went_hungry(&mut self, who: usize) -> usize {
        let told = tell(&mut self.world, EventKind::Hunger, TOWN, &[who]);
        self.forget();
        told
    }

    pub(super) fn forget(&mut self) {
        let campaign = campaign(&mut self.world);
        let people: Vec<usize> = (0..campaign.lives.len()).collect();
        campaign.psyche_forget(&people);
        for mind in &mut campaign.psyche.minds {
            mind.stirred = None;
        }
    }

    /// Begins one over a hunger. Nobody has judged it yet.
    pub(super) fn begins(&mut self, who: usize, cause: usize, kind: CustomKind) -> usize {
        let otherwise = None;
        let ask = Asked::Begin {
            kind,
            cause,
            otherwise,
        };
        with(&mut self.world, |campaign, world| {
            campaign.act_custom(world, who, ask, YES, true)
        });
        self.last()
    }

    pub(super) fn last(&self) -> usize {
        let last = self
            .campaign()
            .events
            .iter()
            .rfind(|of| of.kind == EventKind::Custom);
        last.unwrap().id
    }

    /// The first adult keeps one over the hunger of the second, and nobody feels anything of it any
    /// more. Those who think well of them pay.
    pub(super) fn kept(payers: &[usize]) -> Self {
        let mut case = case();
        let hungry = case.went_hungry(case.adults[1]);
        case.begins(case.adults[0], hungry, CustomKind::FirstCatch);
        for &place in payers {
            case.likes(case.adults[place], case.adults[0], 20);
        }
        case.forget();
        case
    }

    /// Somebody begins one over the hunger of another. Nobody has judged it yet.
    pub(super) fn begun(&mut self, founder: usize, hungry: usize) -> usize {
        let cause = self.went_hungry(hungry);
        self.begins(founder, cause, CustomKind::FirstCatch)
    }

    /// Somebody of age who lives with this one.
    pub(super) fn grown_at_home(&mut self, who: usize) -> usize {
        let mate = self.at_home(who)[0];
        aged(&mut self.world, mate, 30);
        mate
    }

    pub(super) fn likes(&mut self, who: usize, keeper: usize, opinion: i8) {
        campaign(&mut self.world).lives[who].opinions = vec![(keeper, opinion)];
    }

    pub(super) fn hungry(&mut self, who: &[usize]) {
        for &id in who {
            campaign(&mut self.world).lives[id].hunger = 40;
        }
    }

    pub(super) fn custom(&self) -> &Custom {
        self.campaign().customs(TOWN).next().unwrap()
    }

    /// The next day of the table comes, as `advance_day` has it, and is not over yet.
    pub(super) fn comes(&mut self) -> usize {
        let days = self.campaign().days_to_table(self.custom());
        with(&mut self.world, |campaign, world| {
            campaign.day += days;
            world.month = campaign.day / DAYS_PER_MONTH;
            let thought = campaign.thought_before_tables(world);
            campaign.lay_tables(world);
            campaign.psyche_fed(thought);
        });
        self.last()
    }

    pub(super) fn lay(&mut self) -> usize {
        let told = self.comes();
        day_ends(&mut self.world);
        told
    }

    pub(super) fn no_bread(&mut self) {
        campaign(&mut self.world).markets[TOWN].grain = 0;
    }

    pub(super) fn goes(&mut self, who: usize) {
        dies(&mut self.world, who, DeathCause::OldAge, None);
        self.forget();
    }

    pub(super) fn felt(&self, person: usize) -> Vec<(Feeling, u8)> {
        let felt = Feeling::ALL
            .into_iter()
            .zip(mind(&self.world, person).feelings);
        felt.filter(|&(_, level)| level > 0).collect()
    }

    /// Everybody who feels something, but these.
    pub(super) fn moved_but(&self, but: &[usize]) -> Vec<usize> {
        let all = 0..self.campaign().lives.len();
        all.filter(|id| !but.contains(id) && !self.felt(*id).is_empty())
            .collect()
    }

    pub(super) fn remembered(&self, person: usize) -> Vec<(usize, Feeling)> {
        let memories = mind(&self.world, person).memories.iter();
        memories.map(|of| (of.event, of.feeling)).collect()
    }

    /// The home of these but for them.
    pub(super) fn at_home(&self, who: usize) -> Vec<usize> {
        let campaign = self.campaign();
        let members = &campaign.homes[campaign.lives[who].household].members;
        members.iter().copied().filter(|&id| id != who).collect()
    }
}

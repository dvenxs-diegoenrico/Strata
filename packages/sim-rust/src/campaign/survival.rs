//! Fending for oneself (`data/people/survival.json`). Most who starved beside a full granary were
//! children with nobody to keep them, or homes whose wages did not reach; what each of them was
//! like changed nothing. With this layer everyone, whoever they are, knows something of four ways
//! to find a day's food: gathering, fishing and trapping, errands, and asking. They are born with
//! a ceiling (their genes) and sometimes a gift, which runs in families; they learn by growing up,
//! by watching the people of their home and by doing; and what they lived through hardens them.
//!
//! The day a hungry home cannot pay its bread and nobody gives it, each member goes out for it, and
//! [`Campaign::odds`] says how likely they are to find it and why: the reasons add up to the
//! chance, so whatever shows one can show the other. Being fed about four days in ten is what
//! keeps a person alive, so skill, body, character and luck decide who does.
//!
//! What the wild gives is food that never was in the granary; errands are paid by the town's
//! business and alms by a neighbour, so no coin is made. Dice: `campaign.survival`, one stream for
//! gifts and days. Switched on per game (`CampaignOptions::survival`, bit 18 of the save's second
//! flag word), so earlier saves replay as they did.
use super::*;
use crate::rng::Rng;
use serde::Deserialize;
use std::sync::OnceLock;

mod orders;
mod seek;
mod tell;
#[cfg(test)]
mod tests;
pub use orders::Fend;
pub use tell::SurvivalTotals;

pub const WAYS: usize = 4;
const GATHER: usize = 0;
const TRAP: usize = 1;
const ERRANDS: usize = 2;
const ASK: usize = 3;
const FULL: i32 = 1_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WayData {
    id: String,
    name: String,
    told: String,
    base: i32,
    genes: [i32; 3],
    traits: [i32; 7],
    months: [i32; 12],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    from_age: u32,
    seek_from: u8,
    gift_permille: u32,
    gift_heir_permille: u32,
    founder_skill: u32,
    ceiling: i32,
    ceiling_gift: i32,
    ceiling_genes: i32,
    least: i32,
    most: i32,
    skill: i32,
    gift: i32,
    hard_per_month: i32,
    hard_limit: i32,
    busy_permille: i32,
    ill: i32,
    weak_from: u8,
    weak: i32,
    friends: i32,
    friend_from: i8,
    ages: Vec<(u32, i32)>,
    learn_win: i32,
    learn_fail: i32,
    learn_genes: i32,
    grow_up: u16,
    common_limit: u16,
    teach: u16,
    forget_monthly: u16,
    feeds_per_skill: u32,
    wood_per_ration: u32,
    trap_wood_per_ration: u32,
    sea_per_ration: u32,
    firm_per_errand: u64,
    firm_keeps: u64,
    giver_days: u64,
    giver_rests: u32,
    tell_days: u16,
    ways: [WayData; WAYS],
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/people/survival.json"))
                .expect("Strata survival data");
        let ids = rules.ways.iter().map(|way| way.id.as_str());
        assert!(ids.eq(["gather", "trap", "errands", "ask"]), "ways");
        assert!(
            0 < rules.least
                && rules.least < rules.most
                && rules.most < FULL
                && rules
                    .ages
                    .first()
                    .is_some_and(|age| age.0 <= rules.from_age)
                && rules.ages.windows(2).all(|pair| pair[0].0 < pair[1].0)
                && (0..=FULL).contains(&rules.busy_permille)
                && rules.feeds_per_skill > 0
                && rules.founder_skill > 0
                && rules.ceiling - rules.ceiling_genes > 0,
            "survival data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// How a way is called, in Spanish.
pub fn way_name(way: usize) -> &'static str {
    &rules().ways[way].name
}

/// What someone does who takes that way: «recolecta lo que da el monte».
pub fn way_told(way: usize) -> &'static str {
    &rules().ways[way].told
}

/// Why the chance is what it is; each says how many thousandths it adds or takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Skill,
    Gift,
    Genes,
    Character,
    Age,
    Health,
    Place,
    Friends,
    Experience,
}

impl Reason {
    pub const ALL: [Self; 9] = [
        Self::Skill,
        Self::Gift,
        Self::Genes,
        Self::Character,
        Self::Age,
        Self::Health,
        Self::Place,
        Self::Friends,
        Self::Experience,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Skill => "lo que ha aprendido",
            Self::Gift => "un don de nacimiento",
            Self::Genes => "su cuerpo y su cabeza",
            Self::Character => "su carácter",
            Self::Age => "su edad",
            Self::Health => "su salud",
            Self::Place => "el lugar y la estación",
            Self::Friends => "quién le quiere",
            Self::Experience => "lo que ya ha pasado",
        }
    }
}

/// The chance of finding the day's food in one way, and what it is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Odds {
    pub way: usize,
    pub permille: u32,
    pub base: i32,
    /// By [`Reason::ALL`].
    pub reasons: [i32; Reason::ALL.len()],
    /// They also work for a wage, so only part of the day is left.
    pub busy: bool,
}

/// What a person knows of fending for themselves.
#[derive(Clone, Debug, Default)]
struct Wits {
    skill: [u16; WAYS],
    gift: Option<u8>,
    /// How they are doing it now; the followed life can choose it.
    way: Option<u8>,
    chosen: bool,
    /// Days in need of the present month, and months lived in need.
    days: u16,
    months: u16,
    /// Where the present spell was told, until a month passes without need.
    told: Option<usize>,
}

/// Who can fend for themselves and how it went.
#[derive(Clone, Debug, Default)]
pub(super) struct Survival {
    on: bool,
    wits: Vec<Wits>,
    /// The day each home that gave to whoever asked can give again.
    gave: BTreeMap<usize, u32>,
    totals: SurvivalTotals,
}

impl Campaign {
    pub fn survival_enabled(&self) -> bool {
        self.survival.on
    }

    pub(super) fn survival_turn_on(&mut self) {
        rules();
        self.survival.on = true;
    }

    /// What `person` knows of each way, 0 to 1000.
    pub fn survival_skill(&self, person: usize) -> [u16; WAYS] {
        self.survival
            .wits
            .get(person)
            .map_or([0; WAYS], |wits| wits.skill)
    }

    /// The way `person` was born for, if any.
    pub fn survival_gift(&self, person: usize) -> Option<usize> {
        let wits = self.survival.wits.get(person)?;
        wits.gift.map(usize::from)
    }

    /// Months this person has lived in need.
    pub fn hard_months(&self, person: usize) -> u16 {
        self.survival.wits.get(person).map_or(0, |wits| wits.months)
    }

    /// The most `person` can come to know of a way.
    fn ceiling(&self, person: usize, way: usize) -> u16 {
        let rule = rules();
        let weights = &rule.ways[way].genes;
        let total: i32 = weights.iter().map(|weight| weight.abs()).sum();
        let body = rule.ceiling_genes * self.born_for(person, way) / total.max(1);
        let gift = i32::from(self.survival_gift(person) == Some(way)) * rule.ceiling_gift;
        (rule.ceiling + body + gift).clamp(0, FULL) as u16
    }

    /// What body and head add to a way.
    fn born_for(&self, person: usize, way: usize) -> i32 {
        let genes = &self.lives[person].genes;
        let weights = &rules().ways[way].genes;
        let each = weights.iter().zip(genes);
        each.map(|(weight, &gene)| weight * (i32::from(gene) - 128) / 128)
            .sum()
    }

    /// The chance that `person` finds food today in this way, with every reason for it.
    pub fn odds(&self, world: &World, person: usize, way: usize) -> Odds {
        let rule = rules();
        let data = &rule.ways[way];
        let life = &self.lives[person];
        let town = world.people[person].town;
        let age = world.people[person].age(world.month);
        let known = i32::from(self.survival_skill(person)[way]);
        let character = data.traits.iter().zip(life.traits);
        let years = rule.ages.iter().rev().find(|&&(from, _)| age >= from);
        let hungry = life.hunger >= rule.weak_from;
        let friend = way == ASK && self.friend_with_bread(world, person).is_some();
        let hard = i32::from(self.hard_months(person)) * rule.hard_per_month;
        let reasons = [
            rule.skill * known / FULL,
            i32::from(self.survival_gift(person) == Some(way)) * rule.gift,
            self.born_for(person, way),
            character
                .map(|(weight, value)| weight * (i32::from(value) - 50) / 50)
                .sum(),
            years.map_or(-FULL, |&(_, change)| change),
            i32::from(life.condition.is_some()) * rule.ill + i32::from(hungry) * rule.weak,
            data.months[(world.month % 12) as usize] + self.land_gives(town, way, data.base),
            i32::from(friend) * rule.friends,
            hard.min(rule.hard_limit),
        ];
        let whole = data.base + reasons.iter().sum::<i32>();
        let busy = life.activity.works() && age >= lineage::adult_age();
        let whole = if busy {
            whole * rule.busy_permille / FULL
        } else {
            whole
        };
        Odds {
            way,
            permille: whole.clamp(rule.least, rule.most) as u32,
            base: data.base,
            reasons,
            busy,
        }
    }

    /// What a thin wood or an empty sea takes from the ways that live off them.
    fn land_gives(&self, town: usize, way: usize, base: i32) -> i32 {
        let (left, full) = match way {
            GATHER => self.forest(town),
            TRAP => self.fish_stock(town),
            _ => return 0,
        };
        if !self.ecology_enabled() || full == 0 {
            return 0;
        }
        let whole = (left.min(full) * 1_000 / full) as i32;
        -(base * (FULL - whole) / FULL)
    }

    /// The likeliest way for `person` today.
    pub fn best_way(&self, world: &World, person: usize) -> Odds {
        let ways = (0..WAYS).map(|way| self.odds(world, person, way));
        ways.max_by_key(|odds| (odds.permille, std::cmp::Reverse(odds.way)))
            .expect("four ways")
    }

    /// The way they are taking, or the one they would take.
    pub fn survival_way(&self, world: &World, person: usize) -> Odds {
        let taken = self.survival.wits.get(person).and_then(|wits| wits.way);
        match taken {
            Some(way) => self.odds(world, person, usize::from(way)),
            None => self.best_way(world, person),
        }
    }

    /// Before the day's bread: the newborn get their gift, and once a week everyone learns a
    /// little from how they live and whom they live with.
    pub(super) fn survival_day(&mut self, world: &mut World) {
        if !self.survival.on {
            return;
        }
        let rng = world.rng.stream("campaign.survival");
        let rng = rng.expect("survival stream");
        for id in self.survival.wits.len()..self.lives.len() {
            let wits = self.born_with(&world.people, id, rng);
            self.survival.wits.push(wits);
            for way in 0..WAYS {
                let most = self.ceiling(id, way);
                let skill = &mut self.survival.wits[id].skill[way];
                *skill = (*skill).min(most);
            }
        }
        for &id in &world.living {
            if self.day % DAYS_PER_WEEK == self.lives[id].offset {
                self.learn_by_living(&world.people, id);
            }
        }
        if self.day.is_multiple_of(DAYS_PER_MONTH) {
            for &id in &world.living {
                self.month_in_need(id);
            }
        }
    }

    /// A person new to the island. Always the same number of dice.
    fn born_with(&self, people: &[Person], id: usize, rng: &mut Rng) -> Wits {
        let rule = rules();
        let [gifted, which, heir] = [1_000, WAYS as u64, 2].map(|sides| roll(rng, sides));
        let seasoned: [u32; WAYS] =
            std::array::from_fn(|_| roll(rng, u64::from(rule.founder_skill)));
        let parents = people[id].parents;
        let handed = parents.and_then(|parents| {
            let own = |parent: usize| self.survival_gift(parent);
            let [first, second] = [heir as usize, 1 - heir as usize].map(|at| own(parents[at]));
            first.or(second)
        });
        let gift = match handed {
            Some(way) if gifted < rule.gift_heir_permille => Some(way as u8),
            _ if gifted < rule.gift_permille => Some(which as u8),
            _ => None,
        };
        // Whoever came grown brings what their life before taught them.
        let age = people[id].age(self.day / DAYS_PER_MONTH).min(20);
        Wits {
            skill: seasoned.map(|most| (most * age / 20) as u16),
            gift,
            ..Wits::default()
        }
    }

    fn improve(&mut self, id: usize, way: usize, gain: u16, limit: u16) {
        let most = self.ceiling(id, way).min(limit);
        let skill = &mut self.survival.wits[id].skill[way];
        if *skill < most {
            *skill = (*skill + gain).min(most);
        }
    }

    fn learn_by_living(&mut self, people: &[Person], id: usize) {
        let rule = rules();
        let age = people[id].age(self.day / DAYS_PER_MONTH);
        if age < rule.from_age {
            return;
        }
        let common: &[usize] = match self.lives[id].activity {
            Activity::Play => &[GATHER, TRAP],
            Activity::Chore | Activity::Work | Activity::Thrift => &[ERRANDS],
            Activity::Help => &[ERRANDS, ASK],
            Activity::Socialize | Activity::Spend => &[ASK],
            Activity::Loaf => &[TRAP],
            _ => &[],
        };
        for &way in common {
            self.improve(id, way, rule.grow_up, rule.common_limit);
        }
        if age >= lineage::adult_age() {
            return;
        }
        // The way someone of the home knows best, if they know it better.
        let home = &self.homes[self.lives[id].household].members;
        let of = |peer: usize, way: usize| self.survival.wits[peer].skill[way];
        let best = home
            .iter()
            .filter(|&&peer| peer != id)
            .flat_map(|&peer| (0..WAYS).map(move |way| (of(peer, way), way)))
            .max_by_key(|&(skill, way)| (skill, std::cmp::Reverse(way)));
        if let Some((skill, way)) = best {
            self.improve(id, way, rule.teach, skill);
        }
    }

    /// The end of a month: need leaves its mark, and what is not used is forgotten.
    fn month_in_need(&mut self, id: usize) {
        let wits = &mut self.survival.wits[id];
        if wits.days >= DAYS_PER_WEEK as u16 {
            wits.months = wits.months.saturating_add(1);
        }
        if wits.days == 0 {
            wits.told = None;
            if !wits.chosen {
                wits.way = None;
            }
            for skill in &mut wits.skill {
                if *skill > rules().common_limit {
                    *skill -= rules().forget_monthly;
                }
            }
        }
        wits.days = 0;
    }
}

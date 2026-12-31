//! Bosses (`data/world/bosses.json`, option `bosses`): a workshop is a holding (`holdings.rs`), the
//! town's until a family buys it, and somebody runs it in their own manner. The manner comes from who
//! they are and from what they have lived, with rents and at work; it decides pay and prices, who is
//! hired, what becomes of somebody who is ill and what a bad month costs whom. Whoever works there
//! remembers it. No dice. Switched on per game (bit 20 of the save's second flag word), so earlier
//! saves replay as they did.
use super::*;
use crate::campaign::moments::MomentKind;

mod asked;
mod felt;
mod hiring;
#[cfg(test)]
mod tests;
mod trainees;

pub use asked::ShopMatter;
pub(in super::super::super) use asked::{HelpEnds, ShopAsk};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Teaching {
    from_age: u32,
    to_age: u32,
    teaches: u16,
    most: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Bossing {
    #[serde(default)]
    note: String,
    hard_from: i64,
    soft_below: i64,
    dislike_at: i8,
    dislike: i64,
    like_at: i8,
    like: i64,
    pay_permille: [u64; 3],
    ask_percent: [u64; 3],
    absent_pay_permille: [u64; 3],
    replace_days: u32,
    mourn_days: u32,
    treated: [i8; 3],
    kept: i8,
    replaced: i8,
    laid_off: i8,
    leave_at: i8,
    refuse_at: i8,
    cover_months: u8,
    lived_max: i32,
    fade_months: u32,
    lesson_months: u32,
    under_hard: i32,
    under_kind: i32,
    hard_nature: u64,
    closed: i32,
    walked_out: i32,
    good_year: i32,
    alike_skill: u16,
    known_from: u16,
    apprentice: Teaching,
    shop_months: u64,
    least_percent: u64,
    most_percent: u64,
    rest_days: [u32; 4],
    shops: [String; 3],
    takes_over_ill: String,
    takes_over_dead: String,
    leaves: String,
    replaced_line: String,
    kept_line: String,
    ill: String,
    mourning: String,
    laid_off_line: String,
    covers: String,
    begins: String,
    learnt: String,
    heir: String,
    rival: String,
}

fn parse(text: &str) -> Result<Bossing, String> {
    let rules: Bossing = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let _ = &rules.note;
    if rules.soft_below > rules.hard_from || rules.lived_max < 0 {
        return Err("nobody is both hard and kind".into());
    }
    if rules.fade_months == 0 || rules.lesson_months == 0 || rules.shop_months == 0 {
        return Err("lessons and prices take months".into());
    }
    if rules.absent_pay_permille.iter().any(|&pay| pay > 1_000)
        || rules.pay_permille.contains(&0)
        || rules.ask_percent.contains(&0)
    {
        return Err("whoever is absent earns no more, and work is paid".into());
    }
    if rules.least_percent > rules.most_percent || rules.replace_days == 0 {
        return Err("a workshop has a price, and nobody is replaced for nothing".into());
    }
    Ok(rules)
}

fn bossing() -> &'static Bossing {
    static RULES: OnceLock<Bossing> = OnceLock::new();
    RULES.get_or_init(|| {
        parse(include_str!("../../../../../../data/world/bosses.json")).expect("Strata bosses data")
    })
}

/// How somebody runs a workshop. The order of every list of three in the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Style {
    Hard,
    Even,
    Kind,
}

/// Why somebody does not come to work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    Ill,
    Mourning,
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BossTotals {
    /// Workers who left a boss they could not stand.
    pub left: u32,
    pub replaced: u32,
    pub kept: u32,
    pub laid_off: u32,
    /// Coins that owners put in from their own purse, and coins workshops left to families.
    pub covered: u64,
    pub earned: u64,
    pub apprentices: u32,
    /// Workshops that went to whoever learnt there.
    pub heirs: u32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Bosses {
    pub(super) on: bool,
    /// What life at work has taught each person, in points of severity.
    lived: BTreeMap<usize, i32>,
    /// Whom each person learnt with, and how it ended with whom somebody last worked for: the event.
    learnt: BTreeMap<usize, usize>,
    parted: BTreeMap<usize, (usize, usize)>,
    asked: asked::Asked,
    totals: BossTotals,
}

impl Bosses {
    pub(super) fn note_earned(&mut self, coins: u64) {
        self.totals.earned += coins;
    }
}

impl Campaign {
    /// Checks the data and switches the option on, before the first day.
    pub(in super::super::super) fn bosses_turn_on(&mut self) {
        bossing();
        self.goods.shops.bosses.on = true;
    }

    /// Whether families can own workshops and run them their way (`CampaignOptions::bosses`).
    pub fn bosses_enabled(&self) -> bool {
        self.goods.shops.bosses.on
    }

    pub fn boss_totals(&self) -> BossTotals {
        self.goods.shops.bosses.totals
    }

    /// Whom this person learnt their trade with, if they were an apprentice.
    pub fn learnt_with(&self, person: usize) -> Option<usize> {
        self.goods.shops.bosses.learnt.get(&person).copied()
    }

    /// What life at work has made of somebody: over 0 harder, under it kinder.
    pub fn lived_at_work(&self, person: usize) -> i32 {
        let lived = &self.goods.shops.bosses.lived;
        lived.get(&person).copied().unwrap_or(0)
    }

    fn live_work(&mut self, person: usize, points: i32) {
        let most = bossing().lived_max;
        let lived = self.goods.shops.bosses.lived.entry(person).or_insert(0);
        *lived = (*lived + points).clamp(-most, most);
    }

    /// The manner in which somebody runs a workshop: what the player chose for their life, or else
    /// what comes of their character and of what they have lived.
    pub fn work_manner(&self, person: usize) -> Style {
        self.chosen_manner(person)
            .unwrap_or_else(|| self.manner_with(person, None))
    }

    /// The same for one of their people: harder with somebody they dislike.
    fn manner_with(&self, boss: usize, worker: Option<usize>) -> Style {
        let rule = bossing();
        let opinion = worker.map_or(0, |id| self.opinion_of(boss, id));
        let liking = if opinion <= rule.dislike_at {
            rule.dislike
        } else if opinion >= rule.like_at {
            rule.like
        } else {
            0
        };
        let severity = self.greed(boss) as i64
            + i64::from(self.lived_with_rents(boss) + self.lived_at_work(boss))
            + liking;
        if severity >= rule.hard_from {
            Style::Hard
        } else if severity < rule.soft_below {
            Style::Kind
        } else {
            Style::Even
        }
    }

    pub(super) fn shop_manner(&self, shop: &Workshop) -> Style {
        shop.boss.map_or(Style::Even, |boss| self.work_manner(boss))
    }

    /// The permille of a common wage that a workshop pays, and the percent of usual wages it asks for.
    pub(super) fn shop_pays_permille(&self, shop: &Workshop) -> u64 {
        if self.bosses_enabled() {
            bossing().pay_permille[self.shop_manner(shop) as usize]
        } else {
            1_000
        }
    }

    pub(super) fn shop_asks_percent(&self, shop: &Workshop) -> u64 {
        if self.bosses_enabled() {
            bossing().ask_percent[self.shop_manner(shop) as usize]
        } else {
            rules().workshops.margin_percent
        }
    }

    /// Why somebody could not work today, if they could not.
    pub fn absence(&self, person: usize) -> Option<Absence> {
        if self.lives[person].condition.is_some() {
            Some(Absence::Ill)
        } else if self.mourns_since(person, bossing().mourn_days) {
            Some(Absence::Mourning)
        } else {
            None
        }
    }

    /// What a worker who is absent today gets of a day's pay, in permille, noting the day.
    pub(super) fn absent_pay(&mut self, town: usize, index: usize, person: usize) -> u64 {
        if !self.bosses_enabled() {
            return 1_000;
        }
        if self.absence(person).is_none() {
            // Back at work: the count starts again.
            self.goods.shops.open[town][index].missed.remove(&person);
            return 1_000;
        }
        let shop = &self.goods.shops.open[town][index];
        if self.of_the_house(shop, person) {
            return 1_000;
        }
        let pay = bossing().absent_pay_permille[self.shop_manner(shop) as usize];
        let missed = &mut self.goods.shops.open[town][index].missed;
        let days = missed.entry(person).or_insert(0);
        *days += u32::from(*days < bossing().replace_days);
        pay
    }

    /// Whether somebody lives with whoever runs a workshop or with its owner: they are not treated as
    /// people who work for a wage are.
    fn of_the_house(&self, shop: &Workshop, person: usize) -> bool {
        let home = self.lives[person].household;
        let boss = shop.boss.map(|boss| self.lives[boss].household);
        boss == Some(home) || self.shop_family(shop) == Some(home)
    }

    /// Whether whoever runs a workshop is of the home that owns it.
    fn runs_their_own(&self, shop: &Workshop) -> bool {
        let home = shop.boss.map(|boss| self.lives[boss].household);
        home.is_some() && home == self.shop_family(shop)
    }

    /// The household that owns a workshop, unless it is a town's.
    pub(super) fn shop_family(&self, shop: &Workshop) -> Option<usize> {
        let holding = shop.holding?;
        self.landlord_home(holding)
    }

    /// Who runs a town's workshop of a kind.
    pub fn shop_boss(&self, town: usize, kind: WorkshopKind) -> Option<usize> {
        let mut shops = self.goods.shops.open[town].iter();
        shops.find(|shop| shop.kind == kind)?.boss
    }

    /// What a workshop would sell for: what it left in so many months, within what building it costs.
    pub(in super::super::super) fn shop_worth(
        &self,
        town: usize,
        kind: WorkshopKind,
        year: Option<u64>,
    ) -> u64 {
        let rule = bossing();
        let build = self.site_cost(town, kind);
        let gives = year.map_or(build, |coins| coins * rule.shop_months / 12);
        gives.clamp(
            build * rule.least_percent / 100,
            build * rule.most_percent / 100,
        )
    }

    /// A workshop in the middle of a sentence.
    pub fn shop_words(kind: WorkshopKind) -> &'static str {
        &bossing().shops[kind as usize]
    }

    /// Somebody who can look after a workshop today.
    fn can_run(&self, world: &World, town: usize, id: usize) -> bool {
        let person = &world.people[id];
        person.died.is_none()
            && person.town == town
            && person.age(self.day / DAYS_PER_MONTH) >= 16
            && self.lives[id].condition.is_none()
    }

    /// Who runs a workshop: the first of its owners who can, or whoever knows most of those who work
    /// there, the owner's people first.
    fn next_boss(&self, world: &World, town: usize, shop: &Workshop) -> Option<usize> {
        let owner = shop.holding.and_then(|holding| {
            let mut owners = self.owners_of(holding).into_iter();
            owners.find(|&id| self.can_run(world, town, id))
        });
        owner.or_else(|| {
            let family = self.shop_family(shop);
            let workers = shop.workers.iter().copied();
            workers
                .filter(|&id| self.can_run(world, town, id))
                .max_by_key(|&id| {
                    let theirs = family == Some(self.lives[id].household);
                    let knows = self.skill_in(id, shop.kind.skill());
                    // Whoever has run it goes on.
                    let before = shop.boss == Some(id);
                    (theirs, before, knows, std::cmp::Reverse(id))
                })
        })
    }

    /// Says who runs each workshop this month, and tells it when somebody takes an owner's place.
    pub(in super::super::super) fn name_bosses(&mut self, world: &World, town: usize) {
        if !self.bosses_enabled() {
            return;
        }
        for index in 0..self.goods.shops.open[town].len() {
            let shop = &self.goods.shops.open[town][index];
            let (before, kind) = (shop.boss, shop.kind);
            let next = self.next_boss(world, town, shop);
            let family = self.shop_family(shop).is_some();
            self.goods.shops.open[town][index].boss = next;
            let (Some(old), Some(new)) = (before, next) else {
                continue;
            };
            if old == new || !family {
                continue;
            }
            let rule = bossing();
            let (line, cause) = if self.lives[old].death.is_some() {
                (&rule.takes_over_dead, self.just_gone(old))
            } else if self.lives[old].condition.is_some() {
                (&rule.takes_over_ill, self.lives[old].illness_event())
            } else {
                continue;
            };
            let names = [("{old}", old), ("{name}", new)];
            let event = self.tell_shop(world, town, kind, EventKind::Goods, line, &names, cause);
            let holding = self.goods.shops.open[town][index].holding;
            self.takes_over(event, holding, [old, new]);
        }
    }

    /// Writes an event of a workshop. Its people are named in the order given.
    #[allow(clippy::too_many_arguments)]
    fn tell_shop(
        &mut self,
        world: &World,
        town: usize,
        kind: WorkshopKind,
        event: EventKind,
        line: &str,
        names: &[(&str, usize)],
        cause: Option<usize>,
    ) -> usize {
        let mut text = line
            .replace("{what}", Self::shop_words(kind))
            .replace("{town}", TOWN_NAMES[town]);
        for (mark, id) in names {
            text = text.replace(mark, &world.people[*id].name(*id));
        }
        let mut letters = text.chars();
        if let Some(first) = letters.next() {
            text = first.to_uppercase().chain(letters).collect();
        }
        let text = crate::campaign::contracted(&text);
        let actors: Vec<usize> = names.iter().map(|&(_, id)| id).collect();
        self.event_add(event, Some(town), &actors, cause, text)
    }

    /// A month that a family's workshop could not carry: a kind boss pays from the owner's purse while
    /// it lasts, a hard one sends somebody home. Whether it was paid in full.
    pub(super) fn lean_month(
        &mut self,
        world: &World,
        town: usize,
        shop: &mut Workshop,
        short: u64,
    ) -> bool {
        let Some(boss) = shop.boss else {
            return false;
        };
        let theirs = self.runs_their_own(shop);
        if theirs && self.ask_lean(world, town, shop, boss, short) {
            // What they answer says whether it was a bad month.
            return true;
        }
        match self.work_manner(boss) {
            Style::Hard => {
                shop.cut = true;
                false
            }
            Style::Even => false,
            // Nobody puts in the coin of another home.
            Style::Kind => theirs && self.cover(world, town, shop, short),
        }
    }

    /// A month that lived off the till is enough for a hard owner to do with one less. The followed life
    /// is only asked about the months that its till cannot carry.
    pub(super) fn thin_month(&self, shop: &mut Workshop) {
        let hard = self.shop_manner(shop) == Style::Hard;
        let asked = shop
            .boss
            .is_some_and(|boss| self.is_asked(boss, MomentKind::Shop));
        shop.cut |= hard && !asked && self.shop_family(shop).is_some();
    }

    /// The owner's household puts in what a workshop lacks, as far as its bread allows.
    fn cover(&mut self, world: &World, town: usize, shop: &mut Workshop, short: u64) -> bool {
        let rule = bossing();
        let (Some(home), Some(holding)) = (self.shop_family(shop), shop.holding) else {
            return false;
        };
        if shop.covered >= rule.cover_months {
            return false;
        }
        let coins = short.min(self.spare_coins(home));
        if coins == 0 {
            return false;
        }
        self.homes[home].coins -= coins;
        shop.till += coins;
        shop.covered += 1;
        self.note_shop_cost(home, coins);
        self.goods.shops.bosses.totals.covered += coins;
        let owner = self.owners_of(holding)[0];
        let line = rule
            .covers
            .replace("{coins}", &crate::campaign::moments::amount(coins));
        let names = [("{boss}", owner)];
        let event = self.tell_shop(world, town, shop.kind, EventKind::Work, &line, &names, None);
        self.paid_by_the_owner(shop, event, owner);
        coins == short
    }

    /// A month's accounts were good: a year of them softens whoever runs it.
    pub(super) fn good_month(&mut self, shop: &mut Workshop) {
        shop.covered = 0;
        shop.good += 1;
        if shop.good >= 12 {
            shop.good = 0;
            if let Some(boss) = shop.boss.filter(|_| self.bosses_enabled()) {
                self.live_work(boss, bossing().good_year);
            }
        }
    }

    /// A workshop closed: its owner learns from it, and the thing is no more.
    pub(super) fn shop_closed(&mut self, shop: &Workshop, event: usize) {
        if !self.bosses_enabled() {
            return;
        }
        if let Some(boss) = shop.boss {
            self.live_work(boss, bossing().closed);
        }
        let owners = shop.holding.map(|holding| self.owners_of(holding));
        self.shop_mourned(event, &shop.workers, owners.unwrap_or_default());
        if let Some(holding) = shop.holding {
            self.lose_shop(holding, event);
        }
    }

    /// Month's end: what life at work taught wears off.
    pub(super) fn bosses_month(&mut self) {
        let month = self.day / DAYS_PER_MONTH;
        if self.bosses_enabled() && month.is_multiple_of(bossing().fade_months) {
            self.goods.shops.bosses.lived.retain(|_, lived| {
                *lived -= lived.signum();
                *lived != 0
            });
        }
    }
}

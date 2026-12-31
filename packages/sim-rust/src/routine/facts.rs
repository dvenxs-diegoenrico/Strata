//! A town as it stands today, read once: who lives there and what the game says of each.
use std::collections::BTreeMap;

use super::rules::rules;
use crate::campaign::{
    Activity, Area, Campaign, Condition, Event, EventKind, Job, Post, Roof, WeekSeen, WorkshopKind,
};
use crate::demo_world::World;

/// The nineteen ladders, by their data ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Track {
    Trade,
    Craft,
    Faith,
    Medicine,
    Farmer,
    Herder,
    Fisher,
    Forester,
    Miner,
    Clerk,
    Collector,
    Envoy,
    Politician,
    Judge,
    Soldier,
    Sailor,
    Guard,
    Mercenary,
    Spy,
}

impl Track {
    fn of(track: u8) -> Option<Self> {
        Some(match Campaign::track_id(usize::from(track)) {
            "trade" => Self::Trade,
            "craft" => Self::Craft,
            "faith" => Self::Faith,
            "medicine" => Self::Medicine,
            "farmer" => Self::Farmer,
            "herder" => Self::Herder,
            "fisher" => Self::Fisher,
            "forester" => Self::Forester,
            "miner" => Self::Miner,
            "bureaucrat" => Self::Clerk,
            "collector" => Self::Collector,
            "diplomat" => Self::Envoy,
            "politician" => Self::Politician,
            "judge" => Self::Judge,
            "soldier" => Self::Soldier,
            "sailor" => Self::Sailor,
            "guard" => Self::Guard,
            "mercenary" => Self::Mercenary,
            "spy" => Self::Spy,
            _ => return None,
        })
    }
}

/// The hours of a town on a day: by the sun in the first eras, by the clock later.
#[derive(Debug, Clone, Copy)]
pub(super) struct Frame {
    pub rise: u16,
    pub set: u16,
    pub wake: u16,
    /// The working day.
    pub start: u16,
    pub end: u16,
    pub bed: u16,
    /// Electric light: the evening is long and some work goes on at night.
    pub lit: bool,
    /// Engines: the workshops keep shifts.
    pub engines: bool,
}

impl Frame {
    fn of(era: usize, month: usize, techniques: &[&str]) -> Self {
        let rule = rules();
        let (rise, set) = (rule.sun.rise[month], rule.sun.set[month]);
        let frame = rule.frames[era.min(rule.frames.len() - 1)];
        let lit = techniques.contains(&"craft.electricity");
        let at = |from: u16, value: i32| {
            let minute = if frame.by_sun {
                i32::from(from) + value
            } else {
                value
            };
            minute.clamp(120, 1_400) as u16
        };
        let h = rule.hours;
        let wake = at(rise, frame.wake);
        let start = at(rise, frame.start).max(wake + h.meal + 10);
        let end = at(set, frame.end).max(start + 300);
        let mut bed = at(set, frame.bed);
        if !lit {
            bed = bed.min(set + h.dark_bed).min(h.latest_bed);
        }
        Self {
            rise,
            set,
            wake,
            start,
            end,
            bed: bed.clamp(end + 150, 1_400),
            lit,
            engines: techniques.contains(&"craft.steam_engine"),
        }
    }
}

/// How old someone is, for what a day asks of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    Baby,
    Small,
    Child,
    Youth,
    Grown,
    Elder,
}

/// One resident, as the game holds them today.
#[derive(Debug, Clone)]
pub(super) struct Who {
    pub id: usize,
    pub age: u32,
    pub stage: Stage,
    pub home: usize,
    pub mother: Option<usize>,
    pub job: Option<Job>,
    pub track: Option<Track>,
    pub activity: Activity,
    /// A week the game pays as work, or a healer, who is always at it.
    pub paid: bool,
    pub ill: Option<Condition>,
    pub hunger: u8,
    pub ration: bool,
    pub reads: bool,
    pub healer: bool,
    pub area: Option<Area>,
    /// Hired at a workshop, and whether today is one of their days there.
    pub shop: Option<(WorkshopKind, bool)>,
    pub post: Option<Post>,
    pub rules: bool,
    pub week: Option<WeekSeen>,
    /// Today is the day of the week they took their turn: what the week holds happened today.
    pub turn: bool,
    /// 0 for the town itself, else the number of their hamlet, from 1.
    pub hamlet: u8,
    /// Whose death keeps them from their work these days.
    pub mourns: Option<usize>,
    /// Whom they work for this week because of a theft (`minors`), who lives here.
    pub works_for: Option<usize>,
    pub opinions: Vec<(usize, i8)>,
    pub mood: u8,
}

impl Who {
    pub fn rank(&self) -> u8 {
        self.job.map_or(0, |job| job.rank)
    }

    pub fn skill(&self) -> u16 {
        self.job.map_or(0, |job| job.skill)
    }

    pub fn opinion_of(&self, other: usize) -> i8 {
        self.opinions
            .iter()
            .find(|(id, _)| *id == other)
            .map_or(0, |(_, opinion)| *opinion)
    }

    /// Up and about: neither ill nor kept in by a death.
    pub fn able(&self) -> bool {
        self.ill.is_none() && self.mourns.is_none()
    }
}

pub(super) struct Town<'a> {
    pub world: &'a World,
    pub campaign: &'a Campaign,
    pub town: usize,
    pub day: u32,
    pub frame: Frame,
    pub techniques: Vec<&'static str>,
    /// Ascending by id.
    pub who: Vec<Who>,
    index: BTreeMap<usize, usize>,
    /// The members of each home who live here, ascending.
    pub homes: BTreeMap<usize, Vec<usize>>,
    /// What the chronicle says happened here today, oldest first.
    pub events: Vec<&'a Event>,
}

impl<'a> Town<'a> {
    pub fn of(world: &'a World, campaign: &'a Campaign, town: usize) -> Self {
        let rule = rules();
        let day = campaign.day();
        let month = (day / 28 % 12) as usize;
        let techniques = campaign.techniques(town);
        let frame = Frame::of(campaign.era_index(), month, &techniques);
        let roster: BTreeMap<usize, Area> = if campaign.hands_enabled() {
            campaign.area_roster(world, town).into_iter().collect()
        } else {
            BTreeMap::new()
        };
        let mut posts = BTreeMap::new();
        for post in Post::ALL {
            if let Some(holder) = campaign.holder(town, post) {
                posts.insert(holder.person, post);
            }
        }
        let ruler = campaign.seat(town).map(|seat| seat.ruler);
        let months = world.month();
        let mut who = Vec::new();
        let mut homes = BTreeMap::<usize, Vec<usize>>::new();
        for id in world.residents(town) {
            let (Some(life), person) = (campaign.life(id), world.person(id)) else {
                continue;
            };
            let age = person.age(months);
            let ages = rule.ages;
            let stage = match age {
                age if age < ages.small => Stage::Baby,
                age if age < ages.child => Stage::Small,
                age if age < ages.youth => Stage::Child,
                age if age < ages.grown => Stage::Youth,
                age if age < ages.elder => Stage::Grown,
                _ => Stage::Elder,
            };
            let job = campaign.job(id);
            let week = campaign.week_seen(id);
            let mourns = campaign
                .mourning(id)
                .and_then(|death| campaign.event(death))
                .filter(|death| death.day + rule.limits.mourn_days > day)
                .and_then(|death| death.actors.first().copied());
            homes.entry(life.household).or_default().push(id);
            who.push(Who {
                id,
                age,
                stage,
                home: life.household,
                mother: person
                    .parents
                    .map(|parents| parents[0])
                    .filter(|&mother| world.alive(mother) && world.person(mother).town == town),
                job,
                track: job.and_then(|job| Track::of(job.track)),
                activity: life.activity,
                paid: life.activity.works() || life.practitioner,
                ill: life.condition,
                hunger: life.hunger,
                ration: life.received_ration,
                reads: campaign.reads(id),
                healer: life.practitioner,
                area: roster.get(&id).copied(),
                shop: campaign
                    .workplace(id)
                    .map(|kind| (kind, campaign.at_shop_today(id))),
                post: posts.get(&id).copied(),
                rules: ruler == Some(id),
                week,
                turn: campaign.turn_day(id) == Some(day % 7) && week.is_some_and(|w| w.day == day),
                hamlet: hamlet_of(campaign, life.household, 0),
                mourns,
                works_for: campaign
                    .works_for(id)
                    .filter(|&owner| world.alive(owner) && world.person(owner).town == town),
                opinions: life.opinions.clone(),
                mood: life.mood,
            });
        }
        let index = who.iter().enumerate().map(|(at, w)| (w.id, at)).collect();
        let events = campaign
            .events()
            .rev()
            .take_while(|event| event.day == day && day > 0)
            .filter(|event| event.town == Some(town))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        Self {
            world,
            campaign,
            town,
            day,
            frame,
            techniques,
            who,
            index,
            homes,
            events,
        }
    }

    pub fn get(&self, id: usize) -> Option<&Who> {
        self.index.get(&id).map(|&at| &self.who[at])
    }

    pub fn holds(&self, technique: &str) -> bool {
        self.techniques.contains(&technique)
    }

    /// Today's events of a kind.
    pub fn today(&self, kind: EventKind) -> impl Iterator<Item = &'a Event> + '_ {
        self.events
            .iter()
            .copied()
            .filter(move |event| event.kind == kind)
    }

    /// The home's members who live here, ascending.
    pub fn members(&self, home: usize) -> &[usize] {
        self.homes.get(&home).map_or(&[], Vec::as_slice)
    }

    /// Who speaks for a home: its eldest grown member.
    pub fn head(&self, home: usize) -> Option<usize> {
        self.members(home)
            .iter()
            .filter_map(|&id| self.get(id))
            .filter(|who| who.stage >= Stage::Grown)
            .max_by_key(|who| (who.age, std::cmp::Reverse(who.id)))
            .map(|who| who.id)
    }
}

/// Which hamlet a home lives in, 0 for the town: the place of the house that roofs it.
pub(super) fn hamlet_of(campaign: &Campaign, home: usize, depth: u8) -> u8 {
    if !campaign.holdings_enabled() {
        return 0;
    }
    match campaign.roof(home) {
        Roof::Own(house) | Roof::Rented(house) => campaign
            .holdings()
            .get(house)
            .map_or(0, |holding| holding.place),
        Roof::Lodging(host) if depth < 3 => hamlet_of(campaign, host, depth + 1),
        _ => 0,
    }
}

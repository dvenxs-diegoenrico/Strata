//! Posts (`data/world/posts.json`, option `posts`, needs `hands`): a named resident is in charge of
//! each area of a town and of its treasury. How good they are multiplies what the area gives; what
//! the ruler hears about them beforehand is only what people say, and people can be wrong.
//!
//! No dice in play: what is said is a pure function of the seed, the person and the post, from
//! streams of its own (`campaign.posts…`), so nothing is stored and no other stream moves.
use super::{careers::track_by_id, *};
use crate::rng::RngStreams;
use serde::Deserialize;
use std::sync::OnceLock;

mod orders;
#[cfg(test)]
mod tests;

/// What a person can be put in charge of, in a stable order (saves record it). The first five are
/// the areas of `hands.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Post {
    Fields,
    Sea,
    Woods,
    Works,
    Watch,
    Treasury,
}

impl Post {
    pub const ALL: [Self; 6] = [
        Self::Fields,
        Self::Sea,
        Self::Woods,
        Self::Works,
        Self::Watch,
        Self::Treasury,
    ];

    /// What its holder looks after, to follow «al frente de».
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fields => "los campos",
            Self::Sea => "la pesca",
            Self::Woods => "el monte",
            Self::Works => "las obras",
            Self::Watch => "la guardia",
            Self::Treasury => "las arcas",
        }
    }
}

const POSTS: usize = Post::ALL.len();

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Feelings {
    named: i8,
    dismissed: i8,
    passed_over: i8,
    friend_of_passed: i8,
    passed_over_gap: u32,
    friend_from: i8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Talk {
    wrong_permille: u32,
    ability_bands: [u32; 2],
    honesty_bands: [u32; 2],
    ability: [String; 3],
    honesty: [String; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    worst: u64,
    best: u64,
    empty: u64,
    tenure_per_year: u32,
    tenure_most: u32,
    least_age: u32,
    retire_age: u32,
    wage_bread_days: u64,
    owed_months: u64,
    other_fit: u32,
    untraded_fit: u32,
    treasury_fits: BTreeMap<String, u32>,
    feelings: Feelings,
    talk: Talk,
    #[serde(skip)]
    treasury: BTreeMap<usize, u32>,
}

fn compile(text: &str) -> Result<Rules, String> {
    let mut rules: Rules = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let _ = &rules.note;
    if rules.worst > 1_000 || rules.best < 1_000 || rules.best > 2_000 || rules.empty > 1_000 {
        return Err("post effects out of range".into());
    }
    if rules.least_age >= rules.retire_age {
        return Err("post ages out of order".into());
    }
    let talk = &rules.talk;
    if talk.wrong_permille > 1_000
        || talk.ability_bands[0] >= talk.ability_bands[1]
        || talk.honesty_bands[0] >= talk.honesty_bands[1]
    {
        return Err("talk out of range".into());
    }
    if talk
        .ability
        .iter()
        .chain(&talk.honesty)
        .any(|line| line.is_empty() || line.chars().any(char::is_numeric))
    {
        return Err("what is said gives no numbers".into());
    }
    for (id, &fit) in &rules.treasury_fits {
        let track = track_by_id(id).ok_or_else(|| format!("unknown trade {id}"))?;
        if fit > 1_000 {
            return Err(format!("{id}: fit over 1000"));
        }
        rules.treasury.insert(track, fit);
    }
    Ok(rules)
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        compile(include_str!("../../../../data/world/posts.json")).expect("Strata posts data")
    })
}

/// Who holds a post.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holder {
    pub person: usize,
    pub since: u32,
    /// Coins of wages not paid yet.
    pub owed: u64,
    /// The event that put them there.
    pub(super) event: usize,
}

/// Someone a ruler could name: what they are to the ruler and what people say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostCandidate {
    pub person: usize,
    pub tie: Option<&'static str>,
    pub trade: String,
    pub said: String,
}

/// Post-months held over the game, for reports: how many, and how many by the ruler's family.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PostTotals {
    pub held: u32,
    pub kin: u32,
    pub empty: u32,
    pub paid: u64,
}

/// Holders per town, in the order of `Post::ALL`.
pub(super) type Holders = [[Option<Holder>; POSTS]; MAX_TOWNS];

/// What a post's holder makes of the area, in permille.
fn effect(ability: u32) -> u64 {
    let (rule, ability) = (rules(), u64::from(ability.min(1_000)));
    if ability <= 500 {
        rule.worst + (1_000 - rule.worst) * ability / 500
    } else {
        1_000 + (rule.best - 1_000) * (ability - 500) / 500
    }
}

fn band(value: u32, bands: [u32; 2]) -> usize {
    bands.iter().filter(|&&line| value >= line).count()
}

/// The bands people talk of, given the true ones: for some, one of the two is a neighbour's.
fn heard(seed: u32, person: usize, post: Post, truth: [usize; 2]) -> [usize; 2] {
    let mut streams = RngStreams::new(seed.into()).expect("campaign seed");
    let rng = streams
        .stream(&format!("campaign.posts.{person}.{}", post as usize))
        .expect("posts stream");
    let mut said = truth;
    if roll(rng, 1_000) < rules().talk.wrong_permille {
        let which = roll(rng, 2) as usize;
        said[which] = match truth[which] {
            1 => 2 * roll(rng, 2) as usize,
            _ => 1,
        };
    }
    said
}

impl Campaign {
    pub fn holder(&self, town: usize, post: Post) -> Option<Holder> {
        self.posts.get(town)?[post as usize]
    }

    /// How good a person would be at a post, 0 to 1000, without the years in it. The truth: the
    /// ruler only hears `PostCandidate::said`.
    fn knack(&self, person: usize, post: Post) -> u32 {
        let Some(job) = self.job(person) else {
            return 0;
        };
        u32::from(job.skill) * self.suits(person, post) / 1_000
    }

    fn holder_ability(&self, holder: Holder, post: Post) -> u32 {
        let years = (self.day - holder.since) / DAYS_PER_YEAR;
        let tenure = (years * rules().tenure_per_year).min(rules().tenure_most);
        (self.knack(holder.person, post) + tenure).min(1_000)
    }

    pub fn post_totals(&self) -> PostTotals {
        self.post_totals
    }

    /// How good whoever holds a post is at it, 0 to 1000. For reports: the panels never show it.
    pub fn post_ability(&self, town: usize, post: Post) -> Option<u32> {
        self.holder(town, post)
            .map(|holder| self.holder_ability(holder, post))
    }

    /// What the person in charge makes of an area or the treasury, in permille.
    pub fn post_permille(&self, town: usize, post: Post) -> u64 {
        if !self.posts_on {
            return 1_000;
        }
        self.holder(town, post).map_or(rules().empty, |holder| {
            effect(self.holder_ability(holder, post))
        })
    }

    /// What a person is to another: family first, then a friend of theirs.
    fn tie(&self, world: &World, ruler: usize, person: usize) -> Option<&'static str> {
        self.kinship(world, ruler, person).or_else(|| {
            self.lives[ruler]
                .opinions
                .iter()
                .any(|&(id, value)| id == person && value >= rules().feelings.friend_from)
                .then_some("amistad")
        })
    }

    /// Partner, parent, child, sibling, or one of the partner's.
    pub(super) fn kinship(
        &self,
        world: &World,
        ruler: usize,
        person: usize,
    ) -> Option<&'static str> {
        let people = &world.people;
        let of = |a: usize| people[a].parents.into_iter().flatten();
        let either = |she, he| Some(if people[person].female { she } else { he });
        let blood = |a: usize| {
            if of(a).any(|parent| parent == person) {
                either("madre", "padre")
            } else if of(person).any(|parent| parent == a) {
                either("hija", "hijo")
            } else if of(a).any(|parent| of(person).any(|other| other == parent)) {
                either("hermana", "hermano")
            } else {
                None
            }
        };
        let partner = people[ruler].partner;
        if person == ruler {
            None
        } else if partner == Some(person) {
            Some("pareja")
        } else {
            blood(ruler).or_else(|| partner.and_then(blood).map(|_| "familia política"))
        }
    }

    /// A town without fishing grounds has no post at sea.
    pub(super) fn has_place_for(&self, town: usize, post: Post) -> bool {
        post != Post::Sea || self.default_shares(town)[Area::Sea as usize] > 0
    }

    /// The chance to catch an evader as whoever keeps the treasury makes it.
    pub(super) fn treasury_catch(&self, town: usize, chance: u64) -> u64 {
        (chance * self.post_permille(town, Post::Treasury) / 1_000).min(1_000)
    }

    /// Whether a living person of the town could hold a post at all.
    fn fit_for_office(
        &self,
        world: &World,
        town: usize,
        person: usize,
    ) -> Result<(), &'static str> {
        let Some(resident) = world.people.get(person) else {
            return Err("Persona desconocida.");
        };
        let rule = rules();
        if resident.died.is_some() {
            Err("Esa persona ha muerto.")
        } else if resident.town != town {
            Err("Esa persona vive en otro pueblo.")
        } else if self.seat(town).is_some_and(|seat| seat.ruler == person) {
            Err("Quien gobierna no puede tener además un cargo.")
        } else if resident.age(world.month) < rule.least_age {
            Err("Aún no tiene edad para un cargo.")
        } else if resident.age(world.month) >= rule.retire_age {
            Err("Ya no tiene edad para un cargo.")
        } else {
            Ok(())
        }
    }

    /// Everyone who could be named today, ascending.
    pub(super) fn eligible(&self, world: &World, town: usize) -> Vec<usize> {
        let held = |person: usize| {
            self.posts[town]
                .iter()
                .flatten()
                .any(|holder| holder.person == person)
        };
        world
            .living
            .iter()
            .copied()
            .filter(|&id| !held(id) && self.fit_for_office(world, town, id).is_ok())
            .collect()
    }

    pub(super) fn heard_of(&self, person: usize, post: Post) -> [usize; 2] {
        let talk = &rules().talk;
        let truth = [
            band(self.knack(person, post), talk.ability_bands),
            band(
                justice::morals(&self.lives[person]) as u32,
                talk.honesty_bands,
            ),
        ];
        heard(self.world_seed, person, post, truth)
    }

    /// What people say of someone for a post.
    pub fn said_of(&self, person: usize, post: Post) -> String {
        let [ability, honesty] = self.heard_of(person, post);
        let talk = &rules().talk;
        format!("{} y {}", talk.ability[ability], talk.honesty[honesty])
    }

    /// What someone is to a town's ruler.
    pub fn tie_to_ruler(&self, world: &World, town: usize, person: usize) -> Option<&'static str> {
        self.tie(world, self.seat(town)?.ruler, person)
    }

    /// At most six people to choose from: the three of best repute for the post and the three
    /// closest to the ruler.
    pub fn candidates(&self, world: &World, town: usize, post: Post) -> Vec<PostCandidate> {
        if !self.posts_on || town >= self.town_count {
            return Vec::new();
        }
        let Some(ruler) = self.seat(town).map(|seat| seat.ruler) else {
            return Vec::new();
        };
        if !self.has_place_for(town, post) {
            return Vec::new();
        }
        let eligible = self.eligible(world, town);
        let mut able: Vec<_> = eligible
            .iter()
            .map(|&id| {
                let fit = self.suits(id, post);
                let rank = self.job(id).map_or(0, |job| job.rank);
                let said = self.heard_of(id, post)[0];
                (std::cmp::Reverse((said, fit, rank)), id)
            })
            .collect();
        able.sort_unstable();
        let mut close: Vec<_> = eligible
            .iter()
            .filter(|&&id| self.tie(world, ruler, id).is_some())
            .map(|&id| {
                let family = self.kinship(world, ruler, id).is_some();
                let opinion = self.lives[ruler]
                    .opinions
                    .iter()
                    .find(|(peer, _)| *peer == id)
                    .map_or(0, |&(_, value)| value);
                (std::cmp::Reverse((family, opinion)), id)
            })
            .collect();
        close.sort_unstable();
        let mut chosen: Vec<usize> = able.iter().take(3).map(|&(_, id)| id).collect();
        let close = close.iter().map(|&(_, id)| id);
        let others: Vec<usize> = close.filter(|id| !chosen.contains(id)).take(3).collect();
        chosen.extend(others);
        chosen
            .into_iter()
            .map(|person| PostCandidate {
                person,
                tie: self.tie(world, ruler, person),
                trade: self.job(person).map_or_else(
                    || "Sin oficio".to_owned(),
                    |job| careers::track_name(usize::from(job.track)).to_owned(),
                ),
                said: self.said_of(person, post),
            })
            .collect()
    }

    /// How well a trade suits a post, which everyone can see.
    pub(super) fn suits(&self, person: usize, post: Post) -> u32 {
        let Some(job) = self.job(person) else {
            return 0;
        };
        if post == Post::Treasury {
            let track = usize::from(job.track);
            *rules().treasury.get(&track).unwrap_or(&rules().other_fit)
        } else {
            let traded = match post {
                Post::Fields | Post::Sea | Post::Woods => self.land_enabled(),
                Post::Watch => self.offices_enabled(),
                Post::Works | Post::Treasury => true,
            };
            let least = if traded { 0 } else { rules().untraded_fit };
            self.fits(person)[post as usize].max(least)
        }
    }
}

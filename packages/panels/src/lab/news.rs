//! Lo que el laboratorio cuenta de cada isla mientras vive: de los miles de sucesos de la crónica
//! deja pasar los que cambian la vida de un pueblo, y suma los que por sí solos no dicen nada (el
//! hambre de una estación, el saber que llega).
use std::collections::{BTreeMap, VecDeque};

use strata_sim::calendar::DAYS_PER_MONTH;
use strata_sim::campaign::{Event, EventKind};
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::lab::trial::{Measure, Reading};

use super::verdict::thousands;

/// What a piece of news is about, for its color and what the island shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sign {
    War,
    Revolt,
    Riot,
    Plague,
    Flood,
    Fire,
    Eruption,
    Hunger,
    Blight,
    Peace,
    Knowledge,
    Town,
    /// The rule itself: how far the island is from the usual one.
    Gap,
}

impl Sign {
    /// It hurts someone, as against news that is good or only new.
    pub fn grim(self) -> bool {
        !matches!(self, Self::Peace | Self::Knowledge | Self::Town | Self::Gap)
    }

    /// One word for a town that is going through it.
    pub fn word(self) -> &'static str {
        match self {
            Self::War => "Guerra",
            Self::Revolt => "Rebelión",
            Self::Riot => "Motín",
            Self::Plague => "Peste",
            Self::Flood => "Inundación",
            Self::Fire => "Incendio",
            Self::Eruption => "Erupción",
            Self::Hunger => "Hambre",
            Self::Blight => "Plaga",
            Self::Peace => "Paz",
            Self::Knowledge => "Invento",
            Self::Town => "Pueblo nuevo",
            Self::Gap => "Cambio",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub island: usize,
    pub day: u32,
    pub town: Option<usize>,
    pub sign: Sign,
    pub title: String,
    pub detail: String,
    /// Worth slowing down for: a war, a revolt, an eruption, a great loss.
    pub big: bool,
}

/// People who starve in one town in a season before it is news, and before it is great news.
const STARVED: u32 = 3;
const FAMINE: u32 = 12;
/// How far from the usual island, in percent, a change of the rule is told again.
const STEPS: [u64; 5] = [5, 10, 20, 35, 60];
const SEASON: u32 = 84;

/// Reads one island as it lives and tells only what is new.
#[derive(Clone, Debug, Default)]
pub struct Reporter {
    /// The next event of the chronicle to read.
    next: usize,
    season: u32,
    starved: Vec<u32>,
    /// The step of the population gap that was already told, and which way it went.
    told: (usize, bool),
    /// The day and the two towns of each ship that sailed in the last month.
    sailed: VecDeque<(u32, (usize, usize))>,
}

impl Reporter {
    /// The news since the last time, oldest first.
    pub fn read(&mut self, island: usize, world: &World) -> Vec<News> {
        let Some(campaign) = world.campaign() else {
            return Vec::new();
        };
        let mut news = Vec::new();
        while let Some(event) = campaign.event(self.next) {
            self.next += 1;
            news.extend(tell(island, event));
            if event.kind == EventKind::SeaDeparture {
                self.sailed
                    .extend(route(&event.text).map(|way| (event.day, way)));
            }
        }
        while self
            .sailed
            .front()
            .is_some_and(|(day, _)| day + DAYS_PER_MONTH < campaign.day())
        {
            self.sailed.pop_front();
        }
        let season = campaign.day() / SEASON;
        if season != self.season {
            self.season = season;
            let towns = campaign.town_count();
            self.starved.resize(towns.max(self.starved.len()), 0);
            for town in 0..towns {
                let now = campaign.town_deaths(town).hunger;
                let dead = now - std::mem::replace(&mut self.starved[town], now).min(now);
                if dead >= STARVED {
                    news.push(News {
                        island,
                        day: campaign.day(),
                        town: Some(town),
                        sign: Sign::Hunger,
                        title: format!("Hambre en {}", name(town)),
                        detail: format!("Murieron {dead} de hambre esta estación."),
                        big: dead >= FAMINE,
                    });
                }
            }
        }
        news
    }

    /// How many ships sailed each way in the last month.
    pub fn traffic(&self) -> BTreeMap<(usize, usize), u32> {
        let mut ways = BTreeMap::new();
        for &(_, way) in &self.sailed {
            *ways.entry(way).or_default() += 1;
        }
        ways
    }

    /// The rule's mark: told at the end of a year in which the island got clearly further from
    /// the usual one, or crossed to the other side.
    pub fn compare(
        &mut self,
        island: usize,
        day: u32,
        now: &Reading,
        usual: &Reading,
    ) -> Option<News> {
        let (here, there) = (now.get(Measure::Population), usual.get(Measure::Population));
        let more = here > there;
        let apart = here.abs_diff(there) * 100 / there.max(1);
        let step = STEPS.iter().filter(|&&step| apart >= step).count();
        if step == 0 || (step <= self.told.0 && more == self.told.1) {
            return None;
        }
        self.told = (step, more);
        let word = if more { "más" } else { "menos" };
        Some(News {
            island,
            day,
            town: None,
            sign: Sign::Gap,
            title: format!("Ya hay un {apart} % {word} de gente"),
            detail: format!(
                "{} habitantes; con las reglas de siempre, {}.",
                thousands(here),
                thousands(there)
            ),
            big: step >= 3,
        })
    }
}

fn name(town: usize) -> &'static str {
    TOWN_NAMES.get(town).copied().unwrap_or("la isla")
}

/// The news in one event of the chronicle, if there is any.
fn tell(island: usize, event: &Event) -> Option<News> {
    let place = event.town.map_or("la isla", name);
    let text = event.text.as_str();
    let has = |part: &str| text.contains(part);
    let (sign, title, big) = match event.kind {
        EventKind::War if has("levanta a") => (Sign::Revolt, format!("Rebelión en {place}"), true),
        EventKind::War if has("aplasta") => {
            (Sign::Revolt, format!("Cae la rebelión de {place}"), false)
        }
        EventKind::War if has("Combates en") => return None,
        EventKind::War => (Sign::Peace, format!("Acaba la rebelión de {place}"), false),
        EventKind::Diplomacy if has("declara la guerra") => (
            Sign::War,
            format!("{} en guerra", sides(text).unwrap_or(place.into())),
            true,
        ),
        EventKind::Diplomacy if has("firman un pacto") => {
            (Sign::Peace, "Pacto entre pueblos".into(), false)
        }
        EventKind::Diplomacy if has("Campaña entre") => return None,
        EventKind::Diplomacy if has("se rompe") => (Sign::War, "Se rompe un pacto".into(), false),
        EventKind::Diplomacy => (Sign::Peace, "Acaba una guerra".into(), false),
        EventKind::Unrest if has("Motín") => (Sign::Riot, format!("Motín en {place}"), true),
        EventKind::Unrest if has("Protestas") => {
            (Sign::Riot, format!("Protestas en {place}"), false)
        }
        EventKind::Epidemic if has("Brote") => {
            (Sign::Plague, format!("Epidemia en {place}"), false)
        }
        EventKind::Epidemic if has("Un barco de") => (
            Sign::Plague,
            format!("La enfermedad llega por mar a {place}"),
            false,
        ),
        EventKind::Flood if has("golpea") => (Sign::Flood, format!("Crecida en {place}"), false),
        EventKind::Fire if has("golpea") => (Sign::Fire, format!("Incendio en {place}"), false),
        EventKind::Volcano if has("entra en erupción") => {
            (Sign::Eruption, format!("Erupción sobre {place}"), true)
        }
        EventKind::Blight => (
            Sign::Blight,
            format!("Plaga en los campos de {place}"),
            false,
        ),
        EventKind::Relief => (Sign::Peace, format!("Llega socorro a {place}"), false),
        EventKind::Discovery if has("domina") => (
            Sign::Knowledge,
            format!("{place} aprende algo nuevo"),
            false,
        ),
        EventKind::Era => (Sign::Knowledge, "Empieza una nueva era".into(), true),
        EventKind::Hamlet => (Sign::Town, format!("Nueva aldea de {place}"), false),
        EventKind::Charter => (Sign::Town, "Una aldea se hace pueblo".into(), true),
        EventKind::Mint => (Sign::Knowledge, format!("{place} acuña moneda"), false),
        EventKind::Ecology => (
            Sign::Blight,
            format!("La naturaleza cambia en {place}"),
            false,
        ),
        _ => return None,
    };
    Some(News {
        island,
        day: event.day,
        town: event.town,
        sign,
        title,
        detail: text.into(),
        big,
    })
}

/// The towns of "… zarpó de Puerto a La Cumbre con 50 de grano …".
fn route(text: &str) -> Option<(usize, usize)> {
    let (_, rest) = text.split_once("zarpó de ")?;
    let (ends, _) = rest.split_once(" con ")?;
    let (from, to) = ends.split_once(" a ")?;
    let town = |name: &str| TOWN_NAMES.iter().position(|&n| n == name);
    Some((town(from)?, town(to)?))
}

/// "Ribera y Puerto" of "… declara la guerra de Ribera a Puerto: …".
fn sides(text: &str) -> Option<String> {
    let (_, rest) = text.split_once("declara la guerra de ")?;
    let (sides, _) = rest.split_once(':')?;
    let (from, to) = sides.split_once(" a ")?;
    Some(format!("{from} y {to}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::lab::trial::Trial;
    use strata_sim::lab::DAYS_PER_YEAR;

    /// The words of the chronicle are the simulation's: if they change there, the lab must follow.
    #[test]
    fn a_young_island_gives_news_of_every_grave_kind_and_not_too_many() {
        let trial = Trial {
            seed: 42,
            // The first of its dice with a rising, now that a day of bread costs its price in the cards.
            dice: 2,
            years: 12,
            difficulty: Difficulty::Gentle,
            // The island this test was written on, before necessity, drive, hands, goods, ties,
            // psyche, the land and office careers and daily bread joined the game: with necessity, goods, ties or psyche, these twelve years pass without a rising.
            options: CampaignOptions {
                necessity: false,
                drive: false,
                goods: false,
                hands: false,
                posts: false,
                holdings: false,
                ties: false,
                survival: false,
                refuge: false,
                psyche: false,
                land: false,
                offices: false,
                lore: false,
                daily_bread: false,
                // Nor the rules of 2026-12-30: with them these twelve years pass without a rising.
                charters: false,
                districts: false,
                mint: false,
                era_rules: false,
                ..CampaignOptions::GAME
            },
        };
        let mut world = trial.begin();
        let mut reporter = Reporter::default();
        let mut news = Vec::new();
        let mut busiest = 0;
        for _ in 0..trial.years * DAYS_PER_YEAR {
            world.advance_day();
            news.extend(reporter.read(3, &world));
            busiest = busiest.max(reporter.traffic().values().sum());
        }
        assert!(busiest >= 5, "ships are seen to sail: {busiest}");
        for sign in [
            Sign::War,
            Sign::Revolt,
            Sign::Riot,
            Sign::Plague,
            Sign::Flood,
            Sign::Fire,
            Sign::Eruption,
            Sign::Hunger,
            Sign::Peace,
            Sign::Knowledge,
        ] {
            assert!(news.iter().any(|n| n.sign == sign), "{sign:?}");
        }
        assert!(news.iter().all(|n| n.island == 3 && !n.title.is_empty()));
        assert!(news.is_sorted_by_key(|n| n.day));
        let a_year = news.len() as u32 / trial.years;
        assert!((4..30).contains(&a_year), "{a_year} a year");
        let big = news.iter().filter(|n| n.big).count() as u32 / trial.years;
        assert!(big <= 5, "{big} great news a year");
        assert!(reporter.read(3, &world).is_empty(), "nothing is told twice");
    }

    #[test]
    fn the_gap_is_told_when_it_grows_and_not_every_year() {
        let of = |people: u64| {
            let mut reading = Reading::default();
            reading.0[0] = people;
            reading
        };
        let mut reporter = Reporter::default();
        assert!(reporter.compare(1, 1, &of(980), &of(1_000)).is_none());
        let first = reporter.compare(1, 2, &of(930), &of(1_000)).unwrap();
        assert_eq!(first.title, "Ya hay un 7 % menos de gente");
        assert!(reporter.compare(1, 3, &of(920), &of(1_000)).is_none());
        assert!(reporter.compare(1, 4, &of(780), &of(1_000)).unwrap().big);
        let turned = reporter.compare(1, 5, &of(1_060), &of(1_000)).unwrap();
        assert_eq!(turned.title, "Ya hay un 6 % más de gente");
    }

    #[test]
    fn a_war_names_both_towns() {
        let text = "Tilda L43 declara la guerra de Ribera a Puerto: el grano es más barato.";
        assert_eq!(sides(text).unwrap(), "Ribera y Puerto");
    }
}

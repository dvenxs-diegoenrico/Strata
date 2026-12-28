//! The last day of a game, for its closing page: how the biggest town ends, the eras the island
//! lived through and what became of the lives that were followed. What it shows is what there
//! is that day: a town that grew is out in the square, one that shrank has its empty houses
//! behind, and an island with nobody left has only what was built and the graves.
use strata_panels::ending;
use strata_sim::campaign::{era_label, Campaign};
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::reports;
use strata_sim::stories::Story;

use super::ground::Ground;
use super::life::props::{building, form, outdoors};
use super::set::{Gesture, Prop, Set};
use super::tale::told::{eye, graves, scene, under, wings, year, Told};
use crate::scenery::{look_of, Home, Point};

/// The followed lives that fit in one scene, the last ones.
const LIVES: usize = 5;
/// How long after an era begins its people are seen: by then they have changed their clothes.
const SETTLED: u32 = 336 * 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scene {
    /// The square of the biggest town.
    Square,
    /// A house of each era there was.
    Eras,
    /// The followed lives, and who comes from them.
    People,
}

impl Scene {
    pub const ALL: [Self; 3] = [Self::Square, Self::Eras, Self::People];

    pub fn title(self) -> &'static str {
        match self {
            Self::Square => "El último día",
            Self::Eras => "Las épocas",
            Self::People => "Tu gente",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Square => "ultimo-dia",
            Self::Eras => "epocas",
            Self::People => "gente",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scene| scene.key() == key)
    }
}

/// How the island ends beside how it began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// At least a quarter more people than those who founded it.
    Grown,
    Steady,
    /// At least a quarter fewer.
    Shrunk,
    Empty,
}

impl Outcome {
    pub fn of(founders: usize, alive: usize) -> Self {
        if alive == 0 {
            Self::Empty
        } else if alive * 4 >= founders * 5 {
            Self::Grown
        } else if alive * 4 <= founders * 3 {
            Self::Shrunk
        } else {
            Self::Steady
        }
    }
}

/// What the closing scenes read.
pub struct Last<'a> {
    pub world: &'a World,
    pub campaign: &'a Campaign,
    pub outcome: Outcome,
    pub founders: usize,
    pub alive: usize,
    /// The town with the most people.
    pub town: usize,
    /// The first day of each era the island reached, in the order they came.
    pub eras: Vec<(u32, usize)>,
    pub lives: Vec<usize>,
    /// Everyone who comes from the first followed life, and how many of them live.
    pub descent: (usize, usize),
    /// The day, for the parts shared with the stories.
    blank: Story,
}

impl<'a> Last<'a> {
    pub fn of(world: &'a World) -> Option<Self> {
        let campaign = world.campaign()?;
        let stats = reports::stats(world, (world.month() / 12).max(1));
        let founders = stats.history.first().map_or(0, |(_, alive)| *alive) as usize;
        let alive = world.population();
        let town = (0..world.town_count())
            .max_by_key(|&town| (world.residents(town).count(), usize::MAX - town))?;
        let mut eras: Vec<(u32, usize)> = vec![(0, 0)];
        for &(day, era) in campaign.era_history() {
            if eras.iter().all(|&(_, before)| before != era) {
                eras.push((day, era));
            }
        }
        let lives = campaign.followed_lives();
        let descent = lives
            .first()
            .map_or((0, 0), |&first| ending::descent(world, first));
        let blank = Story {
            pattern: "",
            title: String::new(),
            cast: Vec::new(),
            events: Vec::new(),
            day: campaign.day(),
            drama: 0,
            summary: String::new(),
        };
        Some(Self {
            world,
            campaign,
            outcome: Outcome::of(founders, alive),
            founders,
            alive,
            town,
            eras,
            lives,
            descent,
            blank,
        })
    }

    fn told(&self, day: u32, town: usize) -> Option<Told<'_>> {
        Told::at(self.world, &self.blank, day, town)
    }
}

/// What there is to show of this game.
pub fn reel(last: &Last) -> Vec<Scene> {
    let mut reel = vec![Scene::Square];
    if last.eras.len() > 1 {
        reel.push(Scene::Eras);
    }
    if !last.lives.is_empty() {
        reel.push(Scene::People);
    }
    reel
}

pub fn set(last: &Last, which: Scene) -> Option<Set> {
    match which {
        Scene::Square => square(last),
        Scene::Eras => eras(last),
        Scene::People => people(last),
    }
}

pub fn caption(last: &Last, which: Scene) -> String {
    let years = last.world.month() / 12;
    match which {
        Scene::Square => {
            let town = TOWN_NAMES[last.town];
            match last.outcome {
                Outcome::Grown => format!(
                    "Año {years}. {town}, el mayor pueblo de una isla que creció: de {} a {} personas.",
                    last.founders, last.alive
                ),
                Outcome::Steady => format!(
                    "Año {years}. {town} sigue en pie: la isla empezó con {} personas y tiene {}.",
                    last.founders, last.alive
                ),
                Outcome::Shrunk => format!(
                    "Año {years}. {town} tiene casas vacías: de {} personas quedan {} en la isla.",
                    last.founders, last.alive
                ),
                Outcome::Empty => {
                    format!("Año {years}. No queda nadie en la isla. Lo que construyeron sigue ahí.")
                }
            }
        }
        Scene::Eras => {
            let now = last.campaign.current_era().map_or("", |(_, era)| era);
            format!(
                "{years} años y {} épocas, cada una con su casa y su gente. Hoy: {now}.",
                last.eras.len()
            )
        }
        Scene::People => {
            let first = last
                .lives
                .first()
                .map_or(String::new(), |&id| last.world.person(id).name(id));
            match last.descent {
                (0, _) => format!("Las vidas que seguiste. {first} no dejó descendencia."),
                (all, 0) => format!(
                    "Las vidas que seguiste. De {first} descendieron {all} y no queda nadie."
                ),
                (_, living) => format!(
                    "Las vidas que seguiste, con los suyos: {living} de los que viven hoy vienen de {first}."
                ),
            }
        }
    }
}

/// The square of the biggest town as it ends.
fn square(last: &Last) -> Option<Set> {
    let told = last.told(last.campaign.day(), last.town)?;
    let host = &told.host;
    let empty = last.outcome == Outcome::Empty;
    let ground = if empty { Ground::Meadow } else { Ground::Plaza };
    let mut props = outdoors(host, ground, false);
    // The houses round it: which of them are ruins is what the years left.
    let fallen: &[usize] = match last.outcome {
        Outcome::Grown | Outcome::Steady => &[],
        Outcome::Shrunk => &[0, 3],
        Outcome::Empty => &[0, 1, 2, 3, 4],
    };
    let spots = [
        (-0.4, -0.2, 0.6),
        (-0.24, -0.36, 0.3),
        (0.24, -0.36, -0.3),
        (0.41, -0.2, -0.6),
        (0.0, -0.68, 0.0),
    ];
    for (n, (x, z, yaw)) in spots.into_iter().enumerate() {
        let home = match last.outcome {
            _ if fallen.contains(&n) => Home::Ruin,
            Outcome::Grown if n % 2 == 1 => Home::Townhouse.in_look(host.look),
            _ => Home::House.in_look(host.look),
        };
        props.push(Prop::kit(home.model(), [x, 0.0, z], yaw));
    }
    let mut actors = Vec::new();
    if empty {
        props.extend(graves([0.0, 0.0, -0.05], 5, 0.09));
        props.extend(graves([0.045, 0.0, 0.03], 4, 0.09));
        for (n, x) in [-0.24, 0.23, -0.05].into_iter().enumerate() {
            let at = [x, 0.0, 0.05 - 0.06 * n as f32];
            props.push(Prop::kit("nature_flowers", at, n as f32));
        }
    } else {
        props.push(Prop::kit(building(host, "civic"), [0.0, 0.0, -0.4], 0.0));
        let well = [0.0, 0.0, -0.1];
        props.push(Prop::kit(form(host, "prop_well"), well, 0.3));
        let (count, gestures): (usize, &[Gesture]) = match last.outcome {
            Outcome::Grown => (22, &[Gesture::Cheer, Gesture::Talk, Gesture::Cheer]),
            Outcome::Steady => (12, &[Gesture::Talk, Gesture::Listen, Gesture::Idle]),
            _ => (5, &[Gesture::Listen, Gesture::Grieve, Gesture::Idle]),
        };
        if last.outcome == Outcome::Grown {
            for (n, x) in [-0.13, 0.13].into_iter().enumerate() {
                props.push(Prop::kit("tool_banner", [x, 0.0, -0.17], n as f32 * 0.4));
                props.push(Prop::kit("nature_flowers", [x * 0.6, 0.0, -0.07], n as f32));
            }
        }
        if last.outcome == Outcome::Shrunk {
            props.extend(graves([0.27, 0.0, -0.09], 3, 0.06));
        }
        let folk = told.folk(count, &[]);
        actors = wings(&told, &folk, [0.0, 0.0, -0.05], 0.115, gestures);
    }
    let view = eye([0.0, 0.09, -0.08], 0.68, 0.27);
    Some(scene(props, actors, Vec::new(), view, false))
}

/// The houses that fit in a row, and how far apart they stand.
const ROW: usize = 4;
const APART: f32 = 0.2;

/// Where the house of each era stands: in a row, or in two when there are many, with the last
/// ones in front, between those behind.
fn lots(count: usize) -> Vec<[f32; 2]> {
    let row = |count: usize, z: f32| {
        (0..count).map(move |n| [(n as f32 - (count.max(1) - 1) as f32 / 2.0) * APART, z])
    };
    if count <= ROW {
        return row(count, -0.16).collect();
    }
    // Five to eight: one more behind than in front when it is odd, so none hides another.
    let front = (count - 1) / 2;
    let shift = if (count - front - front).is_multiple_of(2) {
        APART / 2.0
    } else {
        0.0
    };
    let mut lots: Vec<[f32; 2]> = row(count - front, -0.42).collect();
    lots.extend(row(front, 0.0).map(|[x, z]| [x + shift, z]));
    lots
}

/// A house of each era that came, in order, with someone of that time at its door.
fn eras(last: &Last) -> Option<Set> {
    let today = last.told(last.campaign.day(), last.town)?;
    let count = last.eras.len();
    let ground = Ground::Meadow;
    let mut props = outdoors(&today.host, ground, false);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let places = lots(count);
    let mut met = Vec::new();
    for (n, &(day, era)) in last.eras.iter().enumerate() {
        let [x, z] = places[n];
        let home = Home::House.in_look(look_of(era));
        props.push(Prop::kit(home.model(), [x, 0.0, z], -x * 0.5).sized(0.86));
        let next = last
            .eras
            .get(n + 1)
            .map_or(last.campaign.day(), |next| next.0);
        let seen = (day + SETTLED).min(next.saturating_sub(1)).max(day);
        let at: Point = [x + 0.02, 0.0, z + 0.12];
        if let Some(then) = last.told(seen, last.town) {
            if let Some(&id) = then.folk(1, &met).first() {
                met.push(id);
                actors.push(then.person(id, Gesture::Idle, at, -x * 0.5));
            }
        }
        let label = era_label(era).unwrap_or("");
        names.push(([x, 0.0, z + 0.145], format!("{label}\n{}", year(day))));
    }
    let view = if count > ROW {
        eye([0.0, 0.0, -0.14], 0.86, 0.6)
    } else {
        eye(
            [0.0, 0.05, -0.07],
            (APART * count as f32 + 0.1).max(0.52),
            0.28,
        )
    };
    Some(scene(props, actors, names, view, false))
}

/// The followed lives in order: a stone for who died and the person for who lives, and behind,
/// those who are left of their families.
fn people(last: &Last) -> Option<Set> {
    let &newest = last.lives.last()?;
    let town = last.world.person(newest).town;
    let told = last.told(last.campaign.day(), town)?;
    let shown = &last.lives[last.lives.len().saturating_sub(LIVES)..];
    let mut props = outdoors(&told.host, Ground::Meadow, last.outcome != Outcome::Empty);
    // Those of each life who are here: whoever shared it and everyone born of them.
    let mut kin = Vec::new();
    for &id in shown {
        let partner = last.world.person(id).partner;
        let partner = partner.filter(|&other| told.lived(other));
        for other in partner.into_iter().chain(told.descendants(id, usize::MAX)) {
            if !shown.contains(&other) && !kin.contains(&other) {
                kin.push(other);
            }
        }
    }
    // The youngest are the last of the line.
    let kin = &kin[kin.len().saturating_sub(12)..];
    let tree = if kin.is_empty() { 1.3 } else { 2.0 };
    props.push(Prop::kit("nature_oak", [0.0, 0.0, -0.26], 0.6).sized(tree));
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    for (n, &id) in shown.iter().enumerate() {
        let x = (n as f32 - (shown.len() - 1) as f32 / 2.0) * 0.118;
        let at = [x, 0.0, 0.0];
        let words = if let Some(died) = told.died(id) {
            let stone = if n % 2 == 0 {
                "prop_grave"
            } else {
                "prop_grave_cross"
            };
            props.push(Prop::kit(stone, at, 0.05 * (n % 3) as f32));
            props.push(Prop::kit("nature_flowers", [x + 0.028, 0.0, 0.022], n as f32).sized(0.4));
            format!("{} años, {}", told.age_on(id, died), year(died))
        } else {
            actors.push(told.person(id, Gesture::Talk, at, 0.0));
            format!("vive, {} años", told.age(id))
        };
        let foot = if told.lived(id) {
            under(at)
        } else {
            [x, 0.0, 0.03]
        };
        names.push((foot, format!("{}\n{words}", told.name(id))));
    }
    for (n, &id) in kin.iter().enumerate() {
        let (row, place) = (n / 6, n % 6);
        let x = (place as f32 - 2.5) * 0.082 + 0.03 * row as f32;
        let at = [x, 0.0, -0.085 - 0.065 * row as f32];
        let gesture = [Gesture::Listen, Gesture::Talk, Gesture::Idle][n % 3];
        actors.push(told.person(id, gesture, at, -x * 1.5));
    }
    let view = eye([0.0, 0.085, -0.05], 0.68, 0.27);
    Some(scene(props, actors, names, view, false))
}

#[cfg(test)]
mod tests;

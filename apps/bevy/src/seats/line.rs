//! The scenes of a family: everyone who comes from one person, over the generations. Its hillside,
//! a step for each generation; those who live, for their portrait; the houses they have; what they
//! work at; and their graves. What has just happened to one of them is shown as it is in a life.
//! Nothing is made up: who is there, whose child they are and what they own is read from the world.
use strata_sim::demo_world::World;

use super::life;
use super::set::Set;
use crate::kit::figures::Trade;

mod gather;
mod kin;
mod slope;

pub use kin::{Kin, Spot, ACROSS};
pub use slope::{ABOVE, BACK, DEEP, RISE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scene {
    /// The generations, a step of the hill for each.
    Slope,
    Portrait,
    Homes,
    Trades,
    Graves,
    // What has happened to one of them these days.
    Birth,
    Wedding,
    Farewell,
}

impl Scene {
    pub const ALL: [Scene; 8] = [
        Self::Slope,
        Self::Portrait,
        Self::Homes,
        Self::Trades,
        Self::Graves,
        Self::Birth,
        Self::Wedding,
        Self::Farewell,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Slope => "La ladera",
            Self::Portrait => "Los que viven",
            Self::Homes => "Sus casas",
            Self::Trades => "Sus oficios",
            Self::Graves => "Los que faltan",
            Self::Birth => "Ha nacido",
            Self::Wedding => "Se ha casado",
            Self::Farewell => "Ha muerto",
        }
    }

    /// The name on the command line (`--escena`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Slope => "ladera",
            Self::Portrait => "retrato",
            Self::Homes => "casas",
            Self::Trades => "oficios",
            Self::Graves => "tumbas",
            Self::Birth => "nace",
            Self::Wedding => "casan",
            Self::Farewell => "muere",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scene| scene.key() == key)
    }

    /// The scene of a life that shows it, when it is about one of them alone.
    fn of_one(self) -> Option<life::Scene> {
        match self {
            Self::Birth => Some(life::Scene::Birth),
            Self::Wedding => Some(life::Scene::Wedding),
            Self::Farewell => Some(life::Scene::Farewell),
            _ => None,
        }
    }
}

/// The scenes the family has now. The hill always; the living while there are any.
pub fn reel(kin: &Kin) -> Vec<Scene> {
    Scene::ALL
        .into_iter()
        .filter(|scene| match scene {
            Scene::Slope => true,
            Scene::Portrait | Scene::Homes => !kin.living.is_empty(),
            Scene::Trades => kin.living.iter().any(|&id| kin.age(id) >= gather::WORKS),
            Scene::Graves => !kin.dead.is_empty(),
            Scene::Birth | Scene::Wedding | Scene::Farewell => kin.news(*scene).is_some(),
        })
        .collect()
}

/// The scene as it is now. `row` is the generation looked at on the hill.
pub fn set(kin: &Kin, scene: Scene, row: usize) -> Set {
    if let (Some(one), Some(seen)) = (scene.of_one(), kin.news(scene)) {
        return life::set(&seen, one);
    }
    match scene {
        Scene::Portrait => gather::portrait(kin),
        Scene::Homes => gather::homes(kin),
        Scene::Trades => gather::trades(kin),
        Scene::Graves => gather::graves(kin),
        _ => slope::set(kin, row),
    }
}

/// How many of `noun`, which takes an s when there are more than one.
pub(super) fn many(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

fn coins(world: &World, kin: &Kin) -> u64 {
    let campaign = world.campaign();
    kin.households()
        .iter()
        .filter_map(|&(home, _)| Some(campaign?.household(home)?.coins))
        .sum()
}

/// A line under the scene: what is to be seen.
pub fn caption(kin: &Kin, scene: Scene, row: usize) -> String {
    if let (Some(one), Some(seen)) = (scene.of_one(), kin.news(scene)) {
        return life::caption(&seen, one);
    }
    let name = |id: usize| kin.world.person(id).name(id);
    match scene {
        Scene::Portrait => {
            let mut towns: Vec<usize> = kin
                .living
                .iter()
                .map(|&id| kin.world.person(id).town)
                .collect();
            towns.sort_unstable();
            towns.dedup();
            let eldest = kin.living.first().map_or(String::new(), |&id| {
                format!(" Quien más años tiene es {}: {}.", name(id), kin.age(id))
            });
            let places = many(towns.len(), "pueblo");
            match kin.living.len() {
                1 => format!(
                    "Solo vive {}.",
                    kin.living.first().map_or(String::new(), |&id| name(id))
                ),
                n => {
                    let seen = gather::portrait(kin).actors.len();
                    let some = if seen < n {
                        format!(" (se ven {seen})")
                    } else {
                        String::new()
                    };
                    format!("Viven {n} de la familia{some}, en {places}.{eldest}")
                }
            }
        }
        Scene::Homes => {
            let homes = kin.households().len();
            let all = many(coins(kin.world, kin) as usize, "moneda");
            match homes {
                1 => format!("Una casa y {all}."),
                n if n > gather::HOUSES => {
                    let seen = gather::HOUSES;
                    format!("{n} casas y {all} entre todas. Se ven las {seen} con más.")
                }
                n => format!("{n} casas y {all} entre todas."),
            }
        }
        Scene::Trades => {
            let parts: Vec<String> = gather::by_trade(kin)
                .into_iter()
                .map(|(trade, ids)| format!("{} {}", ids.len(), place(trade)))
                .collect();
            format!("{}.", parts.join(", "))
        }
        Scene::Graves => format!(
            "{} de la familia. Quien murió último fue {}.",
            match kin.dead.len() {
                1 => "Falta 1".to_owned(),
                n => format!("Faltan {n}"),
            },
            kin.dead.first().map_or(String::new(), |&id| name(id))
        ),
        _ => {
            let row = row.min(kin.rows.len().saturating_sub(1));
            let (all, alive) = kin.counts[row];
            if kin.living.is_empty() && row + 1 == kin.rows.len() {
                return format!("La familia de {} se acabó aquí.", name(kin.root));
            }
            let who = if row == 0 {
                format!("{} empezó la familia", name(kin.root))
            } else {
                let more = if all > kin.rows[row].len() {
                    format!(" (se ven {})", kin.rows[row].len())
                } else {
                    String::new()
                };
                format!("{}{more}", many(all, "persona"))
            };
            let live = match alive {
                0 if row == 0 => "ya no vive".to_owned(),
                1 if row == 0 => "aún vive".to_owned(),
                0 => "no queda nadie".to_owned(),
                1 => "vive 1".to_owned(),
                n => format!("viven {n}"),
            };
            format!(
                "Generación {} de {}: {who}, {live}.",
                row + 1,
                kin.rows.len()
            )
        }
    }
}

fn place(trade: Trade) -> &'static str {
    match trade {
        Trade::None => "en el campo",
        Trade::Commerce => "en el comercio",
        Trade::Craft => "en el taller",
        Trade::Faith => "en la capilla",
        Trade::Medicine => "con los enfermos",
        Trade::Farm => "en la labranza",
        Trade::Herd => "con el rebaño",
        Trade::Fish => "en la pesca",
        Trade::Forest => "en el monte",
        Trade::Mine => "en la mina",
        Trade::Clerk => "en la administración",
        Trade::Tax => "en la recaudación",
        Trade::Envoy => "en la diplomacia",
        Trade::Politics => "en la política",
        Trade::Judge => "en el juzgado",
        Trade::Soldier => "en la milicia",
        Trade::Sailor => "en la mar",
        Trade::Guard => "en la guardia",
        Trade::Mercenary => "a sueldo de armas",
        Trade::Spy => "en lo que nadie cuenta",
    }
}

#[cfg(test)]
mod tests;

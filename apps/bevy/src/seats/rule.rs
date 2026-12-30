//! The scenes of whoever rules a town. The hall says at a glance how the rule goes: how firm the
//! chair is, what the chest and the granary hold, which laws are in force, how much each group
//! weighs and who has come to the door. The rest are what a ruler has to see to: the street, the
//! stores, the neighbours, the works, and whatever is upon the town now, which comes first.
//! Nothing is made up: people, stores, laws, wars and warnings are read from the world.
use strata_panels::text::date;
use strata_sim::campaign::{Campaign, DwellingState, EventKind, WorkshopKind, GROUPS};
use strata_sim::demo_world::TOWN_NAMES;
use strata_sim::routine::town_day;

use super::coffer;
use super::library;
use super::line::many;
use super::pantry::{self, State};
use super::set::Set;

mod alarms;
mod hall;
mod people;
mod reign;
mod sickness;
mod stores;
mod street;

pub use reign::Reign;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scene {
    Rising,
    War,
    Volcano,
    Fire,
    Flood,
    Sickness,
    /// The bank has failed and shut its doors.
    Run,
    Accession,
    Law,
    Hall,
    Street,
    Granary,
    Treasury,
    /// How the town lends and who owes.
    Lending,
    Bank,
    /// The town's mill, its oven, its brewery, and how each home gets its bread.
    Mill,
    Bakery,
    Brewery,
    Bread,
    Towns,
    Works,
    Learning,
    /// Inside the library, at this hour.
    Library,
    /// Nobody is left to rule.
    Empty,
}

impl Scene {
    pub const ALL: [Self; 24] = [
        Self::Rising,
        Self::War,
        Self::Volcano,
        Self::Fire,
        Self::Flood,
        Self::Sickness,
        Self::Run,
        Self::Accession,
        Self::Law,
        Self::Hall,
        Self::Street,
        Self::Granary,
        Self::Treasury,
        Self::Lending,
        Self::Bank,
        Self::Mill,
        Self::Bakery,
        Self::Brewery,
        Self::Bread,
        Self::Towns,
        Self::Works,
        Self::Learning,
        Self::Library,
        Self::Empty,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Rising => "Rebelión",
            Self::War => "Guerra",
            Self::Volcano => "El volcán",
            Self::Fire => "Peligro de fuego",
            Self::Flood => "La crecida",
            Self::Sickness => "El brote",
            Self::Run => "Corrida en el banco",
            Self::Accession => "Toma de mando",
            Self::Law => "Ley a debate",
            Self::Hall => "La sala",
            Self::Street => "La calle",
            Self::Granary => "El granero",
            Self::Treasury => "El tesoro",
            Self::Lending => "Los fiados",
            Self::Bank => "El banco",
            Self::Mill => "El molino",
            Self::Bakery => "El horno",
            Self::Brewery => "La cervecería",
            Self::Bread => "El pan de cada casa",
            Self::Towns => "Los otros pueblos",
            Self::Works => "Las obras",
            Self::Learning => "El saber",
            Self::Library => "La biblioteca",
            Self::Empty => "Sin nadie",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Rising => "rebelion",
            Self::War => "guerra",
            Self::Volcano => "volcan",
            Self::Fire => "fuego",
            Self::Flood => "crecida",
            Self::Sickness => "brote",
            Self::Run => "corrida",
            Self::Accession => "mando",
            Self::Law => "ley",
            Self::Hall => "sala",
            Self::Street => "calle",
            Self::Granary => "granero",
            Self::Treasury => "tesoro",
            Self::Lending => "fiados",
            Self::Bank => "banco",
            Self::Mill => "molino",
            Self::Bakery => "horno",
            Self::Brewery => "cerveceria",
            Self::Bread => "panes",
            Self::Towns => "pueblos",
            Self::Works => "obras",
            Self::Learning => "saber",
            Self::Library => "biblioteca",
            Self::Empty => "nadie",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scene| scene.key() == key)
    }

    /// The workshop it shows, if it is one.
    fn shop(self) -> Option<WorkshopKind> {
        match self {
            Self::Mill => Some(WorkshopKind::Mill),
            Self::Bakery => Some(WorkshopKind::Bakery),
            Self::Brewery => Some(WorkshopKind::Brewery),
            _ => None,
        }
    }

    /// Whether it belongs to the page that goes from the field to the table.
    pub fn of_the_table(self) -> bool {
        self == Self::Bread || self.shop().is_some()
    }

    /// Whether it cannot wait: it takes the stage as soon as it begins.
    pub fn presses(self) -> bool {
        self < Self::Hall
    }
}

/// The scenes of a town these days, the most pressing first.
pub fn reel(reign: &Reign) -> Vec<Scene> {
    if reign.living.is_empty() {
        return vec![Scene::Empty];
    }
    let (campaign, town) = (reign.campaign, reign.town);
    Scene::ALL
        .into_iter()
        .filter(|scene| match scene {
            Scene::Rising => campaign.rebellion(town).is_some(),
            Scene::War => reign.war().is_some(),
            Scene::Volcano => campaign.volcano_watch(town).is_some(),
            Scene::Fire => campaign.fire_watch(town).is_some(),
            Scene::Flood => campaign.flood_watch(town).is_some(),
            Scene::Sickness => campaign.epidemic_watch(town).is_some(),
            Scene::Run => reign.latest(EventKind::BankRun).is_some(),
            Scene::Accession => reign.begun(),
            Scene::Law => reign.latest(EventKind::Law).is_some(),
            Scene::Hall | Scene::Street | Scene::Granary | Scene::Treasury => true,
            Scene::Lending => campaign.town_credit(town).debtors > 0,
            Scene::Bank => {
                let bank = campaign.bank(town);
                let news = reign.latest(EventKind::BankRun).is_some();
                (bank.open && bank.depositors > 0) || (!bank.open && bank.runs > 0 && !news)
            }
            Scene::Mill | Scene::Bakery | Scene::Brewery => scene
                .shop()
                .is_some_and(|kind| pantry::state(&reign.host, kind) != State::Missing),
            Scene::Bread => campaign.goods_enabled(),
            Scene::Towns => !reign.neighbours().is_empty(),
            Scene::Works => !reign.works().is_empty(),
            Scene::Learning => !campaign.field_progress(town).is_empty(),
            Scene::Library => crate::yard::has_library(&campaign.techniques(town)),
            Scene::Empty => false,
        })
        .collect()
}

pub fn set(reign: &Reign, scene: Scene) -> Set {
    match scene {
        Scene::Mill | Scene::Bakery | Scene::Brewery | Scene::Bread => table(reign, scene),
        Scene::Run | Scene::Lending | Scene::Bank => table(reign, scene),
        Scene::Rising => street::rising(reign),
        Scene::War => street::war(reign),
        Scene::Volcano => alarms::volcano(reign),
        Scene::Fire => alarms::fire(reign),
        Scene::Flood => alarms::flood(reign),
        Scene::Sickness => sickness::sickness(reign),
        Scene::Accession => street::accession(reign),
        Scene::Law => street::law(reign),
        Scene::Hall => hall::hall(reign),
        Scene::Street => street::street(reign),
        Scene::Granary => stores::granary(reign),
        Scene::Treasury => stores::treasury(reign),
        Scene::Towns => hall::towns(reign),
        Scene::Works => stores::works(reign),
        Scene::Learning => stores::learning(reign),
        Scene::Library => {
            let day = town_day(reign.world, reign.town);
            library::set(&reign.host, &day, reign.minute)
        }
        Scene::Empty => alarms::empty(reign),
    }
}

/// What a life of the town sees too: a workshop, how its homes get their bread, its loans and
/// its bank.
fn table(reign: &Reign, scene: Scene) -> Set {
    let mut set = match (scene, scene.shop()) {
        (_, Some(kind)) => pantry::shop(&reign.host, kind, None, None),
        (Scene::Run, _) => coffer::shut(&reign.host, true, None),
        (Scene::Lending, _) => coffer::lending(&reign.host),
        (Scene::Bank, _) => coffer::bank(&reign.host, None),
        _ => pantry::ways(&reign.host),
    };
    for actor in &mut set.actors {
        actor.who.rules = Some(actor.id) == reign.ruler;
    }
    set
}

/// What is to be seen, in a line or two.
pub fn caption(reign: &Reign, scene: Scene) -> String {
    let (campaign, town) = (reign.campaign, reign.town);
    let place = TOWN_NAMES[town];
    let ruler = reign.world.person(reign.seat.ruler).name(reign.seat.ruler);
    let told = |kind| reign.latest(kind).map(|event| event.text.clone());
    let by = |day: u32, sure: bool, what: &str| {
        let when = date(day);
        if sure {
            format!("{what} es segura: {when}.")
        } else {
            format!("Puede venir {}: {when}.", what.to_lowercase())
        }
    };
    let done = |done: bool, yes: &str, no: &str| if done { yes.to_owned() } else { no.to_owned() };
    match scene {
        Scene::Library => {
            let day = town_day(reign.world, town);
            library::caption(reign.world, town, &day, reign.minute)
        }
        Scene::Rising => {
            let rounds = campaign.rebellion(town).map_or(0, |rising| rising.rounds);
            let long = match rounds {
                0 | 1 => "Es su primer mes".to_owned(),
                n => format!("Van {n} meses de lucha"),
            };
            format!("{place} se ha levantado contra {ruler}. {long}.")
        }
        Scene::War => match reign.war() {
            Some((war, other)) => {
                let how = if war.attacker == town {
                    "ataca a"
                } else {
                    "se defiende de"
                };
                format!(
                    "{place} {how} {}. Mes {} de guerra.",
                    TOWN_NAMES[other],
                    war.rounds.max(1)
                )
            }
            None => format!("{place} está en paz."),
        },
        Scene::Volcano => campaign
            .volcano_watch(town)
            .map_or_else(String::new, |watch| {
                let act = done(
                    watch.evacuated,
                    "La gente ya se va.",
                    "Nadie se ha ido todavía.",
                );
                format!("{} {act}", by(watch.day, watch.urgent, "La erupción"))
            }),
        Scene::Fire => campaign.fire_watch(town).map_or_else(String::new, |watch| {
            let act = done(
                watch.firebreak,
                "Se abre un cortafuegos.",
                "El monte está sin limpiar.",
            );
            let what = if watch.urgent {
                "El fuego es seguro"
            } else {
                "Puede haber fuego"
            };
            format!("{what}: {}. {act}", date(watch.day))
        }),
        Scene::Flood => campaign
            .flood_watch(town)
            .map_or_else(String::new, |watch| {
                let act = done(watch.dikes, "Se levantan diques.", "No hay diques.");
                format!("{} {act}", by(watch.day, watch.urgent, "La crecida"))
            }),
        Scene::Sickness => campaign
            .epidemic_watch(town)
            .map_or_else(String::new, |watch| {
                let act = done(watch.quarantine, "Hay cuarentena.", "No hay cuarentena.");
                let of = campaign
                    .outbreak_disease(town)
                    .map_or_else(String::new, |(_, name)| format!(" de {name}"));
                if watch.started {
                    let sick = many(watch.sick as usize, "enfermo");
                    format!("{sick}{of} en {place}. {act}")
                } else {
                    format!("Puede venir un brote{of}: {}. {act}", date(watch.day))
                }
            }),
        Scene::Accession => {
            told(EventKind::Politics).unwrap_or(format!("{ruler} gobierna {place}."))
        }
        Scene::Run => told(EventKind::BankRun).unwrap_or_else(|| coffer::bank_caption(&reign.host)),
        Scene::Lending => coffer::lending_caption(&reign.host),
        Scene::Bank => coffer::bank_caption(&reign.host),
        Scene::Law => {
            let event = reign.latest(EventKind::Law);
            // What was proposed is told in the event before the one that says how it went.
            let asked = event.and_then(|event| campaign.event(event.cause?));
            let asked = asked.filter(|asked| asked.kind == EventKind::Law);
            let words = asked
                .into_iter()
                .chain(event)
                .map(|event| event.text.as_str());
            words.collect::<Vec<_>>().join(" ")
        }
        Scene::Hall => {
            let chair = match reign.firm() {
                3 => "Su silla está firme",
                2 => "Su silla tiene grietas",
                1 => "Su silla cojea",
                _ => "Su silla se cae",
            };
            let rule = match reign.ruler {
                Some(_) => format!("{ruler} gobierna {place}. {chair}"),
                None => format!("Nadie se sienta en la silla de {place}"),
            };
            format!("{rule}: legitimidad {} de 1000.", reign.seat.legitimacy)
        }
        Scene::Street => {
            let unrest = campaign.unrest(town);
            let mood = match unrest {
                0..=99 => "La calle está tranquila",
                100..=299 => "En la calle se murmura",
                _ => "La calle protesta",
            };
            let why = reign.grudge().filter(|_| unrest >= 100);
            let why = why.map_or(String::new(), |why| {
                format!(" Lo que más ha pesado hasta hoy: {why}.")
            });
            format!("{mood}: descontento {unrest} de 1000.{why}")
        }
        Scene::Granary => {
            let days = reign.grain_days();
            let open = if campaign.ration_days(town) > 0 {
                " Hoy se reparte pan."
            } else {
                ""
            };
            match days {
                Some(days) => format!("Hay grano para {}.{open}", many(days as usize, "día")),
                None => format!("Quedan {} de grano.{open}", reign.world.towns()[town].grain),
            }
        }
        Scene::Treasury => format!(
            "El tesoro de {place} guarda {}. Ley: {}.",
            many(campaign.treasury(town) as usize, "moneda"),
            Campaign::statute_text(0, reign.seat.laws[0])
        ),
        Scene::Mill | Scene::Bakery | Scene::Brewery | Scene::Bread => match scene.shop() {
            Some(kind) => pantry::shop_caption(&reign.host, kind),
            None => pantry::ways_caption(&reign.host),
        },
        Scene::Towns => {
            let friends = reign
                .neighbours()
                .iter()
                .filter(|&&(other, ..)| campaign.has_pact(town, other))
                .count();
            let wars = reign
                .neighbours()
                .iter()
                .filter(|&&(other, ..)| campaign.at_war(town, other))
                .count();
            let pacts = match friends {
                0 => "sin pactos".to_owned(),
                n => many(n, "pacto"),
            };
            match wars {
                0 => format!("Quienes gobiernan los otros pueblos: {pacts}, sin guerra. Más cerca, mejor trato."),
                n => format!("Quienes gobiernan los otros pueblos: {pacts}, {}. Más cerca, mejor trato.", many(n, "guerra")),
            }
        }
        Scene::Works => {
            let of = |ruin: bool| {
                let homes = reign.works();
                homes
                    .iter()
                    .filter(|(state, _)| matches!(state, DwellingState::Ruin) == ruin)
                    .count()
            };
            let mut parts = Vec::new();
            if of(false) > 0 {
                parts.push(format!("{} en obras", many(of(false), "casa")));
            }
            if of(true) > 0 {
                parts.push(format!("{} en ruinas", many(of(true), "casa")));
            }
            if parts.is_empty() {
                parts.push("No hay casas en obras".to_owned());
            }
            format!(
                "{}. Ley: {}.",
                parts.join(" y "),
                Campaign::statute_text(2, reign.seat.laws[2])
            )
        }
        Scene::Learning => {
            let held = campaign.technique_labels(town).len();
            let read = campaign.literacy_permille(reign.world, town);
            let read = read.map_or(String::new(), |read| {
                format!(" De cada 100 adultos leen {}.", read / 10)
            });
            format!("{place} domina {}.{read}", many(held, "técnica"))
        }
        Scene::Empty => format!("En {place} no queda nadie a quien gobernar."),
    }
}

/// How much a group weighs, as it is told under it.
fn weight(reign: &Reign, group: usize) -> String {
    let part = reign.campaign.clout(reign.town).clout[group];
    format!("{}\npesan {} %", GROUPS[group], (part + 5) / 10)
}

#[cfg(test)]
mod tests;

//! The scenes of a life. What the followed person is going through decides which are shown: a
//! wedding, a birth or a loss while it is recent, a sickbed while it lasts, what they do with
//! their days, and home. Nothing is made up: who is there, what they do, what is on the table
//! and what is in the chest are read from the world.

use strata_sim::campaign::{Activity, Condition, WorkshopKind};

use super::coffer;
use super::pantry;
use super::set::Set;
use strata_sim::demo_world::World;

use crate::kit::ailments::Ailment;
use crate::kit::figures::Trade;

pub(in crate::seats) mod callings;
mod days;
mod home;
pub(in crate::seats) mod props;
mod seen;
mod turns;

pub(in crate::seats) use home::{care, furnished, in_bed, COT, COT_YAW};
pub use seen::Seen;

/// How many days a wedding, a birth or a loss is what the life is about.
pub const FRESH: u32 = 28;

/// A moment of a life that can be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scene {
    /// The end: the grave, and who came.
    Farewell,
    Mourning,
    Wedding,
    Birth,
    Sickbed,
    // The days, one scene for each thing they can be spent on.
    Field,
    Stall,
    Workshop,
    Service,
    Ward,
    Rest,
    Stroll,
    Visit,
    Help,
    Market,
    Prayer,
    Study,
    Quarrel,
    Play,
    School,
    Chores,
    /// At work in the town's mill, its oven or its brewery.
    Miller,
    Baker,
    Brewer,
    /// How the home gets its bread.
    Bread,
    /// On the land or at a post of the town (`callings`).
    Calling,
    /// What the home owes, is owed or has in the bank.
    Accounts,
    /// The table, the hearth and whoever lives there.
    Home,
}

impl Scene {
    pub const ALL: [Scene; 28] = [
        Self::Farewell,
        Self::Mourning,
        Self::Wedding,
        Self::Birth,
        Self::Sickbed,
        Self::Field,
        Self::Stall,
        Self::Workshop,
        Self::Service,
        Self::Ward,
        Self::Rest,
        Self::Stroll,
        Self::Visit,
        Self::Help,
        Self::Market,
        Self::Prayer,
        Self::Study,
        Self::Quarrel,
        Self::Play,
        Self::School,
        Self::Chores,
        Self::Miller,
        Self::Baker,
        Self::Brewer,
        Self::Bread,
        Self::Calling,
        Self::Accounts,
        Self::Home,
    ];

    /// What the button that goes to it says.
    pub fn title(self) -> &'static str {
        match self {
            Self::Farewell => "Despedida",
            Self::Mourning => "Duelo",
            Self::Wedding => "Boda",
            Self::Birth => "Nacimiento",
            Self::Sickbed => "Enfermedad",
            Self::Field => "En el campo",
            Self::Stall => "En el puesto",
            Self::Workshop => "En el taller",
            Self::Service => "En el oficio",
            Self::Ward => "Con los enfermos",
            Self::Rest => "Descanso",
            Self::Stroll => "Paseo",
            Self::Visit => "Con vecinos",
            Self::Help => "Una mano",
            Self::Market => "De compras",
            Self::Prayer => "En la capilla",
            Self::Study => "Estudio",
            Self::Quarrel => "Discusión",
            Self::Play => "Juego",
            Self::School => "Escuela",
            Self::Chores => "En el patio",
            Self::Miller => "En el molino",
            Self::Baker => "En el horno",
            Self::Brewer => "En la cervecería",
            Self::Bread => "El pan de casa",
            Self::Calling => "En su cargo",
            Self::Accounts => "Las cuentas",
            Self::Home => "En casa",
        }
    }

    /// The name on the command line (`--escena`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Farewell => "despedida",
            Self::Mourning => "duelo",
            Self::Wedding => "boda",
            Self::Birth => "nacimiento",
            Self::Sickbed => "enfermedad",
            Self::Field => "campo",
            Self::Stall => "puesto",
            Self::Workshop => "taller",
            Self::Service => "oficio",
            Self::Ward => "enfermos",
            Self::Rest => "descanso",
            Self::Stroll => "paseo",
            Self::Visit => "vecinos",
            Self::Help => "ayuda",
            Self::Market => "compras",
            Self::Prayer => "capilla",
            Self::Study => "estudio",
            Self::Quarrel => "discusion",
            Self::Play => "juego",
            Self::School => "escuela",
            Self::Chores => "patio",
            Self::Miller => "molinero",
            Self::Baker => "panadero",
            Self::Brewer => "cervecero",
            Self::Bread => "pan",
            Self::Calling => "cargo",
            Self::Accounts => "cuentas",
            Self::Home => "casa",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scene| scene.key() == key)
    }

    /// Where somebody works who has a place in one of the town's workshops.
    pub fn of_shop(kind: WorkshopKind) -> Self {
        match kind {
            WorkshopKind::Mill => Self::Miller,
            WorkshopKind::Bakery => Self::Baker,
            WorkshopKind::Brewery => Self::Brewer,
        }
    }

    /// Where an activity is done, which for work depends on the trade.
    pub fn of_activity(activity: Activity, trade: Trade) -> Self {
        match activity {
            Activity::Work | Activity::Thrift => match trade {
                Trade::None | Trade::Farm => Self::Field,
                Trade::Commerce => Self::Stall,
                Trade::Craft => Self::Workshop,
                Trade::Faith => Self::Service,
                Trade::Medicine => Self::Ward,
                _ => Self::Calling,
            },
            Activity::Rest => Self::Rest,
            Activity::Loaf => Self::Stroll,
            Activity::Socialize => Self::Visit,
            Activity::Help => Self::Help,
            Activity::Spend => Self::Market,
            Activity::Pray => Self::Prayer,
            Activity::Study => Self::Study,
            Activity::Quarrel => Self::Quarrel,
            Activity::Play => Self::Play,
            Activity::Learn => Self::School,
            Activity::Chore => Self::Chores,
        }
    }
}

/// The scenes of these days, the most pressing first. A person's days are always there, and
/// home is always the last.
pub fn reel(seen: &Seen) -> Vec<Scene> {
    if seen.life.death.is_some() {
        return vec![Scene::Farewell];
    }
    let mut out = Vec::new();
    if seen.lost().is_some() {
        out.push(Scene::Mourning);
    }
    if seen.newborn().is_some() {
        out.push(Scene::Birth);
    }
    if seen.just_married() {
        out.push(Scene::Wedding);
    }
    let ill = seen.life.condition;
    let sick = seen.ill(seen.id).is_some();
    if sick || ill.is_some() {
        out.push(Scene::Sickbed);
    }
    // Nobody with a fever is out in the field; a bandaged arm does not stop a day's work.
    if !sick && ill.is_none_or(|condition| condition == Condition::Wound) {
        out.extend(seen.campaign.workplace(seen.id).map(Scene::of_shop));
        out.push(Scene::of_activity(seen.life.activity, seen.trade(seen.id)));
    }
    if seen.campaign.goods_enabled() {
        out.push(Scene::Bread);
    }
    if coffer::has_accounts(seen) {
        out.push(Scene::Accounts);
    }
    out.push(Scene::Home);
    out
}

/// Someone who is ill in bed, of what goes about a town before anything else: for captures.
pub fn abed(world: &World) -> Option<usize> {
    let campaign = world.campaign()?;
    (0..world.town_count())
        .flat_map(|town| campaign.epidemic_cases(town))
        .chain((0..world.town_count()).flat_map(|town| world.residents(town)))
        .filter(|&id| world.person(id).died.is_none())
        .find(|&id| Ailment::of(campaign, id).is_some())
}

/// Someone grown whose home has the most to do with loans or a bank: for captures.
pub fn with_accounts(world: &World) -> Option<usize> {
    let campaign = world.campaign()?;
    let weight = |id: usize| {
        let home = campaign.life(id)?.household;
        let (owes, owed) = (
            campaign.household_debt(home),
            campaign.household_claims(home),
        );
        let all = owes * 2 + owed + campaign.household_deposit(home);
        (all > 0).then_some((all, std::cmp::Reverse(id)))
    };
    (0..world.town_count())
        .flat_map(|town| world.residents(town))
        .filter(|&id| world.person(id).age(world.month()) >= 18)
        .filter_map(weight)
        .max()
        .map(|(_, id)| id.0)
}

/// Someone grown who follows a ladder, in the first town that has them: for captures.
pub fn of_calling(world: &World, track: &str) -> Option<usize> {
    let campaign = world.campaign()?;
    (0..world.town_count())
        .flat_map(|town| world.residents(town))
        .filter(|&id| world.person(id).died.is_none())
        .find(|&id| {
            let job = campaign.job(id);
            job.is_some_and(|job| strata_sim::campaign::track_name(usize::from(job.track)) == track)
        })
}

/// The scene as it is now.
pub fn set(seen: &Seen, scene: Scene) -> Set {
    match scene {
        Scene::Home => home::table(seen),
        Scene::Sickbed => home::sickbed(seen),
        Scene::Birth => home::birth(seen),
        Scene::Study => home::study(seen),
        Scene::Rest => home::rest(seen),
        Scene::Farewell | Scene::Mourning => turns::grave(seen, scene),
        Scene::Wedding => turns::wedding(seen),
        Scene::Field => days::field(seen),
        Scene::Stall | Scene::Market => days::market(seen, scene == Scene::Stall),
        Scene::Workshop => days::workshop(seen),
        Scene::Service | Scene::Prayer => days::chapel(seen, scene == Scene::Service),
        Scene::Ward => days::ward(seen),
        Scene::School => days::school(seen),
        Scene::Stroll => days::stroll(seen),
        Scene::Visit | Scene::Quarrel => days::neighbours(seen, scene == Scene::Quarrel),
        Scene::Help => days::help(seen),
        Scene::Play => days::play(seen),
        Scene::Chores => days::chores(seen),
        Scene::Miller => pantry::shop(seen, WorkshopKind::Mill, Some(seen.id), None),
        Scene::Baker => pantry::shop(seen, WorkshopKind::Bakery, Some(seen.id), None),
        Scene::Brewer => pantry::shop(seen, WorkshopKind::Brewery, Some(seen.id), None),
        Scene::Bread => pantry::bread(seen),
        Scene::Accounts => coffer::accounts(seen),
        Scene::Calling => callings::scene(seen, seen.trade(seen.id)),
    }
}

/// A line under the title: what is to be seen, in words, with the names of who is there.
pub fn caption(seen: &Seen, scene: Scene) -> String {
    let name = |id: usize| seen.world.person(id).name(id);
    let me = name(seen.id);
    match scene {
        Scene::Farewell => format!("Los suyos despiden a {me}."),
        Scene::Mourning => match seen.lost() {
            Some(lost) => format!("{me} llora a {}.", name(lost)),
            None => format!("{me} visita a sus muertos."),
        },
        Scene::Wedding => match seen.partner() {
            Some(partner) => format!("{me} y {} forman un hogar.", name(partner)),
            None => format!("{me} celebra."),
        },
        Scene::Birth => match seen.newborn() {
            Some(child) => format!("Ha nacido {}.", name(child)),
            None => format!("{me} cuida de la cuna."),
        },
        Scene::Sickbed => match seen.life.condition {
            _ if seen.campaign.outbreak_case(seen.id).is_some() => {
                match seen
                    .campaign
                    .outbreak_case(seen.id)
                    .and_then(|case| case.disease)
                {
                    Some((_, disease)) => format!("{me} guarda cama: {disease}, como tantos."),
                    None => format!("{me} guarda cama por el brote."),
                }
            }
            Some(condition) => format!("{me} guarda cama: {}.", condition.name().to_lowercase()),
            None => format!("{me} guarda cama."),
        },
        Scene::Home => {
            let bread = if seen.boils() {
                "Hay grano hervido y guiso."
            } else {
                "Hay pan y guiso."
            };
            let table = [
                "No hay nada que comer.",
                "Hay poco en la mesa.",
                bread,
                "La mesa está llena.",
            ][usize::from(seen.food())];
            match seen.household().len() {
                0 if seen.world.person(seen.id).female => format!("{me} vive sola. {table}"),
                0 => format!("{me} vive solo. {table}"),
                1 => format!("{me} y {} en casa. {table}", name(seen.household()[0])),
                n => format!("{me} y {n} más en casa. {table}"),
            }
        }
        Scene::Field => format!("{me} trabaja la tierra."),
        Scene::Stall => format!("{me} atiende el puesto."),
        Scene::Workshop => format!("{me} está con la faena."),
        Scene::Service => format!("{me} habla a los fieles."),
        Scene::Ward => format!("{me} cuida a los enfermos."),
        Scene::Rest => format!("{me} descansa."),
        Scene::Stroll => format!("{me} pasea por la orilla."),
        Scene::Visit => format!("{me} charla con los vecinos."),
        Scene::Help => format!("{me} echa una mano a un vecino."),
        Scene::Market => format!("{me} compra en el mercado."),
        Scene::Prayer => format!("{me} reza."),
        Scene::Study => format!("{me} estudia."),
        Scene::Quarrel => format!("{me} discute con un vecino."),
        Scene::Play => format!("{me} juega."),
        Scene::School => format!("{me} aprende las letras."),
        Scene::Chores => format!("{me} ayuda en casa."),
        Scene::Miller => shop(seen, WorkshopKind::Mill),
        Scene::Baker => shop(seen, WorkshopKind::Bakery),
        Scene::Brewer => shop(seen, WorkshopKind::Brewery),
        Scene::Bread => pantry::bread_caption(seen),
        Scene::Accounts => coffer::accounts_caption(seen),
        Scene::Calling => format!("{me} {}.", callings::does(seen.trade(seen.id))),
    }
}

/// Who works in a shop, and how the shop goes.
fn shop(seen: &Seen, kind: WorkshopKind) -> String {
    let told = pantry::shop_caption(seen, kind);
    if seen.campaign.workplace(seen.id) != Some(kind) {
        return told;
    }
    let trade = match kind {
        WorkshopKind::Mill => "muele el grano",
        WorkshopKind::Bakery => "hornea el pan",
        WorkshopKind::Brewery => "hace la cerveza",
    };
    let me = seen.world.person(seen.id).name(seen.id);
    format!("{me} {trade} del pueblo. {told}")
}

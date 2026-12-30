//! What the followed person has to decide, on the stage while its card is open: the situation, and
//! each thing they could do. The card says what an option costs and what it risks, and so does the
//! line under the scene; nobody knows how it would end, so no scene shows it: they are seen taking
//! the coins, not whether anyone saw them. Who is there is who the card is about (`Concern`).
use strata_sim::campaign::{Card, Concern, ShopMatter, TableCard};
use strata_sim::demo_world::World;

use super::life::Seen;
use super::set::Set;

mod ask;
pub(in crate::seats) mod board;
mod deals;
mod door;
mod need;
mod shop;
mod tables;
mod town;
mod trades;
mod visit;
mod young;

pub(super) use ask::{direct, direct_year, Question};

/// What a card is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Matter {
    Hunger,
    Illness,
    Fall,
    Temptation,
    Match,
    Seat,
    Offer,
    Accusation,
    Levy,
    Plea,
    Leaving,
    Rising,
    Trade,
    SickParent,
    Blamed,
    Dare,
    Bully,
    Goodbye,
    Comfort,
    Quarrel,
    LateRent,
    OwedRent,
    Bid,
    Bargain,
    ShopManner,
    ShopAbsence,
    ShopLean,
    ShopHire,
    Table,
    Helper,
    Heir,
}

impl Matter {
    pub const ALL: [Self; 31] = [
        Self::Hunger,
        Self::Illness,
        Self::Fall,
        Self::Temptation,
        Self::Match,
        Self::Seat,
        Self::Offer,
        Self::Accusation,
        Self::Levy,
        Self::Plea,
        Self::Leaving,
        Self::Rising,
        Self::Trade,
        Self::SickParent,
        Self::Blamed,
        Self::Dare,
        Self::Bully,
        Self::Goodbye,
        Self::Comfort,
        Self::Quarrel,
        Self::LateRent,
        Self::OwedRent,
        Self::Bid,
        Self::Bargain,
        Self::ShopManner,
        Self::ShopAbsence,
        Self::ShopLean,
        Self::ShopHire,
        Self::Table,
        Self::Helper,
        Self::Heir,
    ];

    pub fn of(concern: &Concern) -> Self {
        match concern {
            Concern::Hunger { .. } => Self::Hunger,
            Concern::Illness => Self::Illness,
            Concern::Fall { .. } => Self::Fall,
            Concern::Temptation { .. } => Self::Temptation,
            Concern::Match { .. } => Self::Match,
            Concern::Seat { .. } => Self::Seat,
            Concern::Offer { .. } => Self::Offer,
            Concern::Accusation { .. } => Self::Accusation,
            Concern::Levy { .. } => Self::Levy,
            Concern::Plea { .. } => Self::Plea,
            Concern::Leaving { .. } => Self::Leaving,
            Concern::Rising { .. } => Self::Rising,
            Concern::Trade { .. } => Self::Trade,
            Concern::SickParent { .. } => Self::SickParent,
            Concern::Blamed { .. } => Self::Blamed,
            Concern::Dare { .. } => Self::Dare,
            Concern::Bully { .. } => Self::Bully,
            Concern::Goodbye { .. } => Self::Goodbye,
            Concern::Visit { quarrel: true, .. } => Self::Quarrel,
            Concern::Visit { .. } => Self::Comfort,
            Concern::Rent { owed: true, .. } => Self::LateRent,
            Concern::Rent { .. } => Self::OwedRent,
            Concern::Deal { sells: true, .. } => Self::Bid,
            Concern::Deal { .. } => Self::Bargain,
            Concern::Shop { matter, .. } => match matter {
                ShopMatter::Manner => Self::ShopManner,
                ShopMatter::Absence => Self::ShopAbsence,
                ShopMatter::Lean => Self::ShopLean,
                ShopMatter::Hire => Self::ShopHire,
            },
            Concern::Custom { table, .. } => match table {
                TableCard::Begin => Self::Table,
                TableCard::Join => Self::Helper,
                TableCard::Take => Self::Heir,
            },
        }
    }

    /// The name on the command line (`--escena`), what the button of the situation says, and those
    /// of its options, which are the card's own.
    fn words(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Self::Hunger => (
                "hambre",
                &[
                    "Hambre en casa",
                    "Trabajar horas extra",
                    "Pedir ayuda a un pariente",
                    "Pedir un favor a un vecino",
                    "Aguantar y esperar un reparto",
                ],
            ),
            Self::Illness => (
                "dolencia",
                &[
                    "La dolencia",
                    "Buscar al curandero",
                    "Guardar cama en casa",
                    "Seguir trabajando",
                ],
            ),
            Self::Fall => (
                "puesto-perdido",
                &[
                    "El puesto perdido",
                    "Retomar el oficio con humildad",
                    "Cambiar de oficio",
                    "Buscar a quien te avale",
                ],
            ),
            Self::Temptation => (
                "tentacion",
                &["La tentación", "Llevártelo", "Dejarlo", "Avisar"],
            ),
            Self::Match => ("pedida", &["La pedida", "Casarse", "Esperar", "Rechazar"]),
            Self::Seat => (
                "plaza",
                &[
                    "La plaza libre",
                    "A quien más vale",
                    "A la otra persona",
                    "Dejarla libre",
                ],
            ),
            Self::Offer => ("oferta", &["La oferta", "Aceptar", "Renunciar"]),
            Self::Accusation => (
                "acusacion",
                &["La acusación", "Callar", "Negarlo", "Pagar lo que falta"],
            ),
            Self::Levy => (
                "gravamen",
                &["El gravamen", "Pagarlo", "Esconder los ahorros"],
            ),
            Self::Plea => (
                "a-la-puerta",
                &["A la puerta", "Dárselas", "Prestárselas", "Negarse"],
            ),
            Self::Leaving => (
                "marcharse",
                &["El pueblo en crisis", "Marcharse", "Quedarse"],
            ),
            Self::Rising => (
                "alzamiento",
                &[
                    "El alzamiento",
                    "Unirse al alzamiento",
                    "Defender al gobierno",
                    "Mantenerse al margen",
                ],
            ),
            Self::Trade => (
                "primer-oficio",
                &[
                    "El primer oficio",
                    "Lo que va contigo",
                    "El oficio de casa",
                    "Probar otra cosa",
                ],
            ),
            Self::SickParent => (
                "padre-enfermo",
                &[
                    "En cama desde hoy",
                    "Quedarse a cuidar",
                    "Seguir con lo tuyo",
                ],
            ),
            Self::Blamed => (
                "culpa",
                &[
                    "La culpa de otro",
                    "Decir quién fue",
                    "Callar",
                    "Cargar con la culpa",
                ],
            ),
            Self::Dare => ("reto", &["El reto", "Aceptar el reto", "Tomarlo a risa"]),
            Self::Bully => (
                "burla",
                &[
                    "La burla",
                    "Plantar cara",
                    "Contarlo en casa",
                    "No acercarse",
                ],
            ),
            Self::Goodbye => (
                "amistad-que-se-va",
                &[
                    "Una amistad se va",
                    "Salir a despedirse",
                    "Prometer escribirse",
                    "No salir",
                ],
            ),
            Self::Comfort => (
                "consuelo",
                &[
                    "Alguien viene a verte",
                    "Escuchar",
                    "Darle unas monedas",
                    "Otro día",
                ],
            ),
            Self::Quarrel => (
                "rival",
                &[
                    "Vienen a discutir",
                    "Plantar cara",
                    "Dejarle hablar",
                    "Marcharte",
                ],
            ),
            Self::LateRent => (
                "inquilinos",
                &[
                    "Os deben el alquiler",
                    "Esperar",
                    "Perdonar la deuda",
                    "Echarles de casa",
                ],
            ),
            Self::OwedRent => (
                "alquiler",
                &[
                    "Debéis el alquiler",
                    "Pagarlo todo",
                    "Pedir tiempo",
                    "No decir nada",
                ],
            ),
            Self::Bid => (
                "comprador",
                &["Quieren comprar", "Vender", "Pedir más", "No vender"],
            ),
            Self::Bargain => (
                "en-venta",
                &["En venta", "Comprar", "Ofrecer menos", "Dejarlo pasar"],
            ),
            Self::ShopManner => (
                "taller-manera",
                &[
                    "Cómo se lleva el taller",
                    "Pagar bien y vender barato",
                    "Lo de costumbre",
                    "Pagar poco y vender caro",
                ],
            ),
            Self::ShopAbsence => (
                "taller-falta",
                &[
                    "Quien falta",
                    "Guardarle el sitio y pagarle",
                    "Guardarle el sitio",
                    "Buscar a otra persona",
                ],
            ),
            Self::ShopLean => (
                "taller-mal-mes",
                &[
                    "Un mal mes",
                    "Ponerlo de casa",
                    "Esperar a que mejore",
                    "Despedir a alguien",
                ],
            ),
            Self::ShopHire => (
                "taller-puesto",
                &[
                    "Un sitio libre",
                    "A quien más sabe",
                    "A quien menos cobra",
                    "A quien más lo necesita",
                ],
            ),
            Self::Table => (
                "mesa",
                &["Una mesa cada año", "Empezar la costumbre", "No empezarla"],
            ),
            Self::Helper => (
                "mesa-ajena",
                &["La mesa de otro", "Ayudar a pagarla", "No poner nada"],
            ),
            Self::Heir => (
                "mesa-heredada",
                &["Una mesa sin dueño", "Seguir con ella", "Dejarla a otros"],
            ),
        }
    }

    pub fn key(self) -> &'static str {
        self.words().0
    }

    /// How many things can be answered.
    pub fn options(self) -> usize {
        self.words().1.len() - 1
    }
}

/// A situation, or what one of its options would be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Scene {
    pub matter: Matter,
    pub option: Option<usize>,
}

impl Scene {
    /// The situation and each option, the player's order.
    pub fn all(matter: Matter) -> impl Iterator<Item = Self> {
        let options = (0..matter.options()).map(Some);
        std::iter::once(None)
            .chain(options)
            .map(move |option| Self { matter, option })
    }

    pub fn title(self) -> &'static str {
        let titles = self.matter.words().1;
        titles[self.option.map_or(0, |option| option + 1)]
    }

    /// `tentacion` is the situation and `tentacion:1` its first option.
    pub fn from_key(key: &str) -> Option<Self> {
        let (name, option) = match key.split_once(':') {
            Some((name, number)) => (name, Some(number.parse::<usize>().ok()?.checked_sub(1)?)),
            None => (key, None),
        };
        let matter = Matter::ALL.into_iter().find(|m| m.key() == name)?;
        option
            .is_none_or(|option| option < matter.options())
            .then_some(Self { matter, option })
    }
}

/// The card that waits for someone: a moment, which stops the days, before a need.
pub fn card(world: &World, person: usize) -> Option<Card> {
    world.moment(person).or_else(|| world.card(person))
}

/// What can be seen of a card: what cannot be done has no scene.
pub fn reel(card: &Card, concern: &Concern) -> Vec<Scene> {
    Scene::all(Matter::of(concern))
        .filter(|scene| {
            let option = scene.option.map(|option| card.options.get(option));
            option.is_none_or(|option| option.is_some_and(|option| option.blocked.is_none()))
        })
        .collect()
}

pub fn set(seen: &Seen, concern: &Concern, option: Option<usize>) -> Set {
    match *concern {
        Concern::Hunger { kin, neighbour } => need::hunger(seen, kin, neighbour, option),
        Concern::Illness => need::illness(seen, option),
        Concern::Fall { track } => need::fall(seen, track, option),
        Concern::Temptation { owner } => door::temptation(seen, owner, option),
        Concern::Match { other } => door::pledge(seen, other, option),
        Concern::Seat { track, best, other } => trades::seat(seen, track, best, other, option),
        Concern::Offer { track, judge, next } => trades::offer(seen, track, judge, next, option),
        Concern::Accusation { accuser, .. } => town::accusation(seen, accuser, option),
        Concern::Levy { town, .. } => town::levy(seen, town, option),
        Concern::Plea { asker, .. } => door::plea(seen, asker, option),
        Concern::Leaving { destination, .. } => door::leaving(seen, destination, option),
        Concern::Rising { leader, ruler, .. } => town::rising(seen, leader, ruler, option),
        Concern::Trade { taken, home, other } => {
            trades::first(seen, [Some(taken), home, other], option)
        }
        Concern::SickParent { parent } => young::sick_parent(seen, parent, option),
        Concern::Blamed { sibling, parent } => young::blamed(seen, sibling, parent, option),
        Concern::Dare { mate } => young::dare(seen, mate, option),
        Concern::Bully { rival } => young::bully(seen, rival, option),
        Concern::Goodbye {
            friend,
            destination,
        } => young::goodbye(seen, friend, destination, option),
        Concern::Visit {
            visitor,
            quarrel: true,
        } => visit::quarrel(seen, visitor, option),
        Concern::Visit { visitor, .. } => visit::comfort(seen, visitor, option),
        Concern::Rent {
            other, owed: true, ..
        } => deals::late(seen, other, option),
        Concern::Rent { other, .. } => deals::owing(seen, other, option),
        Concern::Deal {
            other,
            holding,
            sells: true,
        } => deals::bid(seen, other, holding, option),
        Concern::Deal { other, holding, .. } => deals::bargain(seen, other, holding, option),
        Concern::Shop {
            kind,
            matter,
            other,
            picks,
        } => match (matter, other) {
            (ShopMatter::Manner, _) => shop::manner(seen, kind, option),
            (ShopMatter::Absence, Some(id)) => shop::absence(seen, kind, id, option),
            (ShopMatter::Hire, _) => shop::hire(seen, kind, picks.unwrap_or_default(), option),
            (_, other) => shop::lean(seen, kind, other, option),
        },
        Concern::Custom { other, table } => match table {
            TableCard::Begin => tables::begin(seen, other, option),
            TableCard::Join => tables::join(seen, other, option),
            TableCard::Take => tables::take(seen, option),
        },
    }
}

/// What the card says of it: the situation, or what the option costs and how sure it is.
pub fn caption(card: &Card, option: Option<usize>) -> String {
    match option.and_then(|option| card.options.get(option)) {
        None => card.situation.clone(),
        Some(option) => format!(
            "{}: {}. Riesgo {}.",
            option.label,
            option.cost.trim_end_matches('.'),
            option.risk.name()
        ),
    }
}

#[cfg(test)]
mod tests;

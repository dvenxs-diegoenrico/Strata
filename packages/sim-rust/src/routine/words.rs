//! The words on screen (Spanish): where someone is, what they do and why. A panel that is asked
//! about a person reads them from here, so that the reason given is the one the day was laid on.
use super::{Because, Doing, Good, Place, Shut, Stop};
use crate::campaign::{rank_title, track_name, Area};
use crate::demo_world::World;

/// `7:05`, `18:30`.
pub fn clock(minute: u16) -> String {
    format!("{}:{:02}", minute / 60 % 24, minute % 60)
}

fn name(world: &World, person: usize) -> String {
    world
        .try_person(person)
        .map_or_else(|| "alguien".to_owned(), |who| who.name(person))
}

/// Who a home is known by: the first of its members.
fn home_name(world: &World, home: usize) -> String {
    let first = world
        .campaign()
        .and_then(|campaign| campaign.household(home))
        .and_then(|home| home.members.first().copied());
    first.map_or_else(
        || "una casa".to_owned(),
        |id| format!("casa de {}", name(world, id)),
    )
}

impl Place {
    /// Where, to follow «en» or «a»: `la biblioteca`, `el puesto de Juan`.
    pub fn told(&self, world: &World) -> String {
        let fixed = match *self {
            Place::Home(home) => return home_name(world, home),
            Place::Stall(keeper) => return format!("el puesto de {}", name(world, keeper)),
            Place::Bier(dead) => return format!("el féretro de {}", name(world, dead)),
            Place::Away(_) => "otro pueblo",
            Place::Road { .. } => "el camino",
            Place::Field(_) => "el campo",
            Place::Shore => "la orilla",
            Place::Dock => "el embarcadero",
            Place::Sea => "la mar",
            Place::Woods => "el monte",
            Place::Rock => "la cantera",
            Place::Pasture => "los pastos",
            Place::Hall => "el ayuntamiento",
            Place::Plaza => "la plaza",
            Place::Well => "el pozo",
            Place::Bench => "el banco de la plaza",
            Place::Granary => "el granero",
            Place::Library => "la biblioteca",
            Place::School => "la escuela",
            Place::Chapel => "la capilla",
            Place::Smithy => "la fragua",
            Place::Mill => "el molino",
            Place::Bakery => "el horno",
            Place::Brewery => "la cervecería",
            Place::Bank => "el banco",
            Place::Works(_) => "la obra",
            Place::Graveyard => "el camposanto",
            Place::Rounds => "la ronda",
            Place::Hamlet(_) => "la aldea",
        };
        fixed.to_owned()
    }
}

impl Doing {
    /// What they do, said of them: `duerme`, `vende`.
    pub const fn name(self) -> &'static str {
        match self {
            Doing::Sleep => "duerme",
            Doing::Wake => "se prepara",
            Doing::Eat => "come",
            Doing::Cook => "se ocupa de la casa",
            Doing::Fetch => "va por agua",
            Doing::Carry => "lleva una carga",
            Doing::Farm => "trabaja la tierra",
            Doing::Fish => "pesca",
            Doing::Sail => "atiende los barcos",
            Doing::Herd => "cuida el ganado",
            Doing::Fell => "corta leña",
            Doing::Mine => "pica piedra",
            Doing::Forge => "trabaja en la fragua",
            Doing::Build => "construye",
            Doing::Mill => "muele",
            Doing::Bake => "hornea",
            Doing::Brew => "hace cerveza",
            Doing::Keep => "atiende",
            Doing::Sell => "vende",
            Doing::Buy => "compra",
            Doing::Teach => "enseña",
            Doing::Learn => "aprende",
            Doing::Read => "lee",
            Doing::Write => "lleva los papeles",
            Doing::Judge => "está ante el juez",
            Doing::Govern => "gobierna",
            Doing::Collect => "cobra el gravamen",
            Doing::Guard => "hace la ronda",
            Doing::Drill => "se ejercita",
            Doing::Parley => "lleva la palabra del pueblo",
            Doing::Heal => "cura",
            Doing::Nurse => "cuida a un enfermo",
            Doing::Pray => "reza",
            Doing::Preach => "predica",
            Doing::Play => "juega",
            Doing::Talk => "conversa",
            Doing::Quarrel => "discute",
            Doing::Visit => "está de visita",
            Doing::Comfort => "consuela",
            Doing::Court => "corteja",
            Doing::Tell => "cuenta lo que oyó",
            Doing::Avoid => "mira hacia otro lado",
            Doing::Rest => "descansa",
            Doing::Loaf => "pasa el rato",
            Doing::Ail => "guarda cama",
            Doing::Grieve => "está de duelo",
            Doing::Bury => "asiste al entierro",
            Doing::Celebrate => "celebra",
            Doing::Protest => "protesta",
            Doing::Rise => "se ha alzado",
            Doing::Wait => "espera a la puerta",
            Doing::Locked => "se ha quedado dentro, con la puerta cerrada",
            Doing::Queue => "hace cola",
            Doing::Travel => "va de camino",
            Doing::Lend => "atiende los préstamos",
            Doing::Dun => "reclama lo que le deben",
            Doing::Forage => "busca qué comer",
            Doing::Beg => "pide para el pan",
            Doing::Give => "da a quien pide",
            Doing::Remember => "guarda el día con el pueblo",
            Doing::Recount => "cuenta al pueblo lo que pasó",
            Doing::Offer => "se ofrece para recados",
        }
    }
}

impl Good {
    pub const fn name(self) -> &'static str {
        match self {
            Good::Water => "agua",
            Good::Grain => "grano",
            Good::Flour => "harina",
            Good::Bread => "pan",
            Good::Beer => "cerveza",
            Good::Fish => "pescado",
            Good::Firewood => "leña",
            Good::Timber => "madera",
            Good::Milk => "leche",
            Good::Meat => "carne",
            Good::Coin => "monedas",
            Good::Book => "un libro",
            Good::Found => "lo que ha encontrado",
        }
    }
}

impl Shut {
    /// Why the door is shut, of a keeper called `keeper`.
    pub fn told(self, keeper: &str) -> String {
        match self {
            Shut::Ill => format!("{keeper} guarda cama"),
            Shut::Died => format!("{keeper} murió hace poco y nadie ocupa aún su sitio"),
            Shut::Mourning => format!("{keeper} está de duelo"),
            Shut::Away => format!("{keeper} no ha podido venir"),
            Shut::Nobody => "no hay quien lo guarde".to_owned(),
            Shut::Closed => "el pueblo lo tiene cerrado".to_owned(),
            Shut::Resting => format!("{keeper} no trabaja esta semana"),
        }
    }
}

const fn area(area: Area) -> &'static str {
    match area {
        Area::Fields => "los campos",
        Area::Sea => "la pesca",
        Area::Woods => "el monte",
        Area::Works => "las obras",
        Area::Watch => "la guardia",
    }
}

impl Because {
    /// The reason, as a sentence.
    pub fn told(&self, world: &World) -> String {
        let who = |person: usize| name(world, person);
        match *self {
            Because::Night => "Es de noche.".to_owned(),
            Because::Meal => "Es la hora de comer, o va por la comida de su casa.".to_owned(),
            Because::With(minder) => format!("Va con {}, que cuida de la criatura.", who(minder)),
            Because::Week(activity) => format!("Su semana: «{}».", activity.name()),
            Because::Job { track, rank } => format!(
                "Su oficio: {} ({}).",
                rank_title(usize::from(track), usize::from(rank)),
                track_name(usize::from(track))
            ),
            Because::Hands(to) => format!("El pueblo cuenta con sus brazos en {}.", area(to)),
            Because::Heads(post) => format!("Está al frente de {}.", post.name()),
            Because::Rules => "Gobierna el pueblo.".to_owned(),
            Because::Hired(kind) => format!("Trabaja en el taller del pueblo: {}.", kind.name()),
            Because::Keeps(place) => format!(
                "Guarda {}: está abierto mientras esté allí.",
                place.told(world)
            ),
            Because::Opens { keeper, at } => format!(
                "La puerta está cerrada: {} abre a las {}.",
                who(keeper),
                clock(at)
            ),
            Because::LockedIn {
                keeper,
                until,
                meal,
            } => format!(
                "{} salió{} y cerró con gente dentro. Vuelve a las {}.",
                who(keeper),
                if meal { " a comer" } else { "" },
                clock(until)
            ),
            Because::ShutDoor { place, keeper, why } => {
                let keeper = keeper.map_or_else(|| "quien lo guarda".to_owned(), who);
                format!(
                    "Contaba con {}, que hoy no abre: {}.",
                    place.told(world),
                    why.told(&keeper)
                )
            }
            Because::Hunger => "En su casa falta para el pan.".to_owned(),
            Because::Ration => "Le alcanza hoy la limosna del pueblo.".to_owned(),
            Because::Ill(illness) => format!("Tiene {}.", illness.name().to_lowercase()),
            Because::Tends(ill) => format!("Cuida de {}, que guarda cama.", who(ill)),
            Because::Mourns(dead) => format!("Ha muerto {}.", who(dead)),
            Because::Event(event) => world
                .campaign()
                .and_then(|campaign| campaign.event(event))
                .map_or_else(|| "Por algo que pasó hoy.".to_owned(), |e| e.text.clone()),
            Because::Friend(friend) => format!("Se lleva bien con {}.", who(friend)),
            Because::Rival(rival) => format!("No se lleva con {}.", who(rival)),
            Because::Rumor { event, from } => {
                let tale = world
                    .campaign()
                    .and_then(|campaign| campaign.event(event))
                    .map_or_else(String::new, |e| format!(" «{}»", e.text));
                format!("{} cuenta lo que se dice.{tale}", who(from))
            }
            Because::Owes(home) => format!("Su casa toma fiado de la {}.", home_name(world, home)),
            Because::Lends(home) => format!("Fía a la {}.", home_name(world, home)),
            Because::Handover(_) => "Algo cambia de manos.".to_owned(),
            Because::Seat => "Lo decidió quien lleva su vida.".to_owned(),
            Because::Fends { way, dearth } => {
                let how = crate::campaign::way_told(usize::from(way));
                if dearth {
                    format!("Apenas queda grano en el pueblo y no llega para su casa: {how}.")
                } else {
                    format!("En su casa no alcanza para el pan: {how}.")
                }
            }
            Because::MakesUp(owner) => {
                format!("Trabaja esta semana para {}, por lo que hizo.", who(owner))
            }
            Because::FishRoad { home, landing } => {
                let town = |town: usize| {
                    crate::demo_world::TOWN_NAMES
                        .get(town)
                        .copied()
                        .unwrap_or("otro pueblo")
                };
                format!(
                    "Tiene puesto en {}: ha ido a la orilla de {} por pescado para venderlo mañana.",
                    town(home),
                    town(landing)
                )
            }
            Because::Gives(asker) => {
                format!(
                    "{} le ha pedido: en su casa no alcanza para el pan.",
                    who(asker)
                )
            }
        }
    }
}

impl Stop {
    /// One line for a panel: `En la biblioteca: lee, con Idalia L88.`
    pub fn told(&self, world: &World) -> String {
        let mut line = format!("En {}: {}", self.place.told(world), self.doing.name());
        if let Some(with) = self.with {
            line.push_str(&format!(", con {}", name(world, with)));
        }
        if let Some(good) = self.carrying {
            line.push_str(&format!(" ({})", good.name()));
        }
        line.push('.');
        line
    }
}

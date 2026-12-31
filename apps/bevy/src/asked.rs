//! What a capture waits for: a followed life that is asked something (`--panel anio`, `momento` or a
//! kind of moment by its name). The game then stops the days and opens the sheet on its own, as it
//! does for a player. And whose mind it shows (`--panel mente`).
use strata_panels::Command;
use strata_sim::campaign::{
    Acquaintance, Act, Concern, Difficulty, EventKind, Feeling, Load, MomentKind, TableCard,
};
use strata_sim::demo_world::World;

use crate::seats::choice::Matter;
use crate::sim::{first_adult, Sim};

const MONTH: u32 = 28;
const YEARS: u32 = 60;
/// Risings are rare since fields have owners: of 24 islands from `SEED` on, five had one in these
/// years (2026-12-29), the first of them the fourteenth.
const ISLANDS: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Year,
    /// Whatever comes first.
    Moment,
    Kind(MomentKind),
    /// A neighbour who has asked them for bread before.
    Back,
    /// Nothing: a year begun, with friends to look at on the page of its people, one of them just
    /// talked to if so.
    People {
        talked: bool,
    },
    /// A hungry child: the page of how it fends for itself.
    Fend,
    /// A seat of their trade to give, not one they are given.
    Seat,
    /// Someone at the door for comfort, or to argue.
    Door {
        quarrel: bool,
    },
    /// A card about a field, a house or a rent, by what it is about.
    Property(Matter),
    /// A card of whoever runs a workshop, by what it is about.
    Shop(Matter),
    /// A table to begin, to help with or to take on.
    Table(TableCard),
    /// A card of need: whoever has it is followed.
    Need(Matter),
    /// The seat waits for a birth, or the birth has come.
    Cradle {
        born: bool,
    },
}

impl Ask {
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "anio" => Self::Year,
            "momento" => Self::Moment,
            "hambre" => Self::Need(Matter::Hunger),
            "dolencia" => Self::Need(Matter::Illness),
            "puesto-perdido" => Self::Need(Matter::Fall),
            "tentacion" => Self::Kind(MomentKind::Temptation),
            "pedida" => Self::Kind(MomentKind::Match),
            "plaza" => Self::Seat,
            "espera" => Self::Cradle { born: false },
            "nacido" => Self::Cradle { born: true },
            "ascenso" => Self::Kind(MomentKind::Promotion),
            "oficio" => Self::Kind(MomentKind::FirstTrade),
            "enfermo" => Self::Kind(MomentKind::SickParent),
            "culpa" => Self::Kind(MomentKind::Blamed),
            "reto" => Self::Kind(MomentKind::Dare),
            "burla" => Self::Kind(MomentKind::Bully),
            "despedida" => Self::Kind(MomentKind::Goodbye),
            "acusacion" => Self::Kind(MomentKind::Accusation),
            "gravamen" => Self::Kind(MomentKind::Levy),
            "vecino" => Self::Kind(MomentKind::Plea),
            "vecino-vuelve" => Self::Back,
            "marcharse" => Self::Kind(MomentKind::Leaving),
            "alzamiento" => Self::Kind(MomentKind::Rising),
            "gente" => Self::People { talked: false },
            "gente:charla" => Self::People { talked: true },
            "sustento" => Self::Fend,
            "visita" => Self::Kind(MomentKind::Visit),
            "consuelo" => Self::Door { quarrel: false },
            "rival" => Self::Door { quarrel: true },
            "inquilinos" => Self::Property(Matter::LateRent),
            "alquiler" => Self::Property(Matter::OwedRent),
            "comprador" => Self::Property(Matter::Bid),
            "en-venta" => Self::Property(Matter::Bargain),
            "taller-manera" => Self::Shop(Matter::ShopManner),
            "taller-falta" => Self::Shop(Matter::ShopAbsence),
            "taller-mal-mes" => Self::Shop(Matter::ShopLean),
            "taller-puesto" => Self::Shop(Matter::ShopHire),
            "mesa" => Self::Table(TableCard::Begin),
            "mesa-ajena" => Self::Table(TableCard::Join),
            "mesa-heredada" => Self::Table(TableCard::Take),
            _ => return None,
        })
    }
}

/// Follows an island's first adult, and the next one when they die, until they are asked `ask`. When
/// that does not come in a lifetime or two, the next island is tried. Says whether it came.
pub fn live_until(sim: &mut Sim, ask: Ask) -> bool {
    let seed = sim.world().seed();
    (0..ISLANDS).any(|island| {
        if island > 0 {
            sim.start(seed + island, Difficulty::Gentle);
        }
        live_here(sim, ask)
    })
}

fn live_here(sim: &mut Sim, ask: Ask) -> bool {
    if let Ask::Cradle { born } = ask {
        return wait_for_birth(sim, born);
    }
    if ask == Ask::Kind(MomentKind::FirstTrade) {
        return live_childhood(sim);
    }
    if ask == Ask::Fend {
        return find_hungry_child(sim);
    }
    if let Ask::Need(matter) = ask {
        return find_need(sim, matter);
    }
    if let Ask::Kind(kind) = ask {
        if MomentKind::YOUNG.contains(&kind) {
            return live_small(sim, kind);
        }
    }
    follow(sim, first_adult(sim.world()));
    if matches!(ask, Ask::Seat | Ask::Kind(MomentKind::Promotion)) {
        // Whoever leads a trade gives its seats: once the founders have theirs, follow one.
        sim.skip_days(40);
        follow(sim, leader(sim.world()));
    }
    let mut years = 0;
    while sim.world().month() < YEARS * 12 {
        let campaign = sim.world().campaign();
        let Some(id) = campaign.and_then(|campaign| campaign.followed()) else {
            return false;
        };
        if !sim.world().alive(id) {
            let next = first_adult(sim.world());
            if next.is_none_or(|next| !follow(sim, Some(next))) {
                return false;
            }
            continue;
        }
        if let Some(kind) = sim.world().moment_kind(id) {
            let about = match sim.world().concern(id) {
                Some(Concern::Seat { .. }) => Some(Ask::Seat),
                Some(Concern::Custom { table, .. }) => Some(Ask::Table(table)),
                Some(Concern::Visit { quarrel, .. }) => Some(Ask::Door { quarrel }),
                Some(concern @ (Concern::Deal { .. } | Concern::Rent { .. })) => {
                    Some(Ask::Property(Matter::of(&concern)))
                }
                Some(concern @ Concern::Shop { .. }) => Some(Ask::Shop(Matter::of(&concern))),
                _ if ask == Ask::Back && kind == MomentKind::Plea => {
                    remembers(sim.world(), id).then_some(Ask::Back)
                }
                _ => None,
            };
            if ask == Ask::Moment || ask == Ask::Kind(kind) || about == Some(ask) {
                return true;
            }
            let _ = Command::Answer(id, None).run(sim.world_mut());
            continue;
        }
        if sim.world().year_due(id) {
            if ask == Ask::Year && years == 2 {
                return true;
            }
            // Studying and people, when there is room for both.
            let picked = Command::Year(id, 1 << 2 | 1 << 3).run(sim.world_mut());
            if picked.is_err() {
                let _ = Command::Year(id, 0).run(sim.world_mut());
            }
            years += 1;
        }
        if let Ask::People { talked } = ask {
            if years > 5 && with_friends(sim, id, talked) {
                return true;
            }
        }
        if let Ask::Kind(kind @ (MomentKind::Leaving | MomentKind::Rising)) = ask {
            follow(sim, about_to_be_asked(sim.world(), kind));
        }
        if ask == Ask::Kind(MomentKind::Levy) && (sim.world().tick() / 24).is_multiple_of(MONTH) {
            follow(sim, richest(sim.world()));
        }
        if let Ask::Property(matter) = ask {
            // Asked on the first day of a month.
            if (sim.world().tick() / 24 + 1).is_multiple_of(MONTH) {
                follow(sim, about_property(sim.world(), matter));
            }
        }
        // Whoever is followed is asked to help before long.
        if let Ask::Table(table @ (TableCard::Begin | TableCard::Take)) = ask {
            let next = if table == TableCard::Take {
                next_keeper(sim.world())
            } else {
                about_to_be_asked(sim.world(), MomentKind::Custom)
            };
            follow(sim, next);
        }
        if let Ask::Shop(_) = ask {
            if (sim.world().tick() / 24 + 1).is_multiple_of(MONTH) {
                follow(sim, about_a_shop(sim.world(), ask));
            }
        }
        if ask == (Ask::Door { quarrel: true }) && (sim.world().tick() / 24).is_multiple_of(MONTH) {
            follow(sim, about_to_quarrel(sim.world()));
        }
        sim.skip_days(1);
    }
    false
}

/// Whether the card that waits tells how the last visit of the same person ended.
fn remembers(world: &World, id: usize) -> bool {
    let card = world.moment(id);
    card.is_some_and(|card| card.situation.contains("La última vez"))
}

/// Lives on until a child from ten on, old enough to live alone, has gone hungry, and follows it.
fn find_hungry_child(sim: &mut Sim) -> bool {
    while sim.world().month() < YEARS * 12 {
        let world = sim.world();
        let Some(campaign) = world.campaign() else {
            return false;
        };
        let mut lives = (0..world.people().len()).filter(|&id| world.alive(id));
        let found = lives.find(|&id| {
            let age = world.person(id).age(world.month());
            (10..15).contains(&age) && campaign.hard_months(id) > 0
        });
        if follow(sim, found) {
            let id = found.expect("they are followed");
            if sim.world().year_due(id) {
                let _ = Command::Year(id, 0).run(sim.world_mut());
            }
            return true;
        }
        sim.skip_days(MONTH / 4);
    }
    false
}

/// Lives on until someone of the island has a card of need, and follows them.
fn find_need(sim: &mut Sim, matter: Matter) -> bool {
    while sim.world().month() < YEARS * 12 {
        let world = sim.world();
        let mut lives = (0..world.people().len()).filter(|&id| world.alive(id));
        let found = lives.find(|&id| {
            let concern = world.concern(id);
            concern.is_some_and(|concern| Matter::of(&concern) == matter)
        });
        if follow(sim, found) {
            let id = found.expect("they are followed");
            // The page of the year would come first.
            if sim.world().year_due(id) {
                let _ = Command::Year(id, 0).run(sim.world_mut());
            }
            return true;
        }
        sim.skip_days(MONTH / 4);
    }
    false
}

/// Picks a home that expects a child and, for `born`, lives until the eve of the birth: the days of
/// the capture then bring it, as a player sees it.
fn wait_for_birth(sim: &mut Sim, born: bool) -> bool {
    while sim.world().cradles(0).is_empty() {
        sim.skip_days(MONTH);
    }
    let cradle = sim.world().cradles(0)[0];
    if Command::Expect(cradle.mother).run(sim.world_mut()).is_err() {
        return false;
    }
    while born && sim.world().expecting().is_some() {
        let mut tomorrow = sim.world().clone();
        tomorrow.advance_day();
        if tomorrow.expecting().is_none() {
            break;
        }
        sim.skip_days(1);
    }
    sim.world().expecting().is_some()
}

/// Follows a child of eight who goes along to a parent's work every year, until they choose a trade.
fn live_childhood(sim: &mut Sim) -> bool {
    while sim.world().month() < YEARS * 12 {
        let world = sim.world();
        let child = world.residents(0).find(|&id| {
            world.person(id).age(world.month()) == 8 && world.trade_at_home(id).is_some()
        });
        if !follow(sim, child) {
            sim.skip_days(MONTH);
            continue;
        }
        let id = child.expect("they are followed");
        while sim.world().alive(id) {
            let world = sim.world();
            if world.moment_kind(id) == Some(MomentKind::FirstTrade) {
                return true;
            }
            if world.moment(id).is_some() {
                let _ = Command::Answer(id, None).run(sim.world_mut());
                continue;
            }
            if world.year_due(id) {
                let page = world.year_page(id);
                let along = page.and_then(|page| page.options.last().map(|option| option.index));
                let picks = along.map_or(0, |index| 1 << index);
                if Command::Year(id, picks).run(sim.world_mut()).is_err() {
                    let _ = Command::Year(id, 0).run(sim.world_mut());
                }
            }
            sim.skip_days(1);
        }
    }
    false
}

/// Whether this life has people to look at: two friends at least. With `talked`, it has just had a
/// word with one of them.
fn with_friends(sim: &mut Sim, id: usize, talked: bool) -> bool {
    let known = sim.world().people_known(id);
    if known.iter().filter(|one| one.bond == "amistad").count() < 2 {
        return false;
    }
    let free = |one: &&Acquaintance| one.bond == "amistad" && one.acts.contains(&(Act::Talk, None));
    let peer = known.iter().find(free).map(|one| one.id);
    // The page is shown on a day when there is somebody to talk to.
    peer.is_some_and(|peer| {
        let talk = Command::Talk(id, peer, Act::Talk);
        !talked || talk.run(sim.world_mut()).is_ok()
    })
}

/// Follows one child of six after another, each until sixteen, until something of childhood happens
/// to them.
fn live_small(sim: &mut Sim, kind: MomentKind) -> bool {
    let mut child = None;
    while sim.world().month() < YEARS * 12 {
        let world = sim.world();
        let age = |id: usize| world.person(id).age(world.month());
        let there = child.filter(|&id| world.alive(id) && age(id) < 16);
        let leaving = (kind == MomentKind::Goodbye).then(|| left_behind(world));
        let next = leaving.flatten().or(there).or_else(|| {
            let mut lives = (0..world.town_count()).flat_map(|town| world.residents(town));
            lives.find(|&id| age(id) == 6 && world.person(id).parents.is_some())
        });
        let Some(id) = next else {
            sim.skip_days(MONTH);
            continue;
        };
        if child != next {
            follow(sim, next);
            child = next;
        }
        while let Some(asked) = sim.world().moment_kind(id) {
            if asked == kind {
                return true;
            }
            let _ = Command::Answer(id, None).run(sim.world_mut());
        }
        if sim.world().year_due(id) {
            let _ = Command::Year(id, 0).run(sim.world_mut());
        }
        sim.skip_days(1);
    }
    false
}

/// The child who tonight sees a friend's family go: few leave, so a copy of the island lives the
/// last day of the month first.
fn left_behind(world: &World) -> Option<usize> {
    if !(world.tick() / 24 + 1).is_multiple_of(MONTH) {
        return None;
    }
    let mut night = world.clone();
    night.advance_day();
    let campaign = night.campaign()?;
    let mut told = campaign.events().skip(world.campaign()?.events().count());
    let answers = |event: &strata_sim::campaign::Event| {
        let cause = event.cause.and_then(|cause| campaign.event(cause));
        event.kind == EventKind::Choice
            && cause.is_some_and(|cause| cause.kind == EventKind::Relocation)
    };
    told.find(|event| answers(event))
        .and_then(|event| event.actors.first().copied())
}

/// Whose mind a capture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The first adult, whom a new game follows.
    First,
    /// Who grieves the most, among those who feel nothing as much.
    Mourner,
    /// Someone who feels nothing that shows and carries little.
    Calm,
    /// Who carries the most, of those who feel several things.
    Burdened,
    /// Whoever's memories take the longest to read.
    Memories,
    /// Of the children who already have a character, the one with the most to tell.
    Child,
    /// Whom two things pull apart, and who feels the most besides.
    Torn,
}

impl Whose {
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "mente" => Self::First,
            "mente:duelo" => Self::Mourner,
            "mente:calma" => Self::Calm,
            "mente:carga" => Self::Burdened,
            "mente:recuerdos" => Self::Memories,
            "mente:infancia" => Self::Child,
            "mente:dilema" => Self::Torn,
            _ => return None,
        })
    }

    /// The adult (or child) who fits best, or the first one when nobody does.
    pub fn of(self, world: &World) -> Option<usize> {
        let campaign = world.campaign()?;
        let measure = |id: usize| -> Option<usize> {
            let page = campaign.mind_view(world, id)?;
            let first = page.feelings.first();
            match self {
                Self::First => None,
                Self::Mourner => first
                    .filter(|line| line.feeling == Feeling::Grief)
                    .map(|line| line.level.into()),
                Self::Calm => {
                    (first.is_none() && page.load == Load::Low).then_some(page.character.len())
                }
                Self::Burdened => (page.feelings.len() > 2)
                    .then(|| campaign.mind(id).map(|mind| mind.stress.into()))
                    .flatten(),
                Self::Torn => page.pull.map(|_| page.feelings.len()),
                Self::Memories | Self::Child => {
                    let long = page.memories.iter().map(|memory| memory.text.len());
                    Some(long.sum())
                }
            }
        };
        let ages = if self == Self::Child { 6..13 } else { 18..200 };
        let those = world
            .people()
            .map(|(id, _)| id)
            .filter(|&id| world.alive(id) && ages.contains(&world.person(id).age(world.month())));
        let found = those.filter_map(|id| Some((measure(id)?, std::cmp::Reverse(id))));
        let best = found.max().map(|(_, id)| id.0);
        best.or_else(|| first_adult(world))
    }
}

fn follow(sim: &mut Sim, id: Option<usize>) -> bool {
    id.is_some_and(|id| Command::Follow(id).run(sim.world_mut()).is_ok())
}

/// Who would be asked this about the workshop they run tonight, or else whoever runs one.
fn about_a_shop(world: &World, ask: Ask) -> Option<usize> {
    let campaign = world.campaign()?;
    let shops = (0..world.town_count()).flat_map(|town| campaign.workshops(town));
    let mut bosses: Vec<usize> = shops.filter_map(|shop| shop.boss).collect();
    bosses.sort_unstable();
    bosses.dedup();
    let asked = bosses.iter().copied().find(|&id| {
        let mut night = world.clone();
        if night.follow(id).is_err() {
            return false;
        }
        night.advance_day();
        let concern = night.concern(id);
        concern.is_some_and(|concern| Ask::Shop(Matter::of(&concern)) == ask)
    });
    let now = campaign.followed().filter(|id| bosses.contains(id));
    asked.or(now).or(bosses.first().copied())
}

/// Who would be asked this about property tonight: a copy of the island is lived for each head of a
/// home that owns, owes or could buy, few enough to be quick.
fn about_property(world: &World, matter: Matter) -> Option<usize> {
    let campaign = world.campaign()?;
    let homes = (0..).map_while(|home| campaign.household(home).map(|_| home));
    let heads = homes.filter_map(|home| {
        let id = campaign.head_of(world, home)?;
        let coins = campaign.household(home)?.coins;
        let fits = match matter {
            Matter::LateRent | Matter::Bid => !campaign.household_holdings(id).is_empty(),
            Matter::OwedRent => campaign.owed(home) > 0,
            _ => coins > 0,
        };
        fits.then_some((std::cmp::Reverse(coins), id))
    });
    let mut heads: Vec<_> = heads.collect();
    if matter == Matter::LateRent {
        heads.retain(|&(_, id)| {
            let mut theirs = campaign.household_holdings(id).into_iter();
            theirs.any(|house| !campaign.owing(house).is_empty())
        });
    }
    heads.sort_unstable();
    heads.truncate(8);
    heads.into_iter().map(|(_, id)| id).find(|&id| {
        let mut night = world.clone();
        if night.follow(id).is_err() {
            return false;
        }
        night.advance_day();
        let concern = night.concern(id);
        concern.is_some_and(|concern| Matter::of(&concern) == matter)
    })
}

/// The first of those who rank highest in their trade, with years ahead.
fn leader(world: &World) -> Option<usize> {
    let campaign = world.campaign()?;
    world
        .residents(0)
        .filter(|&id| world.person(id).age(world.month()) < 45)
        .max_by_key(|&id| {
            let rank = campaign.job(id).map_or(0, |job| job.rank);
            (rank, std::cmp::Reverse(id))
        })
}

/// The adult of the home with most coin: a levy worth less than a day's bread is not asked about.
fn richest(world: &World) -> Option<usize> {
    let campaign = world.campaign()?;
    let coins = |id: usize| {
        let home = campaign.life(id)?.household;
        campaign.household(home).map(|home| home.coins)
    };
    let lives = (0..world.town_count()).flat_map(|town| world.residents(town));
    let grown = lives.filter(|&id| world.person(id).age(world.month()) >= 18);
    grown.max_by_key(|&id| (coins(id), std::cmp::Reverse(id)))
}

/// Whom a rival comes to argue with this month. Few do (some ten times an island in sixty years), so
/// a copy of the island lives the month first and tells at whose door it was.
fn about_to_quarrel(world: &World) -> Option<usize> {
    let mut later = world.clone();
    for _ in 0..MONTH {
        later.advance_day();
    }
    let campaign = later.campaign()?;
    let mut told = campaign.events().skip(world.campaign()?.events().count());
    told.find_map(|event| {
        let &[person, visitor] = event.actors.as_slice() else {
            return None;
        };
        let opinions = &campaign.life(visitor)?.opinions;
        let rival = opinions.iter().any(|&(id, o)| id == person && o <= -50);
        let there = world.alive(person) && world.person(person).age(world.month()) >= 18;
        (event.kind == EventKind::Choice && rival && there).then_some(person)
    })
}

/// Few homes leave and few towns rise, so no single life would do: on the last day of a month a
/// copy of the island lives it first and says who leads a home that goes, or lives where a town
/// rises.
fn about_to_be_asked(world: &World, kind: MomentKind) -> Option<usize> {
    if !(world.tick() / 24 + 1).is_multiple_of(MONTH) {
        return None;
    }
    let mut night = world.clone();
    night.advance_day();
    let campaign = night.campaign()?;
    let told = campaign.events().skip(world.campaign()?.events().count());
    let grown = |id: usize| night.alive(id) && night.person(id).age(night.month()) >= 18;
    if kind == MomentKind::Leaving {
        let mut gone = told.filter(|event| event.kind == EventKind::Relocation);
        return gone.find_map(|event| event.actors.first().copied().filter(|&id| grown(id)));
    }
    if kind == MomentKind::Custom {
        let mut begun = told.filter(|event| event.kind == EventKind::Custom);
        let begun = begun.find(|event| {
            campaign
                .customs(event.town.unwrap())
                .any(|c| c.event == event.id)
        });
        return begun.and_then(|event| event.actors.first().copied());
    }
    let at_peace = |town: usize| {
        world
            .campaign()
            .is_some_and(|c| c.rebellion(town).is_none())
    };
    let town = (0..night.town_count())
        .find(|&town| at_peace(town) && campaign.rebellion(town).is_some())?;
    let chosen = [
        campaign.rebellion(town).map(|war| war.organizer),
        campaign.seat(town).map(|seat| seat.ruler),
    ];
    let mut lives = night.residents(town);
    lives.find(|&id| grown(id) && !chosen.contains(&Some(id)))
}

/// Whoever would take on a table that is laid the day after tomorrow and has lost its keeper.
fn next_keeper(world: &World) -> Option<usize> {
    let campaign = world.campaign()?;
    let tables = (0..world.town_count()).filter_map(|town| campaign.next_table(world, town));
    let mut waits = tables.filter(|(table, to)| *to == 2 && table.handed_on);
    waits.next().map(|(table, _)| table.custom.keeper)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SEED;

    #[test]
    fn a_capture_can_wait_for_every_kind_that_has_a_name() {
        let needs = ["hambre", "dolencia", "puesto-perdido"].map(|key| {
            std::thread::spawn(move || {
                let mut sim = Sim::new(SEED);
                assert!(live_until(&mut sim, Ask::from_key(key).unwrap()), "{key}");
                let world = sim.world();
                let id = world.campaign().unwrap().followed().unwrap();
                let concern = world.concern(id).expect("a card waits");
                assert_eq!(Matter::of(&concern).key(), key);
                assert!(!world.waiting() && world.card(id).is_some(), "{key}");
            })
        });
        for life in needs {
            life.join().unwrap();
        }
        let keys = [
            "tentacion",
            "pedida",
            "ascenso",
            "oficio",
            "enfermo",
            "culpa",
            "reto",
            "burla",
            "despedida",
            "acusacion",
            "gravamen",
            "vecino",
            "marcharse",
            "alzamiento",
            "visita",
        ];
        let lived = keys.map(|key| {
            std::thread::spawn(move || {
                let ask = Ask::from_key(key).unwrap();
                let mut sim = Sim::new(SEED);
                assert!(live_until(&mut sim, ask), "{key}");
                let world = sim.world();
                let id = world.campaign().unwrap().followed().unwrap();
                assert_eq!(world.moment_kind(id).map(Ask::Kind), Some(ask), "{key}");
            })
        });
        for life in lived {
            life.join().unwrap();
        }
        let mut sim = Sim::new(SEED);
        assert!(live_until(
            &mut sim,
            Ask::from_key("vecino-vuelve").unwrap()
        ));
        let id = sim.world().campaign().unwrap().followed().unwrap();
        assert_eq!(sim.world().moment_kind(id), Some(MomentKind::Plea));
        assert!(remembers(sim.world(), id));
        assert_eq!(Ask::from_key("cronica"), None);
    }

    #[test]
    fn a_capture_can_show_a_child_that_fends_for_itself() {
        let mut sim = Sim::new(SEED);
        assert!(live_until(&mut sim, Ask::from_key("sustento").unwrap()));
        let world = sim.world();
        let campaign = world.campaign().unwrap();
        let id = campaign.followed().unwrap();
        assert!(!world.waiting() && campaign.hard_months(id) > 0);
        assert!(strata_panels::fend::button(world, id).is_some());
    }

    #[test]
    fn a_capture_can_show_the_people_of_a_life() {
        for talked in [false, true] {
            let mut sim = Sim::new(SEED);
            assert!(live_until(&mut sim, Ask::People { talked }));
            let world = sim.world();
            let campaign = world.campaign().unwrap();
            let id = campaign.followed().unwrap();
            assert!(!world.waiting(), "the page is not covered by another");
            let known = world.people_known(id);
            let told = known
                .iter()
                .any(|one| campaign.talk_outcome(one.id).is_some());
            assert_eq!(told, talked);
        }
    }
}

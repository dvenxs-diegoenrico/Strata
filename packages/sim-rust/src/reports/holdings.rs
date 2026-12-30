//! Who owns an island and whether families last: what each town holds, the greatest estate, and of
//! the richest tenth how many were already there a generation before and how many rose from below.
use std::collections::BTreeMap;

use crate::campaign::{Campaign, HoldingKind, Owner, Roof};
use crate::demo_world::{World, TOWN_NAMES};

use super::DAYS_PER_YEAR;

/// Years between two looks at who is rich.
const SPAN: u32 = 25;
/// Who is counted among the rich: grown people.
const GROWN: u32 = 25;

/// Where somebody's household stands among all of the island.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rank {
    RichestTenth,
    Middle,
    PoorerHalf,
}

/// Of the grown people of the richest tenth, those who, or whose parent, was in it a generation
/// before, and those who rose: they or their parents were in the poorer half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Generation {
    pub year: u32,
    pub people: usize,
    pub kept: usize,
    pub risen: usize,
}

/// Looked at every month of a game (`note`), it tells the whole story at the end (`lines`).
#[derive(Debug, Clone, Default)]
pub struct HoldingsWatch {
    last: BTreeMap<usize, Rank>,
    seen: Option<u32>,
    pub generations: Vec<Generation>,
}

/// The households of an island where somebody lives.
fn households(world: &World, campaign: &Campaign) -> Vec<usize> {
    let people = (0..world.town_count()).flat_map(|town| world.residents(town));
    let mut homes: Vec<usize> = people
        .filter_map(|id| Some(campaign.life(id)?.household))
        .collect();
    homes.sort_unstable();
    homes.dedup();
    homes
}

/// Everybody alive and where they stand, by coin, savings and holdings.
fn ranks(world: &World, campaign: &Campaign) -> BTreeMap<usize, Rank> {
    let mut homes = households(world, campaign);
    homes.sort_by_key(|&home| (std::cmp::Reverse(campaign.wealth_of_home(home)), home));
    let (top, half) = (homes.len().div_ceil(10), homes.len() / 2);
    let of_home: BTreeMap<usize, Rank> = homes
        .into_iter()
        .enumerate()
        .map(|(n, home)| {
            let rank = match n {
                n if n < top => Rank::RichestTenth,
                n if n < half => Rank::Middle,
                _ => Rank::PoorerHalf,
            };
            (home, rank)
        })
        .collect();
    let people = (0..world.town_count()).flat_map(|town| world.residents(town));
    people
        .filter_map(|id| Some((id, *of_home.get(&campaign.life(id)?.household)?)))
        .collect()
}

fn percent(part: usize, all: usize) -> usize {
    (part * 100).checked_div(all).unwrap_or(0)
}

impl HoldingsWatch {
    /// Counts with or without the property rules: without them wealth is coin alone.
    pub fn note(&mut self, world: &World) {
        let Some(campaign) = world.campaign() else {
            return;
        };
        let year = campaign.day() / DAYS_PER_YEAR;
        if !year.is_multiple_of(SPAN) || year == 0 || self.seen == Some(year) {
            return;
        }
        let first = self.seen.is_none();
        self.seen = Some(year);
        let now = ranks(world, campaign);
        if !first {
            let rich = now
                .iter()
                .filter(|&(_, &rank)| rank == Rank::RichestTenth)
                .map(|(&id, _)| id)
                .filter(|&id| world.person(id).age(world.month()) >= GROWN);
            let mut told = Generation {
                year,
                people: 0,
                kept: 0,
                risen: 0,
            };
            for id in rich {
                let parents = world.person(id).parents.into_iter().flatten();
                let before: Vec<Rank> = std::iter::once(id)
                    .chain(parents)
                    .filter_map(|id| self.last.get(&id).copied())
                    .collect();
                told.people += 1;
                told.kept += usize::from(before.contains(&Rank::RichestTenth));
                let below = |rank: &Rank| *rank == Rank::PoorerHalf;
                told.risen += usize::from(!before.is_empty() && before.iter().all(below));
            }
            self.generations.push(told);
        }
        self.last = now;
    }

    pub fn lines(&self, world: &World) -> Vec<String> {
        let Some(campaign) = world.campaign().filter(|c| c.holdings_enabled()) else {
            return Vec::new();
        };
        let mut out: Vec<String> = (0..world.town_count())
            .map(|town| town_line(world, campaign, town))
            .collect();
        out.push(format!(
            "Ventas {} · familias echadas {}",
            campaign.holding_sales(),
            campaign.put_out_total()
        ));
        if campaign.landlords_enabled() {
            let [off, settled, out_of_doors] = campaign.old_debts_ended();
            out.push(format!(
                "Deudas viejas de alquiler · perdonadas {off} · con arreglo {settled} · acabadas en la calle {out_of_doors}"
            ));
        }
        out.extend(greatest(world, campaign));
        for told in &self.generations {
            out.push(format!(
                "Año {} · de la décima parte más rica ({} adultos), {} % ya estaba 25 años antes o tenía allí a su padre o su madre; {} % viene de la mitad más pobre",
                told.year,
                told.people,
                percent(told.kept, told.people),
                percent(told.risen, told.people)
            ));
        }
        out
    }
}

fn town_line(world: &World, campaign: &Campaign, town: usize) -> String {
    let mut of = [[0usize; 3]; 3];
    let mut tenants = 0;
    for (id, thing) in campaign.holdings().iter().enumerate() {
        if thing.gone || thing.town != town {
            continue;
        }
        let owner = match thing.parts[0].owner {
            Owner::Person(_) => 0,
            Owner::Town(_) => 1,
            Owner::Common => 2,
        };
        of[thing.kind.place()][owner] += 1;
        if thing.kind == HoldingKind::Field && owner == 0 {
            let people = campaign.workers_of(id).into_iter();
            tenants += people
                .filter(|&hand| campaign.household_part(hand, id) == 0)
                .count();
        }
    }
    let mut roofs = [0usize; 4];
    let homes = households(world, campaign).into_iter();
    let here = |&home: &usize| {
        let head = campaign.head_of(world, home);
        head.is_some_and(|head| world.person(head).town == town)
    };
    for home in homes.filter(here) {
        roofs[match campaign.roof(home) {
            Roof::Own(_) => 0,
            Roof::Rented(_) => 1,
            Roof::Lodging(_) => 2,
            Roof::Rough => 3,
        }] += 1;
    }
    let [[own, public, common], [houses, halls, _], [shops, town_shops, _]] = of;
    let [owned, rented, lodged, rough] = roofs;
    let shops = if campaign.bosses_enabled() {
        format!(" · talleres: {shops} con dueño, {town_shops} del pueblo")
    } else {
        String::new()
    };
    format!(
        "{} · campos: {own} con dueño, {public} del pueblo, {common} comunes, {tenants} arrendatarios · casas: {houses} con dueño, {halls} del pueblo · hogares: {owned} en casa propia, {rented} de alquiler, {lodged} acogidos, {rough} sin techo{shops}",
        TOWN_NAMES[town]
    )
}

/// The household that holds most, and how it came by it.
fn greatest(world: &World, campaign: &Campaign) -> Vec<String> {
    let homes = households(world, campaign).into_iter();
    let Some(home) = homes.max_by_key(|&home| campaign.holdings_worth(home)) else {
        return Vec::new();
    };
    let Some(head) = campaign.head_of(world, home) else {
        return Vec::new();
    };
    let theirs = campaign.household_holdings(head);
    let mut out = vec![format!(
        "La mayor hacienda: la casa de {}, {} cosas que valen {}",
        world.person(head).name(head),
        theirs.len(),
        campaign.holdings_worth(home)
    )];
    let oldest = theirs.iter().filter_map(|&id| {
        let history = &campaign.holdings()[id].history;
        Some((history.len(), std::cmp::Reverse(id), history.first()?))
    });
    if let Some((_, std::cmp::Reverse(id), _)) = oldest.max() {
        for event in &campaign.holdings()[id].history {
            if let Some(event) = campaign.event(*event) {
                out.push(format!(
                    "  año {} · {}",
                    event.day / DAYS_PER_YEAR + 1,
                    event.text
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};

    #[test]
    fn the_watch_tells_towns_estates_and_generations() {
        for holdings in [false, true] {
            let options = CampaignOptions {
                holdings,
                ..CampaignOptions::GAME
            };
            let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
            let mut watch = HoldingsWatch::default();
            for _ in 0..12 * 51 {
                world.advance();
                watch.note(&world);
            }
            let [told] = watch.generations[..] else {
                panic!("one generation in fifty years");
            };
            assert_eq!(told.year, 50);
            assert!(told.people > 0 && told.kept + told.risen <= told.people);
            let lines = watch.lines(&world).join("\n");
            assert_eq!(lines.is_empty(), !holdings);
            if holdings {
                assert!(TOWN_NAMES[..5].iter().all(|name| lines.contains(name)));
                assert!(lines.contains("La mayor hacienda") && lines.contains("Año 50"));
            }
        }
    }
}

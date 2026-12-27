//! Stories of a whole town or of its trade: merchants, wars, floods, disasters, burnt books.
use super::*;

pub(super) fn merchants(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
    for (id, person) in world.people() {
        let Some(record) = campaign.merchant_record(id) else {
            continue;
        };
        if record.voyages < 6 {
            continue;
        }
        let (pattern, drama, verb) = if record.profit > 0 {
            ("Magnate del mar", 40 + record.voyages.min(30), "ganó")
        } else {
            ("Ruina en el mar", 45 + record.voyages.min(30), "perdió")
        };
        out.push(Story {
            pattern,
            title: format!("{}, {} viajes", name(world, id), record.voyages),
            cast: vec![id],
            events: Vec::new(),
            day: campaign.day(),
            drama,
            summary: format!(
                "{} {verb} {} monedas en {} viajes desde {}.",
                name(world, id),
                record.profit.unsigned_abs(),
                record.voyages,
                TOWN_NAMES[person.town]
            ),
        });
    }
}

pub(super) fn by_event(campaign: &Campaign, events: &[&Event], out: &mut Vec<Story>) {
    for e in events {
        match e.kind {
            EventKind::Funeral if e.actors.len() >= 12 => out.push(Story {
                pattern: "Funeral multitudinario",
                title: format!("Funeral con {} deudos", e.actors.len()),
                cast: e.actors.clone(),
                events: chain(campaign, e.id, 1),
                day: e.day,
                drama: 30 + e.actors.len() as u32,
                summary: e.text.clone(),
            }),
            EventKind::Diplomacy if e.text.contains(" vence a ") => out.push(Story {
                pattern: "Guerra decisiva",
                title: "Una guerra termina con vencedor".to_string(),
                cast: Vec::new(),
                events: chain(campaign, e.id, 3),
                day: e.day,
                drama: 70,
                summary: e.text.clone(),
            }),
            EventKind::Flood if e.text.contains("diques frenaron") => out.push(Story {
                pattern: "Diques salvadores",
                title: format!(
                    "Los diques de {}",
                    e.town.map_or("la isla", |t| TOWN_NAMES[t])
                ),
                cast: Vec::new(),
                events: chain(campaign, e.id, 3),
                day: e.day,
                drama: 45,
                summary: e.text.clone(),
            }),
            _ => {}
        }
    }
}

/// Days after a disaster in which its consequences in the same town still count as its chain.
const CHAIN_WINDOW: u32 = 336;

/// Trigger -> relief -> what followed. Roots are the disasters that drew allied relief (the event
/// the relief names as its cause); the tail is the town's own unrest, politics, flight, crime and
/// rebuilding in the following year. Read-only, like the rest of the sifter.
pub(super) fn disaster_chains(campaign: &Campaign, events: &[&Event], out: &mut Vec<Story>) {
    for relief in events.iter().filter(|e| e.kind == EventKind::Relief) {
        let (Some(root_id), Some(town)) = (relief.cause, relief.town) else {
            continue;
        };
        let Some(root) = campaign.event(root_id) else {
            continue;
        };
        let mut ids = chain(campaign, root_id, 1);
        ids.push(relief.id);
        let mut unrest = 0u32;
        let mut politics = 0u32;
        let mut flight = 0u32;
        let mut rebuilt = false;
        // Events are kept in the order they happened.
        let first = events.partition_point(|e| e.day < root.day);
        let year = events[first..]
            .iter()
            .take_while(|e| e.day <= root.day + CHAIN_WINDOW);
        for e in year.filter(|e| e.town == Some(town)) {
            let hit = match e.kind {
                EventKind::Unrest => {
                    unrest += 1;
                    true
                }
                EventKind::Politics => {
                    politics += 1;
                    true
                }
                EventKind::Relocation => {
                    flight += 1;
                    true
                }
                EventKind::Rebuild => {
                    rebuilt = true;
                    true
                }
                _ => false,
            };
            if hit && ids.len() < 12 && !ids.contains(&e.id) {
                ids.push(e.id);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        let town_name = root.town.map_or("la isla", |t| TOWN_NAMES[t]);
        let outcome = if rebuilt {
            "se reconstruyó"
        } else {
            "siguió en ruinas"
        };
        out.push(Story {
            pattern: "Cadena del desastre",
            title: format!("Tras la catástrofe de {town_name}"),
            cast: Vec::new(),
            events: ids,
            day: relief.day,
            drama: 35 + unrest.min(10) * 3 + politics.min(5) * 6 + flight.min(5) * 2
                + if rebuilt { 0 } else { 10 },
            summary: format!(
                "{} -> {} Al cabo del año: {unrest} sucesos de descontento, {politics} cambios de poder, {flight} huidas; {town_name} {outcome}.",
                root.text, relief.text
            ),
        });
    }
}

/// How long after a fire in the archive what is lost still counts as its work.
const FORGETTING: u32 = 5 * DAYS_PER_YEAR;

/// The archive burned and the town forgot how to do things in the years after.
pub(super) fn burnt_books(campaign: &Campaign, events: &[&Event], out: &mut Vec<Story>) {
    for (at, fire) in events.iter().enumerate() {
        let Some(town) = fire
            .town
            .filter(|_| fire.text.starts_with("Arden los libros"))
        else {
            continue;
        };
        let after = events[at + 1..]
            .iter()
            .take_while(|e| e.day <= fire.day + FORGETTING);
        let lost: Vec<_> = after
            .filter(|e| e.kind == EventKind::Discovery && e.town == Some(town))
            .filter_map(|e| Some((e.id, e.text.split_once(" pierde ")?.1.split_once(':')?.0)))
            .collect();
        let Some(&(_, first)) = lost.first() else {
            continue;
        };
        let mut ids = chain(campaign, fire.id, 1);
        ids.extend(lost.iter().map(|&(id, _)| id));
        out.push(Story {
            pattern: "Libros en llamas",
            title: format!("El archivo que perdió {}", TOWN_NAMES[town]),
            cast: Vec::new(),
            events: timeline(ids),
            day: fire.day,
            drama: 50 + 8 * lost.len().min(5) as u32,
            summary: match lost.len() {
                1 => format!("Ardió el archivo y al cabo de pocos años nadie sabía ya de {first}."),
                n => format!(
                    "Ardió el archivo y en pocos años se olvidaron {n} saberes; el primero, {first}."
                ),
            },
        });
    }
}

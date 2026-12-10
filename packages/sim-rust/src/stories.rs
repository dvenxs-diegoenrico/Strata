//! Story sifter (DESIGN §12.2). Patterns are written as queries over the causal event graph and
//! the people it names; every match becomes a **Story** with a title, cast, timeline of event ids,
//! a one-paragraph summary and a drama score. Read-only: it takes `&World` and never changes the
//! simulation, so nothing here touches replays or hashes.
//!
//! Output order is by drama (descending), then by day, then by title, so it is deterministic.
use crate::calendar::DAYS_PER_MONTH;
use crate::campaign::{Campaign, EventKind};
use crate::demo_world::{World, TOWN_NAMES};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    pub pattern: &'static str,
    pub title: String,
    pub cast: Vec<usize>,
    /// Event ids, oldest first, ending with the event that completes the pattern.
    pub events: Vec<usize>,
    pub day: u32,
    pub drama: u32,
    pub summary: String,
}

pub const PATTERNS: [&str; 11] = [
    "Dinastía",
    "Del pueblo al trono",
    "Caída del gobernante",
    "Huérfano en el trono",
    "Rivalidad",
    "Magnate del mar",
    "Ruina en el mar",
    "Funeral multitudinario",
    "Guerra decisiva",
    "Diques salvadores",
    "Cadena del desastre",
];

/// All stories in the world, best first, at most `limit`.
pub fn sift(world: &World, limit: usize) -> Vec<Story> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let events: Vec<_> = campaign.events().collect();
    let mut stories = Vec::new();
    rulers(world, campaign, &events, &mut stories);
    rivalries(world, campaign, &mut stories);
    merchants(world, campaign, &mut stories);
    by_event(world, &events, &mut stories);
    disaster_chains(&events, &mut stories);
    stories.sort_by(|a, b| {
        b.drama
            .cmp(&a.drama)
            .then(a.day.cmp(&b.day))
            .then_with(|| a.title.cmp(&b.title))
    });
    // Keep the list varied: no pattern may take more than a fifth of the places (at least two).
    let cap = (limit / 5).max(2);
    let mut taken = std::collections::BTreeMap::<&str, usize>::new();
    stories.retain(|story| {
        let count = taken.entry(story.pattern).or_insert(0);
        *count += 1;
        *count <= cap
    });
    stories.truncate(limit);
    stories
}

fn name(world: &World, id: usize) -> String {
    world.person(id).name(id)
}

/// The chain of causes of an event, oldest first, at most `depth` links.
fn chain(events: &[&crate::campaign::Event], id: usize, depth: usize) -> Vec<usize> {
    let mut out = vec![id];
    let mut at = id;
    while out.len() <= depth {
        match events.iter().find(|e| e.id == at).and_then(|e| e.cause) {
            Some(cause) => {
                out.push(cause);
                at = cause;
            }
            None => break,
        }
    }
    out.reverse();
    out
}

fn rulers(
    world: &World,
    campaign: &Campaign,
    events: &[&crate::campaign::Event],
    out: &mut Vec<Story>,
) {
    for town in 0..TOWN_NAMES.len() {
        let installs: Vec<_> = events
            .iter()
            .filter(|e| {
                e.kind == EventKind::Politics
                    && e.town == Some(town)
                    && e.text.contains(" gobierna ")
            })
            .collect();
        let mut streak: Vec<&&crate::campaign::Event> = Vec::new();
        for (i, install) in installs.iter().enumerate() {
            let ruler = install.actors[0];
            let prev = i.checked_sub(1).map(|j| installs[j].actors[0]);
            // Orphan on the throne: both parents already dead when the ruler took the seat.
            if let Some(parents) = world.person(ruler).parents {
                let month = install.day / DAYS_PER_MONTH;
                if parents
                    .iter()
                    .all(|&p| world.person(p).died.is_some_and(|m| m <= month))
                {
                    out.push(Story {
                        pattern: "Huérfano en el trono",
                        title: format!(
                            "{}, huérfano en el trono de {}",
                            name(world, ruler),
                            TOWN_NAMES[town]
                        ),
                        cast: vec![ruler],
                        events: chain(events, install.id, 2),
                        day: install.day,
                        drama: 55,
                        summary: format!(
                            "{} gobernó {} cuando ya no vivían sus padres.",
                            name(world, ruler),
                            TOWN_NAMES[town]
                        ),
                    });
                }
            }
            if install.text.contains("tras la victoria de la rebelión") {
                out.push(Story {
                    pattern: "Del pueblo al trono",
                    title: format!(
                        "{} derroca al gobierno de {}",
                        name(world, ruler),
                        TOWN_NAMES[town]
                    ),
                    cast: vec![ruler],
                    events: chain(events, install.id, 4),
                    day: install.day,
                    drama: 85,
                    summary: format!(
                        "Un vecino de {} lideró una rebelión y terminó gobernándola.",
                        TOWN_NAMES[town]
                    ),
                });
            }
            if install.text.contains("tras el gobernante depuesto") {
                if let Some(prev_install) = i.checked_sub(1).map(|j| installs[j]) {
                    let years = (install.day - prev_install.day) / 336;
                    out.push(Story {
                        pattern: "Caída del gobernante",
                        title: format!(
                            "Cae {} en {}",
                            name(world, prev_install.actors[0]),
                            TOWN_NAMES[town]
                        ),
                        cast: vec![prev_install.actors[0], ruler],
                        events: vec![prev_install.id, install.id],
                        day: install.day,
                        drama: 50 + 30u32.saturating_sub(years * 3),
                        summary: format!(
                            "{} perdió el gobierno de {} tras {} y lo tomó {}.",
                            name(world, prev_install.actors[0]),
                            TOWN_NAMES[town],
                            if years == 0 {
                                "menos de un año".to_string()
                            } else {
                                format!("{years} años")
                            },
                            name(world, ruler)
                        ),
                    });
                }
            }
            let child_of_prev = prev.is_some_and(|p| {
                world
                    .person(ruler)
                    .parents
                    .is_some_and(|ps| ps.contains(&p))
            });
            if child_of_prev {
                streak.push(install);
            } else {
                dynasty(world, town, &streak, out);
                streak = vec![install];
            }
        }
        dynasty(world, town, &streak, out);
    }
    let _ = campaign;
}

fn dynasty(world: &World, town: usize, streak: &[&&crate::campaign::Event], out: &mut Vec<Story>) {
    if streak.len() < 3 {
        return;
    }
    let first = streak[0].actors[0];
    out.push(Story {
        pattern: "Dinastía",
        title: format!(
            "La dinastía de {} en {}",
            name(world, first),
            TOWN_NAMES[town]
        ),
        cast: streak.iter().map(|e| e.actors[0]).collect(),
        events: streak.iter().map(|e| e.id).collect(),
        day: streak[streak.len() - 1].day,
        drama: 60 + 10 * streak.len() as u32,
        summary: format!(
            "{} generaciones seguidas de la misma sangre gobernaron {}.",
            streak.len(),
            TOWN_NAMES[town]
        ),
    });
}

fn rivalries(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
    for (a, person) in world.people() {
        if person.died.is_some() {
            continue;
        }
        let Some(life) = campaign.life(a) else {
            continue;
        };
        for &(b, opinion) in &life.opinions {
            if b <= a || opinion > -60 || world.person(b).died.is_some() {
                continue;
            }
            let back = campaign
                .life(b)
                .and_then(|l| l.opinions.iter().find(|&&(x, _)| x == a))
                .map_or(0, |&(_, o)| o);
            if back > -60 {
                continue;
            }
            out.push(Story {
                pattern: "Rivalidad",
                title: format!("{} y {}, enemigos", name(world, a), name(world, b)),
                cast: vec![a, b],
                events: Vec::new(),
                day: campaign.day(),
                drama: 40
                    + (-i32::from(opinion) - 60).max(0) as u32 / 2
                    + (-i32::from(back) - 60).max(0) as u32 / 2,
                summary: format!(
                    "Se desprecian desde hace tiempo en {} ({opinion} y {back}).",
                    TOWN_NAMES[person.town]
                ),
            });
        }
    }
}

fn merchants(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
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

fn by_event(world: &World, events: &[&crate::campaign::Event], out: &mut Vec<Story>) {
    for e in events {
        match e.kind {
            EventKind::Funeral if e.actors.len() >= 12 => out.push(Story {
                pattern: "Funeral multitudinario",
                title: format!("Funeral con {} deudos", e.actors.len()),
                cast: e.actors.clone(),
                events: chain(events, e.id, 1),
                day: e.day,
                drama: 30 + e.actors.len() as u32,
                summary: e.text.clone(),
            }),
            EventKind::Diplomacy if e.text.contains(" vence a ") => out.push(Story {
                pattern: "Guerra decisiva",
                title: "Una guerra termina con vencedor".to_string(),
                cast: Vec::new(),
                events: chain(events, e.id, 3),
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
                events: chain(events, e.id, 3),
                day: e.day,
                drama: 45,
                summary: e.text.clone(),
            }),
            _ => {}
        }
    }
    let _ = world;
}

/// Days after a disaster in which its consequences in the same town still count as its chain.
const CHAIN_WINDOW: u32 = 336;

/// Trigger -> relief -> what followed. Roots are the disasters that drew allied relief (the event
/// the relief names as its cause); the tail is the town's own unrest, politics, flight, crime and
/// rebuilding in the following year. Read-only, like the rest of the sifter.
fn disaster_chains(events: &[&crate::campaign::Event], out: &mut Vec<Story>) {
    for relief in events.iter().filter(|e| e.kind == EventKind::Relief) {
        let (Some(root_id), Some(town)) = (relief.cause, relief.town) else {
            continue;
        };
        let Some(root) = events.iter().find(|e| e.id == root_id) else {
            continue;
        };
        let mut ids = chain(events, root_id, 1);
        ids.push(relief.id);
        let mut unrest = 0u32;
        let mut politics = 0u32;
        let mut flight = 0u32;
        let mut rebuilt = false;
        for e in events.iter().filter(|e| {
            e.town == Some(town) && e.day >= root.day && e.day <= root.day + CHAIN_WINDOW
        }) {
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

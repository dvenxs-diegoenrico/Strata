//! Stories of those who rule: how they rose, fell, and what their blood had to do with it.
use super::*;

pub(super) fn rulers(world: &World, campaign: &Campaign, events: &[&Event], out: &mut Vec<Story>) {
    for town in 0..TOWN_NAMES.len() {
        let installs: Vec<_> = events
            .iter()
            .filter(|e| {
                e.kind == EventKind::Politics
                    && e.town == Some(town)
                    && e.text.contains(" gobierna ")
            })
            .collect();
        let mut streak: Vec<&&Event> = Vec::new();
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
                        events: chain(campaign, install.id, 2),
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
                    events: chain(campaign, install.id, 4),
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
}

fn dynasty(world: &World, town: usize, streak: &[&&Event], out: &mut Vec<Story>) {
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

/// Thrones and blood: one family over several towns, and rulers who had been thieves.
pub(super) fn families(
    world: &World,
    campaign: &Campaign,
    events: &[&Event],
    out: &mut Vec<Story>,
) {
    let mut seats: [Option<&Event>; TOWN_NAMES.len()] = [None; TOWN_NAMES.len()];
    // One story for each pair of towns, however many generations hold both.
    let mut told: Vec<[usize; 2]> = Vec::new();
    for install in events.iter().filter(|e| takes_office(e)) {
        let (Some(town), Some(&ruler)) = (install.town, install.actors.first()) else {
            continue;
        };
        thief_on_the_throne(world, campaign, install, ruler, out);
        seats[town] = Some(install);
        let elsewhere = seats.iter().flatten().filter(|e| e.town != Some(town));
        for &other in elsewhere {
            let rival = other.actors[0];
            let died = campaign.life(rival).and_then(|life| life.died_day);
            let blood = ruler == rival || kinship(world, ruler, rival).is_some();
            let there = other.town.unwrap_or(town);
            let pair = [town.min(there), town.max(there)];
            if !blood || died.is_some_and(|day| day < install.day) || told.contains(&pair) {
                continue;
            }
            told.push(pair);
            let (here, there) = (TOWN_NAMES[town], TOWN_NAMES[there]);
            let who = name(world, ruler);
            out.push(Story {
                pattern: "Una sangre, varios tronos",
                title: format!("{there} y {here}, en la misma familia"),
                cast: if ruler == rival {
                    vec![ruler]
                } else {
                    vec![ruler, rival]
                },
                events: vec![other.id, install.id],
                day: install.day,
                drama: if ruler == rival { 90 } else { 76 },
                summary: match kinship(world, rival, ruler) {
                    _ if ruler == rival => format!("{who} gobernó {there} y {here} a la vez."),
                    Some(tie) => format!(
                        "{who} tomó el gobierno de {here} cuando {}, {tie}, tenía el de {there}.",
                        name(world, rival)
                    ),
                    None => continue,
                },
            });
        }
    }
}

fn thief_on_the_throne(
    world: &World,
    campaign: &Campaign,
    install: &Event,
    ruler: usize,
    out: &mut Vec<Story>,
) {
    // What they did as a child, and how it was settled, is not a fine.
    let fines: Vec<_> = history(campaign, ruler)
        .take_while(|e| e.id < install.id)
        .filter(|e| campaign.is_adult_sentence(e) && e.actors[0] == ruler)
        .collect();
    let Some(last) = fines.last() else {
        return;
    };
    let town = install.town.map_or("la isla", |town| TOWN_NAMES[town]);
    let times = match fines.len() {
        1 => "una vez".to_owned(),
        n => format!("{n} veces"),
    };
    out.push(Story {
        pattern: "Ladrón en el trono",
        title: format!("{}, de la multa al gobierno", name(world, ruler)),
        cast: vec![ruler],
        events: vec![last.id, install.id],
        day: install.day,
        drama: 62 + 4 * fines.len().min(6) as u32,
        summary: format!(
            "La guardia sorprendió robando {times} a quien después gobernó {town}; la última, {} antes.",
            years(install.day - last.day)
        ),
    });
}

//! Stories of enemies: rivals, friends who steal, thefts both ways and people blamed for nothing.
use super::*;

pub(super) fn rivalries(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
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

/// The stories that start with a theft and with whom the victim blames for it.
pub(super) fn thefts(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
    for (victim, _) in world.people() {
        for blame in history(campaign, victim) {
            let (EventKind::Rumor, &[holder, blamed], Some(cause)) =
                (blame.kind, blame.actors.as_slice(), blame.cause)
            else {
                continue;
            };
            let Some(crime) = campaign.event(cause).filter(|_| holder == victim) else {
                continue;
            };
            let thief = crime.actors[0];
            if thief == blamed && campaign.is_young_case(crime) {
                // What a child took is no treason, and no feud between two homes.
                continue;
            }
            if thief == blamed {
                betrayal(world, campaign, crime, blame, out);
                robbed_back(world, campaign, crime, blame, out);
            } else {
                innocent(world, campaign, crime, blame, out);
            }
        }
    }
}

fn betrayal(
    world: &World,
    campaign: &Campaign,
    crime: &Event,
    blame: &Event,
    out: &mut Vec<Story>,
) {
    let [victim, thief] = [blame.actors[0], blame.actors[1]];
    let mut before = history(campaign, victim).take_while(|e| e.id < crime.id);
    let Some(bond) = before.find(|e| e.kind == EventKind::Bond && e.actors.contains(&thief)) else {
        return;
    };
    let since = crime.day - bond.day;
    out.push(Story {
        pattern: "Traición",
        title: format!("{} robó a su amistad", name(world, thief)),
        cast: vec![thief, victim],
        events: vec![bond.id, crime.id, blame.id],
        day: crime.day,
        drama: 46 + (since / DAYS_PER_YEAR).min(40),
        summary: format!(
            "Tras {} de amistad, {} fue a robar a casa de {}, y {} lo supo.",
            years(since),
            name(world, thief),
            name(world, victim),
            name(world, victim)
        ),
    });
}

/// The victim later robbed the thief, both of them grown. Thieves pick a house by chance, not by grudge, so the story
/// tells what happened and never why.
fn robbed_back(
    world: &World,
    campaign: &Campaign,
    crime: &Event,
    blame: &Event,
    out: &mut Vec<Story>,
) {
    let [victim, thief] = [blame.actors[0], blame.actors[1]];
    let mut after = history(campaign, victim).skip_while(|e| e.id <= blame.id);
    let answers = |e: &&Event| {
        let back = e.kind == EventKind::Crime && e.actors.as_slice() == [victim, thief];
        back && !campaign.is_young_case(e)
    };
    let Some(answer) = after.find(answers) else {
        return;
    };
    let wait = answer.day - crime.day;
    out.push(Story {
        pattern: "Robo de ida y vuelta",
        title: format!(
            "{} y {}, de casa en casa",
            name(world, thief),
            name(world, victim)
        ),
        cast: vec![victim, thief],
        events: vec![crime.id, blame.id, answer.id],
        day: answer.day,
        drama: 58 + 20u32.saturating_sub(wait / DAYS_PER_YEAR),
        summary: format!(
            "{} entró a robar en casa de {}, que lo supo. {} después fue al revés.",
            name(world, thief),
            name(world, victim),
            lives::capital(&years(wait))
        ),
    });
}

/// The victim blamed somebody else, the town believed it and within a year they lost their place.
/// When a child had done it, the story says neither who nor of whose family, nor points at the theft.
fn innocent(
    world: &World,
    campaign: &Campaign,
    crime: &Event,
    blame: &Event,
    out: &mut Vec<Story>,
) {
    let (blamed, thief) = (blame.actors[1], crime.actors[0]);
    let mut after = history(campaign, blamed)
        .skip_while(|e| e.id <= blame.id)
        .take_while(|e| e.day <= blame.day + DAYS_PER_YEAR);
    let mut talk = None;
    let fall = after.find(|e| {
        if e.kind == EventKind::Rumor && e.cause == Some(blame.id) {
            talk = Some(e.id);
        }
        talk.is_some() && e.text.contains("perdió la confianza del pueblo")
    });
    let (Some(fall), Some(talk)) = (fall, talk) else {
        return;
    };
    let by_a_child = campaign.is_young_case(crime);
    let tie = kinship(world, thief, blamed).filter(|_| !by_a_child);
    let mut summary = format!(
        "Todo el pueblo habló de {} por un hurto, y ese año bajó de puesto. ",
        name(world, blamed)
    );
    match (by_a_child, tie) {
        (true, _) => summary.push_str("No había tenido nada que ver."),
        (_, Some(tie)) => summary.push_str(&format!("Había sido {}, {tie}.", name(world, thief))),
        _ => summary.push_str(&format!("Había sido {}.", name(world, thief))),
    }
    let mut cast = vec![blamed, thief, blame.actors[0]];
    let mut events = vec![crime.id, blame.id, talk, fall.id];
    if by_a_child {
        cast.remove(1);
        events.remove(0);
    }
    out.push(Story {
        pattern: "El inocente señalado",
        title: format!("{} no fue", name(world, blamed)),
        cast,
        events,
        day: fall.day,
        drama: 72 + 20 * u32::from(tie.is_some()),
        summary,
    });
}

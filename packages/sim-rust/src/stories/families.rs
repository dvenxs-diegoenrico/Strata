//! Stories of couples and families: love across a grudge, leaving together, losing the children.
use super::*;

/// Years together that make a couple's end a story, and days between their deaths.
const TOGETHER: u32 = 30 * DAYS_PER_YEAR;
const APART: u32 = 28;
/// Deaths in one family (a couple and their children, wherever they live), and the days they fall in.
const FAMILY_DEATHS: usize = 4;
const FAMILY_DAYS: u32 = 168;
/// Children who had grown up and were buried by the same parent.
const BURIED: usize = 3;
const GROWN: i32 = 13 * DAYS_PER_YEAR as i32;
/// Living descendants that make a founder the trunk of the island.
const TRUNK: usize = 100;

pub(super) fn sift(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
    for (id, _) in world.people() {
        for wedding in history(campaign, id).filter(|e| e.kind == EventKind::Marriage) {
            // Each wedding is in two histories.
            if wedding.actors[0] == id {
                enemies_in_love(world, campaign, wedding, out);
                together(world, campaign, wedding, out);
                dark_family(world, campaign, wedding, out);
            }
        }
        buried_children(world, campaign, id, out);
    }
    trunk(world, campaign, out);
}

fn died(campaign: &Campaign, id: usize) -> Option<u32> {
    campaign.life(id).and_then(|life| life.died_day)
}

fn enemies_in_love(world: &World, campaign: &Campaign, wedding: &Event, out: &mut Vec<Story>) {
    let [a, b] = [wedding.actors[0], wedding.actors[1]];
    let side =
        |of: usize| -> Vec<usize> { std::iter::once(of).chain(parents(world, of)).collect() };
    let (ours, theirs) = (side(a), side(b));
    let blames = |from: &[usize], to: &[usize]| {
        let all = from.iter().flat_map(|&who| history(campaign, who));
        all.filter(|e| {
            e.kind == EventKind::Rumor
                && e.id < wedding.id
                && e.actors.len() == 2
                && from.contains(&e.actors[0])
                && to.contains(&e.actors[1])
        })
        .min_by_key(|e| e.id)
    };
    let found = blames(&ours, &theirs)
        .into_iter()
        .chain(blames(&theirs, &ours));
    let Some(blame) = found.min_by_key(|e| e.id) else {
        return;
    };
    let own = [a, b].contains(&blame.actors[0]) && [a, b].contains(&blame.actors[1]);
    let mut events = chain(campaign, blame.id, 1);
    events.push(wedding.id);
    out.push(Story {
        pattern: "Amor entre enemigos",
        title: format!("{} y {}, a pesar de todo", name(world, a), name(world, b)),
        cast: vec![a, b],
        events,
        day: wedding.day,
        drama: if own { 64 } else { 74 },
        summary: if own {
            format!(
                "{} creyó un día que {} le había robado. {} después formaron un hogar.",
                name(world, blame.actors[0]),
                name(world, blame.actors[1]),
                lives::capital(&years(wedding.day - blame.day))
            )
        } else {
            format!(
                "{} culpaba a {} de un robo. {} después, sus familias se unieron en una boda.",
                name(world, blame.actors[0]),
                name(world, blame.actors[1]),
                lives::capital(&years(wedding.day - blame.day))
            )
        },
    });
}

fn together(world: &World, campaign: &Campaign, wedding: &Event, out: &mut Vec<Story>) {
    let [a, b] = [wedding.actors[0], wedding.actors[1]];
    let (Some(x), Some(y)) = (died(campaign, a), died(campaign, b)) else {
        return;
    };
    let shared = x.min(y).saturating_sub(wedding.day);
    if world.person(a).partner != Some(b) || x.abs_diff(y) > APART || shared < TOGETHER {
        return;
    }
    let gap = match x.abs_diff(y) {
        0 => "el mismo día".to_owned(),
        1 => "con un día de diferencia".to_owned(),
        n => format!("con {n} días de diferencia"),
    };
    out.push(Story {
        pattern: "Hasta el final",
        title: format!("{} y {}, hasta el final", name(world, a), name(world, b)),
        cast: vec![a, b],
        events: vec![wedding.id],
        day: x.max(y),
        drama: 48 + (shared / DAYS_PER_YEAR - 30).min(20) + (APART - x.abs_diff(y)) / 2,
        summary: format!("Vivieron juntos {} y murieron {gap}.", years(shared)),
    });
}

fn dark_family(world: &World, campaign: &Campaign, wedding: &Event, out: &mut Vec<Story>) {
    let [a, b] = [wedding.actors[0], wedding.actors[1]];
    let children = campaign.life(a).into_iter().flat_map(|life| &life.children);
    let children = children
        .copied()
        .filter(|&child| parents(world, child).any(|p| p == b));
    let mut gone: Vec<(u32, usize)> = [a, b]
        .into_iter()
        .chain(children)
        .filter_map(|id| Some((died(campaign, id)?, id)))
        .collect();
    gone.sort_unstable();
    // The window with the most deaths in it; the earliest of them if several tie.
    let window = |from: usize| {
        let near = gone[from..]
            .iter()
            .take_while(|(day, _)| *day <= gone[from].0 + FAMILY_DAYS);
        (from, near.count())
    };
    let best = (0..gone.len())
        .map(window)
        .max_by_key(|&(from, count)| (count, usize::MAX - from));
    let Some((from, count)) = best.filter(|&(_, count)| count >= FAMILY_DEATHS) else {
        return;
    };
    let lost = &gone[from..from + count];
    let deaths = lost.iter().filter_map(|&(_, id)| {
        history(campaign, id).find(|e| e.kind == EventKind::Death && e.actors[0] == id)
    });
    let events = timeline(deaths.map(|e| e.id).collect());
    // What killed most of them. Of whoever took their own life a story says that they died, and
    // neither names it nor counts them apart.
    let causes: Vec<_> = (lost.iter())
        .filter_map(|&(_, id)| campaign.life(id)?.death)
        .filter(|&cause| cause != DeathCause::Suicide)
        .collect();
    let toll = |cause: DeathCause| causes.iter().filter(|&&other| other == cause).count();
    // Of two that killed as many, the one that struck first.
    let worst = causes.iter().rev().max_by_key(|&&cause| toll(cause));
    let blame = match worst {
        Some(&cause) if toll(cause) == count => format!(", todos por {}", cause.name()),
        Some(&cause) => format!(", {} por {}", toll(cause), cause.name()),
        None => String::new(),
    };
    let left = gone.len() == 2 + campaign.life(a).map_or(0, |life| life.children.len());
    out.push(Story {
        pattern: "La familia que se apagó",
        title: format!("La familia de {} y {}", name(world, a), name(world, b)),
        cast: lost.iter().map(|&(_, id)| id).collect(),
        events,
        day: lost[count - 1].0,
        drama: 60 + 8 * (count as u32).min(6),
        summary: format!(
            "En {} murieron {count} de la familia{}{}.",
            match (lost[count - 1].0 - lost[0].0) / DAYS_PER_MONTH {
                0 => "menos de un mes".to_owned(),
                1 => "poco más de un mes".to_owned(),
                n => format!("{n} meses"),
            },
            blame,
            if left {
                ""
            } else {
                "; alguien quedó para contarlo"
            }
        ),
    });
}

fn buried_children(world: &World, campaign: &Campaign, id: usize, out: &mut Vec<Story>) {
    let Some(life) = campaign
        .life(id)
        .filter(|life| life.children.len() >= BURIED)
    else {
        return;
    };
    let end = life.died_day.unwrap_or(u32::MAX);
    let mut lost: Vec<(u32, usize)> = (life.children.iter())
        .filter_map(|&child| {
            let theirs = campaign.life(child)?;
            let day = theirs.died_day.filter(|&day| day <= end)?;
            (day as i32 - theirs.born_day >= GROWN).then_some((day, child))
        })
        .collect();
    if lost.len() < BURIED {
        return;
    }
    lost.sort_unstable();
    let deaths = lost.iter().filter_map(|&(_, child)| {
        history(campaign, child).find(|e| e.kind == EventKind::Death && e.actors[0] == child)
    });
    let events = timeline(deaths.map(|e| e.id).collect());
    let living = (life.children.iter()).filter(|&&child| died(campaign, child).is_none());
    let all = lost.len() == life.children.len();
    out.push(Story {
        pattern: "Enterró a sus hijos",
        title: format!("{} enterró a {} hijos", name(world, id), lost.len()),
        cast: std::iter::once(id)
            .chain(lost.iter().map(|&(_, child)| child))
            .collect(),
        events,
        day: lost[lost.len() - 1].0,
        drama: 42 + 7 * (lost.len() as u32).min(6) + 12 * u32::from(all),
        summary: format!(
            "Vio crecer y morir a {} de sus {} hijos{}.",
            lost.len(),
            life.children.len(),
            match living.count() {
                _ if all => ": no le sobrevivió ninguno".to_owned(),
                0 => String::new(),
                1 => "; vive uno".to_owned(),
                n => format!("; viven {n}"),
            }
        ),
    });
}

/// The founder with the most descendants alive.
fn trunk(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
    let mut seen = vec![usize::MAX; world.people().count()];
    let mut best: Option<(usize, usize)> = None;
    for (root, person) in world.people() {
        if person.parents.is_some() {
            continue;
        }
        let mut living = 0;
        let mut open = vec![root];
        while let Some(id) = open.pop() {
            for &child in campaign
                .life(id)
                .into_iter()
                .flat_map(|life| &life.children)
            {
                if seen[child] != root {
                    seen[child] = root;
                    living += usize::from(world.person(child).died.is_none());
                    open.push(child);
                }
            }
        }
        if best.is_none_or(|(_, most)| living > most) {
            best = Some((root, living));
        }
    }
    let Some((root, living)) = best.filter(|&(_, living)| living >= TRUNK) else {
        return;
    };
    let share = living * 100 / world.population().max(1);
    out.push(Story {
        pattern: "Un solo tronco",
        title: match share {
            40.. => format!("Media isla viene de {}", name(world, root)),
            _ => format!("La gran familia de {}", name(world, root)),
        },
        cast: vec![root],
        events: Vec::new(),
        day: campaign.day(),
        drama: 45 + (share as u32).min(50),
        summary: format!("Hoy viven {living} personas de su sangre, el {share} % de la isla."),
    });
}

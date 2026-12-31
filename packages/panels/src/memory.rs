//! «Memoria», in the government panel: the days a town keeps (`remembrance`), its customs (`customs`)
//! and those it tells its children of (`famed.rs`).
use strata_sim::campaign::{Campaign, Custom, EventKind, KeptDay};
use strata_sim::demo_world::World;

use crate::sheet::{Item, Tone};
use crate::text::{capital, wrap};

pub fn add(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let customs = campaign.customs(town);
    let fames = campaign.fames(town).count();
    if campaign.next_kept(town).is_none() && customs.count() == 0 && fames == 0 {
        return;
    }
    out.push(Item::Gap);
    out.push(Item::Heading("Memoria".into()));
    let mut line = |text: String, tone| {
        for line in wrap(&text, 46) {
            out.push(Item::Line(line, tone));
        }
    };
    days(world, campaign, town, &mut line);
    for custom in campaign.customs(town) {
        line(told(world, campaign, custom), Tone::Plain);
    }
    for fame in campaign.fames(town) {
        line(crate::famed::told(world, campaign, fame), Tone::Plain);
    }
}

fn when(to: u32) -> String {
    match to {
        1 => "mañana".to_owned(),
        _ => format!("dentro de {to} días"),
    }
}

/// Who began a custom and why, who keeps it, how it went and when it is next.
fn told(world: &World, campaign: &Campaign, custom: &Custom) -> String {
    let name = |id: usize| world.person(id).name(id);
    let began = campaign.event(custom.event);
    let cause = began.and_then(|event| campaign.event(event.cause?));
    let why = cause.map_or_else(String::new, |event| {
        let who = event.actors[0];
        let died = event.kind == EventKind::Death;
        match (who == custom.founder, died) {
            (true, _) => ", que había pasado hambre".to_owned(),
            (_, true) => format!(" cuando {} murió de hambre", name(who)),
            _ => format!(" cuando {} pasó hambre", name(who)),
        }
    });
    let year = custom.since / 336 + 1;
    let began = format!("La empezó {} en el año {year}{why}.", name(custom.founder));
    let keeper = world.person(custom.keeper);
    let keeps = if keeper.died.is_some() || keeper.town != custom.town {
        format!("{}, que la ponía, ya no está.", name(custom.keeper))
    } else if custom.keeper == custom.founder {
        "Aún la pone.".to_owned()
    } else {
        format!("Ahora la pone {}.", name(custom.keeper))
    };
    let last = match (custom.times, custom.missed, custom.fed) {
        (0, 0, _) => "Todavía no se ha puesto ninguna vez.".to_owned(),
        (_, 1.., _) => "La última vez no hubo pan que poner.".to_owned(),
        (_, _, 0) => "La última vez nadie pasaba hambre.".to_owned(),
        (_, _, 1) => "La última vez comió 1 persona.".to_owned(),
        (_, _, many) => format!("La última vez comieron {many} personas."),
    };
    let homes = custom.homes.iter().filter(|(_, years)| *years > 0).count();
    let homes = match homes {
        0 => String::new(),
        1 => " La ha pagado 1 casa.".to_owned(),
        many => format!(" La han pagado {many} casas."),
    };
    let next = campaign.days_to_table(custom);
    let next = format!(" Toca {}.", when(next));
    let title = capital(custom.kind.name());
    format!("{title}. {began} {keeps} {last}{homes}{next}")
}

/// The days the town keeps: the next one, what it has become and who still remembers.
fn days(world: &World, campaign: &Campaign, town: usize, line: &mut impl FnMut(String, Tone)) {
    let Some((next, to)) = campaign.next_kept(town) else {
        return;
    };
    let what = |day: &KeptDay| {
        if day.feast {
            format!("hace fiesta por haber salido {}", day.of_title())
        } else {
            format!("recuerda {}", day.title())
        }
    };
    let today = campaign.special_day(town).filter(|kept| !kept.ends);
    let text = match today {
        Some(kept) => format!("Hoy {}.", what(&kept.day)),
        None => {
            // As things stand, what the town will do then.
            let kept = campaign.will_keep(world, next);
            let when = capital(&when(to));
            if kept.ends {
                let of_title = next.of_title();
                format!("{when} hace otro año {of_title}, y casi nadie se acuerda ya.")
            } else {
                format!("{when} {}.", what(&kept.day))
            }
        }
    };
    line(text, Tone::Accent);
    for day in campaign.days_kept(town) {
        let count = campaign.who_remember(world, day);
        let dead = match day.dead {
            0 => None,
            1 => Some("1 muerto".to_owned()),
            dead => Some(format!("{dead} muertos")),
        };
        let homes = match day.homes {
            0 => None,
            1 => Some("1 plaza de vivienda perdida".to_owned()),
            homes => Some(format!("{homes} plazas de vivienda perdidas")),
        };
        let took: Vec<String> = dead.into_iter().chain(homes).collect();
        let took = took.join(" y ");
        let it = day.kind.pronoun();
        let lived = match count.lived {
            0 => format!("ya no queda nadie que {it} viviera"),
            1 => format!("1 {it} vivió"),
            many => format!("{many} {it} vivieron"),
        };
        let feast = if day.feast { " Ya es una fiesta." } else { "" };
        let share = count.hold * 100 / count.of.max(1);
        let title = capital(&day.title());
        line(
            format!(
                "{title}: {took}. {} recuerda el {share} % del pueblo; {lived}.{feast}",
                capital(it)
            ),
            Tone::Plain,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::government::sheet;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn sheet_of(world: &World) -> Vec<Item> {
        sheet(world, 0).right
    }

    #[test]
    fn the_government_shows_the_days_the_town_keeps() {
        let options = CampaignOptions {
            remembrance: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
        let heading = Item::Heading("Memoria".into());
        assert!(!sheet_of(&world).contains(&heading));
        let keeps =
            |world: &World, town| world.campaign().unwrap().next_kept(town).map(|(_, to)| to);
        // The first of its towns to have one.
        let town = loop {
            world.advance_day();
            if let Some(town) = (0..world.town_count()).find(|&town| keeps(&world, town).is_some())
            {
                break town;
            }
            assert!(
                world.month() < 80 * 12,
                "eighty years with nothing to remember"
            );
        };
        let next = |world: &World| keeps(world, town);
        let lines = |world: &World| {
            let lines = sheet(world, town)
                .right
                .into_iter()
                .filter_map(|item| match item {
                    Item::Line(text, _) => Some(text),
                    _ => None,
                });
            lines.collect::<Vec<_>>().join(" ")
        };
        assert!(sheet(&world, town).right.contains(&heading));
        while next(&world) != Some(1) {
            world.advance_day();
        }
        assert!(
            lines(&world).contains("Mañana recuerda "),
            "{}",
            lines(&world)
        );
        world.advance_day();
        let text = lines(&world);
        assert!(
            text.contains("Hoy recuerda ") && text.contains(" % del pueblo"),
            "{text}"
        );
    }

    #[test]
    fn a_town_tells_its_customs_and_who_keeps_them() {
        let options = CampaignOptions {
            customs: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
        let begun = |world: &World| {
            let campaign = world.campaign().unwrap();
            let mut towns = 0..world.town_count();
            towns.find(|&town| campaign.customs(town).any(|custom| custom.times > 1))
        };
        let town = loop {
            world.advance_day();
            if let Some(town) = begun(&world) {
                break town;
            }
            assert!(world.month() < 60 * 12, "sixty years without a custom");
        };
        let campaign = world.campaign().unwrap();
        let lines = sheet(&world, town).right.into_iter();
        let lines = lines.filter_map(|item| match item {
            Item::Line(text, _) => Some(text),
            _ => None,
        });
        let text = lines.collect::<Vec<_>>().join(" ");
        for custom in campaign.customs(town) {
            let founder = world.person(custom.founder).name(custom.founder);
            assert!(
                text.contains(&format!("La empezó {founder} en el año")),
                "{text}"
            );
        }
        assert!(text.contains(" Toca "), "{text}");
    }
}

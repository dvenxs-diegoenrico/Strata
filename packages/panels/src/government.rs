//! Gobierno: who rules a town, how legitimate they are, its laws, its groups and its neighbours.
//! The town's orders against a coming disaster (dikes, quarantine, evacuation, firebreaks) show
//! as buttons while the simulation allows them.
use strata_sim::calendar::{DAYS_PER_MONTH, MONTHS_PER_YEAR};
use strata_sim::campaign::{Campaign, KeptDay, GROUPS, STATUTE_COUNT};
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{capital, wrap};

/// The warnings a town is under (floods, outbreaks, eruptions, fires), each with whether it is
/// urgent. Days are shown within the year, as the native panel does.
pub fn watches(campaign: &Campaign, town: usize) -> Vec<(String, bool)> {
    let year = DAYS_PER_MONTH * MONTHS_PER_YEAR;
    let day = |day: u32, near: bool| {
        let day = day % year + 1;
        if near {
            format!("hacia el día {day}")
        } else {
            format!("el día {day}")
        }
    };
    dangers(campaign, town, day)
        .into_iter()
        .map(|danger| (danger.text, danger.urgent))
        .collect()
}

/// What threatens a town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Threat {
    Flood,
    Outbreak,
    Eruption,
    Fire,
}

pub struct Danger {
    pub threat: Threat,
    pub text: String,
    /// It is certain, or it is already here.
    pub urgent: bool,
}

/// The dangers a town knows of. `when` words the day, told that day and whether it is only a rough
/// guess: the government panel gives the day of the year, the warnings over the island how many
/// days are left.
pub fn dangers(
    campaign: &Campaign,
    town: usize,
    when: impl Fn(u32, bool) -> String,
) -> Vec<Danger> {
    let mut out = Vec::new();
    let mut add = |threat, urgent, text: String, answer: Option<&str>| {
        let text = match answer {
            Some(answer) => format!("{text} ({answer})"),
            None => text,
        };
        out.push(Danger {
            threat,
            text,
            urgent,
        });
    };
    if let Some(watch) = campaign.flood_watch(town) {
        let day = when(watch.day, false);
        let text = if watch.urgent {
            format!("URGENTE: crecida segura {day}")
        } else {
            format!("Pronóstico: posible crecida {day}")
        };
        let answer = watch.dikes.then_some("diques en obra");
        add(Threat::Flood, watch.urgent, text, answer);
    }
    if let Some(watch) = campaign.epidemic_watch(town) {
        let text = if watch.started {
            format!("BROTE: {} enfermos", watch.sick)
        } else {
            format!("Aviso: posible brote {}", when(watch.day, true))
        };
        let answer = watch.quarantine.then_some("en cuarentena");
        add(Threat::Outbreak, watch.started, text, answer);
    }
    if let Some(watch) = campaign.volcano_watch(town) {
        let day = when(watch.day, false);
        let text = if watch.urgent {
            format!("URGENTE: erupción segura {day}")
        } else {
            format!("Señales: posible erupción {day}")
        };
        let answer = watch.evacuated.then_some("evacuando");
        add(Threat::Eruption, watch.urgent, text, answer);
    }
    if let Some(watch) = campaign.fire_watch(town) {
        let day = when(watch.day, false);
        let text = if watch.urgent {
            format!("URGENTE: incendio seguro {day}")
        } else {
            format!("Aviso: posible incendio {day}")
        };
        let answer = watch.firebreak.then_some("cortafuegos");
        add(Threat::Fire, watch.urgent, text, answer);
    }
    out
}

pub fn sheet(world: &World, town: usize) -> Sheet {
    let town = town.min(world.town_count() - 1);
    let mut sheet = Sheet::new("Gobierno");
    sheet.tabs = TOWN_NAMES
        .iter()
        .take(world.town_count())
        .map(|&t| t.into())
        .collect();
    sheet.tab = town;
    let Some(campaign) = world.campaign() else {
        sheet.line("Esta partida no lleva gobierno.", Tone::Muted);
        return sheet;
    };
    let Some(seat) = campaign.seat(town) else {
        sheet.line("Este pueblo no tiene gobernante.", Tone::Muted);
        return sheet;
    };
    sheet.subtitle = format!(
        "Gobierna {} desde el año {}",
        world.person(seat.ruler).name(seat.ruler),
        seat.since_day / (DAYS_PER_MONTH * MONTHS_PER_YEAR) + 1
    );
    let left = &mut sheet.left;
    left.push(Item::Meter {
        name: "Legitimidad".into(),
        value: seat.legitimacy,
        max: 1_000,
    });
    if campaign.unrest_enabled() {
        left.push(Item::Meter {
            name: "Descontento".into(),
            value: campaign.unrest(town),
            max: 1_000,
        });
    }
    left.push(Item::Line(
        format!("Tesoro del pueblo: {} monedas", campaign.treasury(town)),
        Tone::Plain,
    ));
    left.push(Item::Gap);
    left.push(Item::Heading("Leyes vigentes".into()));
    for (which, &law) in seat.laws.iter().enumerate().take(STATUTE_COUNT) {
        left.push(Item::Line(Campaign::statute_text(which, law), Tone::Plain));
    }
    left.push(Item::Gap);
    left.push(Item::Heading("Peso de cada grupo".into()));
    let clout = campaign.clout(town);
    for (i, name) in GROUPS.iter().enumerate() {
        left.push(Item::Meter {
            name: (*name).into(),
            value: clout.clout[i],
            max: 1_000,
        });
    }
    if let Some(rising) = campaign.rebellion(town) {
        left.push(Item::Line(
            format!("Rebelión en curso: ronda {}", rising.rounds),
            Tone::Alarm,
        ));
    }
    lending(campaign, town, left);
    provisions(world, campaign, town, left);
    let right = &mut sheet.right;
    let warnings = watches(campaign, town);
    if !warnings.is_empty() {
        right.push(Item::Heading("Avisos".into()));
        for (text, urgent) in warnings {
            right.push(Item::Line(
                text,
                if urgent { Tone::Alarm } else { Tone::Accent },
            ));
        }
        right.push(Item::Gap);
    }
    right.push(Item::Heading("Relaciones".into()));
    for other in (0..world.town_count()).filter(|&t| t != town) {
        let note = if campaign.at_war(town, other) {
            " · en guerra"
        } else if campaign.has_pact(town, other) {
            " · pacto"
        } else {
            ""
        };
        right.push(Item::Line(
            format!(
                "{} {:+}{note}",
                TOWN_NAMES[other],
                campaign.relation(town, other)
            )
            .replace('-', "−"),
            Tone::Plain,
        ));
    }
    right.push(Item::Gap);
    right.push(Item::Heading("Guerras".into()));
    let mut peace = true;
    for war in campaign
        .wars()
        .iter()
        .filter(|w| w.attacker == town || w.defender == town)
    {
        peace = false;
        right.push(Item::Line(
            format!(
                "{} contra {} (mes {})",
                TOWN_NAMES[war.attacker], TOWN_NAMES[war.defender], war.rounds
            ),
            Tone::Alarm,
        ));
    }
    if peace {
        right.push(Item::Line("En paz.".into(), Tone::Muted));
    }
    knowledge(world, campaign, town, right);
    memory(world, campaign, town, right);
    for (label, allowed, command) in [
        (
            "Levantar diques",
            world.can_build_dikes(town),
            Command::Dikes(town),
        ),
        (
            "Cuarentena",
            world.can_quarantine(town),
            Command::Quarantine(town),
        ),
        ("Evacuar", world.can_evacuate(town), Command::Evacuate(town)),
        (
            "Cortafuegos",
            world.can_cut_firebreak(town),
            Command::Firebreak(town),
        ),
        (
            "Abrir el pósito",
            world.can_open_posito(town),
            Command::Posito(town),
        ),
        (
            "Acuñar moneda",
            world.can_order_mint(town),
            Command::Mint(town),
        ),
        (
            "Dar carta de pueblo",
            world.can_grant_charter(town),
            Command::Charter(town),
        ),
    ] {
        if allowed.is_ok() {
            sheet.buttons.push((label.into(), Action::Run(command)));
        }
    }
    if crate::rule::offered(world, town) {
        sheet.buttons.push(("Quién lleva qué".into(), Action::Rule));
    }
    if crate::goods::offered(world, town) {
        let page = ("Del campo a la mesa".into(), Action::Goods);
        sheet.buttons.push(page);
    }
    sheet
}

/// The badge of each era in the packed icon sheet (`data/art/recipes/era_signifiers.json`).
pub fn era_badge(era: &str) -> &'static str {
    match era {
        "agrarian-civic" => "era-agrarian",
        "mercantile-industrial" => "era-industrial",
        "grid-broadcast" => "era-grid",
        "internet-network" => "era-network",
        "automated-bio" => "era-bio",
        "strata-horizon" => "era-horizon",
        _ => "era-origins",
    }
}

/// How the town lends, what its homes owe, and its bank if it has one (credit rules).
fn lending(campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    if !campaign.credit_enabled() {
        return;
    }
    out.push(Item::Gap);
    out.push(Item::Heading("Crédito".into()));
    let mut line = |text: String, tone| out.push(Item::Line(text, tone));
    let (_, how) = campaign.credit_stage(town);
    line(format!("Aquí {how}."), Tone::Muted);
    let credit = campaign.town_credit(town);
    if credit.debtors == 0 {
        line("Nadie debe nada.".into(), Tone::Plain);
    } else {
        line(
            format!(
                "Hogares con deudas: {} · deben {} monedas",
                credit.debtors, credit.outstanding
            ),
            Tone::Plain,
        );
    }
    if credit.in_default > 0 {
        line(
            format!("Hogares embargados: {}", credit.in_default),
            Tone::Accent,
        );
    }
    let bank = campaign.bank(town);
    if bank.open && bank.depositors > 0 {
        line(
            format!(
                "Banco: {} en caja para {} en depósitos",
                bank.vault, bank.deposits
            ),
            Tone::Plain,
        );
    } else if bank.runs > 0 && !bank.open {
        line("El banco quebró y sigue cerrado.".into(), Tone::Alarm);
    }
}

/// What the town does when its grain runs low, and what it owes for grain (provision rules).
fn provisions(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let Some(policy) = campaign.grain_policy(world, town) else {
        return;
    };
    out.push(Item::Gap);
    out.push(Item::Heading("Abasto".into()));
    let mut line = |text: String, tone| out.push(Item::Line(text, tone));
    let pays = match (policy.levies, policy.charity) {
        (true, _) => "lo pagan los ricos con una derrama",
        (_, true) => "lo pagan las limosnas de los devotos",
        _ => "lo paga el negocio del pueblo",
    };
    line(
        format!(
            "Compra grano fuera si le quedan menos de {} días; {pays}.",
            policy.act_below
        ),
        Tone::Muted,
    );
    let gives = if policy.charity {
        ", y da de comer gratis a un pueblo hambriento"
    } else {
        ""
    };
    line(
        format!("Vende lo que pasa de {} días{gives}.", policy.keep_days),
        Tone::Muted,
    );
    for debt in campaign.town_debts() {
        if debt.debtor == town {
            line(
                format!(
                    "Debe {} monedas de grano a {}",
                    debt.owed, TOWN_NAMES[debt.creditor]
                ),
                Tone::Accent,
            );
        } else if debt.creditor == town {
            line(
                format!(
                    "{} le debe {} monedas de grano",
                    TOWN_NAMES[debt.debtor], debt.owed
                ),
                Tone::Plain,
            );
        }
    }
}

/// The days the town keeps: the next one, what it has become and who still remembers.
fn memory(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let Some((next, to)) = campaign.next_kept(town) else {
        return;
    };
    out.push(Item::Gap);
    out.push(Item::Heading("Memoria".into()));
    let mut line = |text: String, tone| {
        for line in wrap(&text, 46) {
            out.push(Item::Line(line, tone));
        }
    };
    let when = |to: u32| match to {
        1 => "mañana".to_owned(),
        _ => format!("dentro de {to} días"),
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

/// The island's era and what this town knows, when the discovery layer is on: a bar per field
/// towards its next technique, the share of adults who read (letters ladder), and the
/// techniques the town holds.
fn knowledge(world: &World, campaign: &Campaign, town: usize, out: &mut Vec<Item>) {
    let Some((era, label)) = campaign.current_era() else {
        return;
    };
    out.push(Item::Gap);
    out.push(Item::Heading("Saber".into()));
    out.push(Item::Badge {
        icon: era_badge(era),
        text: format!("Era de la isla: {label}"),
    });
    for field in campaign.field_progress(town) {
        let (name, max) = match field.next {
            Some((next, threshold)) => (format!("{}: hacia {next}", field.label), threshold),
            None => (
                format!("{} (todo dominado)", field.label),
                field.points.max(1),
            ),
        };
        out.push(Item::Meter {
            name,
            value: field.points.min(max),
            max,
        });
    }
    if let Some(permille) = campaign.literacy_permille(world, town) {
        out.push(Item::Meter {
            name: format!("saben leer (adultos, {} %)", permille / 10),
            value: permille,
            max: 1_000,
        });
    }
    let held = campaign.technique_labels(town);
    if held.is_empty() {
        out.push(Item::Line(
            "Aún no domina ninguna técnica.".into(),
            Tone::Muted,
        ));
    } else {
        for line in wrap(&format!("Domina: {}.", held.join(", ")), 46) {
            out.push(Item::Line(line, Tone::Plain));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{era_ids, CampaignOptions, Difficulty};

    #[test]
    fn every_era_has_its_own_badge_in_the_packed_sheet() {
        let manifest = include_str!("../../../assets/packed/manifest.json");
        let mut seen = Vec::new();
        for era in era_ids() {
            let badge = era_badge(era);
            assert!(
                manifest.contains(&format!("\"icon_system_origins_{badge}_intact\"")),
                "{era}: no {badge} badge packed"
            );
            assert!(!seen.contains(&badge), "{era} shares {badge}");
            seen.push(badge);
        }
    }

    #[test]
    fn the_government_shows_the_era_and_what_the_town_knows() {
        let mut world =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        // Five years of months: knowledge has started to gather.
        for _ in 0..60 {
            world.advance();
        }
        let sheet = sheet(&world, 0);
        assert!(sheet.right.contains(&Item::Heading("Saber".into())));
        assert!(sheet.right.iter().any(|item| matches!(
            item,
            Item::Badge { icon, text } if icon.starts_with("era-") && text.starts_with("Era de la isla:")
        )));
        let meters = sheet
            .right
            .iter()
            .filter(|item| matches!(item, Item::Meter { value, max, .. } if value <= max))
            .count();
        assert_eq!(meters, 5, "one bar per field of knowledge, and the readers");
        assert!(sheet.right.iter().any(|item| matches!(
            item,
            Item::Meter { name, max: 1_000, .. } if name.starts_with("saben leer")
        )));
        let off = CampaignOptions {
            discoveries: false,
            ..CampaignOptions::GAME
        };
        let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, off);
        assert!(!sheet_of(&world).contains(&Item::Heading("Saber".into())));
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
    fn the_government_shows_how_the_town_provides() {
        let mut world =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..24 {
            world.advance();
        }
        let left = sheet(&world, 0).left;
        assert!(left.contains(&Item::Heading("Abasto".into())));
        let policy = world.campaign().unwrap().grain_policy(&world, 0).unwrap();
        let says = |what: &str| {
            left.iter()
                .any(|item| matches!(item, Item::Line(text, _) if text.contains(what)))
        };
        assert!(says(&format!("menos de {} días", policy.act_below)));
        assert!(says(&format!("pasa de {} días", policy.keep_days)));
        let off = CampaignOptions {
            provision: false,
            ..CampaignOptions::GAME
        };
        let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, off);
        assert!(!sheet(&world, 0)
            .left
            .contains(&Item::Heading("Abasto".into())));
    }

    #[test]
    fn the_government_shows_how_the_town_lends() {
        let mut world =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..24 {
            world.advance();
        }
        let town = (0..world.town_count())
            .find(|&town| world.campaign().unwrap().town_credit(town).debtors > 0)
            .expect("somebody owes something after two years");
        let left = sheet(&world, town).left;
        assert!(left.contains(&Item::Heading("Crédito".into())));
        let owed = world.campaign().unwrap().town_credit(town).outstanding;
        let says = |what: &str| {
            left.iter()
                .any(|item| matches!(item, Item::Line(text, _) if text.contains(what)))
        };
        assert!(says("se fía de palabra") && says(&format!("deben {owed} monedas")));
        let off = CampaignOptions {
            credit: false,
            ..CampaignOptions::GAME
        };
        let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, off);
        assert!(!sheet(&world, 0)
            .left
            .contains(&Item::Heading("Crédito".into())));
    }

    fn sheet_of(world: &World) -> Vec<Item> {
        sheet(world, 0).right
    }
}

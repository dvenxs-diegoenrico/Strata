//! Gobierno: who rules a town, how legitimate they are, its laws, its groups and its neighbours.
//! The town's orders against a coming disaster (dikes, quarantine, evacuation, firebreaks) show
//! as buttons while the simulation allows them.
use strata_sim::calendar::{DAYS_PER_MONTH, MONTHS_PER_YEAR};
use strata_sim::campaign::{Campaign, GROUPS, STATUTE_COUNT};
use strata_sim::demo_world::{World, TOWN_COUNT, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};

/// The warnings a town is under (floods, outbreaks, eruptions, fires), each with whether it is
/// urgent. Days are shown within the year, as the native panel does.
pub fn watches(campaign: &Campaign, town: usize) -> Vec<(String, bool)> {
    let year = DAYS_PER_MONTH * MONTHS_PER_YEAR;
    let mut out = Vec::new();
    if let Some(watch) = campaign.flood_watch(town) {
        let text = if watch.urgent {
            format!("URGENTE: crecida segura el día {}", watch.day % year + 1)
        } else {
            format!(
                "Pronóstico: posible crecida el día {}",
                watch.day % year + 1
            )
        };
        let text = if watch.dikes {
            format!("{text} (diques en obra)")
        } else {
            text
        };
        out.push((text, watch.urgent));
    }
    if let Some(watch) = campaign.epidemic_watch(town) {
        let text = if watch.started {
            format!("BROTE: {} enfermos", watch.sick)
        } else {
            format!("Aviso: posible brote hacia el día {}", watch.day % year + 1)
        };
        let text = if watch.quarantine {
            format!("{text} (en cuarentena)")
        } else {
            text
        };
        out.push((text, watch.started));
    }
    if let Some(watch) = campaign.volcano_watch(town) {
        let text = if watch.urgent {
            format!("URGENTE: erupción segura el día {}", watch.day % year + 1)
        } else {
            format!("Señales: posible erupción el día {}", watch.day % year + 1)
        };
        let text = if watch.evacuated {
            format!("{text} (evacuando)")
        } else {
            text
        };
        out.push((text, watch.urgent));
    }
    if let Some(watch) = campaign.fire_watch(town) {
        let text = if watch.urgent {
            format!("URGENTE: incendio seguro el día {}", watch.day % year + 1)
        } else {
            format!("Aviso: posible incendio el día {}", watch.day % year + 1)
        };
        let text = if watch.firebreak {
            format!("{text} (cortafuegos)")
        } else {
            text
        };
        out.push((text, watch.urgent));
    }
    out
}

pub fn sheet(world: &World, town: usize) -> Sheet {
    let town = town.min(TOWN_COUNT - 1);
    let mut sheet = Sheet::new("Gobierno");
    sheet.tabs = TOWN_NAMES.iter().map(|&t| t.into()).collect();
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
    for other in (0..TOWN_COUNT).filter(|&t| t != town) {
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
    ] {
        if allowed.is_ok() {
            sheet.buttons.push((label.into(), Action::Run(command)));
        }
    }
    sheet
}

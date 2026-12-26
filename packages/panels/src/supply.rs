//! Abasto: el grano de un pueblo, quién comió el último día y por qué no, los envíos desde los
//! otros pueblos (por tierra o en barco) y el reparto de emergencia, como el panel de abasto del
//! juego de macroquad.
use strata_sim::campaign::{FoodReport, RATIONS_COST};
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};

/// Share of the day's food left uncovered, in percent, from which a town is in shortage.
pub const SHORTAGE: u32 = 15;

/// Why the day's rations fell short: grain missing from the stores, or households that could not
/// pay for grain that was there. `None` when nothing was missed.
pub fn hunger_cause(report: FoodReport) -> Option<&'static str> {
    match (report.missing_grain, report.unaffordable) {
        (0, 0) => None,
        (grain, coins) if coins >= grain => Some("falta de monedas"),
        _ => Some("falta de grano"),
    }
}

/// The towns that could send grain to `town`.
pub fn donors(world: &World, town: usize) -> impl Iterator<Item = usize> {
    (0..world.town_count()).filter(move |&from| from != town)
}

/// Days by sea between two towns in use, `None` when they share an island.
pub fn sea_days(world: &World, from: usize, to: usize) -> Option<u32> {
    world
        .campaign()
        .and_then(|campaign| campaign.sea_days(from, to))
}

pub fn sheet(world: &World, town: usize) -> Sheet {
    let town = town.min(world.town_count() - 1);
    let Some(campaign) = world.campaign() else {
        let mut sheet = Sheet::new(format!("Abasto de {}", TOWN_NAMES[town]));
        sheet.line("El abasto diario llega con la campaña.", Tone::Muted);
        return sheet;
    };
    let report = campaign.food_report(town);
    let urgent = report.is_some_and(|data| data.shortage_percent() >= SHORTAGE);
    let place = &world.towns()[town];
    let mut sheet = Sheet::new(format!(
        "{} {}",
        if urgent { "Escasez en" } else { "Abasto de" },
        TOWN_NAMES[town]
    ));
    sheet.subtitle = format!(
        "{} de grano en almacén · precio {} monedas",
        place.grain,
        place.market.price()
    );
    sheet.tabs = TOWN_NAMES
        .iter()
        .take(world.town_count())
        .map(|&t| t.into())
        .collect();
    sheet.tab = town;

    if let Some(site) = campaign.terrain().towns.get(town) {
        let adjustment = campaign.grain_percent(town) as i32 - 100;
        let climate = campaign.terrain().climate.is_some();
        sheet.line(
            if climate {
                format!(
                    "Cosecha {adjustment:+} % · agua dulce +{} pts",
                    campaign.freshwater_bonus(town)
                )
            } else {
                format!("Terreno · {adjustment:+} % a la cosecha")
            },
            Tone::Accent,
        );
        let potential = site.yields;
        let mut resources = format!(
            "Madera {} · piedra {} · metal {}",
            potential.wood, potential.stone, potential.metal
        );
        if climate && potential.salt > 0 {
            resources.push_str(&format!(" · sal {}", potential.salt));
        }
        sheet.line(resources, Tone::Muted);
        sheet.left.push(Item::Gap);
    }

    sheet.left.push(Item::Heading("Último día".into()));
    if let Some(data) = report {
        let shortage = data.shortage_percent();
        let drought = place.drought();
        let mut harvest = if data.drought_loss > 0 {
            format!(
                "Cosecha {} · {} menos por sequía",
                data.harvest, data.drought_loss
            )
        } else if drought {
            format!("Cosecha {} · sequía activa", data.harvest)
        } else {
            format!("Cosecha {} de grano", data.harvest)
        };
        if campaign.terrain().climate.is_some() {
            harvest.push_str(&format!(
                " · pesca {}/{}",
                data.fish_served, data.fish_caught
            ));
        }
        sheet.line(harvest, if drought { Tone::Accent } else { Tone::Muted });
        sheet.left.push(Item::Meter {
            name: "Alimento cubierto".into(),
            value: data.covered(),
            max: data.demand.max(1),
        });
        sheet.line(
            format!("{shortage} % sin cubrir"),
            if urgent { Tone::Alarm } else { Tone::Good },
        );
        sheet.line(
            format!(
                "Faltó grano: {} · faltaron monedas: {} · repartido: {}",
                data.missing_grain, data.unaffordable, data.distributed
            ),
            Tone::Muted,
        );
        if urgent {
            let advice = if data.unaffordable >= data.missing_grain {
                "La mayoría no pudo pagar: un reparto de emergencia les da de comer."
            } else if donors(world, town).any(|from| world.grain_offer(from, town) > 0) {
                "Falta grano: otros pueblos pueden enviar parte de su reserva."
            } else {
                "Falta grano: una bendición de cosecha aumenta la producción."
            };
            sheet.line(advice, Tone::Accent);
        }
    } else {
        sheet.line(
            "Avanza un día para ver qué hogares pudieron comer.",
            Tone::Muted,
        );
    }
    let hungry = report.map_or(0, |data| data.severe_hunger);
    let deaths = campaign.town_deaths(town);
    sheet.line(
        format!(
            "Hambre grave: {hungry} · fallecidos {} ({} por hambre)",
            deaths.total, deaths.hunger
        ),
        if hungry > 0 { Tone::Alarm } else { Tone::Muted },
    );
    let island = campaign.hunger_deaths();
    sheet.line(
        format!(
            "En la isla murieron de hambre {} sin grano y {} sin monedas",
            island.no_grain, island.unaffordable
        ),
        Tone::Muted,
    );

    sheet.left.push(Item::Gap);
    sheet
        .left
        .push(Item::Heading("Reparto de emergencia".into()));
    let remaining = campaign.ration_days(town);
    if remaining > 0 {
        sheet.line(
            format!("Reparto activo · quedan {remaining} días"),
            Tone::Good,
        );
    } else if world.providence() >= RATIONS_COST && !world.finished() {
        sheet.left.push(Item::Row {
            lead: "Abrir reparto".into(),
            text: format!("{RATIONS_COST} pt · hasta siete días"),
            action: Action::Run(Command::Rations(town)),
            selected: false,
        });
    } else {
        sheet.line(
            format!("Abrir reparto · {RATIONS_COST} pt · te falta providencia"),
            Tone::Muted,
        );
    }
    sheet.line(
        "Usa el almacén para alimentar a quien no puede pagar.",
        Tone::Muted,
    );

    sheet
        .right
        .push(Item::Heading("Traer grano de otro pueblo".into()));
    sheet.right.push(Item::Line(
        "Cada origen guarda una semana de reserva.".into(),
        Tone::Muted,
    ));
    for from in donors(world, town) {
        let amount = world.grain_offer(from, town);
        let lead = TOWN_NAMES[from].to_string();
        if amount == 0 {
            let why = if campaign.shipped_today(from) {
                "ya envió hoy"
            } else {
                "sin excedente"
            };
            sheet
                .right
                .push(Item::Line(format!("{lead} · {why}"), Tone::Muted));
            continue;
        }
        let text = match sea_days(world, from, town) {
            Some(days) => format!("barco {amount} · {days} d"),
            None => format!("enviar {amount}"),
        };
        sheet.right.push(Item::Row {
            lead,
            text,
            action: Action::Run(Command::Grain(from, town)),
            selected: false,
        });
    }
    if let Some(cargo) = campaign
        .sea_cargo()
        .iter()
        .filter(|cargo| cargo.to == town)
        .min_by_key(|cargo| cargo.arrival)
    {
        sheet.right.push(Item::Gap);
        sheet.right.push(Item::Line(
            format!(
                "Próximo barco: {} de grano desde {}, llega en {} días",
                cargo.grain,
                TOWN_NAMES[cargo.from],
                cargo.arrival - campaign.day()
            ),
            Tone::Accent,
        ));
    }
    relocation(&mut sheet, world, town);
    sheet
}

/// Whose household moves when the player relocates one out of `town`: the followed life if it
/// lives there, otherwise the town's first resident (as in the macroquad game).
pub fn mover(world: &World, town: usize) -> Option<usize> {
    world
        .campaign()
        .and_then(|campaign| campaign.followed())
        .filter(|&id| {
            let person = world.person(id);
            person.died.is_none() && person.town == town
        })
        .or_else(|| world.villager(town, None))
}

/// "Trasladar un hogar": while a drought lasts, one household a week can move by land to a town
/// of its island that has water, food and room.
fn relocation(sheet: &mut Sheet, world: &World, town: usize) {
    let (Some(campaign), true) = (world.campaign(), world.towns()[town].drought()) else {
        return;
    };
    sheet.right.push(Item::Gap);
    sheet.right.push(Item::Heading("Trasladar un hogar".into()));
    let Some(resident) = mover(world, town) else {
        sheet.right.push(Item::Line(
            "No queda nadie para trasladar.".into(),
            Tone::Muted,
        ));
        return;
    };
    sheet.right.push(Item::Line(
        format!(
            "Hogar de {} · la sequía permite un traslado por semana",
            world.person(resident).name(resident)
        ),
        Tone::Muted,
    ));
    let island = |t: usize| world.campaign().map(|campaign| campaign.island(t));
    for to in (0..world.town_count()).filter(|&to| to != town && island(to) == island(town)) {
        let place = &world.towns()[to];
        let water = campaign.well(to).map_or(0, |well| well.water);
        let hungry = campaign
            .food_report(to)
            .map_or(0, |report| report.shortage_percent());
        let facts = format!(
            "cupo {} · agua {water} % · {hungry} % sin ración",
            place.available_capacity()
        );
        match world.relocation_plan(resident, to) {
            Ok(plan) => sheet.right.push(Item::Row {
                lead: TOWN_NAMES[to].into(),
                text: format!("{} personas · {facts}", plan.members),
                action: Action::Run(Command::Relocate(resident, to)),
                selected: false,
            }),
            Err(why) => {
                sheet.right.push(Item::Line(
                    format!("{} · {facts}", TOWN_NAMES[to]),
                    Tone::Muted,
                ));
                sheet.right.push(Item::Line(why.into(), Tone::Muted));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(missing_grain: u32, unaffordable: u32) -> FoodReport {
        FoodReport {
            demand: 100,
            missing_grain,
            unaffordable,
            ..FoodReport::default()
        }
    }

    #[test]
    fn the_dominant_cause_of_a_shortfall_is_named() {
        assert_eq!(hunger_cause(report(0, 0)), None);
        assert_eq!(hunger_cause(report(0, 7)), Some("falta de monedas"));
        assert_eq!(hunger_cause(report(9, 2)), Some("falta de grano"));
        assert_eq!(hunger_cause(report(5, 5)), Some("falta de monedas"));
    }
}

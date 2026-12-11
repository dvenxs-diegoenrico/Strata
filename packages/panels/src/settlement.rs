//! Puerto: al empezar una partida se elige dónde fundarlo, y después su cuadrilla levanta un
//! huerto y una pesquería en casillas de su territorio. Es el planificador de asentamientos del
//! juego de macroquad: la ficha lee qué casillas se pueden usar y la orden vuelve como mandato.
use strata_sim::campaign::{Campaign, WorkKind};
use strata_sim::demo_world::World;
use strata_sim::terrain::{Freshwater, Tile};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::wrap;

/// Spanish name of each biome, by id.
pub const BIOMES: [&str; 10] = [
    "Mar", "Montaña", "Glaciar", "Tundra", "Desierto", "Estepa", "Selva", "Pantano", "Bosque",
    "Llanura",
];

pub fn tile_name(tile: &Tile) -> &'static str {
    match tile.freshwater {
        Freshwater::River => "Río",
        Freshwater::Lake => "Lago",
        Freshwater::None => BIOMES
            .get(usize::from(tile.biome))
            .copied()
            .unwrap_or("Tierra"),
    }
}

/// The work the planner's tab stands for.
pub fn kind_of(tab: usize) -> WorkKind {
    WorkKind::ALL[tab.min(WorkKind::ALL.len() - 1)]
}

/// Whether the crew is free to start `kind`: nothing under way and no such work yet.
fn crew_free(campaign: &Campaign, kind: WorkKind) -> bool {
    !campaign
        .works()
        .iter()
        .any(|work| work.ready_day > campaign.day() || work.kind == kind)
}

/// The tiles the player may pick now: where Puerto can be founded at the start, then where the
/// crew can build `kind`.
pub fn sites(campaign: &Campaign, kind: WorkKind) -> Vec<usize> {
    if campaign.can_found_puerto() {
        return campaign
            .founding_sites()
            .iter()
            .enumerate()
            .filter_map(|(index, &open)| open.then_some(index))
            .collect();
    }
    if !crew_free(campaign, kind) {
        return Vec::new();
    }
    (0..campaign.terrain().tiles.len())
        .filter(|&index| campaign.work_bonus(index, kind).is_ok())
        .collect()
}

fn usable(campaign: &Campaign, kind: WorkKind, tile: usize) -> bool {
    if campaign.can_found_puerto() {
        campaign
            .founding_sites()
            .get(tile)
            .copied()
            .unwrap_or(false)
    } else {
        crew_free(campaign, kind) && campaign.work_bonus(tile, kind).is_ok()
    }
}

pub fn sheet(world: &World, tab: usize, selected: Option<usize>) -> Sheet {
    let Some(campaign) = world.campaign() else {
        let mut sheet = Sheet::new("Puerto");
        sheet.line("Esta partida no tiene obras.", Tone::Muted);
        return sheet;
    };
    let founding = campaign.can_found_puerto();
    let kind = kind_of(tab);
    let terrain = campaign.terrain();
    let mut sheet = Sheet::new(if founding {
        "Fundar Puerto"
    } else {
        "Obras de Puerto"
    });
    if founding {
        sheet.subtitle = "La partida empieza cuando Puerto tenga sitio".into();
        sheet.line(
            "Elige una casilla resaltada en la isla principal.",
            Tone::Plain,
        );
        sheet.line(
            "El terreno cercano determina qué podrás producir.",
            Tone::Muted,
        );
    } else {
        sheet.subtitle = format!(
            "Una cuadrilla ocupa {} % del trabajo productivo",
            campaign.crew_percent()
        );
        sheet.tabs = WorkKind::ALL
            .iter()
            .map(|kind| match kind {
                WorkKind::Farm => "Huerto".to_string(),
                WorkKind::Fishery => "Pesquería".to_string(),
            })
            .collect();
        sheet.tab = tab.min(WorkKind::ALL.len() - 1);
        sheet.line(
            match kind {
                WorkKind::Farm => "Siembra a 4 casillas o menos del agua dulce.",
                WorkKind::Fishery => "Construye junto a una casilla de agua con peces.",
            },
            Tone::Muted,
        );
    }
    sheet.left.push(Item::Gap);
    let blocked = if founding || crew_free(campaign, kind) {
        None
    } else if campaign
        .works()
        .iter()
        .any(|work| work.ready_day > campaign.day())
    {
        Some("La cuadrilla está trabajando.")
    } else {
        Some("Puerto ya tiene esta obra.")
    };
    match (
        blocked,
        selected.and_then(|index| Some((index, terrain.tiles.get(index)?))),
    ) {
        (Some(message), _) => sheet.line(message, Tone::Accent),
        (None, Some((index, tile))) => {
            sheet.left.push(Item::Heading(format!(
                "{} · casilla {}, {}",
                tile_name(tile),
                index % terrain.width + 1,
                index / terrain.width + 1
            )));
            if founding {
                let access = terrain.water_access(index).unwrap_or_default();
                let far = |n: Option<u8>| n.map_or("lejos".to_string(), |n| format!("a {n}"));
                sheet.line(
                    format!(
                        "Río {} · Lago {} · Suelo {}",
                        far(access.river),
                        far(access.lake),
                        tile.yields().food
                    ),
                    Tone::Muted,
                );
                let (hint, tone) = if !usable(campaign, kind, index) {
                    (
                        "Elige tierra habitable lejos de otros pueblos.",
                        Tone::Alarm,
                    )
                } else if access.river == Some(1) {
                    ("La ribera protege a Puerto de la sequía.", Tone::Good)
                } else if access.lake.is_some_and(|n| n <= 1) {
                    ("El lago cercano amortigua la sequía.", Tone::Good)
                } else {
                    (
                        "Busca un sitio junto al río para evitar sequías.",
                        Tone::Muted,
                    )
                };
                sheet.line(hint, tone);
            } else {
                match campaign.work_bonus(index, kind) {
                    Ok(bonus) => {
                        sheet.line(
                            match kind {
                                WorkKind::Farm => {
                                    format!("+{bonus} puntos al rendimiento del grano")
                                }
                                WorkKind::Fishery => {
                                    format!("+{bonus} % al rendimiento de la pesca")
                                }
                            },
                            Tone::Good,
                        );
                        sheet.line(format!("{} días de obra", kind.days()), Tone::Muted);
                    }
                    Err(error) => sheet.line(error, Tone::Alarm),
                }
            }
            if usable(campaign, kind, index) {
                let (label, command) = if founding {
                    ("Fundar aquí", Command::Found(index))
                } else {
                    ("Construir aquí", Command::Build(index, kind))
                };
                sheet.buttons.push((label.into(), Action::Run(command)));
            }
        }
        (None, None) => {
            let count = sites(campaign, kind).len();
            sheet.line("Pulsa una casilla de la isla.", Tone::Plain);
            sheet.line(
                format!("{count} casillas resaltadas sirven ahora."),
                Tone::Muted,
            );
        }
    }
    if !founding {
        sheet.right.push(Item::Heading("Obras".into()));
        if campaign.works().is_empty() {
            sheet.right.push(Item::Line(
                "Puerto todavía no tiene obras.".into(),
                Tone::Muted,
            ));
        }
        for work in campaign.works() {
            let remaining = work.ready_day.saturating_sub(campaign.day());
            let status = if remaining == 0 {
                "en producción".into()
            } else {
                format!("{remaining} días restantes")
            };
            sheet.right.push(Item::Line(
                format!("{} · {status}", work.kind.name()),
                Tone::Accent,
            ));
        }
        sheet.right.push(Item::Gap);
        for line in wrap(
            "Cada obra tarda unos días y, terminada, rinde todo el año. Solo hay una de cada tipo.",
            44,
        ) {
            sheet.right.push(Item::Line(line, Tone::Muted));
        }
    }
    sheet
}

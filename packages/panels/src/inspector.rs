//! El inspector de desarrollo: los números que la simulación lleva de un pueblo o de una casilla
//! (agua, lluvia, rendimiento, suelo), como el inspector del juego de macroquad.
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::terrain::Freshwater;

use crate::settlement::tile_name;
use crate::sheet::{Item, Sheet, Tone};

/// The last tab reads a tile; the ones before it, the towns in use.
pub fn tile_tab(world: &World) -> usize {
    world.town_count()
}

fn or_far(value: Option<u8>) -> String {
    value.map_or("—".into(), |n| n.to_string())
}

/// What the simulation knows of a town, as (label, value).
pub fn town_fields(world: &World, town: usize) -> Option<Vec<(&'static str, String)>> {
    let campaign = world.campaign()?;
    let place = world.towns().get(town)?;
    let weather = campaign.weather_status(town)?;
    let well = campaign.well(town)?;
    let food = campaign.food_report(town);
    let yes = |b: bool| {
        if b {
            "Sí".to_string()
        } else {
            "No".to_string()
        }
    };
    let food_of = |f: fn(strata_sim::campaign::FoodReport) -> u32| {
        food.map_or("—".to_string(), |report| f(report).to_string())
    };
    Some(vec![
        ("Río más cercano · hex", or_far(weather.water.river)),
        ("Lago más cercano · hex", or_far(weather.water.lake)),
        ("Protección", weather.protection.name().into()),
        ("Sequía activa", yes(place.drought())),
        (
            "Rendimiento por lluvia · %",
            weather.rainfall_yield.to_string(),
        ),
        ("Rendimiento efectivo · %", place.weather.to_string()),
        ("Próximo cambio · día", weather.next_day.to_string()),
        (
            "Próxima lluvia · %",
            weather.next_rainfall_yield.to_string(),
        ),
        (
            "Próximo rendimiento · %",
            weather.next_effective_yield.to_string(),
        ),
        (
            "Grano con decreto de sequía · %",
            campaign.drought_decree_yield(town).to_string(),
        ),
        ("Agua en el pozo", well.water.to_string()),
        (
            "Bono de agua dulce · pts",
            campaign.freshwater_bonus(town).to_string(),
        ),
        (
            "Rendimiento del terreno · %",
            campaign.grain_percent(town).to_string(),
        ),
        ("Grano cosechado ayer", food_of(|r| r.harvest)),
        ("Grano perdido por sequía", food_of(|r| r.drought_loss)),
        ("Raciones servidas de pesca", food_of(|r| r.fish_served)),
        ("Grano en almacén", place.grain.to_string()),
    ])
}

/// What the simulation knows of a tile, as (label, value), and its name.
pub fn tile_fields(world: &World, index: usize) -> Option<(String, Vec<(&'static str, String)>)> {
    let terrain = world.campaign()?.terrain();
    let tile = terrain.tiles.get(index)?;
    let water = terrain.water_access(index)?;
    let output = tile.yields();
    let (x, y) = (index % terrain.width, index / terrain.width);
    let surface = match tile.freshwater {
        Freshwater::River => "Río",
        Freshwater::Lake => "Lago",
        Freshwater::None if tile.is_sea() => "Mar",
        Freshwater::None => "Tierra",
    };
    let owner = tile.town.checked_sub(1).map_or("—".to_string(), |town| {
        TOWN_NAMES[usize::from(town)].to_string()
    });
    Some((
        format!("Casilla {x}, {y} · {}", tile_name(tile)),
        vec![
            ("Columna", x.to_string()),
            ("Fila", y.to_string()),
            ("Bioma · ID", tile.biome.to_string()),
            ("Pueblo", owner),
            ("Superficie", surface.into()),
            ("Elevación · 0–255", tile.elevation.to_string()),
            ("Temperatura · 0–255", tile.temperature.to_string()),
            ("Humedad · 0–255", tile.rainfall.to_string()),
            ("Fertilidad · 0–100", tile.fertility.to_string()),
            ("Río más cercano · hex", or_far(water.river)),
            ("Lago más cercano · hex", or_far(water.lake)),
            ("Potencial de grano", output.food.to_string()),
            (
                "Grano adicional por agua dulce",
                output.freshwater_food.to_string(),
            ),
            ("Potencial de pesca", output.fish.to_string()),
            ("Potencial de madera", output.wood.to_string()),
            ("Potencial de piedra", output.stone.to_string()),
            ("Potencial de metal", output.metal.to_string()),
            ("Potencial de sal", output.salt.to_string()),
        ],
    ))
}

pub fn sheet(world: &World, tab: usize, tile: Option<usize>) -> Sheet {
    let mut sheet = Sheet::new("Inspector de desarrollo");
    sheet.subtitle = format!("Semilla {} · tick {}", world.seed(), world.tick());
    sheet.tabs = TOWN_NAMES
        .iter()
        .take(world.town_count())
        .map(|name| name.to_string())
        .chain(["Casilla".to_string()])
        .collect();
    let tile_tab = tile_tab(world);
    sheet.tab = tab.min(tile_tab);
    let reading = if tab >= tile_tab {
        tile.and_then(|index| tile_fields(world, index))
    } else {
        town_fields(world, tab).map(|fields| (TOWN_NAMES[tab].to_string(), fields))
    };
    let Some((title, fields)) = reading else {
        sheet.line(
            if tab >= tile_tab {
                "Pulsa una casilla de la isla."
            } else {
                "Esta partida no lleva estos datos."
            },
            Tone::Plain,
        );
        return sheet;
    };
    sheet.left.push(Item::Heading(title));
    let half = fields.len().div_ceil(2);
    for (index, (label, value)) in fields.into_iter().enumerate() {
        let column = if index < half {
            &mut sheet.left
        } else {
            &mut sheet.right
        };
        column.push(Item::Line(format!("{label} · {value}"), Tone::Plain));
    }
    sheet
}

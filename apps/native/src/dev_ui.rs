use macroquad::prelude::*;
use serde_json::{json, Value};
use strata_sim::{
    demo_world::{World, TOWN_NAMES},
    terrain::Freshwater,
};

use crate::{button, hex_view, label, Demo, BACK, EDGE, GOLD, MAP, MUTED, PANEL, TEXT};

pub const OPEN: Rect = Rect::new(1137.0, 69.0, 117.0, 25.0);
const BODY: Rect = Rect::new(852.0, 111.0, 402.0, 728.0);
const CLOSE: Rect = Rect::new(1149.0, 125.0, 77.0, 30.0);
const TOWN: Rect = Rect::new(879.0, 164.0, 164.0, 32.0);
pub const TILE: Rect = Rect::new(1054.0, 164.0, 172.0, 32.0);
#[cfg(not(target_arch = "wasm32"))]
const COPY: Rect = Rect::new(879.0, 782.0, 150.0, 34.0);

#[derive(Default)]
pub struct Inspector {
    tiles: bool,
    tile: Option<usize>,
    message: Option<&'static str>,
}

struct Field {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    key: &'static str,
    label: &'static str,
    value: Value,
}

struct Reading {
    title: String,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    kind: &'static str,
    id: usize,
    fields: Vec<Field>,
}

impl Reading {
    #[cfg(not(target_arch = "wasm32"))]
    fn snapshot(self, world: &World) -> Value {
        let data: serde_json::Map<_, _> = self
            .fields
            .into_iter()
            .map(|field| (field.key.to_string(), field.value))
            .collect();
        json!({
            "seed": world.seed(), "tick": world.tick(), "kind": self.kind,
            "id": self.id, "title": self.title, "data": data,
        })
    }
}

fn field(key: &'static str, label: &'static str, value: impl Into<Value>) -> Field {
    Field {
        key,
        label,
        value: value.into(),
    }
}

fn town_reading(world: &World, town: usize) -> Option<Reading> {
    let campaign = world.campaign()?;
    let place = world.towns().get(town)?;
    let weather = campaign.weather_status(town)?;
    let well = campaign.well(town)?;
    let food = campaign.food_report(town);
    Some(Reading {
        title: TOWN_NAMES[town].to_string(),
        kind: "town",
        id: town,
        fields: vec![
            field(
                "river_distance",
                "Río más cercano · hex",
                json!(weather.water.river),
            ),
            field(
                "lake_distance",
                "Lago más cercano · hex",
                json!(weather.water.lake),
            ),
            field("protection", "Protección", weather.protection.name()),
            field("drought", "Sequía activa", place.drought()),
            field(
                "rainfall_yield_percent",
                "Rendimiento por lluvia · %",
                weather.rainfall_yield,
            ),
            field(
                "effective_yield_percent",
                "Rendimiento efectivo · %",
                place.weather,
            ),
            field("next_day", "Próximo cambio · día", weather.next_day),
            field(
                "next_rainfall_yield_percent",
                "Próxima lluvia · %",
                weather.next_rainfall_yield,
            ),
            field(
                "next_effective_yield_percent",
                "Próximo rendimiento · %",
                weather.next_effective_yield,
            ),
            field(
                "drought_decree_percent",
                "Grano con decreto de sequía · %",
                campaign.drought_decree_yield(town),
            ),
            field("well", "Agua en el pozo", well.water),
            field(
                "freshwater_bonus_percent",
                "Bono de agua dulce · pts",
                campaign.freshwater_bonus(town),
            ),
            field(
                "grain_modifier_percent",
                "Rendimiento del terreno · %",
                campaign.grain_percent(town),
            ),
            field(
                "harvest",
                "Grano cosechado ayer",
                json!(food.map(|report| report.harvest)),
            ),
            field(
                "drought_loss",
                "Grano perdido por sequía",
                json!(food.map(|report| report.drought_loss)),
            ),
            field(
                "fish_served",
                "Raciones servidas de pesca",
                json!(food.map(|report| report.fish_served)),
            ),
            field("grain_stock", "Grano en almacén", place.grain),
        ],
    })
}

fn tile_reading(world: &World, index: usize) -> Option<Reading> {
    let terrain = world.campaign()?.terrain();
    let tile = terrain.tiles.get(index)?;
    let water = terrain.water_access(index)?;
    let output = tile.yields();
    let (x, y) = (index % terrain.width, index / terrain.width);
    let freshwater = match tile.freshwater {
        Freshwater::River => "Río",
        Freshwater::Lake => "Lago",
        Freshwater::None if tile.is_sea() => "Mar",
        Freshwater::None => "Tierra",
    };
    let owner = tile.town.checked_sub(1).map(usize::from);
    Some(Reading {
        title: format!("Casilla {x}, {y} · {}", hex_view::tile_name(tile)),
        kind: "tile",
        id: index,
        fields: vec![
            field("x", "Columna", json!(x)),
            field("y", "Fila", json!(y)),
            field("biome_id", "Bioma · ID", tile.biome),
            field("town_id", "Pueblo · ID", json!(owner)),
            field("water_type", "Superficie", freshwater),
            field("elevation", "Elevación · 0–255", tile.elevation),
            field("temperature", "Temperatura · 0–255", tile.temperature),
            field("rainfall", "Humedad · 0–255", tile.rainfall),
            field("fertility", "Fertilidad · 0–100", tile.fertility),
            field(
                "river_distance",
                "Río más cercano · hex",
                json!(water.river),
            ),
            field("lake_distance", "Lago más cercano · hex", json!(water.lake)),
            field("grain_potential", "Potencial de grano", output.food),
            field(
                "freshwater_grain",
                "Grano adicional por agua dulce",
                output.freshwater_food,
            ),
            field("fishing_potential", "Potencial de pesca", output.fish),
            field("wood", "Potencial de madera", output.wood),
            field("stone", "Potencial de piedra", output.stone),
            field("metal", "Potencial de metal", output.metal),
            field("salt", "Potencial de sal", output.salt),
        ],
    })
}

impl Inspector {
    fn reading(&self, world: &World, town: usize) -> Option<Reading> {
        if self.tiles {
            tile_reading(world, self.tile?)
        } else {
            town_reading(world, town)
        }
    }

    pub fn wants_tile(&self) -> bool {
        self.tiles
    }

    pub fn set_tile(&mut self, tile: Option<usize>) {
        self.tile = tile;
        self.message = None;
    }

    pub fn closed_by(&self, cursor: Vec2) -> bool {
        CLOSE.contains(cursor)
    }

    pub fn click(&mut self, cursor: Vec2, world: &World, town: usize) -> bool {
        if !BODY.contains(cursor) {
            return false;
        }
        if TOWN.contains(cursor) || TILE.contains(cursor) {
            self.tiles = TILE.contains(cursor);
            self.message = None;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if COPY.contains(cursor) {
            if let Some(reading) = self.reading(world, town) {
                let text =
                    serde_json::to_string_pretty(&reading.snapshot(world)).expect("debug JSON");
                macroquad::miniquad::window::clipboard_set(&text);
                self.message = Some(
                    if macroquad::miniquad::window::clipboard_get().as_deref()
                        == Some(text.as_str())
                    {
                        "JSON copiado."
                    } else {
                        "No se pudo copiar."
                    },
                );
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = (world, town);
        true
    }

    pub fn selected_tile(&self) -> Option<usize> {
        self.tile.filter(|_| self.tiles)
    }

    pub fn highlight(&self, demo: &Demo) {
        if let (Some(tile), Some(map)) = (self.selected_tile(), &demo.seeded_map) {
            let point = demo.view.screen(map.grid.center(tile));
            let r = map.grid.radius * demo.view.zoom();
            if MAP.contains(point - Vec2::splat(r)) && MAP.contains(point + Vec2::splat(r)) {
                draw_poly_lines(point.x, point.y, 6, r, 30.0, 1.5, GOLD);
            }
        }
    }

    pub fn draw(&self, demo: &Demo, cursor: Vec2) {
        draw_rectangle(BODY.x, BODY.y, BODY.w, BODY.h, PANEL);
        draw_rectangle_lines(BODY.x, BODY.y, BODY.w, BODY.h, 1.0, EDGE);
        label("Inspector de desarrollo", 879.0, 147.0, 24.0, TEXT);
        button("Cerrar", CLOSE, cursor, false);
        button("Pueblo", TOWN, cursor, !self.tiles);
        button("Casilla", TILE, cursor, self.tiles);
        let world = &demo.world;
        label(
            &format!("Semilla {} · tick {}", world.seed(), world.tick()),
            879.0,
            219.0,
            16.0,
            MUTED,
        );
        let Some(reading) = self.reading(world, demo.town) else {
            let prompt = if demo.seeded_map.is_some() && demo.relief.is_none() {
                "Pulsa una casilla del mapa."
            } else {
                "Abre el mapa 2D de la semilla para ver casillas."
            };
            label(prompt, 879.0, 264.0, 16.0, TEXT);
            return;
        };
        let title = format!("{}  ·  #{}", reading.title, reading.id);
        label(&title, 879.0, 254.0, 22.0, GOLD);
        for (index, row) in reading.fields.iter().enumerate() {
            let y = 286.0 + index as f32 * 25.3;
            if index % 2 == 0 {
                draw_rectangle(873.0, y - 17.0, 358.0, 24.0, BACK);
            }
            let value = match &row.value {
                Value::String(value) => value.as_str().to_string(),
                Value::Null => "—".into(),
                Value::Bool(value) => (if *value { "Sí" } else { "No" }).into(),
                value => value.to_string(),
            };
            label(row.label, 880.0, y, 15.0, MUTED);
            label(&value, 1111.0, y, 15.0, TEXT);
        }
        #[cfg(not(target_arch = "wasm32"))]
        button("Copiar JSON", COPY, cursor, false);
        if let Some(message) = self.message {
            label(message, 1046.0, 805.0, 15.0, GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::Difficulty;

    #[test]
    fn debug_snapshot_contains_real_weather_and_tile_data() {
        let world = World::new_campaign(42, 40, Difficulty::Gentle);
        let campaign = world.campaign().unwrap();
        let snapshot = town_reading(&world, 0).unwrap().snapshot(&world);
        let status = campaign.weather_status(0).unwrap();
        assert_eq!(snapshot["seed"], 42);
        assert_eq!(snapshot["data"]["protection"], status.protection.name());
        assert_eq!(
            snapshot["data"]["next_effective_yield_percent"],
            status.next_effective_yield
        );
        let tile = campaign.terrain().towns[0].tile;
        let snapshot = tile_reading(&world, tile).unwrap().snapshot(&world);
        assert_eq!(snapshot["id"], tile);
        assert_eq!(
            snapshot["data"]["biome_id"],
            campaign.terrain().tiles[tile].biome
        );
        assert_eq!(world.tick(), 0);
    }
}

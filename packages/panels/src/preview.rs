//! Vista previa del mundo: what the menu says about the island a seed makes, and about the tile
//! under the cursor, as in the macroquad menu. The island itself is shown in 3D behind the menu.
use strata_sim::terrain::{Freshwater, Terrain};

use crate::settlement::BIOMES;

pub const HEADING: &str = "Vista previa del mundo";
pub const HINT: &str = "Explora una casilla para ver su potencial.";
pub const INVALID: &str = "Introduce una semilla válida.";
/// While a game is under way the island behind the menu stays that game's.
pub const IN_PLAY: &str = "Al fondo sigue tu partida. La isla nueva se verá al empezarla.";

/// Shape, climate, size and islands of the map: "Archipiélago · Templado · 128 × 64 · 3 islas".
pub fn summary(terrain: &Terrain) -> String {
    let shape = terrain.geography.map_or("Archipiélago", |kind| kind.name());
    let climate = terrain.climate.map_or("", |kind| kind.name());
    let islands = terrain.land_components().1.len();
    let mut parts = vec![shape.to_string()];
    if !climate.is_empty() {
        parts.push(climate.to_string());
    }
    parts.push(format!("{} × {}", terrain.width, terrain.height));
    parts.push(match islands {
        1 => "1 isla".to_string(),
        count => format!("{count} islas"),
    });
    parts.join(" · ")
}

/// What a tile offers: its name and its yields. Open sea without fish says nothing.
pub fn tile(terrain: &Terrain, index: usize) -> Option<(String, String)> {
    let tile = terrain.tiles.get(index)?;
    if tile.is_sea() && tile.fish == 0 {
        return None;
    }
    let yields = tile.yields();
    let biome = BIOMES
        .get(usize::from(tile.biome))
        .copied()
        .unwrap_or("Tierra");
    let caption = match tile.freshwater {
        Freshwater::River => format!("{biome} · Río"),
        Freshwater::Lake => "Lago".into(),
        Freshwater::None => match tile.freshwater_distance {
            Some(distance) => format!("{biome} · Agua dulce a {distance} casillas"),
            None => biome.into(),
        },
    };
    let mut parts = Vec::new();
    if tile.biome > 0 {
        let mut grain = format!(
            "Alt. {} · Grano {}",
            tile.elevation.saturating_sub(terrain.sea_level),
            yields.food
        );
        if yields.freshwater_food > 0 {
            grain.push_str(&format!(" +{} por agua", yields.freshwater_food));
        }
        parts.push(grain);
    }
    if yields.fish > 0 {
        parts.push(format!("Pesca {}", yields.fish));
    }
    if tile.biome > 0 {
        parts.push(format!(
            "Madera {} · Piedra {} · Metal {}",
            yields.wood, yields.stone, yields.metal
        ));
    }
    if yields.salt > 0 {
        parts.push(format!("Sal {}", yields.salt));
    }
    Some((caption, parts.join(" · ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_names_the_seeds_island_and_what_a_tile_gives() {
        let terrain = Terrain::watersheds(42);
        let summary = summary(&terrain);
        assert!(summary.contains(&format!("{} × {}", terrain.width, terrain.height)));
        assert!(summary.contains("isla"), "{summary}");
        let land = (0..terrain.tiles.len())
            .find(|&index| terrain.tiles[index].biome > 0)
            .expect("an island has land");
        let (caption, potential) = tile(&terrain, land).expect("land always says something");
        assert!(!caption.is_empty());
        assert!(potential.starts_with("Alt. "), "{potential}");
        let empty_sea = (0..terrain.tiles.len())
            .find(|&index| terrain.tiles[index].is_sea() && terrain.tiles[index].fish == 0);
        if let Some(index) = empty_sea {
            assert_eq!(tile(&terrain, index), None);
        }
    }
}

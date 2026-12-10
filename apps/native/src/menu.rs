use macroquad::prelude::*;
use strata_sim::terrain::{Freshwater, Terrain};

use super::hex_view::{HexView, BIOMES, LAKE, RIVER};
use super::{button, label, Demo, BACK, EDGE, GOLD, MUTED, TEXT};

pub const NEW: Rect = Rect::new(64.0, 376.0, 340.0, 56.0);
pub const CONTINUE: Rect = Rect::new(64.0, 444.0, 340.0, 52.0);
pub const BACK_TO_WORLD: Rect = Rect::new(64.0, 509.0, 340.0, 52.0);
pub const SEED: Rect = Rect::new(64.0, 632.0, 148.0, 40.0);
pub const RANDOM_SEED: Rect = Rect::new(221.0, 632.0, 183.0, 40.0);
pub const DIFFICULTY: Rect = Rect::new(64.0, 704.0, 148.0, 43.0);
pub const GUIDE: Rect = Rect::new(221.0, 704.0, 183.0, 43.0);

pub fn draw(
    demo: &Demo,
    cover: &Texture2D,
    preview: Option<&WorldPreview>,
    time: f32,
    cursor: Vec2,
) {
    clear_background(BACK);
    // White art fades to the background at the edge of the menu.
    let height = 864.0;
    let width = cover.width() * height / cover.height();
    draw_texture_ex(
        cover,
        1280.0 - width,
        0.0,
        color_u8!(204, 215, 205, 255),
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            ..Default::default()
        },
    );
    draw_rectangle(0.0, 0.0, 420.0, height, BACK);
    for i in 0..100 {
        let opacity = ((99 - i) * 255 / 100) as u8;
        draw_rectangle(
            420.0 + 4.0 * i as f32,
            0.0,
            4.0,
            height,
            color_u8!(16, 24, 24, opacity),
        );
    }
    for index in 0..24 {
        let x = 572.0 + ((index as f32 * 61.7 + time * 14.0) % 696.0);
        let y = 204.0 + ((index as f32 * 53.4 - time * 7.0).rem_euclid(570.0));
        let alpha = (0.16 + (time * 2.0 + index as f32).sin().abs() * 0.32).min(1.0);
        draw_rectangle(
            x.floor(),
            y.floor(),
            3.0,
            3.0,
            Color::new(1.0, 0.80, 0.42, alpha),
        );
    }
    label(
        "C R Ó N I C A   D E   L A   I S L A",
        66.0,
        118.0,
        18.0,
        GOLD,
    );
    label("STRATA", 60.0, 206.0, 69.0, TEXT);
    draw_line(66.0, 237.0, 404.0, 237.0, 1.0, GOLD);
    label(
        "Guía cinco pueblos durante cien años.",
        66.0,
        279.0,
        23.0,
        TEXT,
    );
    label(
        "Sigue una vida y descubre qué deja atrás.",
        66.0,
        313.0,
        19.0,
        MUTED,
    );
    button("Nueva partida", NEW, cursor, true);
    button("Cargar partida", CONTINUE, cursor, false);
    if demo.started {
        button("Volver a la isla", BACK_TO_WORLD, cursor, false);
    }
    if let Some((notice, _)) = demo.notice.filter(|(_, until)| get_time() < *until) {
        label(notice, 66.0, 610.0, 18.0, GOLD);
    }
    label("SEMILLA DEL MUNDO", 64.0, 623.0, 15.0, GOLD);
    label("DIFICULTAD", 64.0, 695.0, 15.0, GOLD);
    button(&demo.seed_text, SEED, cursor, demo.editing_seed);
    button("Semilla al azar", RANDOM_SEED, cursor, false);
    button(demo.difficulty.name(), DIFFICULTY, cursor, false);
    button("Guía de juego", GUIDE, cursor, false);
    WorldPreview::draw(preview, cursor, !demo.manual_settlement);
}

const PREVIEW: Rect = Rect::new(606.0, 72.0, 598.0, 720.0);
const GRID: Rect = Rect::new(635.0, 154.0, 540.0, 492.0);
pub struct WorldPreview {
    pub seed: u32,
    terrain: Terrain,
    target: RenderTarget,
    islands: usize,
    grid: HexView,
}

impl WorldPreview {
    pub fn new(seed: u32, scree: &Image) -> Self {
        let terrain = Terrain::watersheds(seed);
        let islands = terrain.land_components().1.len();
        let grid = HexView::fit(&terrain, GRID);
        let target = grid.raster(&terrain, 1.0, scree);
        Self {
            seed,
            terrain,
            target,
            islands,
            grid,
        }
    }

    fn draw(preview: Option<&Self>, cursor: Vec2, show_puerto: bool) {
        draw_rectangle(PREVIEW.x, PREVIEW.y, PREVIEW.w, PREVIEW.h, BACK);
        draw_rectangle_lines(PREVIEW.x, PREVIEW.y, PREVIEW.w, PREVIEW.h, 1.5, EDGE);
        label("Vista previa del mundo", GRID.x, 112.0, 28.0, TEXT);
        draw_rectangle(GRID.x, GRID.y, GRID.w, GRID.h, BIOMES[0].0);
        let Some(preview) = preview else {
            label("Introduce una semilla válida.", 774.0, 395.0, 20.0, TEXT);
            return;
        };
        let shape = preview
            .terrain
            .geography
            .map_or("Archipiélago", |kind| kind.name());
        let climate = preview.terrain.climate.map_or("", |kind| kind.name());
        label(
            &format!(
                "{shape} · {climate} · {} × {} · {} islas",
                preview.terrain.width, preview.terrain.height, preview.islands,
            ),
            GRID.x,
            137.0,
            17.0,
            MUTED,
        );
        preview.grid.draw(&preview.target);
        for town in preview.terrain.towns.iter().skip(usize::from(!show_puerto)) {
            let p = preview.grid.center(town.tile);
            draw_circle(p.x, p.y, 3.1, BACK);
            draw_circle(p.x, p.y, 2.0, GOLD);
        }
        for (index, (color, name)) in BIOMES[1..]
            .iter()
            .copied()
            .chain([(RIVER, "Río"), (LAKE, "Lago")])
            .enumerate()
        {
            let (x, y) = (
                GRID.x + (index % 4) as f32 * 135.0,
                672.0 + (index / 4) as f32 * 22.0,
            );
            draw_rectangle(x, y - 11.0, 11.0, 11.0, color);
            label(name, x + 17.0, y, 16.0, MUTED);
        }
        if let Some((index, tile)) = preview
            .grid
            .at(cursor)
            .map(|index| (index, &preview.terrain.tiles[index]))
            .filter(|(_, tile)| !tile.is_sea() || tile.fish > 0)
        {
            let p = preview.grid.center(index);
            draw_poly_lines(p.x, p.y, 6, preview.grid.radius + 0.8, 30.0, 1.1, WHITE);
            let yields = tile.yields();
            let biome = BIOMES[usize::from(tile.biome)].1;
            let caption = match tile.freshwater {
                Freshwater::River => format!("{biome} · Río"),
                Freshwater::Lake => "Lago".into(),
                Freshwater::None => match tile.freshwater_distance {
                    Some(distance) => format!("{biome} · Agua dulce a {distance} casillas"),
                    None => biome.into(),
                },
            };
            label(&caption, GRID.x, 744.0, 19.0, GOLD);
            let mut potential = if tile.biome > 0 {
                format!(
                    "Alt. {} · Grano {}",
                    tile.elevation.saturating_sub(preview.terrain.sea_level),
                    yields.food
                )
            } else {
                String::new()
            };
            if yields.freshwater_food > 0 {
                potential.push_str(&format!(" +{} por agua", yields.freshwater_food));
            }
            if yields.fish > 0 {
                if !potential.is_empty() {
                    potential.push_str(" · ");
                }
                potential.push_str(&format!("Pesca {}", yields.fish));
            }
            if tile.biome > 0 {
                potential.push_str(&format!(
                    " · Madera {} · Piedra {} · Metal {}",
                    yields.wood, yields.stone, yields.metal
                ));
            }
            if yields.salt > 0 {
                potential.push_str(&format!(" · Sal {}", yields.salt));
            }
            label(&potential, GRID.x, 768.0, 16.0, TEXT);
        } else {
            label(
                "Explora una casilla para ver su potencial.",
                GRID.x,
                755.0,
                17.0,
                MUTED,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MENU;

    #[test]
    fn new_games_offer_a_fresh_seed_and_accept_zero() {
        let mut demo = Demo::new();
        demo.prefer_seeded = true;
        demo.seed_text = "0".into();
        demo.click(NEW.center(), &[]);
        assert_eq!(demo.world.seed(), 0);
        assert_eq!(
            demo.world.campaign().unwrap().terrain(),
            &Terrain::watersheds(0)
        );
        assert!(demo.seeded_map.is_some() && demo.relief.is_none());
        demo.close_tutorial();
        demo.click(crate::relief::TOGGLE.center(), &[]);
        assert!(!demo.relief.as_ref().unwrap().illustrated());
        demo.click(crate::relief::TOGGLE.center(), &[]);
        assert!(demo.seeded_map.is_some() && demo.relief.is_none());
        demo.click(MENU.center(), &[]);

        let offered = demo.seed_text.parse::<u32>().unwrap();
        assert_ne!(offered, 0);
        demo.click(RANDOM_SEED.center(), &[]);
        let randomized = demo.seed_text.parse::<u32>().unwrap();
        assert_ne!(randomized, 0);
        assert_ne!(randomized, offered);
        demo.click(NEW.center(), &[]);
        demo.click(vec2(744.0, 500.0), &[]);
        assert_eq!(demo.world.seed(), randomized);
        assert_eq!(
            demo.world.campaign().unwrap().terrain(),
            &Terrain::watersheds(randomized)
        );
    }
}

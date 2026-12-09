use macroquad::prelude::*;
use strata_sim::terrain::{Freshwater, Terrain, Tile};

const HEX_WIDTH: f32 = 1.732_050_8;
pub const RIVER: Color = color_u8!(72, 165, 212, 255);
pub const LAKE: Color = color_u8!(57, 121, 201, 255);
pub const BIOMES: [(Color, &str); 10] = [
    (color_u8!(25, 52, 68, 255), "Mar"),
    (color_u8!(161, 150, 146, 255), "Montaña"),
    (color_u8!(208, 227, 233, 255), "Glaciar"),
    (color_u8!(130, 159, 160, 255), "Tundra"),
    (color_u8!(211, 167, 98, 255), "Desierto"),
    (color_u8!(161, 161, 92, 255), "Estepa"),
    (color_u8!(33, 112, 83, 255), "Selva"),
    (color_u8!(80, 136, 136, 255), "Pantano"),
    (color_u8!(63, 130, 66, 255), "Bosque"),
    (color_u8!(122, 166, 86, 255), "Llanura"),
];

#[derive(Clone, Copy)]
pub struct HexView {
    pub bounds: Rect,
    pub radius: f32,
    origin: Vec2,
    width: usize,
    height: usize,
}

impl HexView {
    pub fn fit(terrain: &Terrain, bounds: Rect) -> Self {
        let units = vec2(
            (terrain.width as f32 + 0.5) * HEX_WIDTH,
            (terrain.height as f32 - 1.0) * 1.5 + 2.0,
        );
        let radius = ((bounds.size() - Vec2::splat(12.0)) / units).min_element();
        let origin = bounds.point()
            + (bounds.size() - units * radius) / 2.0
            + vec2(HEX_WIDTH / 2.0, 1.0) * radius;
        Self {
            bounds,
            radius,
            origin,
            width: terrain.width,
            height: terrain.height,
        }
    }

    pub fn center(&self, index: usize) -> Vec2 {
        let (x, y) = (index % self.width, index / self.width);
        self.origin
            + vec2(
                (x as f32 + (y % 2) as f32 / 2.0) * HEX_WIDTH,
                y as f32 * 1.5,
            ) * self.radius
    }

    pub fn neighbors(&self, index: usize) -> impl Iterator<Item = usize> {
        let (x, y) = (index % self.width, index / self.width);
        let diagonal = if y % 2 == 0 { -1 } else { 1 };
        let (width, height) = (self.width, self.height);
        [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (diagonal, -1),
            (diagonal, 1),
        ]
        .into_iter()
        .filter_map(move |(dx, dy)| {
            let (x, y) = (x.checked_add_signed(dx)?, y.checked_add_signed(dy)?);
            (x < width && y < height).then_some(y * width + x)
        })
    }

    pub fn at(&self, point: Vec2) -> Option<usize> {
        if !self.bounds.contains(point) {
            return None;
        }
        let local = (point - self.origin) / self.radius;
        let row = (local.y / 1.5).round() as i32;
        let mut nearest = None;
        let mut best = self.radius.powi(2);
        for y in row - 1..=row + 1 {
            if !(0..self.height as i32).contains(&y) {
                continue;
            }
            let col = (local.x / HEX_WIDTH - (y % 2) as f32 * 0.5).round() as i32;
            if (0..self.width as i32).contains(&col) {
                let index = y as usize * self.width + col as usize;
                let distance = point.distance_squared(self.center(index));
                if distance < best {
                    best = distance;
                    nearest = Some(index);
                }
            }
        }
        nearest
    }

    pub fn raster(&self, terrain: &Terrain, scale: f32, scree: &Image) -> RenderTarget {
        let relief = crate::mountain_relief::MountainRelief::new(terrain, self, scree);
        let target = render_target(
            (self.bounds.w * scale) as u32,
            (self.bounds.h * scale) as u32,
        );
        target.texture.set_filter(FilterMode::Nearest);
        set_camera(&Camera2D {
            render_target: Some(target.clone()),
            ..Camera2D::from_display_rect(self.bounds)
        });
        clear_background(BIOMES[0].0);
        for (index, tile) in terrain.tiles.iter().enumerate() {
            if tile.is_sea() {
                continue;
            }
            let p = self.center(index);
            let base = match tile.freshwater {
                Freshwater::River => RIVER,
                Freshwater::Lake => LAKE,
                Freshwater::None => BIOMES[usize::from(tile.biome)].0,
            };
            let shade = 0.84 + f32::from(tile.elevation.saturating_sub(terrain.sea_level)) / 550.0;
            let color = Color::new(base.r * shade, base.g * shade, base.b * shade, 1.0);
            draw_poly(p.x, p.y, 6, self.radius, 30.0, color);
        }
        relief.draw();
        set_default_camera();
        target
    }

    pub fn draw(&self, raster: &RenderTarget) {
        draw_texture_ex(
            &raster.texture,
            self.bounds.x,
            self.bounds.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(self.bounds.size()),
                flip_y: true,
                ..Default::default()
            },
        );
    }
}

pub fn tile_name(tile: &Tile) -> &'static str {
    match tile.freshwater {
        Freshwater::River => "Río",
        Freshwater::Lake => "Lago",
        Freshwater::None => BIOMES[usize::from(tile.biome)].1,
    }
}

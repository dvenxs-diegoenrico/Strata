use crate::hex_view::HexView;
use macroquad::prelude::*;
use strata_sim::terrain::{Freshwater, Terrain};

pub struct MountainRelief {
    pixels: Texture2D,
    bounds: Rect,
}

struct Sample {
    point: Vec2,
    lift: f32,
    altitude: f32,
    shade: f32,
    wet: bool,
}

impl MountainRelief {
    pub fn new(terrain: &Terrain, grid: &HexView, scree: &Image) -> Self {
        let sea = f32::from(terrain.sea_level);
        let altitude = |tile: usize| {
            (f32::from(terrain.tiles[tile].elevation) - sea).max(0.0) / (255.0 - sea).max(1.0)
        };
        let light = vec2(-0.64, -0.77);
        let samples: Vec<_> = terrain
            .tiles
            .iter()
            .enumerate()
            .map(|(index, tile)| {
                let point = grid.center(index);
                let height = altitude(index);
                let shade = grid.neighbors(index).fold(0.0, |gradient, next| {
                    let direction = (grid.center(next) - point).normalize();
                    gradient + (height - altitude(next)) * direction.dot(light)
                });
                let bank = match tile.freshwater_distance {
                    Some(1) => 0.30,
                    Some(2) => 0.68,
                    _ => 1.0,
                };
                Sample {
                    point,
                    altitude: height,
                    lift: grid.radius * 7.0 * smoothstep(0.53, 0.99, height) * bank,
                    shade,
                    wet: tile.biome == 0 || tile.freshwater != Freshwater::None,
                }
            })
            .collect();
        let pixel_size = (grid.radius * 2.0 / f32::from(scree.height))
            .max(grid.bounds.size().max_element() / 2048.0);
        let size = (grid.bounds.size() / pixel_size)
            .ceil()
            .min(Vec2::splat(2048.0));
        let mut image = Image::gen_image_color(size.x as u16, size.y as u16, BLANK);
        let raster = |point| (point - grid.bounds.point()) / pixel_size;
        let mut ridges = Vec::new();
        let w = terrain.width;
        // Adjacent staggered hex rows tessellate into triangles between their centers.
        // Draw from north to south so a raised foreground ridge can cover a rear slope.
        for y in 0..terrain.height.saturating_sub(1) {
            for x in 0..w.saturating_sub(1) {
                let north = y * w + x;
                let south = north + w;
                let triangles = if y % 2 == 0 {
                    [[north, north + 1, south], [south, north + 1, south + 1]]
                } else {
                    [[north, north + 1, south + 1], [north, south + 1, south]]
                };
                for indices in triangles {
                    let face = indices.map(|index| &samples[index]);
                    if face.iter().any(|sample| sample.wet) {
                        continue;
                    }
                    if face.iter().any(|sample| sample.altitude > 0.31) {
                        let shade = face.map(|s| {
                            (s.shade * 3.1).clamp(-1.0, 1.0) * smoothstep(0.31, 0.63, s.altitude)
                        });
                        rasterize(
                            &mut image,
                            face.map(|s| raster(s.point)),
                            |weights, _, _| {
                                let value = interpolate(shade, weights);
                                let band = (value.abs() * 4.0).round() as u8;
                                (band != 0).then_some(if value > 0.0 {
                                    [238, 216, 158, band * 17]
                                } else {
                                    [25, 31, 29, band * 25]
                                })
                            },
                        );
                    }
                    if face.iter().any(|sample| sample.lift > grid.radius * 0.06) {
                        let a = surface(face[0], grid.radius);
                        let b = surface(face[1], grid.radius);
                        let c = surface(face[2], grid.radius);
                        let normal = (b - a).cross(c - a).normalize_or_zero();
                        let face_light = normal.dot(vec3(-0.60, -0.71, 0.37));
                        ridges.push((
                            face.map(|s| raster(s.point - vec2(0.0, s.lift))),
                            face.map(|s| {
                                let crest = smoothstep(0.71, 0.96, s.altitude) * 0.22;
                                (0.15 + face_light + s.shade * 1.3 + crest).clamp(0.0, 1.0)
                            }),
                            face.map(|s| smoothstep(0.53, 0.68, s.altitude)),
                        ));
                    }
                }
            }
        }
        let rock = scree.get_image_data();
        let (width, height) = (usize::from(scree.width), usize::from(scree.height));
        for (points, light, cover) in ridges {
            rasterize(&mut image, points, |weights, x, y| {
                let texel = rock[y % height * width + x % width];
                // Let the atlas grain break up the rock edge where it meets vegetation.
                let threshold = 0.23 + f32::from(texel[0]) * (0.32 / 255.0);
                if interpolate(cover, weights) < threshold {
                    return None;
                }
                let tone = (interpolate(light, weights) * 5.0).round() as usize;
                let light = [58, 70, 86, 104, 125, 148][tone.min(5)];
                let shade = |channel| (u16::from(channel) * light / 100).min(255) as u8;
                (texel[3] != 0).then_some([
                    shade(texel[0]),
                    shade(texel[1]),
                    shade(texel[2]),
                    texel[3],
                ])
            });
        }
        let pixels = Texture2D::from_image(&image);
        pixels.set_filter(FilterMode::Nearest);
        let bounds = Rect::new(
            grid.bounds.x,
            grid.bounds.y,
            size.x * pixel_size,
            size.y * pixel_size,
        );
        Self { pixels, bounds }
    }

    pub fn draw(&self) {
        draw_texture_ex(
            &self.pixels,
            self.bounds.x,
            self.bounds.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(self.bounds.size()),
                ..Default::default()
            },
        );
    }
}

fn surface(s: &Sample, radius: f32) -> Vec3 {
    vec3(s.point.x / radius, s.point.y / radius, s.altitude * 15.0)
}

fn smoothstep(min: f32, max: f32, value: f32) -> f32 {
    let t = ((value - min) / (max - min)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn interpolate(values: [f32; 3], w: Vec3) -> f32 {
    values[0] * w.x + values[1] * w.y + values[2] * w.z
}

fn rasterize(
    image: &mut Image,
    [a, b, c]: [Vec2; 3],
    texel: impl Fn(Vec3, usize, usize) -> Option<[u8; 4]>,
) {
    let ab = b - a;
    let ac = c - a;
    let det = ab.perp_dot(ac);
    if det.abs() < f32::EPSILON {
        return;
    }
    let low = a.min(b).min(c).floor().max(Vec2::ZERO);
    let size = vec2(f32::from(image.width), f32::from(image.height));
    let high = a.max(b).max(c).ceil().min(size);
    let stride = usize::from(image.width);
    let data = image.get_image_data_mut();
    for y in low.y as usize..high.y as usize {
        for x in low.x as usize..high.x as usize {
            let point = vec2(x as f32 + 0.5, y as f32 + 0.5) - a;
            let u = point.perp_dot(ac) / det;
            let v = ab.perp_dot(point) / det;
            let weights = vec3(1.0 - u - v, u, v);
            if weights.min_element() >= -f32::EPSILON {
                if let Some(color) = texel(weights, x, y) {
                    data[y * stride + x] = color;
                }
            }
        }
    }
}

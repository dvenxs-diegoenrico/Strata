//! Palette lock and ink outline for the 3D relief.
//!
//! The relief is drawn into a low-resolution target; this pass snaps every
//! pixel to the official palette with one lookup in `palette_lut_3d.png`
//! (layout in `assets/packed/manifest.json`: texel x = r + 16*b,
//! y = row*16 + g, channel value = index * 17) and draws a 1-pixel ink line
//! on the darker side of strong colour edges. `snap` is the CPU reference of
//! the shader and is what the tests pin.

use macroquad::prelude::*;

const LUT_PNG: &[u8] = include_bytes!("../../../assets/packed/palette_lut_3d.png");
/// `#171916`, the palette's ink.
#[cfg(test)]
pub const INK: [u8; 3] = [23, 25, 22];
/// Luminance step (0..1) that counts as an edge.
const EDGE: f32 = 0.16;

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}";

const FRAGMENT: &str = "#version 100
precision mediump float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
uniform sampler2D Lut;
uniform float Row;
uniform vec2 Texel;
uniform float Edge;
float luma(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }
void main() {
    vec3 c = texture2D(Texture, uv).rgb;
    float here = luma(c);
    float step = Edge;
    float brightest = max(
        max(luma(texture2D(Texture, uv + vec2(Texel.x, 0.0)).rgb),
            luma(texture2D(Texture, uv - vec2(Texel.x, 0.0)).rgb)),
        max(luma(texture2D(Texture, uv + vec2(0.0, Texel.y)).rgb),
            luma(texture2D(Texture, uv - vec2(0.0, Texel.y)).rgb)));
    if (brightest - here > step) {
        gl_FragColor = vec4(23.0 / 255.0, 25.0 / 255.0, 22.0 / 255.0, 1.0);
        return;
    }
    vec3 q = floor(c * 15.0 + 0.5);
    vec2 p = vec2(q.r + 16.0 * q.b + 0.5, Row * 16.0 + q.g + 0.5);
    gl_FragColor = vec4(texture2D(Lut, p / vec2(256.0, 64.0)).rgb, 1.0);
}";

pub struct PaletteLock {
    material: Material,
    /// Kept alive: the material stores only the raw GL id of the texture.
    _lut: Texture2D,
}

impl PaletteLock {
    pub fn new() -> Self {
        let lut = Texture2D::from_file_with_format(LUT_PNG, Some(ImageFormat::Png));
        lut.set_filter(FilterMode::Nearest);
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Row", UniformType::Float1),
                    UniformDesc::new("Texel", UniformType::Float2),
                    UniformDesc::new("Edge", UniformType::Float1),
                ],
                textures: vec!["Lut".to_string()],
                ..Default::default()
            },
        )
        .expect("palette shader");
        material.set_texture("Lut", lut.clone());
        Self {
            material,
            _lut: lut,
        }
    }

    /// Draws `texture` (a low-resolution render target) with the lock active.
    pub fn draw(&self, texture: &Texture2D, row: u32, dest: Rect) {
        self.material.set_uniform("Row", row as f32);
        self.material
            .set_uniform("Texel", vec2(1.0 / texture.width(), 1.0 / texture.height()));
        self.material.set_uniform("Edge", EDGE);
        gl_use_material(&self.material);
        draw_texture_ex(
            texture,
            dest.x,
            dest.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(dest.size()),
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}

/// CPU reference of the lookup: the palette colour a pixel snaps to.
#[cfg(test)]
pub fn snap(lut: &Image, row: u32, rgb: [u8; 3]) -> [u8; 3] {
    let q = rgb.map(|c| (f32::from(c) / 255.0 * 15.0 + 0.5).floor() as u32);
    let x = q[0] + 16 * q[2];
    let y = row * 16 + q[1];
    let pixel = lut.get_image_data()[(y * lut.width() as u32 + x) as usize];
    [pixel[0], pixel[1], pixel[2]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn lut() -> Image {
        Image::from_file_with_format(LUT_PNG, Some(ImageFormat::Png)).unwrap()
    }

    fn base_palette() -> Vec<[u8; 3]> {
        let palette: Value = serde_json::from_str(include_str!(
            "../../../data/art/palettes/strata_core_v1.json"
        ))
        .unwrap();
        let mut colours: Vec<[u8; 3]> = palette["colors"]
            .as_object()
            .unwrap()
            .values()
            .map(|hex| {
                let hex = hex.as_str().unwrap().trim_start_matches('#');
                [0, 2, 4].map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            })
            .collect();
        colours.sort();
        colours.dedup();
        colours
    }

    #[test]
    fn the_lut_has_the_documented_shape() {
        let lut = lut();
        assert_eq!((lut.width(), lut.height()), (256, 64));
    }

    #[test]
    fn every_snapped_pixel_is_a_palette_colour() {
        let lut = lut();
        let palette = base_palette();
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    let out = snap(&lut, 0, [r as u8, g as u8, b as u8]);
                    assert!(palette.contains(&out), "{out:?} is not in the palette");
                }
            }
        }
    }

    #[test]
    fn most_palette_colours_own_their_cell_and_ink_is_exact() {
        let lut = lut();
        let palette = base_palette();
        let fixed = palette.iter().filter(|c| snap(&lut, 0, **c) == **c).count();
        assert!(
            fixed * 100 >= palette.len() * 75,
            "{fixed} of {} colours round-trip",
            palette.len()
        );
        assert_eq!(snap(&lut, 0, INK), INK);
    }

    #[test]
    fn the_night_row_snaps_to_a_different_palette_than_noon() {
        let lut = lut();
        let mut differing = [0u32; 3];
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    let c = [r as u8, g as u8, b as u8];
                    for (slot, row) in differing.iter_mut().zip([1, 2, 3]) {
                        *slot += u32::from(snap(&lut, 0, c) != snap(&lut, row, c));
                    }
                }
            }
        }
        // Measured: dawn 1112, sunset 676, night 1361 of 4096 cells differ from
        // noon. Require at least a tenth of the cube to move for every ramp.
        assert!(differing.iter().all(|&n| n > 409), "{differing:?}");
    }
}

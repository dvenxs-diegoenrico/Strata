//! Shader data textures: the 1-D palette strip and the 16x16x16 palette-snap cube (port of `pipeline.palette_lut*`).

use crate::palette::Palette;
use crate::pyjson::J;
use image::{Rgba, RgbaImage};
use std::collections::HashMap;

fn uniq(it: impl Iterator<Item = [u8; 3]>) -> Vec<[u8; 3]> {
    let mut out: Vec<[u8; 3]> = vec![];
    for c in it {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

fn lighting<'a>(pal: &'a Palette, st: &str) -> impl Iterator<Item = [u8; 3]> + 'a {
    let st = st.to_string();
    pal.lighting_order
        .iter()
        .filter(move |(s, _)| *s == st)
        .flat_map(|(_, m)| m.iter().map(|(_, c)| *c))
}

/// 1-row RGBA of every palette hex: [base][dawn][sunset][night], each segment de-duplicated on its own.
pub fn palette_lut(pal: &Palette) -> Result<(RgbaImage, J), String> {
    let mut segs = J::obj();
    let mut texels: Vec<[u8; 3]> = vec![];
    let mut add = |label: &str, hexes: Vec<[u8; 3]>, texels: &mut Vec<[u8; 3]>| {
        let out = uniq(hexes.into_iter());
        segs.set(
            label,
            J::Obj(vec![
                ("offset".into(), J::Int(texels.len() as i64)),
                ("count".into(), J::Int(out.len() as i64)),
            ]),
        );
        texels.extend(out);
    };
    add(
        "base",
        pal.order.iter().map(|(_, c)| *c).collect(),
        &mut texels,
    );
    for st in ["dawn", "sunset", "night"] {
        add(st, lighting(pal, st).collect(), &mut texels);
    }
    let mut im = RgbaImage::new(texels.len() as u32, 1);
    for (i, c) in texels.iter().enumerate() {
        im.put_pixel(i as u32, 0, Rgba([c[0], c[1], c[2], 255]));
    }
    let ink = *pal.colors.get("ink").ok_or("palette has no ink")?;
    let ink_index = texels
        .iter()
        .position(|c| *c == ink)
        .ok_or("ink missing from LUT")?;
    let info = J::Obj(vec![
        ("file".into(), J::s("palette_lut.png")),
        ("width".into(), J::Int(texels.len() as i64)),
        ("height".into(), J::Int(1)),
        ("count".into(), J::Int(texels.len() as i64)),
        ("segments".into(), segs),
        ("ink_index".into(), J::Int(ink_index as i64)),
        ("note".into(), J::s("texel i = i-th palette hex; snap to nearest over base + the active ramp segment. A data texture.")),
    ]);
    Ok((im, info))
}

const N: usize = 16;
const STATES: [&str; 4] = ["noon", "dawn", "sunset", "night"];
const WEIGHTS: [i64; 3] = [2, 4, 3];

/// 16^3 RGB -> palette cubes, one row of cubes per time of day; a palette colour owns the cell it falls in.
pub fn palette_lut_3d(pal: &Palette) -> (RgbaImage, J) {
    let base = uniq(pal.order.iter().map(|(_, c)| *c));
    let mut sets: Vec<Vec<[u8; 3]>> = vec![base];
    for st in &STATES[1..] {
        sets.push(uniq(
            pal.order.iter().map(|(_, c)| *c).chain(lighting(pal, st)),
        ));
    }
    let mut im = RgbaImage::new((N * N) as u32, (N * STATES.len()) as u32);
    // Same rounding as the shader: floor(c * 15 + 0.5)
    let cell = |c: [u8; 3]| c.map(|v| (v as f64 / 255.0 * (N - 1) as f64 + 0.5) as usize);
    for (row, cols) in sets.iter().enumerate() {
        let mut owner: HashMap<[usize; 3], [u8; 3]> = HashMap::new();
        for c in cols {
            owner.entry(cell(*c)).or_insert(*c);
        }
        for b in 0..N {
            for g in 0..N {
                for r in 0..N {
                    let best = owner.get(&[r, g, b]).copied().unwrap_or_else(|| {
                        let (tr, tg, tb) = ((r * 17) as i64, (g * 17) as i64, (b * 17) as i64);
                        let d = |c: &[u8; 3]| {
                            WEIGHTS[0] * (c[0] as i64 - tr).pow(2)
                                + WEIGHTS[1] * (c[1] as i64 - tg).pow(2)
                                + WEIGHTS[2] * (c[2] as i64 - tb).pow(2)
                        };
                        let mut best = cols[0];
                        for c in cols {
                            if d(c) < d(&best) {
                                best = *c;
                            }
                        }
                        best
                    });
                    im.put_pixel(
                        (r + N * b) as u32,
                        (row * N + g) as u32,
                        Rgba([best[0], best[1], best[2], 255]),
                    );
                }
            }
        }
    }
    let rows = J::Obj(
        STATES
            .iter()
            .enumerate()
            .map(|(i, s)| (s.to_string(), J::Int(i as i64)))
            .collect(),
    );
    let colours = J::Obj(
        STATES
            .iter()
            .zip(&sets)
            .map(|(s, c)| (s.to_string(), J::Int(c.len() as i64)))
            .collect(),
    );
    let info = J::Obj(vec![
        ("file".into(), J::s("palette_lut_3d.png")),
        ("size".into(), J::ints(&[im.width() as i64, im.height() as i64])),
        ("cube".into(), J::Int(N as i64)),
        ("rows".into(), rows),
        ("layout".into(), J::s("texel(x = r + 16*b, y = row*16 + g); channel value = index*17; sample with texelFetch(floor(c*15+0.5)); a palette colour owns its own cell")),
        ("weights".into(), J::ints(&WEIGHTS)),
        ("colours".into(), colours),
        ("note".into(), J::s("Row 0 = the 256x16 base-palette cube. A data texture, not art.")),
    ]);
    (im, info)
}

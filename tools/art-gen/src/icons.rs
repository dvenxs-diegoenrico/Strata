//! 16x16 simulation icons (port of `render_icons.py`): the badge shape carries the category
//! (circle = profession, square = need, octagon = overlay, banner = era), a dark glyph carries the meaning.

use crate::canvas::{name, Canvas, Name};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

const S: i32 = 16;

#[derive(Deserialize)]
pub struct Group {
    pub shape: String,
    pub fill: String,
}

#[derive(Deserialize)]
pub struct IconRec {
    pub name: String,
    pub group: String,
    pub glyph: Vec<String>,
}

#[derive(Deserialize)]
pub struct IconSpec {
    pub culture: String,
    pub era: String,
    pub state: String,
    pub glyph_origin: [i32; 2],
    pub legend: BTreeMap<String, String>,
    pub shade_of_fill: BTreeMap<String, String>,
    pub groups: BTreeMap<String, Group>,
    pub icons: Vec<IconRec>,
}

impl IconSpec {
    pub fn id(&self, rec: &IconRec) -> String {
        format!(
            "icon_{}_{}_{}_{}",
            self.culture, self.era, rec.name, self.state
        )
    }
}

fn in_shape(shape: &str, x: i32, y: i32) -> bool {
    let (fx, fy) = (x as f64, y as f64);
    if shape == "circle" {
        return (fx - 7.5).powi(2) + (fy - 7.5).powi(2) <= 6.5 * 6.5;
    }
    if !((1..=14).contains(&x) && (1..=14).contains(&y)) {
        return false;
    }
    if shape == "banner" {
        let cut = (fy - 12.0) * 1.5 + 0.5 - if y == 14 { 0.0 } else { 1.0 };
        return !(y >= 13 && (fx - 7.5).abs() <= cut);
    }
    let cut = if shape == "square" { 1 } else { 3 };
    (x - 1).min(14 - x) + (y - 1).min(14 - y) >= cut
}

fn icon_partner(_: &str) -> Name {
    "warm_charcoal"
}

pub fn render_icon(rec: &IconRec, spec: &IconSpec) -> Result<Canvas, String> {
    let grp = spec.groups.get(&rec.group).ok_or("unknown icon group")?;
    let fill = name(&grp.fill);
    let shade = name(
        spec.shade_of_fill
            .get(&grp.fill)
            .ok_or("no shade for fill")?,
    );
    let mut c = Canvas::new(S, S);
    let mask: HashSet<(i32, i32)> = (0..S)
        .flat_map(|y| (0..S).map(move |x| (x, y)))
        .filter(|&(x, y)| in_shape(&grp.shape, x, y))
        .collect();
    for &(x, y) in &mask {
        c.px(x, y, fill);
    }
    for &(x, y) in &mask {
        if !mask.contains(&(x + 1, y)) || !mask.contains(&(x, y + 1)) {
            c.px(x, y, shade);
        }
    }
    let [gx, gy] = spec.glyph_origin;
    for (j, row) in rec.glyph.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            if ch != '.' {
                let col = spec
                    .legend
                    .get(&ch.to_string())
                    .ok_or("glyph char not in legend")?;
                c.px(gx + i as i32, gy + j as i32, name(col));
            }
        }
    }
    c.outline_sel(icon_partner);
    c.despeckle();
    Ok(c)
}

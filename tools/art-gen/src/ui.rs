//! Editorial UI frames, headers, corner ornaments and narrative stamps (port of `render_ui.py`).

use crate::canvas::{name, Canvas, Name};
use crate::rng::seeded_rng;
use crate::shading::dark_partner;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Panel {
    pub name: String,
    pub mode: String,
    pub bg: String,
    pub line: String,
    pub bevel: String,
    pub inner: String,
    pub inner_style: String,
    #[serde(default)]
    pub accent: Option<String>,
    pub deco: String,
    pub deco_color: String,
    pub emblem: String,
    pub emblem_color: String,
    pub corner: String,
    pub header_bg: String,
}

#[derive(Deserialize)]
pub struct Stamp {
    pub name: String,
    pub kind: String,
    pub size: [i32; 2],
}

#[derive(Deserialize)]
pub struct Sized1 {
    pub size: i32,
}
#[derive(Deserialize)]
pub struct Sized2 {
    pub size: [i32; 2],
}

#[derive(Deserialize)]
pub struct UiSpec {
    pub culture: String,
    pub era: String,
    pub state: String,
    pub frame: Sized1,
    pub header: Sized2,
    pub corner_ornament: Sized1,
    pub emblems: BTreeMap<String, Vec<String>>,
    pub panels: Vec<Panel>,
    pub stamps: Vec<Stamp>,
}

fn nm(s: &str) -> Name {
    name(s)
}

/// Filled rect with its four corner pixels removed (restrained 1px corner radius).
fn rr(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, col: Name) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if (x == x0 || x == x1) && (y == y0 || y == y1) {
                continue;
            }
            c.px(x, y, col);
        }
    }
}

/// `cols` = (top, bottom, left, right).
fn perimeter(
    c: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    cols: [Name; 4],
    dash: Option<(i32, i32)>,
) {
    let (on, off) = dash.unwrap_or((1, 0));
    for x in x0..=x1 {
        if x % (on + off) < on {
            c.px(x, y0, cols[0]);
            c.px(x, y1, cols[1]);
        }
    }
    for y in y0..=y1 {
        if y % (on + off) < on {
            c.px(x0, y, cols[2]);
            c.px(x1, y, cols[3]);
        }
    }
}

pub fn render_frame(p: &Panel) -> Canvas {
    let mut c = Canvas::new(32, 32);
    let (line, bg, bevel, inner, dc) = (
        nm(&p.line),
        nm(&p.bg),
        nm(&p.bevel),
        nm(&p.inner),
        nm(&p.deco_color),
    );
    rr(&mut c, 0, 0, 31, 31, line);
    rr(&mut c, 1, 1, 30, 30, bg);
    perimeter(&mut c, 1, 1, 30, 30, [bevel; 4], None);
    let style = p.inner_style.as_str();
    match style {
        "single" => perimeter(&mut c, 3, 3, 28, 28, [inner; 4], None),
        "double" => {
            perimeter(&mut c, 3, 3, 28, 28, [inner; 4], None);
            perimeter(&mut c, 5, 5, 26, 26, [inner; 4], None);
        }
        "thick" => {
            perimeter(&mut c, 2, 2, 29, 29, [inner; 4], None);
            perimeter(&mut c, 3, 3, 28, 28, [inner; 4], None);
        }
        "split" => perimeter(
            &mut c,
            3,
            3,
            28,
            28,
            ["muted_blue", "terracotta", "muted_blue", "terracotta"],
            Some((3, 1)),
        ),
        _ => {}
    }
    let mid = [10, 14, 18, 22];
    match p.deco.as_str() {
        "ticks" => {
            for v in mid {
                c.vline(v, 5, 6, dc);
                c.vline(v, 25, 26, dc);
                c.hline(5, 6, v, dc);
                c.hline(25, 26, v, dc);
            }
        }
        "rungs" => {
            for v in mid {
                c.hline(3, 7, v, dc);
                c.hline(24, 28, v, dc);
            }
        }
        "dots" => {
            for (x, y) in [(15, 3), (15, 27), (3, 15), (27, 15)] {
                c.rect(x, y, x + 1, y + 1, dc);
                c.rect(x, y, x, y, "bone");
            }
        }
        "margin" => c.vline(7, 2, 29, dc),
        "rules" => {
            for v in [10, 18] {
                c.vline(v, 5, 6, dc);
                c.vline(v, 25, 26, dc);
                c.hline(5, 6, v, dc);
                c.hline(25, 26, v, dc);
            }
        }
        _ => {}
    }
    match p.accent.as_deref().filter(|a| !a.is_empty()) {
        Some(acc) if style != "split" => {
            for (x, y) in [(3, 3), (27, 3), (3, 27), (27, 27)] {
                c.rect(x, y, x + 1, y + 1, nm(acc));
            }
        }
        _ if style == "split" => {
            c.rect(3, 3, 4, 4, "pale_gold");
            c.rect(27, 27, 28, 28, "pale_gold");
        }
        _ => {}
    }
    c.despeckle();
    c
}

pub fn render_header(p: &Panel, emblems: &BTreeMap<String, Vec<String>>) -> Result<Canvas, String> {
    let mut c = Canvas::new(96, 16);
    let (inner, acc) = (nm(&p.inner), nm(p.accent.as_deref().unwrap_or("")));
    rr(&mut c, 0, 0, 95, 15, nm(&p.line));
    rr(&mut c, 1, 1, 94, 14, nm(&p.header_bg));
    c.hline(3, 92, 2, nm(&p.bevel));
    c.hline(3, 92, 12, inner);
    if p.mode == "dark" {
        c.hline(3, 92, 13, "ink");
    }
    let em = emblems.get(&p.emblem).ok_or("unknown emblem")?;
    for (j, row) in em.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            match ch {
                'X' => c.px(4 + i as i32, 3 + j as i32, nm(&p.emblem_color)),
                'a' => c.px(4 + i as i32, 3 + j as i32, "terracotta"),
                _ => {}
            }
        }
    }
    c.hline(82, 85, 7, inner);
    for (yy, w) in [(5, 1), (6, 3), (7, 5), (8, 3), (9, 1)] {
        c.hline(88 - w / 2, 88 + w / 2, yy, acc);
    }
    c.despeckle();
    Ok(c)
}

pub fn render_corner(p: &Panel) -> Result<Canvas, String> {
    let mut c = Canvas::new(16, 16);
    let (inner, acc) = (nm(&p.inner), nm(p.accent.as_deref().unwrap_or("")));
    let k = p.corner.as_str();
    match k {
        "rivet" => {
            c.hline(0, 11, 0, inner);
            c.vline(0, 0, 11, inner);
            c.rect(2, 2, 4, 4, acc);
            c.px(2, 2, "bone");
        }
        "cap" => {
            for y in 0..10 {
                for x in 0..10 {
                    if x + y <= 7 {
                        c.px(x, y, "brass");
                    } else if x + y == 8 {
                        c.px(x, y, "ink");
                    }
                }
            }
            c.rect(2, 2, 3, 3, "pale_gold");
        }
        "bracket" => {
            c.hline(0, 12, 0, inner);
            c.hline(0, 12, 1, inner);
            c.vline(0, 0, 12, inner);
            c.vline(1, 0, 12, inner);
            c.hline(9, 12, 2, inner);
            c.vline(2, 9, 12, inner);
            c.rect(3, 3, 5, 5, acc);
        }
        "fleuron" => {
            for (dy, w) in [(0, 1), (1, 3), (2, 5), (3, 3), (4, 1)] {
                c.hline(5 - w / 2, 5 + w / 2, 2 + dy, acc);
            }
            c.px(5, 4, "ink");
            c.hline(0, 2, 4, inner);
            c.vline(4, 0, 2, inner);
            c.hline(8, 14, 4, inner);
            c.vline(4, 8, 14, inner);
        }
        "node" => {
            c.disc(3.0, 3.0, 2.3, inner);
            c.px(3, 3, "bone");
            c.hline(6, 13, 3, inner);
            c.vline(3, 6, 13, inner);
            c.rect(13, 2, 14, 4, inner);
            c.rect(2, 13, 4, 14, inner);
        }
        "plain" => {
            c.hline(0, 12, 0, "ink");
            c.hline(0, 12, 2, "ink");
            c.vline(0, 0, 12, "ink");
            c.vline(2, 0, 12, "ink");
        }
        "ab" => {
            c.hline(0, 12, 0, "muted_blue");
            c.hline(0, 12, 1, "muted_blue");
            c.vline(0, 0, 12, "terracotta");
            c.vline(1, 0, 12, "terracotta");
            c.rect(3, 3, 5, 5, "pale_gold");
        }
        _ => return Err(format!("unknown corner {k}")),
    }
    if k != "plain" {
        c.outline_sel(dark_partner);
    }
    c.despeckle();
    Ok(c)
}

/// The Python source used the literals 6.28 / 6.2832 (not TAU); parity needs the same bits.
#[allow(clippy::approx_constant)]
pub fn render_stamp(st: &Stamp) -> Result<Canvas, String> {
    let mut rng = seeded_rng(&["stamp", &st.name]);
    match st.kind.as_str() {
        "wax" => {
            let mut c = Canvas::new(24, 24);
            let cx = 11.5f64;
            let (ph1, ph2) = (rng.random() * 6.28, rng.random() * 6.28);
            for y in 0..24 {
                for x in 0..24 {
                    let (dx, dy) = (x as f64 - cx, y as f64 - cx);
                    let a = dy.atan2(dx);
                    let r = 9.4 + 1.1 * (7.0 * a + ph1).sin() + 0.6 * (3.0 * a + ph2).sin();
                    let d = dx.hypot(dy);
                    if d <= r {
                        let col = if dx + dy < -5.0 && d > r - 4.0 {
                            "roof_light"
                        } else if dx + dy > 6.0 && d > r - 4.0 {
                            "roof_dark"
                        } else {
                            "terracotta"
                        };
                        c.px(x, y, col);
                    }
                }
            }
            for y in 0..24 {
                for x in 0..24 {
                    let d = (x as f64 - cx).hypot(y as f64 - cx);
                    if (6.0..=7.2).contains(&d) {
                        c.px(x, y, "roof_dark");
                    }
                }
            }
            for (dx, dy) in [
                (0, 0),
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (2, 0),
                (-2, 0),
                (0, 2),
                (0, -2),
                (1, 1),
                (-1, -1),
            ] {
                c.px(
                    11 + dx,
                    11 + dy,
                    if (dx as i32).abs() + (dy as i32).abs() < 3 {
                        "roof_dark"
                    } else {
                        "roof_light"
                    },
                );
            }
            c.px(11, 11, "roof_light");
            c.outline_sel(dark_partner);
            c.despeckle();
            Ok(c)
        }
        "ink_stamp" => {
            let mut c = Canvas::new(24, 24);
            let cx = 11.5f64;
            let gaps = [(0.35, 0.85), (3.5, 3.95)];
            for y in 0..24 {
                for x in 0..24 {
                    let (dx, dy) = (x as f64 - cx, y as f64 - cx);
                    let d = dx.hypot(dy);
                    let a = dy.atan2(dx).rem_euclid(6.2832);
                    if gaps.iter().any(|(lo, hi)| *lo <= a && a <= *hi) {
                        continue;
                    }
                    if (9.2..=11.0).contains(&d) || (7.0..=7.9).contains(&d) {
                        c.px(x, y, "berry");
                    }
                }
            }
            for y in 0..24 {
                for x in 0..24 {
                    let m = (x as f64 - cx).abs() + (y as f64 - cx).abs();
                    if (2.6..=4.6).contains(&m) {
                        c.px(x, y, "berry");
                    }
                }
            }
            c.rect(11, 11, 12, 12, "cloth_berry_dark");
            c.despeckle();
            Ok(c)
        }
        "divider_ledger" => {
            let mut c = Canvas::new(64, 8);
            c.hline(3, 28, 3, "ink");
            c.hline(36, 60, 3, "ink");
            c.hline(3, 28, 4, "aged_paper");
            c.hline(36, 60, 4, "aged_paper");
            c.rect(0, 1, 1, 6, "ink");
            c.rect(62, 1, 63, 6, "ink");
            for (yy, w) in [(0, 1), (1, 3), (2, 5), (3, 7), (4, 5), (5, 3), (6, 1)] {
                c.hline(32 - w / 2, 32 + w / 2, yy, "ink");
            }
            for (yy, w) in [(1, 1), (2, 3), (3, 5), (4, 3), (5, 1)] {
                c.hline(32 - w / 2, 32 + w / 2, yy, "brass");
            }
            c.px(31, 2, "pale_gold");
            for tx in [12, 20, 44, 52] {
                c.vline(tx, 1, 2, "ink");
                c.vline(tx, 5, 6, "ink");
            }
            c.despeckle();
            Ok(c)
        }
        "divider_chronicle" => {
            let mut c = Canvas::new(64, 8);
            c.hline(7, 56, 3, "dust");
            c.hline(7, 56, 4, "warm_charcoal");
            for nx in [4, 32, 59] {
                c.rect(nx - 2, 1, nx + 2, 6, "muted_blue");
                c.rect(nx - 1, 0, nx + 1, 7, "muted_blue");
                c.rect(nx - 1, 3, nx, 4, "pale_gold");
            }
            for ax in [18, 46] {
                for (dy, off) in [(0, 0), (1, 1), (2, 2), (3, 3), (4, 2), (5, 1), (6, 0)] {
                    c.hline(ax, ax + off, 1 + dy, "pale_gold");
                }
            }
            c.despeckle();
            Ok(c)
        }
        k => Err(format!("unknown stamp {k}")),
    }
}

/// Every UI asset of the recipe, by id (frames, headers, corners, stamps and dividers).
pub fn ui_canvases(s: &UiSpec) -> Result<Vec<(String, Canvas)>, String> {
    let mut out = vec![];
    for p in &s.panels {
        let pre = format!("ui_{}_{}_{}", s.culture, s.era, p.name);
        out.push((format!("{pre}-frame_{}", s.state), render_frame(p)));
        out.push((
            format!("{pre}-header_{}", s.state),
            render_header(p, &s.emblems)?,
        ));
        out.push((format!("{pre}-corner_{}", s.state), render_corner(p)?));
    }
    for st in &s.stamps {
        out.push((
            format!("narrative_{}_{}_{}_{}", s.culture, s.era, st.name, s.state),
            render_stamp(st)?,
        ));
    }
    Ok(out)
}

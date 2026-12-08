//! 48x48 portraits (port of `render_characters.render_portrait`).

use crate::canvas::{pyround, Canvas, Name};
use crate::character::*;
use crate::shading::dark_partner;

struct Expr {
    bl: [i32; 5],
    br: [i32; 5],
    lid: i32,
    wide: i32,
    mouth: &'static str,
    blush: bool,
    arc: bool,
    sweat: bool,
    bags: bool,
    tears: bool,
}

fn expr(name: &str) -> Result<Expr, String> {
    let e = |bl, br, lid, wide, mouth| Expr {
        bl,
        br,
        lid,
        wide,
        mouth,
        blush: false,
        arc: false,
        sweat: false,
        bags: false,
        tears: false,
    };
    Ok(match name {
        "neutral" => e([0; 5], [0; 5], 0, 0, "flat"),
        "content" => Expr {
            blush: true,
            arc: true,
            ..e([0; 5], [0; 5], 1, 0, "smile")
        },
        "curious" => e([0; 5], [-2; 5], 0, 1, "o"),
        "confident" => e([1, 1, 1, 0, 0], [0, 0, 1, 1, 1], 1, 0, "smirk"),
        "worried" => Expr {
            sweat: true,
            ..e([2, 1, 0, -1, -2], [-2, -1, 0, 1, 2], 0, 1, "wobble")
        },
        "tired" => Expr {
            bags: true,
            ..e([1; 5], [1; 5], 2, 0, "small")
        },
        "angry" => e([-2, -1, 0, 1, 2], [2, 1, 0, -1, -2], 1, 0, "frown_tight"),
        "grieving" => Expr {
            tears: true,
            ..e([2, 1, 0, -2, -3], [-3, -2, 0, 1, 2], 1, 0, "frown")
        },
        _ => return Err(format!("unknown expression {name}")),
    })
}

fn mouth_pts(kind: &str) -> Vec<(i32, i32)> {
    let row = |a: i32, b: i32, dy: i32| (a..b).map(move |dx| (dx, dy)).collect::<Vec<_>>();
    let cat = |mut a: Vec<(i32, i32)>, b: Vec<(i32, i32)>| {
        a.extend(b);
        a
    };
    match kind {
        "flat" => row(-2, 2, 0),
        "small" => row(-1, 1, 0),
        "smile" => cat(row(-3, 3, 0), vec![(-3, -1), (2, -1)]),
        "smirk" => cat(row(-2, 3, 0), vec![(3, 0), (3, -1)]),
        "o" => [-1, 0]
            .iter()
            .flat_map(|&dx| [-1, 0, 1].map(move |dy| (dx, dy)))
            .collect(),
        "wobble" => cat(row(-3, 1, 0), row(0, 3, 1)),
        "frown" => cat(row(-3, 3, 0), vec![(-3, 1), (2, 1)]),
        _ => cat(row(-2, 2, 0), vec![(-2, 1), (1, 1)]), // frown_tight
    }
}

fn head(age: &str) -> (f64, f64, f64) {
    match age {
        "youth" => (9.5, 10.5, 22.5),
        "middle_aged" => (11.0, 12.0, 20.5),
        "elder" => (10.0, 12.5, 21.5),
        _ => (10.5, 12.0, 20.5),
    }
}

const PCX: f64 = 23.5;

fn in_ellipse(x: i32, y: i32, ecx: f64, ecy: f64, erx: f64, ery: f64) -> bool {
    let (a, b) = ((x as f64 - ecx) / erx, (y as f64 - ecy) / ery);
    a.powf(2.0) + b.powf(2.0) <= 1.0
}

fn inside(shape: &str, rx: f64, ry: f64, cy: f64, x: i32, y: i32, grow: f64) -> bool {
    let (dx, dy) = (
        (x as f64 - PCX) / (rx + grow),
        (y as f64 - cy) / (ry + grow),
    );
    match shape {
        "oval" => {
            let taper = 1.0 - 0.28 * dy.max(0.0).powf(2.0);
            (dx / taper).powf(2.0) + dy.powf(2.0) <= 1.0
        }
        "round" => (dx / 1.07).powf(2.0) + (dy / 0.96).powf(2.0) <= 1.0,
        _ => dx.abs().powf(4.0) + dy.abs().powf(4.0) <= 1.0,
    }
}

pub fn render_portrait(ch: &Character, age: &str, ex_name: &str) -> Result<Canvas, String> {
    let mut c = Canvas::new(48, 48);
    let (rx, ry, cy) = head(age);
    let ytop = cy - ry;
    let (sk, sh, sl) = (
        skin(&ch.skin, ""),
        skin(&ch.skin, "shade"),
        skin(&ch.skin, "light"),
    );
    let (base, acc) = (ch.cloth_base.as_str(), ch.acc());
    let hair_main = hair_for_age(&ch.hair_color, age, false);
    let hair_side = hair_for_age(&ch.hair_color, age, true);
    let (hs_main, hl_main) = hair_shade_light(hair_main);
    let (hs_side, hl_side) = hair_shade_light(hair_side);
    let shape = ch.head_shape.as_str();
    let inn = |x: i32, y: i32, g: f64| inside(shape, rx, ry, cy, x, y, g);
    let ex = expr(ex_name)?;
    let hood = ch.headwear == "hood";
    let style = if hood { "covered" } else { ch.hair.as_str() };
    let eye_y = pyround(cy) - 1;
    let mouth_y = pyround(cy + ry * 0.60);
    let ink: Name = "ink";
    let mink = mouth_ink(ch);
    let fh = ch.facial_hair.as_str();

    if style == "long" {
        for y in ytop as i32 + 2..48 {
            for x in 0..48 {
                let d = (x as f64 - PCX).abs();
                if d <= rx + 3.2
                    && ((y as f64) < ytop + ry + 10.0 || d > rx - 1.0)
                    && (in_ellipse(x, y, PCX, cy + 4.0, rx + 3.6, ry + 9.0) || y as f64 > cy)
                {
                    c.px(x, y, hair_side);
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for y in 0..48 {
            for x in 0..48 {
                if in_ellipse(x, y, PCX + sx * (rx + 0.2), cy + 1.0, 2.0, 3.2) {
                    c.px(x, y, sh);
                }
            }
        }
    }
    let sy = if age != "elder" { 37 } else { 39 };
    for y in sy..48 {
        let k = y - sy;
        let i = if age != "elder" {
            [5, 3, 2, 1, 1][k.min(4) as usize]
        } else {
            [7, 5, 4, 3, 2, 1][k.min(5) as usize]
        }
        .max(0);
        for x in 6 + i..42 - i {
            let col = if x >= 33 {
                cloth(base, "dark")
            } else if x <= 11 {
                cloth(base, "light")
            } else {
                cloth(base, "")
            };
            c.px(x, y, col);
        }
    }
    let cut = ch.cut.as_str();
    let neck_top = (cy + ry) as i32 - 3;
    for y in neck_top..sy + 4 {
        c.hline(20, 27, y, sh);
    }
    if cut == "robe" {
        c.rect(17, sy - 3, 30, sy + 1, cloth(acc, "dark"));
        c.rect(18, sy - 3, 29, sy - 1, cloth(acc, ""));
        c.rect(21, sy - 2, 26, sy + 1, sh);
    } else if cut == "wrap" {
        for i in 0..10 {
            c.hline(16 + i, 18 + i, sy + i, cloth(acc, ""));
            c.hline(31 - i - 2, 31 - i, sy + i, cloth(base, "dark"));
        }
        for i in 0..5 {
            c.hline(21 + i, 26 - i, sy + i - 1, sh);
        }
    } else {
        c.ellipse(PCX, sy as f64 - 1.0, 6.2, 5.0, cloth(acc, "dark"));
        c.ellipse(PCX, sy as f64 - 1.4, 5.2, 4.2, sh);
    }
    for y in 0..48 {
        for x in 0..48 {
            if inn(x, y, 0.0) {
                let (xf, yf) = (x as f64, y as f64);
                let col = if xf >= PCX + rx * 0.55 || yf >= cy + ry * 0.78 {
                    sh
                } else if xf <= PCX - rx * 0.45 && yf < cy + 2.0 && yf > ytop + 8.0 {
                    sl
                } else {
                    sk
                };
                c.px(x, y, col);
            }
        }
    }
    let ny = eye_y + 5;
    match ch.nose.as_str() {
        "small" => c.hline(23, 24, ny, sh),
        "long" => {
            c.vline(24, eye_y + 1, ny, sh);
            c.hline(22, 24, ny + 1, sh);
        }
        _ => {
            c.hline(21, 26, ny, sh);
            c.hline(23, 24, ny - 1, sh);
        }
    }
    match fh {
        "stubble" => {
            for y in mouth_y - 2..48 {
                for x in 0..48 {
                    if inn(x, y, 0.0)
                        && !((x as f64 - 23.5).abs() < 3.5 && ((y - mouth_y) as f64).abs() < 1.6)
                    {
                        c.px(x, y, sh);
                    }
                }
            }
        }
        "mustache" => {
            c.rect(20, mouth_y - 3, 27, mouth_y - 2, hair_main);
            c.px(19, mouth_y - 2, hair_main);
            c.px(28, mouth_y - 2, hair_main);
            c.hline(21, 26, mouth_y - 3, hs_main);
        }
        "beard" => {
            for y in mouth_y - 3..48 {
                for x in 0..48 {
                    if inn(x, y, 0.0) {
                        c.px(x, y, hair_main);
                    }
                }
            }
            c.hline(18, 29, mouth_y - 3, hs_main);
        }
        _ => {}
    }
    for (dx, dy) in mouth_pts(ex.mouth) {
        c.px(
            23 + dx,
            mouth_y + dy,
            if fh != "beard" { mink } else { ink },
        );
    }
    if ex.mouth == "o" {
        c.rect(22, mouth_y, 23, mouth_y, "ink");
    }
    let (w, mut h) = match ch.eyes.as_str() {
        "round" => (5, 5),
        "almond" => (6, 4),
        _ => (4, 4),
    };
    if age == "youth" {
        h += 1;
    }
    h += ex.wide;
    for sx in [-1i32, 1] {
        let cx_eye = 23.5 + sx as f64 * 4.6;
        let x0 = pyround(cx_eye - w as f64 / 2.0 + 0.5);
        let y0 = eye_y - 1;
        if ex.arc {
            c.hline(x0 + 1, x0 + w - 2, y0 + 1, ink);
            c.vline(x0, y0 + 2, y0 + 2, ink);
            c.vline(x0 + w - 1, y0 + 2, y0 + 2, ink);
        } else {
            c.hline(x0, x0 + w - 1, y0, ink);
            for yy in 1..h {
                c.hline(x0, x0 + w - 1, y0 + yy, "bone");
            }
            let iw = if w < 6 { 2 } else { 3 };
            let ix = x0 + (w - iw) / 2;
            for yy in 1..h {
                c.hline(ix, ix + iw - 1, y0 + yy, ink);
            }
            if h > 2 {
                c.px(ix, y0 + 1, "bone");
            }
            for yy in 1..1 + ex.lid {
                c.hline(x0, x0 + w - 1, y0 + yy, sh);
            }
        }
        if ex.bags || age == "elder" {
            c.hline(x0 + 1, x0 + w - 2, y0 + h, sh);
        }
        if ex.tears {
            let tx = x0 + if sx < 0 { 1 } else { w - 2 };
            c.vline(tx, y0 + h + 1, y0 + h + 5, "water_shallow");
        }
        let mut arr = if sx < 0 {
            ex.bl.to_vec()
        } else {
            ex.br.to_vec()
        };
        arr.push(arr[4]);
        let bcol = if age != "elder" {
            hs_main
        } else {
            "rock_light"
        };
        let (by, bx0) = (eye_y - 4, x0 - 1);
        for (i, off) in arr.iter().enumerate() {
            let xx = bx0 + i as i32;
            c.px(xx, by + off, bcol);
            c.px(xx, by + off + 1, bcol);
        }
    }
    if ex.blush || age == "youth" {
        for sx in [-1, 1] {
            let bx = 23 + sx * 7 - i32::from(sx < 0);
            c.hline(bx, bx + 2, mouth_y - 3, "roof_light");
            c.hline(bx, bx + 2, mouth_y - 2, "roof_light");
        }
    }
    if ex.sweat {
        c.rect(34, eye_y - 7, 35, eye_y - 5, "water_shallow");
        c.px(34, eye_y - 7, "water_foam");
    }
    if age == "middle_aged" || age == "elder" {
        for sx in [-1, 1] {
            c.vline(23 + sx * 6 - i32::from(sx < 0), mouth_y - 3, mouth_y, sh);
        }
    }
    if age == "elder" {
        c.hline(19, 28, eye_y - 8, sh);
        c.hline(21, 26, eye_y - 10, sh);
        for sx in [-1, 1] {
            c.vline(23 + sx * 9 - i32::from(sx < 0), eye_y, eye_y + 2, sh);
        }
    }
    // hair (front)
    let short_kind = style == "short" || style == "long";
    let hairline = |x: i32| {
        let d = (x as f64 - PCX).abs();
        if short_kind {
            ytop + 6.0 + 0.38 * d
        } else {
            ytop + 4.0 + 0.25 * d
        }
    };
    if matches!(style, "short" | "cropped" | "bun" | "long") {
        for y in 0..48 {
            for x in 0..48 {
                let gx = rx + if short_kind { 1.4 } else { 0.8 };
                let gy = ry + if short_kind { 2.0 } else { 1.2 };
                if in_ellipse(x, y, PCX, cy - 1.6, gx, gy) && (y as f64) < hairline(x) {
                    let side = (x as f64 - PCX).abs() > rx - 3.0;
                    let (mc, ms, ml) = if side {
                        (hair_side, hs_side, hl_side)
                    } else {
                        (hair_main, hs_main, hl_main)
                    };
                    let col = if (y as f64) < ytop + 3.0 && (x as f64) < PCX - 1.0 {
                        ml
                    } else if y as f64 >= hairline(x) - 1.6 && !side {
                        ms
                    } else {
                        mc
                    };
                    c.px(x, y, col);
                }
            }
        }
        if style == "bun" {
            c.disc(PCX, ytop - 1.5, 4.4, hair_main);
            c.disc(PCX - 1.2, ytop - 2.6, 2.0, hl_main);
            c.hline(21, 26, (ytop + 1.0) as i32, hs_main);
        }
        if style == "long" {
            for y in (ytop + 9.0) as i32..46 {
                c.hline(
                    (PCX - rx - 3.0) as i32,
                    (PCX - rx + 1.0) as i32,
                    y,
                    hair_side,
                );
                c.hline((PCX + rx - 1.5) as i32, (PCX + rx + 2.5) as i32, y, hs_side);
            }
        }
    } else if style == "covered" {
        let hc = if !hood { acc } else { base };
        for y in 0..48 {
            for x in 0..48 {
                let in_outer = in_ellipse(x, y, PCX, cy - 0.5, rx + 3.4, ry + 3.2)
                    && (y as f64) < cy + ry + 2.0;
                let in_face =
                    in_ellipse(x, y, PCX, cy + 1.5, rx - 1.6, ry - 2.0) && y as f64 > ytop + 6.0;
                if in_outer && !in_face {
                    let col = if x as f64 >= PCX + 5.0 {
                        cloth(hc, "dark")
                    } else if x as f64 <= PCX - 7.0 && (y as f64) < cy {
                        cloth(hc, "light")
                    } else {
                        cloth(hc, "")
                    };
                    c.px(x, y, col);
                }
            }
        }
    }
    match ch.headwear.as_str() {
        "headband" => {
            for y in (ytop + 5.0) as i32..(ytop + 7.0) as i32 {
                for x in 0..48 {
                    if inn(x, y, 0.6) {
                        c.px(
                            x,
                            y,
                            if y == (ytop + 6.0) as i32 {
                                cloth(acc, "dark")
                            } else {
                                cloth(acc, "")
                            },
                        );
                    }
                }
            }
        }
        "strawhat" => {
            c.ellipse(PCX, ytop + 6.0, 19.0, 3.6, "thatch_dark");
            c.ellipse(PCX, ytop + 4.5, 19.0, 3.4, "thatch_mid");
            c.ellipse(PCX, ytop + 1.0, 9.5, 6.5, "thatch_mid");
            c.rect(15, (ytop + 2.5) as i32, 32, (ytop + 3.5) as i32, "brass");
            c.ellipse(PCX - 3.0, ytop - 1.0, 3.5, 2.2, "brass");
        }
        "cap" => {
            for y in (ytop - 6.0) as i32..(ytop + 8.0) as i32 {
                for x in 0..48 {
                    if in_ellipse(x, y, PCX, ytop + 4.5, rx + 1.4, 9.0) && (y as f64) < ytop + 7.0 {
                        let col = if (y as f64) < ytop + 1.0 && (x as f64) < PCX - 1.0 {
                            cloth(base, "")
                        } else {
                            cloth(base, "dark")
                        };
                        c.px(x, y, col);
                    }
                }
            }
            c.hline(
                (PCX - rx - 2.0) as i32,
                (PCX + rx + 2.0) as i32,
                (ytop + 7.0) as i32,
                cloth(base, "dark"),
            );
        }
        _ => {}
    }
    match ch.accessory.as_str() {
        "necklace" => {
            for (a, b, y) in [
                (19, 20, sy + 1),
                (20, 21, sy + 3),
                (22, 25, sy + 5),
                (26, 27, sy + 3),
                (27, 28, sy + 1),
            ] {
                c.hline(a, b, y, "brass");
            }
            c.rect(23, sy + 6, 24, sy + 7, "pale_gold");
        }
        "earring" => {
            for sx in [-1.0f64, 1.0] {
                let xx = (PCX + sx * (rx + 0.6)) as i32 - i32::from(sx < 0.0);
                c.rect(xx, (cy + 4.0) as i32, xx + 1, (cy + 5.0) as i32, "brass");
            }
        }
        "satchel" => {
            for y in sy..48 {
                let xs = 9 + ((y - sy) as f64 * 1.3) as i32;
                c.hline(xs, xs + 3, y, "wood_mid");
                c.px(xs + 3, y, "wood_dark");
            }
            c.rect(23, 44, 25, 46, "brass");
        }
        "scarf" => {
            c.ellipse(PCX, sy as f64 + 0.5, 9.6, 3.6, cloth(acc, ""));
            c.ellipse(PCX, sy as f64 + 1.6, 9.6, 2.6, cloth(acc, "dark"));
            c.rect(26, sy + 2, 29, sy + 8, cloth(acc, ""));
            c.vline(29, sy + 2, sy + 8, cloth(acc, "dark"));
        }
        _ => {}
    }
    c.outline_sel(dark_partner);
    c.despeckle();
    Ok(c)
}

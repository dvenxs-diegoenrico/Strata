//! 32x48 street-zoom characters (port of `render_characters_tall.py`).

use crate::canvas::Canvas;
use crate::character::*;
use crate::shading::dark_partner;

const HEAD_TOP: i32 = 4;
const HEAD_ROWS: i32 = 8;
const X0: i32 = 11;
const X1: i32 = 20;

fn inset(shape: &str) -> [i32; 8] {
    match shape {
        "oval" => [2, 1, 0, 0, 0, 0, 1, 3],
        "round" => [2, 1, 0, 0, 0, 0, 1, 2],
        _ => [1, 0, 0, 0, 0, 0, 0, 1],
    }
}

pub fn render_tall(ch: &Character, pose: &str) -> Result<Canvas, String> {
    let mut c = Canvas::new(32, 48);
    let (base, acc) = (ch.cloth_base.as_str(), ch.acc());
    let (sk, sh, sl) = (
        skin(&ch.skin, ""),
        skin(&ch.skin, "shade"),
        skin(&ch.skin, "light"),
    );
    let hair_main = hair_for_age(&ch.hair_color, "adult", false);
    let (h_shade, h_light) = hair_shade_light(hair_main);
    let cut = ch.cut.as_str();
    let headwear = ch.headwear.as_str();
    let walking = pose == "walking-a" || pose == "walking-b";
    let dy = i32::from(pose == "walking-a");
    let (wide, tuck) = match pose {
        "walking-a" => (Some('L'), Some('R')),
        "walking-b" => (Some('R'), Some('L')),
        _ => (None, None),
    };

    let (leg_top, leg_bot) = (26 + dy, 43);
    for (side, lx) in [('L', 12), ('R', 17)] {
        let ox = if Some(side) == wide {
            if side == 'L' {
                -2
            } else {
                2
            }
        } else if Some(side) == tuck {
            if side == 'L' {
                1
            } else {
                -1
            }
        } else {
            0
        };
        let up = if Some(side) == tuck { 2 } else { 0 };
        let x = lx + ox;
        if cut != "robe" {
            c.rect(x, leg_top, x + 2, leg_bot - up, cloth(base, "dark"));
        }
        let (sx0, sx1) = (x - 1, x + 3);
        c.rect(sx0, 44 - up, sx1, 45 - up, "wood_dark");
        c.hline(sx0, sx1, 44 - up, "wood_mid");
    }
    let (t_top, t_bot) = (13 + dy, 25 + dy);
    for y in t_top..=t_bot {
        let k = (y - t_top) as f64 / (t_bot - t_top) as f64;
        let (x0, x1) = if k < 0.45 { (10, 21) } else { (11, 20) };
        c.hline(x0, x1, y, cloth(base, ""));
        c.px(x0, y, cloth(base, "light"));
        c.px(x1, y, cloth(base, "dark"));
        if k > 0.3 {
            c.px(x1 - 1, y, cloth(base, "dark"));
        }
    }
    if cut == "robe" {
        for y in t_bot + 1..43 {
            let k = (y - t_bot) as f64 / (43 - t_bot) as f64;
            let (x0, x1) = (11 - (k * 2.4) as i32, 20 + (k * 2.4) as i32);
            c.hline(x0, x1, y, cloth(base, ""));
            c.px(x0, y, cloth(base, "light"));
            c.hline(x1 - 1, x1, y, cloth(base, "dark"));
        }
        c.hline(8, 23, 43, cloth(base, "dark"));
    } else if cut == "tunic" {
        for y in t_bot + 1..30 + dy {
            c.hline(10, 21, y, cloth(base, ""));
            c.px(21, y, cloth(base, "dark"));
        }
        c.hline(10, 21, 29 + dy, cloth(base, "dark"));
    }
    if !acc.is_empty() {
        if cut == "wrap" {
            for i in 0..11 {
                c.hline(11 + i / 2, 12 + i / 2 + 1, t_top + i, cloth(acc, ""));
            }
        } else {
            c.hline(14, 17, t_top, cloth(acc, ""));
            if cut == "tunic" {
                c.hline(10, 21, t_bot - 1, cloth(acc, ""));
                c.hline(10, 21, t_bot, cloth(acc, "dark"));
            }
        }
    }
    for (side, ax) in [('L', 8), ('R', 22)] {
        let fwd = walking && side == if wide == Some('L') { 'R' } else { 'L' };
        let back = walking && !fwd;
        let top = 14 + dy;
        let bot = 25 + dy + i32::from(fwd) - i32::from(back);
        let ox = if fwd {
            if side == 'L' {
                -1
            } else {
                1
            }
        } else {
            0
        };
        c.rect(ax + ox, top, ax + ox + 1, bot, cloth(base, ""));
        c.vline(
            ax + ox + i32::from(side != 'L'),
            top + 1,
            bot,
            cloth(base, if side == 'L' { "light" } else { "dark" }),
        );
        c.rect(ax + ox, bot + 1, ax + ox + 1, bot + 2, sk);
        c.hline(ax + ox, ax + ox + 1, bot + 2, sh);
    }
    let hy = HEAD_TOP + dy;
    let ins = inset(&ch.head_shape);
    for r in 0..HEAD_ROWS {
        let i = ins[r as usize];
        c.hline(X0 + i, X1 - i, hy + r, sk);
        c.px(X1 - i, hy + r, sh);
        if (2..=5).contains(&r) {
            c.px(X0 + i, hy + r, sl);
        }
    }
    c.hline(X0 + ins[7], X1 - ins[7], hy + HEAD_ROWS - 1, sh);
    c.hline(14, 17, hy + HEAD_ROWS, sh);
    let ey = hy + 3;
    for (side, ex) in [('L', 13), ('R', 17)] {
        let out = if side == 'L' { -1 } else { 1 };
        let lash = if side == 'R' {
            (ex + out, ex + 1 + 1)
        } else {
            (ex - 1, ex + 1)
        };
        let outer_white = if side == 'L' { ex - 1 } else { ex + 2 };
        match ch.eyes.as_str() {
            "round" => {
                c.hline(lash.0, lash.1, ey, "ink");
                c.rect(ex, ey + 1, ex + 1, ey + 2, "ink");
                c.px(ex, ey + 1, "bone");
                c.px(outer_white, ey + 1, "bone");
            }
            "almond" => {
                c.hline(lash.0, lash.1, ey, "ink");
                c.rect(ex, ey + 1, ex + 1, ey + 1, "ink");
                c.px(outer_white, ey + 1, "bone");
                c.px(if side == 'L' { ex + 1 } else { ex }, ey + 2, sh);
            }
            _ => {
                c.hline(ex, ex + 1, ey, "ink");
                c.hline(ex, ex + 1, ey + 1, "ink");
                c.px(ex, ey + 1, "bone");
            }
        }
    }
    for ex in [13, 17] {
        let thick = ch.brows == "thick";
        c.hline(
            ex - i32::from(thick),
            ex + 1,
            ey - 2,
            if hair_main != "hair_black" {
                hair_main
            } else {
                h_light
            },
        );
        if ch.brows == "straight" {
            c.hline(ex, ex + 1, ey - 2, h_shade);
        }
    }
    let ny = ey + 3;
    match ch.nose.as_str() {
        "long" => c.vline(15, ey + 1, ny, sh),
        "broad" => c.hline(14, 17, ny, sh),
        _ => {
            c.px(15, ny, sh);
            c.px(16, ny, sh);
        }
    }
    let my = ny + 1;
    let mcol = if ch.facial_hair == "beard" {
        "ink"
    } else {
        mouth_ink(ch)
    };
    c.hline(15, 16, my, mcol);
    let style = if headwear == "hood" {
        "covered"
    } else {
        ch.hair.as_str()
    };
    if matches!(style, "short" | "long" | "bun" | "cropped") {
        let rows: &[(i32, i32)] = match style {
            "short" | "long" => &[(12, 19), (11, 20), (11, 20)],
            _ => &[(12, 19), (11, 20)],
        };
        for (i, (a, b)) in rows.iter().enumerate() {
            let y = hy - 2 + i as i32;
            c.hline(*a, *b, y, hair_main);
            if i == 0 {
                c.hline(*a, a + (b - a) / 2, y, h_light);
            }
            c.px(*b, y, h_shade);
        }
        if style == "short" || style == "long" {
            for sx in [11, 20] {
                c.vline(sx, hy + 1, hy + 2, hair_main);
            }
            c.hline(13, 15, hy + 1, hair_main);
        }
        if style == "bun" {
            c.rect(14, hy - 5, 17, hy - 3, hair_main);
            c.hline(14, 15, hy - 5, h_light);
            c.px(17, hy - 3, h_shade);
        }
        if style == "long" {
            for y in hy + 1..23 + dy {
                c.hline(9, 10, y, hair_main);
                c.hline(21, 22, y, h_shade);
            }
            c.hline(9, 10, hy + 2, h_light);
        }
    } else if style == "covered" {
        let hood = if headwear != "hood" { acc } else { base };
        c.hline(12, 19, hy - 2, cloth(hood, "dark"));
        c.rect(10, hy - 1, 21, hy + 1, cloth(hood, ""));
        for y in hy + 2..hy + HEAD_ROWS + 1 {
            c.hline(10, 11, y, cloth(hood, ""));
            c.hline(20, 21, y, cloth(hood, "dark"));
        }
    }
    match headwear {
        "headband" => {
            c.hline(X0, X1, hy + 1, cloth(acc, ""));
            c.hline(X0, X1, hy + 2, cloth(acc, "dark"));
        }
        "strawhat" => {
            c.hline(7, 24, hy, "thatch_mid");
            c.hline(9, 22, hy + 1, "thatch_dark");
            c.rect(12, hy - 3, 19, hy - 1, "thatch_mid");
            c.hline(12, 19, hy - 1, "brass");
            c.hline(13, 15, hy - 3, "brass");
        }
        "cap" => {
            c.rect(11, hy - 2, 20, hy + 1, cloth(base, "dark"));
            c.hline(11, 15, hy - 2, cloth(base, ""));
            c.hline(9, 16, hy + 2, cloth(base, "dark"));
        }
        _ => {}
    }
    match ch.facial_hair.as_str() {
        "stubble" => {
            c.hline(X0 + 2, X1 - 2, hy + HEAD_ROWS - 2, sh);
            c.hline(X0 + 3, X1 - 3, hy + HEAD_ROWS - 1, sh);
        }
        "mustache" => {
            c.hline(13, 18, ny, hair_main);
            c.hline(13, 14, ny + 1, hair_main);
            c.hline(17, 18, ny + 1, hair_main);
        }
        "beard" => {
            c.hline(12, 19, my - 1, hair_main);
            c.hline(12, 19, my, hair_main);
            c.hline(13, 18, my + 1, hair_main);
            c.hline(14, 17, my + 2, h_shade);
            c.hline(15, 16, my, "ink");
        }
        _ => {}
    }
    match ch.accessory.as_str() {
        "necklace" => {
            c.hline(14, 17, t_top + 1, "brass");
            c.rect(15, t_top + 2, 16, t_top + 3, "pale_gold");
        }
        "earring" => {
            for ex in [10, 21] {
                c.vline(ex, hy + 4, hy + 5, "brass");
            }
        }
        "satchel" => {
            for i in 0..11 {
                c.hline(11 + i, 12 + i, t_top + i, "wood_mid");
            }
            c.rect(21, t_bot - 3, 24, t_bot + 2, "wood_dark");
            c.hline(21, 24, t_bot - 3, "wood_light");
        }
        "scarf" => {
            c.rect(12, t_top, 19, t_top + 1, cloth(acc, ""));
            c.rect(19, t_top + 2, 20, t_top + 5, cloth(acc, "dark"));
        }
        _ => {}
    }
    c.outline_sel(dark_partner);
    c.hline(9, 22, 46, "warm_charcoal");
    c.hline(11, 20, 47, "warm_charcoal");
    c.despeckle();
    Ok(c)
}

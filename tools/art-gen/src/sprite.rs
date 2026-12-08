//! 24x24 character sprites (port of `render_characters.render_sprite`).

use crate::canvas::{Canvas, Name};
use crate::character::*;
use crate::shading::dark_partner;

const FEET: i32 = 22;
const CX: i32 = 12;
const WALKS: [&str; 4] = ["walking-a", "walking-b", "walking-c", "walking-d"];
const POSES: [&str; 12] = [
    "walking-a",
    "walking-b",
    "walking-c",
    "walking-d",
    "sleeping",
    "socializing",
    "eating",
    "carrying",
    "celebrating",
    "arguing",
    "grieving",
    "illness",
];

struct Age {
    legs: i32,
    torso: i32,
    half: i32,
    head_h: i32,
    stoop: i32,
}

fn age_spr(age: &str) -> Result<Age, String> {
    let (legs, torso, half, head_h, stoop) = match age {
        "youth" => (3, 4, 3, 7, 0),
        "adult" => (5, 7, 4, 8, 0),
        "middle_aged" => (5, 7, 5, 8, 0),
        "elder" => (4, 6, 4, 8, 1),
        _ => return Err(format!("unknown age {age}")),
    };
    Ok(Age {
        legs,
        torso,
        half,
        head_h,
        stoop,
    })
}

fn tool(c: &mut Canvas, name: &str, x: i32, torso_top: i32, dy: i32) {
    let t = torso_top + dy;
    match name {
        "net" => {
            c.vline(x, t - 1, FEET, "wood_mid");
            c.rect(x, t - 3, x + 2, t - 1, "sand_mid");
            c.hline(x, x + 2, t - 3, "sand_dark");
        }
        "hoe" => {
            c.vline(x, t - 2, FEET, "wood_mid");
            c.rect(x, t - 3, x + 2, t - 3, "rock_light");
            c.px(x + 2, t - 2, "rock_mid");
        }
        "hammer" => {
            c.vline(x, t, t + 5, "wood_mid");
            c.rect(x - 1, t - 2, x + 1, t - 1, "rock_mid");
            c.hline(x - 1, x + 1, t - 2, "rock_light");
        }
        "herbs" => {
            c.rect(x, t + 2, x + 1, t + 5, "grass_mid");
            c.px(x, t + 2, "grass_hi");
            c.px(x + 1, t + 1, "berry");
        }
        "satchel" => {
            c.rect(x - 1, t + 3, x + 1, t + 5, "wood_dark");
            c.hline(x - 1, x + 1, t + 3, "wood_light");
            c.px(x, t + 4, "pale_gold");
        }
        "staff" => {
            c.vline(x, t - 4, FEET, "wood_light");
            c.rect(x - 1, t - 6, x, t - 5, "brass");
        }
        _ => {}
    }
}

pub fn render_sprite(
    ch: &Character,
    age: &str,
    prof: Option<&Profession>,
    state: &str,
) -> Result<Canvas, String> {
    let pose = if POSES.contains(&state) {
        state
    } else {
        "idle"
    };
    let mut c = Canvas::new(24, 24);
    let a = age_spr(age)?;
    let (half, legs, torso_h, head_h, stoop) = (a.half, a.legs, a.torso, a.head_h, a.stoop);
    let cut = ch.cut.as_str();
    let (base, acc) = (ch.cloth_base.as_str(), ch.acc());
    let (sk, sh) = (skin(&ch.skin, ""), skin(&ch.skin, "shade"));
    let bob = i32::from(pose == "walking-a" || pose == "walking-b");
    let head_dy = i32::from(pose == "grieving" || pose == "illness");
    let torso_bot = FEET - legs + bob;
    let torso_top = torso_bot - torso_h + 1;
    let (x0, x1) = (CX - half, CX + half - 1);
    let ht = torso_top - head_h + stoop + head_dy;
    let shift = stoop + i32::from(pose == "illness");
    let (hx0, hx1) = (CX - 4 + shift, CX + 3 + shift);
    let hair_main = hair_for_age(&ch.hair_color, age, false);
    let hair_side = hair_for_age(&ch.hair_color, age, true);
    let mut headwear = ch.headwear.as_str();
    let mut apron = false;
    let mut tool_name: Option<&str> = None;
    if let Some(p) = prof {
        headwear = p.headwear.as_str();
        apron = p.apron;
        tool_name = Some(p.tool.as_str());
    }

    let (wide, tuck): (Option<i32>, Option<i32>) = match pose {
        "walking-a" => (Some(CX - 3), Some(CX + 1)),
        "walking-b" => (Some(CX + 1), Some(CX - 3)),
        "walking-c" => (None, Some(CX + 1)),
        "walking-d" => (None, Some(CX - 3)),
        _ => (None, None),
    };
    let leg_top = FEET - legs + 1 + bob.min(0);
    for lx in [CX - 3, CX + 1] {
        let left = lx < CX;
        let ox = if Some(lx) == wide {
            if left {
                -1
            } else {
                1
            }
        } else if Some(lx) == tuck {
            if left {
                1
            } else {
                -1
            }
        } else {
            0
        };
        let up = i32::from(Some(lx) == tuck || pose == "celebrating");
        let x = lx + ox;
        if cut != "robe" {
            c.rect(x, leg_top, x + 1, FEET - up, cloth(base, "dark"));
        }
        let shoe_y = if cut != "robe" {
            FEET - up
        } else if Some(lx) == tuck {
            FEET - 1
        } else {
            FEET
        };
        if cut == "robe" && WALKS.contains(&pose) {
            c.hline(x, x + 1, shoe_y, "wood_dark");
        } else if cut == "robe" {
            if pose != "celebrating" {
                c.hline(lx, lx + 1, FEET, "wood_dark");
            }
        } else {
            c.hline(
                if left { x - 1 } else { x },
                if left { x + 1 } else { x + 2 },
                shoe_y,
                "wood_dark",
            );
        }
    }
    // torso
    c.rect(x0, torso_top, x1, torso_bot, cloth(base, ""));
    c.vline(x1, torso_top, torso_bot, cloth(base, "dark"));
    c.vline(x0 + 1, torso_top + 1, torso_bot - 1, cloth(base, "light"));
    c.px(x0, torso_bot, sk);
    c.px(x1, torso_bot, sk);
    if cut == "robe" {
        for y in torso_bot + 1..FEET {
            c.hline(x0 - 1, x1 + 1, y, cloth(base, ""));
            c.px(x1 + 1, y, cloth(base, "dark"));
        }
        c.hline(x0 - 1, x1 + 1, FEET - 1, cloth(base, "dark"));
    }
    if !acc.is_empty() {
        if cut == "wrap" {
            for i in 0..torso_h {
                c.hline(x0 + 1 + i, x0 + 2 + i, torso_top + i, cloth(acc, ""));
            }
        } else {
            c.hline(CX - 2, CX + 1, torso_top, cloth(acc, ""));
            if cut == "tunic" {
                c.hline(x0, x1, torso_bot - 1, cloth(acc, ""));
            }
        }
    }
    if apron {
        c.rect(
            CX - 2,
            torso_top + 2,
            CX + 1,
            if cut == "robe" {
                FEET - 1
            } else {
                torso_bot + 2
            },
            "wood_dark",
        );
        c.hline(CX - 2, CX + 1, torso_top + 2, "wood_mid");
    }

    // head
    let mut insets = vec![0i32; head_h as usize];
    insets[0] = 1;
    if ch.head_shape == "oval" || ch.head_shape == "round" {
        insets[(head_h - 1) as usize] = if ch.head_shape == "oval" { 2 } else { 1 };
        if ch.head_shape == "oval" {
            insets[(head_h - 2) as usize] = 1;
        }
    }
    for r in 0..head_h {
        let i = insets[r as usize];
        c.hline(hx0 + i, hx1 - i, ht + r, sk);
        if hx1 - i >= hx0 + i {
            c.px(hx1 - i, ht + r, sh);
        }
    }
    let last = insets[(head_h - 1) as usize];
    c.hline(hx0 + last, hx1 - last, ht + head_h - 1, sh);
    let ey = ht + 3;
    let (ex_l, ex_r) = (CX - 2 + shift, CX + 1 + shift);
    c.px(ex_l, ey, "ink");
    c.px(ex_r, ey, "ink");
    if ch.eyes == "round" {
        c.px(ex_l, ey + 1, "ink");
        c.px(ex_r, ey + 1, "ink");
    }
    let mouth_y = ht + head_h - 2;
    let nose_y = mouth_y - 1;
    if ch.nose == "long" {
        c.px(CX + shift, nose_y, sh);
    } else if ch.nose == "broad" {
        c.hline(CX - 1 + shift, CX + shift, nose_y, sh);
    }
    let mcol: Name = if ch.facial_hair == "beard" { "ink" } else { sh };
    c.hline(CX - 1 + shift, CX + shift, mouth_y, mcol);
    if age == "middle_aged" || age == "elder" {
        c.px(hx0 + 1, mouth_y - 1, sh);
        c.px(hx1 - 2, mouth_y - 1, sh);
    }

    // hair / hood
    let style = if headwear == "hood" {
        "covered"
    } else {
        ch.hair.as_str()
    };
    match style {
        "short" => {
            c.hline(hx0 + 1, hx1 - 1, ht - 1, hair_main);
            c.rect(hx0, ht, hx1, ht + 1, hair_main);
            c.px(hx0, ht + 2, hair_side);
            c.px(hx1, ht + 2, hair_side);
        }
        "cropped" | "bun" => {
            c.hline(hx0 + 1, hx1 - 1, ht - 1, hair_main);
            c.hline(hx0, hx1, ht, hair_main);
            if style == "bun" {
                c.rect(CX - 1 + shift, ht - 3, CX + 1 + shift, ht - 2, hair_main);
            }
        }
        "long" => {
            c.hline(hx0 + 1, hx1 - 1, ht - 1, hair_main);
            c.rect(hx0, ht, hx1, ht + 1, hair_main);
            c.vline(hx0, ht + 2, ht + head_h + 1, hair_side);
            c.vline(hx1, ht + 2, ht + head_h + 1, hair_side);
        }
        "covered" => {
            let hood = if headwear != "hood" { acc } else { base };
            c.hline(hx0 + 1, hx1 - 1, ht - 1, cloth(hood, "dark"));
            c.rect(hx0 - 1, ht, hx1 + 1, ht + 1, cloth(hood, ""));
            for y in ht + 2..ht + head_h {
                c.px(hx0 - 1, y, cloth(hood, "dark"));
                c.px(hx0, y, cloth(hood, ""));
                c.px(hx1, y, cloth(hood, "dark"));
                c.px(hx1 + 1, y, cloth(hood, "dark"));
            }
        }
        _ => {}
    }
    match headwear {
        "headband" => c.hline(hx0, hx1, ht + 1, cloth(acc, "")),
        "strawhat" => {
            c.hline(hx0 - 2, hx1 + 2, ht, "thatch_mid");
            c.hline(hx0 - 1, hx1 + 1, ht + 1, "thatch_dark");
            c.hline(hx0 + 1, hx1 - 1, ht - 1, "thatch_mid");
            c.hline(hx0 + 2, hx1 - 2, ht - 2, "thatch_mid");
        }
        "cap" => {
            c.hline(hx0 + 1, hx1 - 1, ht - 1, cloth(base, "dark"));
            c.hline(hx0, hx1, ht, cloth(base, "dark"));
            c.px(hx0 + 1, ht - 1, cloth(base, ""));
        }
        _ => {}
    }
    match ch.facial_hair.as_str() {
        "stubble" => c.hline(hx0 + 2, hx1 - 2, ht + head_h - 2, sh),
        "mustache" => c.hline(CX - 2 + shift, CX + 1 + shift, nose_y, hair_main),
        "beard" => {
            c.hline(hx0 + 1, hx1 - 1, ht + head_h - 2, hair_main);
            c.hline(hx0 + 2, hx1 - 2, ht + head_h - 1, hair_main);
            c.hline(CX - 2 + shift, CX + 1 + shift, nose_y, hair_main);
            c.hline(CX - 1 + shift, CX + shift, mouth_y, "ink");
        }
        _ => {}
    }
    match ch.accessory.as_str() {
        "necklace" => c.hline(CX - 1, CX, torso_top + 1, "brass"),
        "earring" => {
            c.px(hx0, ht + head_h - 3, "brass");
            c.px(hx1, ht + head_h - 3, "brass");
        }
        "satchel" if tool_name.is_none() => {
            c.vline(CX + 2, torso_top, torso_bot, "wood_mid");
            c.rect(x1 + 1, torso_bot - 2, x1 + 3, torso_bot, "wood_dark");
        }
        "scarf" => {
            c.hline(CX - 3, CX + 2, torso_top, cloth(acc, ""));
            c.vline(CX + 2, torso_top + 1, torso_top + 3, cloth(acc, "dark"));
        }
        _ => {}
    }
    if age == "elder" {
        let cane_x = x1 + 2;
        c.vline(cane_x, torso_top + 3, FEET, "wood_mid");
        c.hline(cane_x - 1, cane_x, torso_top + 2, "wood_mid");
    }
    let (cm, cd) = (cloth(base, ""), cloth(base, "dark"));
    match pose {
        "socializing" => {
            c.vline(x1 + 1, torso_top - 1, torso_top + 1, cm);
            c.px(x1 + 1, torso_top - 2, sk);
            c.px(x1, torso_bot, cd);
        }
        "walking-c" | "walking-d" => {
            let hand_x = if pose == "walking-c" { x1 } else { x0 };
            let o = if hand_x == x1 { 1 } else { -1 };
            c.px(hand_x + o, torso_bot - 1, cm);
            c.px(hand_x + o, torso_bot, sk);
            c.px(if hand_x == x1 { x0 } else { x1 }, torso_bot, cd);
        }
        "walking-a" | "walking-b" => {
            let (fwd_x, back_x) = if pose == "walking-a" {
                (x0, x1)
            } else {
                (x1, x0)
            };
            let out = if fwd_x == x0 { -1 } else { 1 };
            c.px(fwd_x + out, torso_bot - 2, cm);
            c.px(fwd_x + out, torso_bot - 1, cm);
            c.px(fwd_x + out, torso_bot, sk);
            c.px(fwd_x, torso_bot, cd);
            c.px(back_x, torso_bot, cd);
            c.px(back_x, torso_bot - 1, cd);
        }
        "eating" => {
            c.vline(x1 + 1, mouth_y + 1, torso_top + 1, cm);
            c.px(x1 + 1, mouth_y, sk);
            c.rect(hx1 - 1, mouth_y - 1, hx1 + 1, mouth_y, "thatch_mid");
            c.hline(hx1 - 1, hx1 + 1, mouth_y - 1, "pale_gold");
            c.hline(CX - 1 + shift, CX + shift, mouth_y, "ink");
            c.px(x0, torso_bot, cd);
        }
        "carrying" => {
            let top = torso_top + 1;
            let bot = (torso_top + 5).min(FEET - 3);
            c.rect(x0 - 1, top, x1 + 1, bot, "wood_mid");
            c.hline(x0 - 1, x1 + 1, top, "wood_light");
            c.hline(x0 - 1, x1 + 1, bot, "wood_dark");
            c.vline(CX, top + 1, bot - 1, "wood_dark");
            c.vline(x0 - 1, top, bot, "wood_dark");
            c.vline(x1 + 1, top, bot, "wood_dark");
            c.vline(x0 - 1, top + 1, top + 2, sk);
            c.vline(x1 + 1, top + 1, top + 2, sk);
            c.hline(CX - 2, CX + 1, top - 1, "grass_hi");
            c.hline(CX - 1, CX + 2, top - 2, "grass_mid");
        }
        "celebrating" => {
            for ax in [x0 - 1, x1 + 1] {
                c.vline(ax, ht - 1, torso_top + 1, cm);
                c.px(ax, ht - 2, sk);
            }
            c.hline(x0 - 4, x0 - 3, ht - 1, "pale_gold");
            c.hline(x1 + 3, x1 + 4, ht - 1, "berry");
            c.hline(x0 - 4, x0 - 3, ht + 2, "berry");
            c.hline(x1 + 3, x1 + 4, ht + 2, "pale_gold");
            c.hline(CX - 1 + shift, CX + shift, mouth_y, "ink");
            c.hline(CX - 2 + shift, CX + 1 + shift, mouth_y - 1, sh);
        }
        "arguing" => {
            c.hline(x1 + 1, x1 + 2, torso_top + 1, cm);
            c.px(x1 + 3, torso_top + 1, sk);
            c.px(x1 + 4, torso_top + 1, sk);
            c.px(x0 - 1, torso_top + 2, cm);
            c.px(x0 - 1, torso_top + 3, sk);
            c.hline(ex_l - 1, ex_l, ey - 1, "ink");
            c.hline(ex_r, ex_r + 1, ey - 1, "ink");
            c.rect(CX - 1 + shift, mouth_y - 1, CX + shift, mouth_y, "ink");
        }
        "grieving" => {
            for ax in [hx0, hx1] {
                c.vline(ax, ht + head_h - 1, torso_top + 1, cm);
            }
            let hy = ey + 2;
            c.rect(CX - 3 + shift, hy, CX - 2 + shift, hy + 1, sk);
            c.rect(CX + 1 + shift, hy, CX + 2 + shift, hy + 1, sk);
            c.hline(CX - 3 + shift, CX - 2 + shift, hy + 1, sh);
            c.hline(CX + 1 + shift, CX + 2 + shift, hy + 1, sh);
            c.px(ex_l, ey + 1, "water_shallow");
            c.px(ex_r, ey + 1, "water_shallow");
        }
        "illness" => {
            c.px(hx0 + 1, ey + 2, "grass_light");
            c.px(hx1 - 1, ey + 2, "grass_light");
            c.rect(CX - 1, torso_top + 3, CX, torso_top + 3, sk);
            c.px(x0, torso_top + 3, cm);
            c.px(x0 + 1, torso_top + 3, cm);
            c.vline(hx1 + 1, ht + 1, ht + 2, "water_shallow");
            c.px(hx1 + 1, ht, "water_foam");
        }
        _ => {}
    }
    if let Some(t) = tool_name {
        let dy = if state == "working" { -2 } else { 0 };
        tool(&mut c, t, x1 + 2, torso_top, dy);
        if state == "working" {
            c.px(x1 + 1, torso_top + 1, cm);
            c.px(x1 + 1, torso_top, sk);
        }
    }

    if pose == "sleeping" {
        let mut r = Canvas::new(24, 24);
        for y in 0..24 {
            for x in 0..24 {
                r.set(y, 23 - x, c.get(x, y));
            }
        }
        let mut c2 = Canvas::new(24, 24);
        c2.stamp(&r, 0, 5);
        c2.rect(1, 21, 22, 22, "cloth_undyed");
        c2.hline(1, 22, 22, "cloth_undyed_dark");
        c2.rect(1, 19, 3, 20, "cloth_undyed");
        c2.outline_sel(dark_partner);
        c2.despeckle();
        return Ok(c2);
    }
    c.outline_sel(dark_partner);
    c.hline(CX - 4, CX + 3, 23, "warm_charcoal");
    c.despeckle();
    Ok(c)
}

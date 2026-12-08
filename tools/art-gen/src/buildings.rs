//! Settlement buildings (port of `render_tiles.py`, buildings section): intact, construction site, damaged.

use crate::canvas::{pyround, Canvas, Name};
use crate::draw::T;
use crate::shading::dark_partner;

pub struct Info {
    pub wall_top: i32,
    pub roof: (i32, i32),
}

/// Gable roof as widening rows; left slope lit, bottom eave dark.
pub fn tri_roof(
    c: &mut Canvas,
    y_top: i32,
    y_bot: i32,
    half_full: i32,
    main: Name,
    light: Name,
    dark: Name,
) {
    let cx = 12;
    let n = y_bot - y_top + 1;
    for (i, y) in (y_top..=y_bot).enumerate() {
        let hw = 1.max(pyround((i as f64 + 1.0) / n as f64 * half_full as f64));
        c.hline(cx - hw, cx + hw - 1, y, main);
        c.hline(cx - hw, cx - hw + 1, y, light);
        c.px(cx + hw - 1, y, dark);
    }
    c.hline(cx - half_full, cx + half_full - 1, y_bot, dark);
}

pub fn wall(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, style: &str) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x - x0, y - y0);
            let col: Name = match style {
                "plank" => ["wood_light", "wood_mid", "wood_mid", "wood_dark"][(dx % 4) as usize],
                "stone" => {
                    let r = dy / 3;
                    if dy % 3 == 2 || dx % 6 == if r % 2 != 0 { 0 } else { 3 } {
                        "rock_dark"
                    } else if dy % 3 == 0
                        && (if r % 2 != 0 { [1, 2] } else { [4, 5] }).contains(&(dx % 6))
                    {
                        "rock_light"
                    } else {
                        "rock_mid"
                    }
                }
                "plaster" => {
                    if x >= x1 - 1 || y >= y1 - 1 {
                        "plaster_shadow"
                    } else {
                        "aged_paper"
                    }
                }
                "basalt" => {
                    if dy % 4 == 3
                        || (dx % 5 == if (dy / 4) % 2 != 0 { 0 } else { 2 } && dy % 4 < 2)
                    {
                        "ash_dark"
                    } else {
                        "ash_mid"
                    }
                }
                "barn" => ["cloth_madder", "cloth_madder", "cloth_madder_dark"][(dx % 3) as usize],
                _ => "wood_mid",
            };
            c.px(x, y, col);
        }
    }
}

pub fn door(c: &mut Canvas, x: i32, y0: i32, y1: i32) {
    let w = 4;
    c.rect(x, y0, x + w - 1, y1, "wood_dark");
    c.rect(x + 1, y0 + 1, x + w - 2, y1, "wood_mid");
    c.vline(x + w - 2, (y0 + y1) / 2, (y0 + y1) / 2 + 1, "pale_gold");
}

pub fn window(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x, y, x + 3, y + 3, "wood_dark");
    c.hline(x + 1, x + 2, y + 1, "window_glass");
    c.hline(x + 1, x + 2, y + 2, "window_glass_lo");
}

fn house_front(c: &mut Canvas) {
    door(c, 10, 15, 21);
    window(c, 5, 15);
    window(c, 16, 15);
}

pub fn build_intact(style: &str) -> Result<(Canvas, Info), String> {
    let mut c = Canvas::new(T, T);
    let mut info = Info {
        wall_top: 12,
        roof: (4, 11),
    };
    match style {
        "house_plank" => {
            wall(&mut c, 3, 12, 20, 21, "plank");
            tri_roof(&mut c, 3, 11, 10, "thatch_mid", "brass", "thatch_dark");
            house_front(&mut c);
        }
        "house_stone" => {
            wall(&mut c, 3, 12, 20, 21, "stone");
            tri_roof(&mut c, 4, 11, 10, "rock_dark", "rock_mid", "ash_dark");
            c.rect(15, 2, 17, 8, "rock_mid");
            c.hline(15, 17, 2, "rock_dark");
            c.px(16, 1, "dust");
            house_front(&mut c);
        }
        "house_plaster" => {
            wall(&mut c, 3, 12, 20, 21, "plaster");
            tri_roof(&mut c, 3, 11, 10, "terracotta", "roof_light", "roof_dark");
            house_front(&mut c);
            c.vline(4, 15, 17, "cloth_indigo");
            c.vline(9, 15, 18, "cloth_indigo");
        }
        "house_basalt" => {
            wall(&mut c, 3, 12, 20, 21, "basalt");
            tri_roof(&mut c, 4, 11, 10, "ash_dark", "ash_mid", "soft_black");
            house_front(&mut c);
            c.rect(3, 2, 5, 8, "ash_mid");
            c.px(4, 1, "dust");
            c.px(5, 0, "dust");
        }
        "market" => {
            for x in [2, 21] {
                c.vline(x, 8, 21, "wood_dark");
            }
            for x in 2..22 {
                for y in 5..10 {
                    c.px(
                        x,
                        y,
                        if ((x - 2) / 2) % 2 == 0 {
                            "cloth_madder"
                        } else {
                            "cloth_undyed"
                        },
                    );
                }
            }
            c.hline(2, 21, 9, "cloth_madder_dark");
            for x in (3..21).step_by(4) {
                c.hline(x, x + 1, 10, "cloth_madder_dark");
            }
            c.rect(3, 15, 20, 18, "wood_mid");
            c.hline(3, 20, 15, "wood_light");
            c.hline(3, 20, 18, "wood_dark");
            c.rect(4, 19, 6, 21, "wood_dark");
            c.rect(17, 19, 19, 21, "wood_dark");
            for (gx, gc) in [
                (4, "lava_hot"),
                (8, "grass_hi"),
                (12, "brass"),
                (16, "grass_light"),
            ] {
                c.rect(gx, 13, gx + 2, 14, gc);
            }
            c.rect(9, 19, 15, 21, "wood_light");
            c.hline(9, 15, 19, "wood_dark");
            info.wall_top = 9;
        }
        "workshop" => {
            wall(&mut c, 3, 12, 20, 21, "plank");
            c.rect(3, 12, 10, 21, "rock_mid");
            c.rect(3, 12, 10, 12, "rock_dark");
            c.rect(5, 2, 8, 11, "rock_mid");
            c.vline(8, 2, 11, "rock_dark");
            c.hline(5, 8, 2, "rock_dark");
            c.px(6, 1, "dust");
            c.px(7, 0, "dust");
            c.rect(5, 16, 8, 19, "lava_dark");
            c.rect(6, 17, 7, 18, "lava_hot");
            for y in 7..12 {
                c.hline(2, 21, y, if y > 7 { "roof_dark" } else { "roof_light" });
            }
            c.hline(2, 21, 11, "ash_dark");
            c.rect(13, 14, 19, 21, "wood_dark");
            c.rect(14, 14, 18, 15, "ash_dark");
            c.rect(14, 19, 17, 20, "rock_dark");
            c.hline(14, 17, 19, "rock_light");
            c.rect(15, 21, 16, 21, "wood_mid");
            info.roof = (7, 11);
        }
        "farm" => {
            wall(&mut c, 3, 8, 20, 17, "barn");
            tri_roof(&mut c, 1, 7, 10, "roof_dark", "terracotta", "ash_dark");
            c.rect(9, 10, 14, 17, "wood_dark");
            c.rect(10, 11, 13, 17, "wood_mid");
            c.vline(11, 11, 17, "wood_dark");
            c.vline(12, 11, 17, "wood_dark");
            c.hline(10, 13, 14, "wood_dark");
            c.rect(2, 18, 21, 21, "soil_mid");
            c.hline(2, 21, 19, "soil_dark");
            c.hline(2, 21, 21, "soil_dark");
            for x in (3..21).step_by(4) {
                c.vline(x, 17, 18, "grass_hi");
                c.vline(x + 1, 20, 20, "grass_mid");
            }
            info = Info {
                wall_top: 8,
                roof: (1, 7),
            };
        }
        "civic" => {
            c.rect(2, 20, 21, 21, "rock_light");
            c.hline(2, 21, 21, "rock_mid");
            c.rect(3, 11, 20, 19, "ash_dark");
            for x in [3, 8, 14, 19] {
                c.rect(x, 11, x + 1, 19, "parchment");
                c.vline(x + 1, 11, 19, "plaster_shadow");
            }
            c.hline(2, 21, 10, "brass");
            tri_roof(
                &mut c,
                3,
                9,
                10,
                "aged_paper",
                "parchment",
                "plaster_shadow",
            );
            c.rect(11, 5, 12, 7, "brass");
            c.rect(11, 1, 12, 2, "pale_gold");
            c.rect(10, 16, 13, 19, "wood_dark");
            c.rect(11, 15, 12, 15, "wood_dark");
            c.vline(12, 17, 18, "pale_gold");
            info = Info {
                wall_top: 11,
                roof: (3, 9),
            };
        }
        _ => return Err(format!("unknown building style {style}")),
    }
    Ok((c, info))
}

/// Foundation + timber frame + partial walls + material stack; no finished roof.
pub fn apply_construction(style: &str) -> Canvas {
    let mut c = Canvas::new(T, T);
    c.rect(2, 20, 21, 21, "rock_mid");
    c.hline(2, 21, 20, "rock_light");
    c.hline(2, 21, 21, "rock_dark");
    let w = match style {
        "house_plank" | "workshop" => "plank",
        "house_stone" => "stone",
        "house_plaster" => "plaster",
        "house_basalt" => "basalt",
        "farm" => "barn",
        _ => "stone",
    };
    wall(&mut c, 3, 16, 9, 19, w);
    for x in [3, 9, 15, 20] {
        c.vline(x, 8, 19, "wood_light");
        if x != 3 {
            c.vline(if x < 20 { x + 1 } else { x - 1 }, 8, 19, "wood_dark");
        }
    }
    c.hline(3, 20, 8, "wood_light");
    c.hline(3, 20, 9, "wood_dark");
    c.hline(3, 20, 13, "wood_light");
    c.hline(3, 20, 14, "wood_dark");
    c.vline(11, 3, 8, "wood_light");
    c.vline(12, 3, 8, "wood_dark");
    c.hline(8, 15, 3, "wood_light");
    c.hline(5, 10, 5, "wood_light");
    for (i, y) in [17, 18, 19].into_iter().enumerate() {
        c.hline(
            16,
            21,
            y,
            if i % 2 == 0 { "wood_light" } else { "wood_mid" },
        );
    }
    c.hline(16, 21, 20, "wood_dark");
    c.vline(1, 9, 20, "wood_mid");
    c.vline(2, 9, 20, "wood_mid");
    for y in (10..20).step_by(3) {
        c.hline(1, 2, y, "wood_dark");
    }
    c
}

/// Roof breach, scorched wall, crack, rubble: state read by shape, not colour alone.
pub fn apply_damage(c: &mut Canvas, info: &Info) {
    let (r0, r1) = info.roof;
    let ry = r0 + 2.max((r1 - r0) / 2);
    c.rect(11, ry, 14, ry + 2, "ash_dark");
    c.vline(12, ry, ry + 2, "wood_dark");
    c.vline(14, ry, ry + 2, "wood_dark");
    for y in r0 - 1..r0 + 3 {
        if y == ry - 1 {
            c.clear_rect(13, y, 15, y);
        }
    }
    c.clear_rect(14, ry - 2, 15, ry - 1);
    let wt = info.wall_top;
    for i in 0..5 {
        c.px(8 + i / 2, wt + 2 + i, "ink");
        c.px(8 + (i + 1) / 2, wt + 2 + i, "ink");
    }
    c.rect(17, wt + 1, 19, wt + 2, "ash_mid");
    c.clear_rect(2, 20, 3, 21);
    c.rect(18, 19, 21, 21, "rock_mid");
    c.hline(18, 21, 19, "rock_light");
    c.hline(19, 21, 21, "rock_dark");
    c.hline(16, 19, 18, "wood_dark");
}

pub fn render_building(style: &str, state: &str) -> Result<Canvas, String> {
    let mut c = match state {
        "intact" => build_intact(style)?.0,
        "construction" => apply_construction(style),
        "damaged" => {
            let (mut c, info) = build_intact(style)?;
            apply_damage(&mut c, &info);
            c
        }
        _ => return Err(format!("unknown state {state}")),
    };
    c.outline_sel(dark_partner);
    c.despeckle();
    Ok(c)
}

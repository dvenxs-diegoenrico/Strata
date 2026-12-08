//! World kit: extra buildings, props and terrain tiles (port of `render_world_kit.py`).

use crate::buildings::{apply_construction, apply_damage, door, tri_roof, wall, window, Info};
use crate::canvas::Canvas;
use crate::draw::T;
use crate::rng::PyRandom;
use crate::shading::dark_partner;
use crate::tiles::{dabs, dabs_pad, texture, Cells, SHAPES};

pub fn kit_intact(style: &str) -> Result<(Canvas, Info), String> {
    let mut c = Canvas::new(T, T);
    let (wall_top, roof): (i32, (i32, i32));
    match style {
        "inn" => {
            wall(&mut c, 2, 12, 21, 21, "plaster");
            c.hline(2, 21, 12, "wood_dark");
            for x in [2, 7, 14, 20] {
                c.vline(x, 12, 21, "wood_dark");
            }
            tri_roof(&mut c, 3, 11, 11, "roof_dark", "roof_light", "ash_dark");
            c.rect(16, 1, 18, 6, "rock_mid");
            c.hline(16, 18, 1, "rock_dark");
            door(&mut c, 10, 15, 21);
            window(&mut c, 4, 15);
            window(&mut c, 16, 15);
            c.hline(21, 23, 13, "wood_dark");
            c.rect(22, 14, 23, 16, "brass");
            (wall_top, roof) = (12, (3, 11));
        }
        "mill" => {
            wall(&mut c, 7, 11, 16, 21, "stone");
            tri_roof(&mut c, 5, 10, 7, "thatch_mid", "brass", "thatch_dark");
            c.rect(11, 16, 12, 21, "wood_dark");
            c.px(12, 8, "brass");
            for d in 1..8 {
                for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let (x, y) = (12 + sx * d, 8 + sy * d);
                    if (0..T).contains(&x) && (0..T).contains(&y) {
                        c.px(x, y, if d % 2 != 0 { "wood_light" } else { "wood_mid" });
                    }
                }
            }
            c.rect(11, 7, 12, 8, "brass");
            (wall_top, roof) = (11, (5, 10));
        }
        "chapel" => {
            wall(&mut c, 4, 13, 19, 21, "stone");
            tri_roof(&mut c, 9, 12, 8, "roof_dark", "roof_light", "ash_dark");
            c.rect(10, 4, 13, 12, "rock_mid");
            c.vline(10, 4, 12, "rock_light");
            c.vline(13, 4, 12, "rock_dark");
            c.rect(11, 6, 12, 8, "ink");
            c.px(11, 7, "brass");
            tri_roof(&mut c, 1, 3, 3, "roof_dark", "roof_light", "ash_dark");
            c.vline(12, 0, 1, "pale_gold");
            c.rect(10, 16, 13, 21, "wood_dark");
            c.rect(11, 15, 12, 15, "wood_dark");
            c.vline(12, 18, 19, "pale_gold");
            window(&mut c, 5, 15);
            window(&mut c, 16, 15);
            (wall_top, roof) = (13, (1, 12));
        }
        "granary" => {
            c.rect(4, 18, 5, 21, "wood_dark");
            c.rect(18, 18, 19, 21, "wood_dark");
            c.rect(3, 17, 20, 17, "rock_mid");
            wall(&mut c, 3, 9, 20, 16, "plank");
            tri_roof(&mut c, 2, 8, 11, "thatch_mid", "brass", "thatch_dark");
            c.rect(10, 11, 13, 16, "wood_dark");
            c.vline(11, 11, 16, "wood_mid");
            for (i, y) in [19, 20, 21].into_iter().enumerate() {
                c.rect(7 + i as i32, y, 8 + i as i32, y, "sand_light");
            }
            c.hline(7, 10, 21, "sand_dark");
            c.vline(1, 14, 21, "wood_mid");
            for y in (15..21).step_by(2) {
                c.hline(1, 2, y, "wood_dark");
            }
            (wall_top, roof) = (9, (2, 8));
        }
        "watchtower" => {
            wall(&mut c, 8, 9, 15, 21, "basalt");
            c.rect(6, 6, 17, 8, "wood_mid");
            c.hline(6, 17, 6, "wood_light");
            c.hline(6, 17, 8, "wood_dark");
            for x in [6, 9, 12, 15, 17] {
                c.vline(x, 4, 5, "wood_dark");
            }
            tri_roof(&mut c, 1, 3, 5, "roof_dark", "roof_light", "ash_dark");
            c.rect(11, 12, 12, 14, "ink");
            c.rect(11, 18, 12, 21, "wood_dark");
            c.rect(15, 0, 16, 1, "lava_hot");
            (wall_top, roof) = (9, (1, 8));
        }
        "lighthouse" => {
            for y in (4..=20).rev() {
                let hw = 5 - (20 - y) / 6;
                let bone = ((20 - y) / 3) % 2 == 0;
                c.hline(
                    12 - hw,
                    11 + hw,
                    y,
                    if bone { "bone" } else { "terracotta" },
                );
                c.px(
                    11 + hw,
                    y,
                    if bone {
                        "plaster_shadow"
                    } else {
                        "cloth_madder_dark"
                    },
                );
            }
            c.rect(5, 20, 18, 21, "rock_mid");
            c.hline(5, 18, 20, "rock_light");
            c.rect(9, 3, 14, 5, "pale_gold");
            c.hline(9, 14, 5, "brass");
            c.rect(8, 2, 15, 2, "roof_dark");
            c.rect(11, 0, 12, 1, "roof_dark");
            c.rect(11, 17, 12, 20, "wood_dark");
            window(&mut c, 10, 10);
            (wall_top, roof) = (6, (2, 5));
        }
        "bakery" => {
            wall(&mut c, 4, 12, 19, 21, "plaster");
            tri_roof(&mut c, 4, 11, 10, "thatch_mid", "brass", "thatch_dark");
            c.rect(15, 1, 17, 8, "rock_mid");
            c.vline(15, 1, 8, "rock_light");
            c.hline(15, 17, 1, "rock_dark");
            c.rect(6, 15, 9, 21, "wood_dark");
            c.rect(7, 17, 8, 20, "lava_dark");
            c.hline(7, 8, 19, "lava_hot");
            door(&mut c, 12, 15, 21);
            window(&mut c, 16, 15);
            c.rect(3, 17, 4, 18, "brass");
            (wall_top, roof) = (12, (4, 11));
        }
        "school" => {
            wall(&mut c, 3, 13, 20, 21, "plaster");
            tri_roof(&mut c, 6, 12, 10, "roof_light", "bone", "plaster_shadow");
            c.rect(10, 2, 13, 5, "wood_mid");
            c.rect(11, 3, 12, 4, "brass");
            tri_roof(&mut c, 0, 1, 2, "roof_dark", "roof_light", "ash_dark");
            for x in [5, 11, 16] {
                window(&mut c, x, 15);
            }
            door(&mut c, 10, 17, 21);
            c.hline(8, 15, 21, "rock_light");
            (wall_top, roof) = (13, (6, 12));
        }
        "watchhouse" => {
            wall(&mut c, 3, 11, 20, 21, "basalt");
            c.hline(3, 20, 11, "rock_light");
            tri_roof(&mut c, 5, 10, 10, "roof_dark", "roof_light", "ash_dark");
            c.rect(4, 4, 4, 11, "wood_dark");
            c.rect(5, 4, 8, 7, "cloth_madder");
            c.hline(5, 8, 7, "cloth_madder_dark");
            c.rect(14, 14, 15, 17, "ink");
            c.hline(14, 15, 15, "dust");
            door(&mut c, 9, 15, 21);
            c.rect(18, 15, 19, 21, "wood_mid");
            c.vline(18, 14, 21, "rock_light");
            c.px(19, 14, "pale_gold");
            (wall_top, roof) = (11, (5, 10));
        }
        "treasury" => {
            wall(&mut c, 3, 9, 20, 21, "stone");
            c.rect(2, 8, 21, 9, "rock_light");
            c.hline(2, 21, 8, "bone");
            c.hline(2, 21, 9, "rock_dark");
            tri_roof(&mut c, 2, 7, 9, "rock_mid", "rock_light", "rock_dark");
            c.rect(10, 4, 13, 6, "pale_gold");
            c.hline(10, 13, 6, "brass");
            c.px(11, 5, "brass");
            c.rect(9, 13, 14, 21, "brass");
            c.rect(10, 14, 13, 21, "wood_dark");
            c.rect(11, 17, 12, 18, "pale_gold");
            window(&mut c, 4, 12);
            window(&mut c, 16, 12);
            c.hline(7, 16, 21, "rock_light");
            (wall_top, roof) = (9, (2, 7));
        }
        "courthouse" => {
            wall(&mut c, 3, 11, 20, 21, "plaster");
            c.rect(2, 9, 21, 10, "bone");
            c.hline(2, 21, 10, "plaster_shadow");
            tri_roof(&mut c, 3, 8, 10, "roof_light", "bone", "plaster_shadow");
            for x in [4, 8, 14, 18] {
                c.rect(x, 11, x + 1, 21, "bone");
                c.vline(x + 1, 11, 21, "plaster_shadow");
            }
            door(&mut c, 10, 14, 21);
            c.rect(11, 5, 12, 7, "brass");
            c.hline(9, 14, 6, "brass");
            c.px(9, 7, "pale_gold");
            c.px(14, 7, "pale_gold");
            c.hline(2, 21, 21, "rock_light");
            (wall_top, roof) = (11, (3, 8));
        }
        "jail" => {
            wall(&mut c, 3, 8, 20, 21, "basalt");
            c.hline(3, 20, 8, "rock_light");
            c.rect(3, 6, 20, 7, "rock_dark");
            for x in (3..=20).step_by(3) {
                c.rect(x, 5, x + 1, 6, "rock_mid");
            }
            for x in [6, 15] {
                c.rect(x, 11, x + 2, 15, "ink");
                for bx in [x, x + 1, x + 2] {
                    c.vline(bx, 11, 15, if bx == x + 1 { "dust" } else { "ink" });
                }
            }
            c.rect(10, 15, 13, 21, "wood_dark");
            c.vline(11, 15, 21, "ink");
            c.vline(12, 15, 21, "ink");
            c.px(13, 18, "brass");
            (wall_top, roof) = (8, (5, 7));
        }
        "council-hall" => {
            wall(&mut c, 2, 10, 21, 21, "stone");
            c.hline(2, 21, 10, "rock_light");
            tri_roof(&mut c, 3, 6, 10, "roof_dark", "roof_light", "ash_dark");
            c.rect(11, 1, 12, 5, "wood_dark");
            c.rect(13, 1, 17, 3, "cloth_madder");
            c.hline(13, 17, 3, "cloth_madder_dark");
            c.px(11, 0, "pale_gold");
            door(&mut c, 10, 15, 21);
            c.rect(9, 12, 14, 14, "brass");
            window(&mut c, 4, 14);
            window(&mut c, 17, 14);
            c.hline(7, 16, 21, "rock_light");
            (wall_top, roof) = (10, (3, 6));
        }
        "manor" => {
            wall(&mut c, 3, 11, 20, 21, "plaster");
            c.rect(3, 11, 20, 12, "wood_dark");
            tri_roof(&mut c, 4, 9, 11, "thatch_mid", "thatch_dark", "wood_dark");
            c.rect(16, 3, 18, 8, "rock_mid");
            c.hline(16, 18, 3, "rock_dark");
            door(&mut c, 9, 14, 21);
            c.rect(8, 13, 15, 13, "pale_gold");
            window(&mut c, 4, 15);
            window(&mut c, 17, 15);
            c.rect(2, 19, 3, 21, "deep_forest");
            c.rect(20, 19, 21, 21, "deep_forest");
            (wall_top, roof) = (11, (4, 9));
        }
        "parish-chapel" => {
            wall(&mut c, 5, 11, 18, 21, "plaster");
            tri_roof(&mut c, 4, 8, 11, "roof_dark", "roof_light", "ash_dark");
            c.rect(11, 2, 12, 6, "bone");
            c.hline(10, 13, 4, "bone");
            c.px(11, 1, "pale_gold");
            c.rect(9, 12, 14, 14, "muted_blue");
            c.hline(9, 14, 12, "bone");
            door(&mut c, 10, 15, 21);
            window(&mut c, 6, 15);
            window(&mut c, 15, 15);
            (wall_top, roof) = (11, (4, 8));
        }
        "guildhall" => {
            wall(&mut c, 2, 10, 21, 21, "plaster");
            c.rect(2, 10, 21, 11, "wood_dark");
            tri_roof(&mut c, 3, 7, 10, "roof_light", "thatch_mid", "wood_dark");
            c.rect(10, 12, 13, 14, "pale_gold");
            c.hline(10, 13, 14, "brass");
            door(&mut c, 9, 15, 21);
            for x in [3, 6, 15, 18] {
                c.rect(x, 14, x + 1, 17, "ink");
                c.hline(x, x + 1, 15, "dust");
            }
            c.rect(1, 19, 2, 21, "brass");
            (wall_top, roof) = (10, (3, 7));
        }
        "assembly-hall" => {
            c.rect(3, 9, 20, 10, "wood_mid");
            c.hline(3, 20, 9, "wood_light");
            for x in [4, 9, 14, 19] {
                c.rect(x, 11, x + 1, 21, "wood_dark");
                c.vline(x, 11, 21, "wood_mid");
            }
            tri_roof(&mut c, 2, 5, 9, "roof_dark", "roof_light", "ash_dark");
            c.rect(6, 17, 17, 21, "rock_mid");
            c.hline(6, 17, 17, "rock_light");
            c.rect(10, 13, 13, 16, "cloth_madder");
            c.hline(10, 13, 16, "wood_dark");
            (wall_top, roof) = (9, (2, 5));
        }
        "customs-house" => {
            wall(&mut c, 3, 11, 20, 21, "stone");
            c.hline(3, 20, 11, "rock_light");
            tri_roof(&mut c, 4, 8, 11, "roof_dark", "roof_light", "ash_dark");
            c.rect(14, 3, 14, 11, "wood_dark");
            c.rect(10, 3, 18, 3, "wood_mid");
            c.rect(9, 4, 11, 5, "brass");
            c.rect(17, 4, 19, 5, "brass");
            door(&mut c, 5, 15, 21);
            c.rect(12, 14, 19, 15, "wood_mid");
            c.rect(13, 16, 14, 21, "wood_dark");
            c.rect(18, 16, 19, 21, "wood_dark");
            (wall_top, roof) = (11, (4, 8));
        }
        "barracks" => {
            wall(&mut c, 2, 11, 21, 21, "basalt");
            c.hline(2, 21, 11, "rock_light");
            tri_roof(&mut c, 3, 8, 11, "roof_dark", "roof_light", "ash_dark");
            c.rect(3, 4, 3, 11, "wood_dark");
            c.rect(4, 4, 8, 6, "cloth_madder");
            door(&mut c, 9, 15, 21);
            for x in [4, 17] {
                c.rect(x, 14, x + 1, 17, "ink");
                c.hline(x, x + 1, 15, "dust");
            }
            c.rect(18, 12, 19, 13, "brass");
            (wall_top, roof) = (11, (3, 8));
        }
        "war-tent" => {
            for r in 0..11 {
                let half = r + 1;
                let col = if r % 4 < 2 {
                    "cloth_undyed"
                } else {
                    "cloth_madder"
                };
                c.hline(12 - half, 11 + half, 8 + r, col);
            }
            c.hline(11, 12, 7, "wood_dark");
            c.px(11, 6, "wood_dark");
            c.px(12, 5, "cloth_madder");
            c.px(13, 5, "cloth_madder");
            c.rect(10, 14, 13, 19, "ink");
            c.hline(10, 13, 14, "wood_dark");
            c.hline(2, 21, 20, "wood_dark");
            (wall_top, roof) = (12, (2, 8));
        }
        "embassy" => {
            wall(&mut c, 3, 10, 20, 21, "plaster");
            c.hline(3, 20, 10, "rock_light");
            tri_roof(&mut c, 4, 7, 10, "roof_light", "bone", "plaster_shadow");
            c.rect(4, 2, 4, 8, "wood_dark");
            c.rect(5, 2, 8, 4, "muted_blue");
            c.rect(19, 2, 19, 8, "wood_dark");
            c.rect(15, 2, 18, 4, "cloth_madder");
            door(&mut c, 10, 14, 21);
            c.rect(9, 11, 14, 12, "pale_gold");
            window(&mut c, 5, 14);
            window(&mut c, 16, 14);
            (wall_top, roof) = (10, (4, 7));
        }
        "harbor-fort" => {
            wall(&mut c, 2, 9, 21, 21, "basalt");
            c.hline(2, 21, 9, "rock_light");
            for x in (2..=20).step_by(4) {
                c.rect(x, 6, x + 1, 8, "rock_mid");
                c.hline(x, x + 1, 6, "rock_light");
            }
            c.rect(10, 3, 13, 8, "rock_dark");
            c.rect(11, 1, 12, 3, "wood_dark");
            c.rect(12, 1, 15, 2, "cloth_madder");
            c.rect(5, 13, 6, 15, "ink");
            c.rect(17, 13, 18, 15, "ink");
            door(&mut c, 10, 14, 21);
            (wall_top, roof) = (9, (6, 8));
        }
        "funeral-chapel" => {
            wall(&mut c, 4, 11, 19, 21, "plaster_shadow");
            c.hline(4, 19, 11, "rock_light");
            tri_roof(&mut c, 5, 7, 11, "roof_dark", "rock_mid", "ash_dark");
            c.rect(11, 1, 12, 6, "bone");
            c.hline(9, 14, 3, "bone");
            door(&mut c, 10, 15, 21);
            c.rect(9, 12, 14, 13, "ink");
            window(&mut c, 5, 15);
            window(&mut c, 16, 15);
            c.rect(2, 19, 3, 21, "deep_forest");
            c.rect(20, 19, 21, 21, "deep_forest");
            (wall_top, roof) = (11, (5, 7));
        }
        "dike-lodge" => {
            wall(&mut c, 3, 12, 20, 21, "wood_mid");
            c.hline(3, 20, 12, "wood_dark");
            tri_roof(&mut c, 4, 9, 12, "thatch_mid", "thatch_dark", "wood_dark");
            door(&mut c, 9, 14, 21);
            window(&mut c, 4, 15);
            c.rect(15, 14, 20, 16, "soil_mid");
            c.hline(15, 20, 14, "soil_light");
            c.rect(16, 17, 20, 21, "soil_dark");
            c.rect(2, 9, 2, 21, "wood_dark");
            c.rect(1, 9, 3, 9, "brass");
            (wall_top, roof) = (12, (4, 9));
        }
        "waystation" => {
            wall(&mut c, 3, 11, 20, 21, "stone");
            c.hline(3, 20, 11, "rock_light");
            tri_roof(&mut c, 3, 8, 11, "roof_dark", "roof_light", "ash_dark");
            door(&mut c, 9, 15, 21);
            c.rect(16, 14, 18, 17, "brass");
            c.hline(16, 18, 14, "pale_gold");
            c.vline(17, 12, 14, "wood_dark");
            c.rect(4, 14, 7, 21, "wood_mid");
            c.hline(4, 7, 14, "wood_light");
            c.rect(5, 17, 6, 19, "parchment");
            (wall_top, roof) = (11, (3, 8));
        }
        "grain-store" => {
            c.rect(4, 19, 5, 21, "wood_dark");
            c.rect(18, 19, 19, 21, "wood_dark");
            wall(&mut c, 3, 11, 20, 18, "wood_mid");
            c.hline(3, 20, 11, "wood_dark");
            for x in (5..20).step_by(3) {
                c.vline(x, 12, 17, "wood_dark");
            }
            tri_roof(&mut c, 3, 7, 11, "thatch_mid", "thatch_dark", "wood_dark");
            c.rect(9, 13, 14, 18, "ink");
            c.rect(10, 14, 13, 18, "wood_light");
            c.rect(8, 19, 15, 19, "wood_dark");
            (wall_top, roof) = (11, (3, 7));
        }
        "drying-barn" => {
            wall(&mut c, 2, 11, 21, 21, "wood_light");
            c.hline(2, 21, 11, "wood_mid");
            tri_roof(&mut c, 2, 8, 11, "thatch_mid", "thatch_mid", "wood_dark");
            for x in (4..21).step_by(3) {
                c.rect(x, 13, x + 1, 17, "ink");
            }
            c.rect(9, 18, 14, 21, "ink");
            door(&mut c, 9, 18, 21);
            c.rect(3, 19, 7, 21, "pale_gold");
            c.hline(3, 7, 19, "sand_light");
            (wall_top, roof) = (11, (2, 8));
        }
        "infirmary" => {
            wall(&mut c, 3, 11, 20, 21, "plaster_shadow");
            c.hline(3, 20, 11, "bone");
            tri_roof(&mut c, 3, 8, 11, "roof_light", "roof_dark", "ash_dark");
            door(&mut c, 9, 15, 21);
            c.rect(10, 4, 13, 8, "bone");
            c.rect(11, 3, 12, 9, "cloth_madder");
            c.rect(10, 5, 13, 6, "cloth_madder");
            window(&mut c, 4, 14);
            window(&mut c, 16, 14);
            (wall_top, roof) = (11, (3, 8));
        }
        "vent-lookout" => {
            c.rect(9, 8, 14, 21, "wood_dark");
            c.rect(10, 9, 13, 21, "wood_mid");
            c.vline(10, 9, 21, "wood_light");
            c.rect(6, 5, 17, 8, "wood_mid");
            c.hline(6, 17, 5, "wood_light");
            c.rect(7, 6, 16, 7, "ink");
            tri_roof(&mut c, 6, 3, 5, "roof_dark", "rock_mid", "ash_dark");
            c.rect(4, 20, 19, 21, "rock_dark");
            door(&mut c, 10, 17, 21);
            (wall_top, roof) = (8, (6, 3));
        }
        "evacuation-camp" => {
            c.rect(2, 12, 11, 21, "cloth_undyed");
            c.hline(2, 11, 12, "cloth_undyed_light");
            c.rect(6, 17, 7, 21, "ink");
            c.rect(12, 14, 21, 21, "cloth_ochre");
            c.hline(12, 21, 14, "cloth_ochre_light");
            c.rect(16, 18, 17, 21, "ink");
            c.rect(1, 21, 22, 21, "soil_dark");
            c.rect(6, 8, 7, 12, "wood_dark");
            c.rect(14, 10, 15, 14, "wood_dark");
            (wall_top, roof) = (12, (2, 11));
        }
        "fire-station" => {
            wall(&mut c, 3, 11, 20, 21, "wood_mid");
            c.hline(3, 20, 11, "wood_dark");
            tri_roof(&mut c, 3, 8, 11, "roof_dark", "roof_light", "ash_dark");
            c.rect(6, 13, 17, 21, "ink");
            c.rect(7, 14, 16, 21, "wood_light");
            c.vline(11, 14, 21, "wood_dark");
            c.vline(12, 14, 21, "wood_dark");
            c.rect(9, 5, 14, 7, "lava_dark");
            c.rect(11, 4, 12, 6, "lava_hot");
            (wall_top, roof) = (11, (3, 8));
        }
        "cistern" => {
            c.rect(4, 10, 19, 21, "rock_mid");
            c.hline(4, 19, 10, "rock_light");
            c.vline(4, 10, 21, "rock_light");
            c.vline(19, 10, 21, "rock_dark");
            c.rect(6, 7, 17, 9, "rock_dark");
            c.rect(7, 8, 16, 8, "water_mid");
            c.rect(9, 14, 14, 21, "water_deep");
            c.rect(9, 14, 14, 15, "water_mid");
            c.rect(10, 17, 13, 18, "water_foam");
            (wall_top, roof) = (10, (4, 7));
        }
        _ => return Err(format!("unknown kit building {style}")),
    }
    Ok((c, Info { wall_top, roof }))
}

pub fn render_kit_building(style: &str, state: &str) -> Result<Canvas, String> {
    let mut c = match state {
        "intact" => kit_intact(style)?.0,
        "construction" => apply_construction(style),
        "damaged" => {
            let (mut c, info) = kit_intact(style)?;
            apply_damage(&mut c, &info);
            c
        }
        _ => return Err(format!("unknown state {state}")),
    };
    c.outline_sel(dark_partner);
    c.despeckle();
    Ok(c)
}

pub fn kit_prop(kind: &str) -> Result<Canvas, String> {
    let mut c = Canvas::new(T, T);
    match kind {
        "well" => {
            c.rect(7, 16, 16, 21, "rock_mid");
            c.hline(7, 16, 16, "rock_light");
            c.hline(7, 16, 21, "rock_dark");
            c.hline(8, 15, 17, "water_deep");
            c.vline(7, 16, 21, "rock_light");
            c.vline(16, 16, 21, "rock_dark");
            c.rect(8, 8, 8, 16, "wood_dark");
            c.rect(15, 8, 15, 16, "wood_dark");
            tri_roof(&mut c, 4, 8, 6, "thatch_mid", "brass", "thatch_dark");
            c.vline(12, 9, 12, "dust");
            c.rect(11, 13, 12, 14, "wood_mid");
        }
        "signpost" => {
            c.rect(11, 6, 12, 21, "wood_dark");
            c.vline(11, 6, 21, "wood_mid");
            c.rect(3, 7, 10, 10, "wood_light");
            c.hline(3, 10, 10, "wood_dark");
            c.px(3, 8, "wood_dark");
            c.rect(13, 12, 20, 15, "wood_light");
            c.hline(13, 20, 15, "wood_dark");
            c.hline(14, 19, 13, "brass");
            c.hline(4, 9, 8, "wood_dark");
        }
        "stall" => {
            for x in (3..21).step_by(2) {
                c.rect(
                    x,
                    7,
                    x + 1,
                    10,
                    if (x / 2) % 2 == 0 {
                        "terracotta"
                    } else {
                        "bone"
                    },
                );
            }
            c.hline(3, 20, 11, "cloth_madder_dark");
            c.rect(3, 12, 3, 21, "wood_dark");
            c.rect(20, 12, 20, 21, "wood_dark");
            c.rect(3, 16, 20, 21, "wood_mid");
            c.hline(3, 20, 16, "wood_light");
            c.hline(3, 20, 21, "wood_dark");
            for (x, col) in [
                (5, "berry"),
                (9, "leaf_light"),
                (13, "brass"),
                (17, "terracotta"),
            ] {
                c.rect(x, 14, x + 1, 15, col);
            }
        }
        "cart" => {
            c.rect(5, 13, 18, 17, "wood_mid");
            c.hline(5, 18, 13, "wood_light");
            c.hline(5, 18, 17, "wood_dark");
            c.rect(6, 11, 17, 12, "sand_light");
            c.hline(6, 17, 11, "sand_mid");
            for wx in [8.0, 16.0] {
                c.disc(wx, 19.0, 3.0, "wood_dark");
                c.disc(wx, 19.0, 2.0, "wood_light");
                c.px(wx as i32, 19, "brass");
            }
            c.hline(18, 22, 16, "wood_dark");
        }
        "campfire" => {
            for (x, y) in [(6, 20), (8, 21), (15, 21), (17, 20)] {
                c.rect(x, y, x + 1, y, "rock_mid");
            }
            c.hline(8, 15, 20, "wood_dark");
            c.hline(9, 14, 19, "wood_mid");
            c.rect(10, 14, 13, 18, "lava_hot");
            c.rect(11, 12, 12, 13, "lava_hot");
            c.rect(11, 15, 12, 18, "pale_gold");
            c.px(11, 11, "lava_hot");
        }
        "menhir" => {
            for y in 3..22 {
                let hw = if y > 7 { 3 } else { 2 };
                let (x0, x1) = (12 - hw, 11 + hw);
                c.hline(x0, x1, y, "rock_mid");
                c.px(x0, y, "rock_light");
                c.px(x1, y, "rock_dark");
            }
            c.rect(9, 17, 14, 21, "leaf_mid");
            c.hline(9, 14, 17, "leaf_light");
            c.rect(11, 8, 12, 9, "brass");
            c.rect(11, 12, 12, 12, "brass");
        }
        "flowers" => {
            c.rect(5, 17, 18, 21, "grass_mid");
            c.hline(7, 16, 16, "grass_mid");
            c.hline(5, 18, 17, "grass_light");
            for (x, y, col) in [
                (6, 18, "berry"),
                (10, 17, "pale_gold"),
                (14, 18, "bone"),
                (8, 20, "bone"),
                (12, 20, "berry"),
                (16, 20, "pale_gold"),
            ] {
                c.rect(x, y, x + 1, y, col);
                c.px(x, y + 1, "leaf_dark");
            }
        }
        "logpile" => {
            for (r, y) in [19, 15, 11].into_iter().enumerate() {
                let (x0, x1) = (3 + r as i32 * 2, 20 - r as i32 * 2);
                c.rect(x0, y, x1, y + 2, "wood_mid");
                c.hline(x0, x1, y, "wood_light");
                c.hline(x0, x1, y + 3, "wood_dark");
                for ex in [x0, x1 - 1] {
                    c.rect(ex, y, ex + 1, y + 2, "sand_mid");
                    c.px(ex, y + 1, "wood_dark");
                }
                for sx in (x0 + 4..x1 - 3).step_by(4) {
                    c.vline(sx, y + 1, y + 2, "wood_dark");
                }
            }
        }
        "fence" => {
            for x in [3, 10, 17] {
                c.rect(x, 13, x + 1, 21, "wood_dark");
                c.vline(x, 13, 21, "wood_mid");
            }
            c.hline(3, 18, 15, "wood_light");
            c.hline(3, 18, 16, "wood_mid");
            c.hline(3, 18, 18, "wood_light");
            c.hline(3, 18, 19, "wood_mid");
        }
        "stocks" => {
            c.rect(5, 15, 6, 21, "wood_dark");
            c.rect(17, 15, 18, 21, "wood_dark");
            c.rect(5, 14, 18, 15, "wood_mid");
            c.hline(5, 18, 14, "wood_light");
            c.rect(5, 17, 18, 18, "wood_mid");
            c.hline(5, 18, 18, "wood_dark");
            for x in [9, 13] {
                c.rect(x, 15, x + 1, 17, "ink");
            }
            c.hline(3, 20, 21, "rock_mid");
        }
        "notice-board" => {
            c.rect(6, 12, 7, 21, "wood_dark");
            c.rect(16, 12, 17, 21, "wood_dark");
            c.rect(4, 4, 19, 13, "wood_mid");
            c.hline(4, 19, 4, "wood_light");
            c.hline(4, 19, 13, "wood_dark");
            c.rect(6, 6, 10, 10, "parchment");
            c.rect(12, 6, 17, 9, "aged_paper");
            c.hline(7, 9, 8, "ink");
            c.hline(13, 16, 7, "ink");
            c.px(8, 6, "terracotta");
            c.px(14, 6, "terracotta");
        }
        "barricade" => {
            for (x, y0) in [(3, 13), (8, 12), (13, 13), (18, 12)] {
                c.rect(x, y0, x + 1, 21, "wood_dark");
                c.vline(x, y0, 21, "wood_mid");
                c.px(x, y0, "wood_light");
            }
            c.hline(2, 20, 15, "wood_light");
            c.hline(2, 20, 16, "wood_mid");
            c.hline(2, 20, 19, "wood_mid");
            c.hline(2, 20, 20, "wood_dark");
            c.rect(9, 17, 12, 18, "rock_mid");
            c.hline(9, 12, 17, "rock_light");
        }
        "strongbox" => {
            c.rect(4, 12, 19, 21, "wood_dark");
            c.rect(5, 13, 18, 20, "wood_mid");
            c.hline(5, 18, 13, "wood_light");
            c.rect(4, 10, 19, 12, "wood_light");
            c.hline(4, 19, 10, "wood_mid");
            for x in [6, 17] {
                c.vline(x, 10, 21, "ink");
            }
            c.rect(11, 14, 12, 17, "brass");
            c.px(11, 15, "ink");
            c.rect(9, 7, 10, 9, "pale_gold");
            c.rect(13, 8, 14, 9, "brass");
        }
        "bell-post" => {
            c.rect(11, 10, 12, 21, "wood_dark");
            c.vline(11, 10, 21, "wood_mid");
            c.rect(6, 6, 17, 7, "wood_mid");
            c.hline(6, 17, 6, "wood_light");
            c.rect(10, 8, 13, 10, "brass");
            c.rect(9, 11, 14, 12, "brass");
            c.hline(9, 14, 12, "pale_gold");
            c.px(11, 13, "ink");
            c.rect(8, 21, 15, 21, "rock_mid");
        }
        "throne" => {
            c.rect(8, 4, 15, 14, "wood_dark");
            c.rect(9, 5, 14, 13, "cloth_madder");
            c.hline(8, 15, 3, "pale_gold");
            c.px(8, 4, "pale_gold");
            c.px(15, 4, "pale_gold");
            c.rect(6, 12, 17, 14, "wood_mid");
            c.rect(7, 15, 8, 21, "wood_dark");
            c.rect(15, 15, 16, 21, "wood_dark");
            c.rect(10, 14, 13, 15, "cloth_madder_dark");
            c.rect(5, 21, 18, 21, "rock_mid");
        }
        "banner-pole" => {
            c.rect(6, 3, 7, 21, "wood_dark");
            c.vline(6, 3, 21, "wood_mid");
            c.px(6, 2, "pale_gold");
            c.px(7, 2, "pale_gold");
            c.rect(8, 4, 17, 11, "cloth_madder");
            c.hline(8, 17, 4, "cloth_madder_dark");
            c.hline(8, 17, 11, "cloth_madder_dark");
            c.rect(12, 6, 13, 9, "pale_gold");
            c.px(11, 7, "brass");
            c.px(14, 7, "brass");
            c.rect(4, 21, 9, 21, "rock_mid");
        }
        "ledger-desk" => {
            c.rect(3, 9, 20, 11, "wood_mid");
            c.hline(3, 20, 9, "wood_light");
            c.rect(4, 12, 5, 21, "wood_dark");
            c.rect(18, 12, 19, 21, "wood_dark");
            c.rect(6, 6, 13, 8, "parchment");
            c.hline(6, 13, 8, "aged_paper");
            c.hline(8, 11, 7, "ink");
            c.rect(16, 6, 17, 8, "ink");
            c.px(17, 5, "bone");
            c.rect(7, 13, 16, 14, "wood_dark");
        }
        "ballot-urn" => {
            c.rect(7, 11, 16, 20, "wood_mid");
            c.hline(7, 16, 11, "wood_light");
            c.rect(7, 19, 16, 20, "wood_dark");
            c.rect(10, 9, 13, 10, "ink");
            c.rect(10, 5, 13, 8, "parchment");
            c.hline(10, 13, 8, "aged_paper");
            c.rect(10, 14, 13, 16, "brass");
            c.rect(6, 21, 17, 21, "rock_mid");
        }
        "decree-stand" => {
            c.rect(11, 8, 12, 21, "wood_dark");
            c.rect(4, 3, 19, 10, "wood_mid");
            c.hline(4, 19, 3, "wood_light");
            c.rect(6, 4, 17, 9, "parchment");
            c.hline(8, 15, 5, "ink");
            c.hline(8, 13, 7, "ink");
            c.rect(14, 7, 16, 8, "cloth_madder");
            c.rect(8, 21, 15, 21, "rock_mid");
        }
        "pulpit" => {
            c.rect(7, 8, 16, 17, "wood_mid");
            c.hline(7, 16, 8, "wood_light");
            c.rect(8, 9, 15, 11, "bone");
            c.hline(8, 15, 11, "aged_paper");
            c.rect(10, 12, 13, 15, "pale_gold");
            c.rect(9, 18, 14, 21, "wood_dark");
            c.rect(6, 21, 17, 21, "rock_mid");
        }
        "toll-barrier" => {
            c.rect(3, 8, 4, 21, "wood_dark");
            c.rect(19, 8, 20, 21, "wood_dark");
            c.rect(4, 12, 19, 13, "bone");
            for x in (6..19).step_by(4) {
                c.rect(x, 12, x + 1, 13, "cloth_madder");
            }
            c.rect(2, 21, 5, 21, "rock_mid");
            c.rect(18, 21, 21, 21, "rock_mid");
            c.rect(8, 16, 11, 19, "brass");
        }
        "gallows" => {
            c.rect(4, 3, 5, 21, "wood_dark");
            c.vline(4, 3, 21, "wood_mid");
            c.rect(4, 3, 17, 4, "wood_mid");
            c.hline(4, 17, 3, "wood_light");
            c.px(6, 5, "wood_dark");
            c.px(7, 6, "wood_dark");
            c.vline(15, 5, 9, "bone");
            c.rect(14, 10, 16, 11, "bone");
            c.rect(3, 21, 18, 21, "rock_mid");
        }
        "war-banner" => {
            c.rect(6, 3, 7, 21, "wood_dark");
            c.vline(6, 3, 21, "wood_mid");
            c.rect(8, 4, 17, 6, "cloth_charcoal");
            c.rect(8, 7, 14, 10, "cloth_charcoal");
            c.rect(9, 5, 10, 8, "cloth_madder");
            c.hline(12, 14, 11, "cloth_charcoal");
            c.px(15, 8, "cloth_madder_dark");
            c.rect(4, 21, 9, 21, "rock_mid");
        }
        "spear-rack" => {
            c.rect(3, 15, 20, 16, "wood_mid");
            c.hline(3, 20, 15, "wood_light");
            c.rect(4, 17, 5, 21, "wood_dark");
            c.rect(18, 17, 19, 21, "wood_dark");
            for x in [7, 10, 13, 16] {
                c.vline(x, 4, 14, "wood_mid");
                c.rect(x - 1, 2, x + 1, 3, "rock_light");
                c.px(x, 1, "rock_light");
            }
        }
        "grave-mound" => {
            c.rect(5, 15, 18, 20, "soil_mid");
            c.hline(7, 16, 14, "soil_mid");
            c.hline(5, 18, 15, "soil_light");
            c.rect(11, 6, 12, 15, "wood_mid");
            c.rect(8, 8, 15, 9, "wood_mid");
            c.hline(8, 15, 8, "wood_light");
            c.rect(4, 21, 19, 21, "soil_dark");
        }
        "treaty-table" => {
            c.rect(3, 11, 20, 13, "wood_mid");
            c.hline(3, 20, 11, "wood_light");
            c.rect(4, 14, 5, 21, "wood_dark");
            c.rect(18, 14, 19, 21, "wood_dark");
            c.rect(7, 8, 16, 10, "parchment");
            c.hline(9, 14, 9, "ink");
            c.rect(11, 6, 12, 7, "cloth_madder");
            c.px(5, 9, "ink");
            c.px(5, 8, "bone");
            c.px(18, 9, "ink");
            c.px(18, 8, "bone");
        }
        "border-stone" => {
            c.rect(8, 7, 15, 20, "rock_mid");
            c.rect(9, 5, 14, 7, "rock_mid");
            c.hline(9, 14, 5, "rock_light");
            c.vline(8, 7, 20, "rock_light");
            c.vline(15, 7, 20, "rock_dark");
            c.rect(10, 9, 13, 10, "rock_dark");
            c.rect(10, 12, 13, 13, "rock_dark");
            c.rect(10, 15, 13, 16, "rock_dark");
            c.rect(6, 21, 17, 21, "soil_dark");
        }
        "signal-beacon" => {
            c.rect(9, 8, 14, 9, "wood_mid");
            c.rect(10, 10, 11, 21, "wood_dark");
            c.rect(12, 10, 13, 21, "wood_mid");
            c.rect(8, 6, 15, 7, "ink");
            c.rect(10, 3, 13, 5, "lava_dark");
            c.rect(11, 2, 12, 4, "lava_hot");
            c.px(11, 3, "pale_gold");
            c.rect(7, 21, 16, 21, "rock_mid");
        }
        "harbor-chain" => {
            c.rect(3, 6, 4, 21, "wood_dark");
            c.rect(19, 6, 20, 21, "wood_dark");
            c.rect(3, 5, 4, 5, "brass");
            c.rect(19, 5, 20, 5, "brass");
            for x in (5..19).step_by(2) {
                let y = 9 + [0, 1, 1, 2, 2, 2, 1, 1, 0][((x - 5) / 2) as usize % 9];
                c.px(x, y, "rock_mid");
                c.px(x + 1, y, "rock_dark");
            }
            c.rect(2, 21, 5, 21, "rock_mid");
            c.rect(18, 21, 21, 21, "rock_mid");
        }
        "headstone" => {
            c.rect(9, 8, 14, 20, "rock_mid");
            c.rect(10, 6, 13, 8, "rock_mid");
            c.hline(10, 13, 6, "rock_light");
            c.vline(9, 8, 20, "rock_light");
            c.vline(14, 8, 20, "rock_dark");
            c.rect(11, 10, 12, 14, "rock_dark");
            c.rect(10, 12, 13, 12, "rock_dark");
            c.rect(6, 21, 17, 21, "soil_dark");
        }
        "obelisk" => {
            c.rect(10, 3, 13, 18, "bone");
            c.rect(11, 1, 12, 3, "bone");
            c.vline(10, 3, 18, "plaster_shadow");
            c.vline(13, 3, 18, "rock_mid");
            c.rect(7, 18, 16, 19, "rock_light");
            c.rect(5, 20, 18, 21, "rock_mid");
            c.rect(11, 6, 12, 7, "brass");
        }
        "bier" => {
            c.rect(3, 12, 20, 13, "wood_mid");
            c.hline(3, 20, 12, "wood_light");
            c.rect(4, 14, 5, 21, "wood_dark");
            c.rect(18, 14, 19, 21, "wood_dark");
            c.rect(6, 8, 17, 11, "cloth_charcoal");
            c.hline(6, 17, 8, "cloth_madder_dark");
            c.rect(10, 5, 13, 7, "bone");
            c.px(11, 4, "pale_gold");
        }
        "handcart" => {
            c.rect(3, 12, 17, 15, "wood_mid");
            c.hline(3, 17, 12, "wood_light");
            c.rect(5, 6, 14, 11, "cloth_undyed");
            c.hline(5, 14, 6, "plaster_shadow");
            c.rect(8, 4, 11, 6, "cloth_ochre");
            c.rect(17, 13, 20, 13, "wood_dark");
            c.rect(6, 16, 9, 20, "wood_dark");
            c.rect(7, 17, 8, 19, "wood_light");
            c.rect(12, 16, 15, 20, "wood_dark");
            c.rect(13, 17, 14, 19, "wood_light");
        }
        "bundle-pile" => {
            c.rect(4, 13, 11, 20, "cloth_ochre");
            c.hline(4, 11, 13, "pale_gold");
            c.rect(12, 10, 19, 20, "cloth_moss");
            c.hline(12, 19, 10, "cloth_undyed");
            c.vline(8, 13, 20, "wood_dark");
            c.hline(12, 19, 15, "wood_dark");
            c.rect(3, 21, 20, 21, "soil_dark");
        }
        "sandbag-wall" => {
            for (row, y) in (11..21).step_by(3).enumerate() {
                let off = if row % 2 == 0 { 0 } else { 3 };
                for x in (2 + off..21).step_by(6) {
                    c.rect(
                        x,
                        y,
                        (x + 5).min(21),
                        y + 2,
                        if row % 2 == 0 {
                            "soil_light"
                        } else {
                            "cloth_undyed"
                        },
                    );
                    c.hline(x, (x + 5).min(21), y + 2, "soil_dark");
                }
            }
        }
        "flood-gauge" => {
            c.rect(10, 3, 13, 21, "wood_mid");
            c.vline(10, 3, 21, "wood_light");
            c.vline(13, 3, 21, "wood_dark");
            for y in (5..20).step_by(3) {
                c.hline(7, 9, y, "ink");
            }
            c.rect(10, 15, 13, 21, "water_mid");
            c.hline(10, 13, 15, "water_foam");
            c.rect(6, 21, 17, 21, "rock_mid");
        }
        "grain-sack" => {
            c.rect(7, 10, 16, 20, "cloth_undyed");
            c.rect(9, 8, 14, 10, "cloth_undyed");
            c.hline(9, 14, 8, "cloth_undyed_light");
            c.vline(7, 10, 20, "cloth_undyed_light");
            c.vline(16, 10, 20, "cloth_undyed_dark");
            c.hline(9, 14, 10, "wood_dark");
            c.rect(10, 13, 13, 15, "pale_gold");
        }
        "grain-heap" => {
            c.rect(3, 17, 20, 20, "pale_gold");
            c.rect(5, 13, 18, 16, "pale_gold");
            c.rect(8, 10, 15, 12, "sand_light");
            c.hline(8, 15, 10, "pale_gold");
            c.rect(3, 19, 20, 20, "sand_mid");
            c.rect(2, 21, 21, 21, "wood_dark");
        }
        "rotten-heap" => {
            c.rect(3, 17, 20, 20, "soil_mid");
            c.rect(5, 13, 18, 16, "soil_dark");
            c.rect(8, 10, 15, 12, "soil_mid");
            c.rect(6, 14, 8, 15, "leaf_dark");
            c.rect(13, 16, 16, 17, "leaf_mid");
            c.rect(10, 11, 11, 11, "leaf_light");
            c.rect(2, 21, 21, 21, "soil_dark");
        }
        "empty-bin" => {
            c.rect(4, 10, 19, 20, "wood_mid");
            c.rect(6, 12, 17, 18, "ink");
            c.hline(4, 19, 10, "wood_light");
            c.rect(4, 10, 5, 20, "wood_dark");
            c.rect(18, 10, 19, 20, "wood_dark");
            c.rect(8, 17, 15, 18, "sand_dark");
            c.rect(3, 21, 20, 21, "soil_dark");
        }
        "winnowing-fan" => {
            c.rect(5, 12, 18, 17, "wood_light");
            c.hline(5, 18, 12, "wood_mid");
            c.rect(6, 13, 17, 16, "pale_gold");
            c.rect(10, 18, 13, 20, "wood_dark");
            c.rect(8, 21, 15, 21, "wood_dark");
            c.px(8, 10, "pale_gold");
            c.px(13, 9, "sand_light");
            c.px(16, 10, "pale_gold");
        }
        "quarantine-flag" => {
            c.rect(6, 2, 7, 21, "wood_dark");
            c.rect(8, 3, 17, 10, "pale_gold");
            c.hline(8, 17, 3, "brass");
            c.rect(11, 5, 14, 8, "ink");
            c.rect(4, 21, 9, 21, "rock_mid");
        }
        "sickbed" => {
            c.rect(3, 13, 20, 16, "cloth_undyed");
            c.hline(3, 20, 13, "cloth_undyed_light");
            c.rect(3, 9, 7, 12, "cloth_undyed_light");
            c.rect(9, 12, 18, 13, "cloth_moss");
            c.rect(3, 17, 4, 21, "wood_dark");
            c.rect(19, 17, 20, 21, "wood_dark");
        }
        "herb-rack" => {
            c.rect(3, 6, 4, 21, "wood_dark");
            c.rect(19, 6, 20, 21, "wood_dark");
            c.rect(3, 6, 20, 7, "wood_mid");
            for x in (6..19).step_by(4) {
                c.rect(x, 8, x + 2, 14, "leaf_mid");
                c.rect(x, 8, x, 14, "leaf_light");
                c.px(x + 1, 15, "wood_dark");
            }
            c.rect(2, 21, 21, 21, "soil_dark");
        }
        "quarantine-rope" => {
            c.rect(3, 8, 4, 21, "wood_dark");
            c.rect(19, 8, 20, 21, "wood_dark");
            c.hline(4, 19, 11, "cloth_undyed");
            c.hline(4, 19, 12, "cloth_madder");
            c.hline(4, 19, 15, "cloth_undyed");
            c.hline(4, 19, 16, "cloth_madder");
            c.rect(2, 21, 5, 21, "rock_mid");
            c.rect(18, 21, 21, 21, "rock_mid");
        }
        "warm-spring" => {
            c.rect(4, 15, 19, 20, "rock_mid");
            c.rect(6, 16, 17, 19, "water_shallow");
            c.hline(6, 17, 16, "water_foam");
            c.hline(4, 19, 15, "rock_light");
            c.rect(8, 10, 9, 13, "dust");
            c.rect(13, 8, 14, 12, "dust");
            c.px(10, 12, "dust");
        }
        "ash-pile" => {
            c.rect(3, 17, 20, 20, "ash_mid");
            c.rect(5, 13, 18, 16, "ash_dark");
            c.rect(8, 10, 15, 12, "ash_mid");
            c.rect(10, 8, 13, 9, "ash_dark");
            c.rect(6, 15, 7, 16, "rock_light");
            c.rect(2, 21, 21, 21, "soft_black");
        }
        "crack-marker" => {
            c.rect(10, 5, 13, 21, "wood_mid");
            c.vline(10, 5, 21, "wood_light");
            c.rect(8, 5, 15, 8, "lava_dark");
            c.hline(8, 15, 5, "lava_hot");
            c.rect(11, 6, 12, 7, "pale_gold");
            c.rect(5, 21, 18, 21, "ash_dark");
        }
        "water-barrel" => {
            c.rect(6, 8, 17, 20, "wood_mid");
            c.rect(7, 6, 16, 8, "wood_mid");
            c.hline(7, 16, 6, "wood_light");
            c.rect(8, 7, 15, 7, "water_mid");
            c.hline(6, 17, 11, "wood_dark");
            c.hline(6, 17, 16, "wood_dark");
            c.vline(6, 8, 20, "wood_light");
            c.vline(17, 8, 20, "wood_dark");
            c.rect(5, 21, 18, 21, "soil_dark");
        }
        "bucket-rack" => {
            c.rect(3, 8, 4, 21, "wood_dark");
            c.rect(19, 8, 20, 21, "wood_dark");
            c.rect(3, 8, 20, 9, "wood_mid");
            for x in (6..19).step_by(5) {
                c.rect(x, 10, x + 2, 15, "wood_mid");
                c.hline(x, x + 2, 10, "wood_light");
                c.hline(x, x + 2, 15, "wood_dark");
                c.px(x + 1, 9, "ink");
            }
            c.rect(2, 21, 21, 21, "soil_dark");
        }
        "firebreak-stakes" => {
            for x in (3..21).step_by(5) {
                c.rect(x, 9, x + 1, 21, "wood_mid");
                c.rect(x, 7, x + 1, 8, "lava_dark");
            }
            c.hline(3, 20, 12, "cloth_undyed");
            c.hline(3, 20, 13, "cloth_madder");
            c.rect(2, 21, 21, 21, "soil_dark");
        }
        "fire-bell" => {
            c.rect(5, 3, 6, 21, "wood_dark");
            c.rect(17, 3, 18, 21, "wood_dark");
            c.rect(5, 3, 18, 4, "wood_mid");
            c.rect(9, 6, 14, 12, "brass");
            c.rect(8, 12, 15, 13, "brass");
            c.hline(9, 14, 6, "pale_gold");
            c.rect(11, 14, 12, 15, "ink");
            c.rect(4, 21, 19, 21, "rock_mid");
        }
        "charred-stump" => {
            c.rect(7, 12, 16, 20, "soft_black");
            c.rect(9, 8, 11, 11, "soft_black");
            c.rect(13, 9, 15, 11, "soft_black");
            c.rect(8, 13, 9, 19, "ash_dark");
            c.rect(14, 14, 15, 20, "wood_dark");
            c.px(12, 12, "lava_dark");
            c.rect(5, 21, 18, 21, "ash_dark");
        }
        "water-cart" => {
            c.rect(3, 10, 15, 16, "wood_mid");
            c.rect(4, 8, 14, 10, "water_mid");
            c.hline(4, 14, 8, "water_foam");
            c.hline(3, 15, 10, "wood_light");
            c.rect(15, 14, 20, 14, "wood_dark");
            c.rect(5, 17, 8, 21, "wood_dark");
            c.rect(6, 18, 7, 20, "wood_light");
            c.rect(11, 17, 14, 21, "wood_dark");
            c.rect(12, 18, 13, 20, "wood_light");
        }
        _ => return Err(format!("unknown kit prop {kind}")),
    }
    c.outline_sel(dark_partner);
    c.despeckle();
    Ok(c)
}

pub fn kit_terrain(kind: &str, rng: &mut PyRandom) -> Result<Canvas, String> {
    match kind {
        "field" => {
            let mut c = Canvas::new(T, T);
            for y in 0..T {
                c.hline(
                    0,
                    T - 1,
                    y,
                    ["soil_mid", "soil_light", "soil_mid", "soil_dark"][(y % 4) as usize],
                );
            }
            for y in [1, 5, 9, 13, 17, 21] {
                for x in (1..T - 2).step_by(4) {
                    if rng.random() < 0.8 {
                        c.rect(x, y, x + 1, y, "leaf_light");
                        if y > 0 {
                            c.px(x, y - 1, "leaf_mid");
                        }
                    }
                }
            }
            Ok(c)
        }
        "meadow" => {
            let mut c = texture("grass", rng)?;
            let mut occ = Cells::new();
            for (col, n) in [("bone", 3), ("pale_gold", 3), ("berry", 2)] {
                dabs_pad(&mut c, rng, col, n, &[(2, 1)], &mut occ, 2);
            }
            Ok(c)
        }
        "marsh" => {
            let mut c = Canvas::new(T, T);
            c.fill("grass_dark");
            let mut occ = Cells::new();
            dabs(
                &mut c,
                rng,
                "water_shallow",
                4,
                &[(4, 2), (5, 2), (3, 2)],
                &mut occ,
            );
            dabs(&mut c, rng, "water_mid", 3, &[(3, 1), (4, 1)], &mut occ);
            dabs(&mut c, rng, "grass_mid", 5, SHAPES, &mut occ);
            dabs(&mut c, rng, "leaf_light", 3, &[(1, 3)], &mut occ);
            Ok(c)
        }
        "plaza" => {
            let mut c = Canvas::new(T, T);
            c.fill("road_mid");
            for (r, y) in (0..T).step_by(4).enumerate() {
                c.hline(0, T - 1, y + 3, "road_dark");
                let off = if r % 2 == 0 { 0 } else { 3 };
                for x in (off..T).step_by(6) {
                    c.vline(x % T, y, y + 2, "road_dark");
                    if x + 3 < T {
                        c.hline((x + 1) % T, x + 3, y, "road_light");
                    }
                }
            }
            Ok(c)
        }
        "scorched" => {
            let mut c = Canvas::new(T, T);
            c.fill("ash_dark");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "ash_mid", 8, SHAPES, &mut occ);
            dabs(&mut c, rng, "soil_dark", 4, &[(3, 2), (2, 2)], &mut occ);
            dabs(&mut c, rng, "lava_dark", 2, &[(2, 1), (1, 1)], &mut occ);
            Ok(c)
        }
        "cobble" => {
            let mut c = Canvas::new(T, T);
            c.fill("rock_mid");
            for (r, y) in (0..T).step_by(6).enumerate() {
                c.hline(0, T - 1, y + 5, "rock_dark");
                let off = if r % 2 == 0 { 0 } else { 4 };
                for x in (off..T + 4).step_by(8) {
                    c.vline(x % T, y, y + 4, "rock_dark");
                    c.hline((x + 1) % T, (x + 3) % T, y, "rock_light");
                }
            }
            Ok(c)
        }
        "carpet" => {
            let mut c = Canvas::new(T, T);
            c.fill("rock_mid");
            c.rect(6, 0, 17, T - 1, "cloth_madder");
            c.vline(6, 0, T - 1, "pale_gold");
            c.vline(17, 0, T - 1, "pale_gold");
            c.vline(7, 0, T - 1, "cloth_madder_dark");
            c.vline(16, 0, T - 1, "cloth_madder_dark");
            for y in (2..T).step_by(6) {
                c.rect(11, y, 12, y + 1, "pale_gold");
            }
            Ok(c)
        }
        "agora" => {
            let mut c = Canvas::new(T, T);
            c.fill("rock_light");
            for y in (0..T).step_by(8) {
                c.hline(0, T - 1, y + 7, "rock_mid");
            }
            for x in (0..T).step_by(8) {
                c.vline(x + 7, 0, T - 1, "rock_mid");
            }
            c.rect(10, 10, 13, 13, "brass");
            c.rect(11, 11, 12, 12, "pale_gold");
            Ok(c)
        }
        "trampled" => {
            let mut c = Canvas::new(T, T);
            c.fill("soil_mid");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "soil_dark", 9, SHAPES, &mut occ);
            dabs(&mut c, rng, "soil_light", 5, &[(3, 1), (2, 1)], &mut occ);
            for y in [4, 11, 18] {
                c.hline(2, 21, y, "soil_dark");
            }
            Ok(c)
        }
        "quay" => {
            let mut c = Canvas::new(T, T);
            c.fill("rock_mid");
            for y in (0..T).step_by(6) {
                c.hline(0, T - 1, y + 5, "rock_dark");
                c.hline(0, T - 1, y, "rock_light");
            }
            for (i, x) in (3..T).step_by(8).enumerate() {
                c.rect(
                    x,
                    2 + (i as i32 % 2) * 6,
                    x + 1,
                    3 + (i as i32 % 2) * 6,
                    "brass",
                );
            }
            Ok(c)
        }
        "flooded" => {
            let mut c = Canvas::new(T, T);
            c.fill("water_mid");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "soil_mid", 6, SHAPES, &mut occ);
            dabs(&mut c, rng, "water_foam", 3, &[(3, 1), (2, 1)], &mut occ);
            Ok(c)
        }
        "silt" => {
            let mut c = Canvas::new(T, T);
            c.fill("soil_mid");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "soil_light", 8, SHAPES, &mut occ);
            dabs(&mut c, rng, "soil_dark", 4, &[(3, 2), (2, 2)], &mut occ);
            Ok(c)
        }
        "straw" => {
            let mut c = Canvas::new(T, T);
            c.fill("sand_mid");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "pale_gold", 9, SHAPES, &mut occ);
            dabs(&mut c, rng, "sand_dark", 4, &[(3, 1), (2, 1)], &mut occ);
            Ok(c)
        }
        "ash-field" => {
            let mut c = Canvas::new(T, T);
            c.fill("ash_mid");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "ash_dark", 9, SHAPES, &mut occ);
            dabs(&mut c, rng, "rock_light", 3, &[(2, 1), (1, 1)], &mut occ);
            Ok(c)
        }
        "rich-ash" => {
            let mut c = Canvas::new(T, T);
            c.fill("soil_dark");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "ash_dark", 6, SHAPES, &mut occ);
            dabs(&mut c, rng, "grass_dark", 5, &[(3, 2), (2, 2)], &mut occ);
            Ok(c)
        }
        "char-field" => {
            let mut c = Canvas::new(T, T);
            c.fill("soft_black");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "ash_dark", 9, SHAPES, &mut occ);
            dabs(&mut c, rng, "lava_dark", 2, &[(2, 1), (1, 1)], &mut occ);
            Ok(c)
        }
        "firebreak-strip" => {
            let mut c = Canvas::new(T, T);
            c.fill("soil_mid");
            let mut occ = Cells::new();
            dabs(&mut c, rng, "soil_light", 8, SHAPES, &mut occ);
            dabs(&mut c, rng, "soil_dark", 4, &[(3, 1), (2, 1)], &mut occ);
            Ok(c)
        }
        _ => Err(format!("unknown kit terrain {kind}")),
    }
}

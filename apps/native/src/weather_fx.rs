use macroquad::prelude::*;
use strata_sim::{calendar::DAYS_PER_WEEK, demo_world::TOWN_COUNT};

use super::{label, Demo, BACK, GOLD, MAP, RED};

pub fn nearest(cell: Vec2, towns: &[Vec2; TOWN_COUNT]) -> (usize, f32) {
    towns
        .iter()
        .enumerate()
        .map(|(town, &site)| (town, site.distance_squared(cell)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("five towns")
}

pub fn dry_ground(sprite: &str, cell: Vec2, towns: &[Vec2; TOWN_COUNT]) -> Option<(usize, Color)> {
    if sprite.starts_with("water")
        || sprite.contains("lava")
        || sprite.contains("bridge")
        || sprite.contains("shallow")
        || sprite.contains("beach")
    {
        return None;
    }
    let (town, distance) = nearest(cell, towns);
    let falloff = (1.0 - distance / 75.0).max(0.0);
    if falloff == 0.0 {
        return None;
    }
    Some((
        town,
        color_u8!(202, 121, 56, (falloff * 133.0 + 30.0) as u8),
    ))
}

pub fn town_badge(demo: &Demo, town: usize, pin: Rect, cursor: Vec2) {
    let drought = demo.world.towns()[town].drought();
    let severe = demo.alerts.active(town);
    let watched = demo
        .world
        .campaign()
        .is_some_and(|campaign| campaign.drought_watch(town).is_some());
    let recent_death = demo.world.campaign().is_some_and(|campaign| {
        campaign
            .town_deaths(town)
            .last_day
            .is_some_and(|day| campaign.day() - day < DAYS_PER_WEEK)
    });
    let (text, width) = match (drought, severe, watched) {
        (true, true, _) => ("Sequía y escasez", 114.0),
        (true, false, _) => ("Sequía", 64.0),
        (false, true, _) => ("Escasez", 64.0),
        (false, false, true) => ("Lluvias bajas", 100.0),
        _ => ("", 0.0),
    };
    if !text.is_empty() {
        let x = (pin.center().x - width / 2.0).clamp(MAP.x + 3.0, MAP.x + MAP.w - width - 3.0);
        let y = (pin.y - 23.0).max(MAP.y + 3.0);
        draw_rectangle(x, y, width, 20.0, BACK);
        label(
            text,
            x + 7.0,
            y + 15.0,
            15.0,
            if severe { RED } else { GOLD },
        );
    }
    if recent_death && (demo.town == town || drought) {
        let x = (pin.right() + 9.0).min(MAP.right() - 9.0).round();
        let y = pin.center().y.round();
        draw_rectangle(x - 7.0, y - 8.0, 14.0, 16.0, BACK);
        draw_rectangle(x - 1.0, y - 5.0, 2.0, 10.0, RED);
        draw_rectangle(x - 4.0, y - 2.0, 8.0, 2.0, RED);
        if Rect::new(x - 9.0, y - 10.0, 18.0, 20.0).contains(cursor) {
            let at = (x - 58.0).clamp(MAP.x + 2.0, MAP.right() - 145.0);
            draw_rectangle(at, y + 13.0, 142.0, 22.0, BACK);
            label("Fallecimiento reciente", at + 6.0, y + 29.0, 14.0, RED);
        }
    }
}

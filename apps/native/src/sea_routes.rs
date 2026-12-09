use macroquad::prelude::*;
use std::collections::VecDeque;
use strata_sim::{
    campaign::{island_of, SeaCargo, ISLAND_NAMES},
    terrain::Terrain,
};

use super::{button, Demo, Island, MAP};

pub const TOGGLE: Rect = Rect::new(37.0, 160.0, 150.0, 28.0);
pub const INK: Color = color_u8!(163, 221, 218, 231);
pub const PORTS: [Vec2; 3] = [vec2(50.5, 46.5), vec2(70.5, 24.5), vec2(70.5, 58.5)];
const LANE: f32 = 60.5;

pub fn path(from: usize, to: usize) -> [Vec2; 4] {
    let [a, b] = [PORTS[from], PORTS[to]];
    [a, vec2(LANE, a.y), vec2(LANE, b.y), b]
}

pub fn dashes(from: usize, to: usize) -> impl Iterator<Item = Vec2> {
    let points = path(from, to);
    points
        .into_iter()
        .zip(points.into_iter().skip(1))
        .flat_map(|(a, b)| {
            let steps = (a.distance(b) / 1.08).ceil() as u32;
            (0..steps).map(move |i| a.lerp(b, i as f32 / steps as f32))
        })
}

pub fn boat_position(cargo: &SeaCargo, day: u32, partial_day: f32) -> (Vec2, bool) {
    let points = path(island_of(cargo.from), island_of(cargo.to));
    voyage_position(&points, cargo, day, partial_day).expect("illustrated sea lane")
}

pub fn voyage_position(
    points: &[Vec2],
    cargo: &SeaCargo,
    day: u32,
    partial_day: f32,
) -> Option<(Vec2, bool)> {
    let travel = cargo.arrival - cargo.departure;
    let elapsed = day.saturating_sub(cargo.departure) as f32 + partial_day;
    let progress = (elapsed / travel as f32).clamp(0.0, 1.0);
    let mut distance = points
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .sum::<f32>()
        * progress;
    for pair in points.windows(2) {
        let length = pair[0].distance(pair[1]);
        if length > 0.0 && distance <= length {
            return Some((
                pair[0].lerp(pair[1], distance / length),
                pair[1].x < pair[0].x,
            ));
        }
        distance -= length;
    }
    let end = *points.last()?;
    let west = points.iter().rev().nth(1).is_some_and(|p| end.x < p.x);
    Some((end, west))
}

pub type SeaLanes = [[Vec<Vec2>; ISLAND_NAMES.len()]; ISLAND_NAMES.len()];

pub fn generated_paths(terrain: &Terrain) -> SeaLanes {
    let (labels, _) = terrain.land_components();
    let mut islands = [None; ISLAND_NAMES.len()];
    for (town, site) in terrain.towns.iter().enumerate() {
        islands[island_of(town)] = labels[site.tile];
    }
    let neighbors = |index: usize| {
        let (x, y) = (index % terrain.width, index / terrain.width);
        [
            x.checked_sub(1).map(|_| index - 1),
            (x + 1 < terrain.width).then_some(index + 1),
            y.checked_sub(1).map(|_| index - terrain.width),
            (y + 1 < terrain.height).then_some(index + terrain.width),
        ]
        .into_iter()
        .flatten()
    };
    // Each voyage starts and ends in open water next to the settlement's island.
    let mut ports = [const { Vec::new() }; ISLAND_NAMES.len()];
    for (index, _) in terrain
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, tile)| tile.is_sea())
    {
        for (island, component) in islands.iter().enumerate() {
            if component.is_some() && neighbors(index).any(|tile| &labels[tile] == component) {
                ports[island].push(index);
            }
        }
    }
    let mut lanes = SeaLanes::default();
    for (from, origins) in ports.iter().enumerate() {
        let mut previous = vec![None; labels.len()];
        let mut pending = VecDeque::from_iter(origins.iter().copied());
        for &origin in origins {
            previous[origin] = Some(origin);
        }
        while let Some(current) = pending.pop_front() {
            for next in neighbors(current) {
                if terrain.tiles[next].is_sea() && previous[next].is_none() {
                    previous[next] = Some(current);
                    pending.push_back(next);
                }
            }
        }
        for (to, destinations) in ports.iter().enumerate().skip(from + 1) {
            // Walk back from each shore candidate and keep the shortest water lane.
            let best = destinations
                .iter()
                .filter_map(|&destination| {
                    let mut current = destination;
                    let mut path = Vec::new();
                    loop {
                        path.push(vec2(
                            (current % terrain.width) as f32 + 0.5,
                            (current / terrain.width) as f32 + 0.5,
                        ));
                        let parent = previous[current]?;
                        if parent == current {
                            return Some(path);
                        }
                        current = parent;
                    }
                })
                .min_by_key(Vec::len);
            if let Some(path) = best {
                lanes[from][to] = path.iter().copied().rev().collect();
                lanes[to][from] = path;
            }
        }
    }
    lanes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_routes_cross_water_and_work_in_both_directions() {
        let terrains = std::iter::once(Terrain::archipelago(42))
            .chain((0..32).chain([42, u32::MAX]).map(Terrain::watersheds));
        for terrain in terrains {
            let lanes = generated_paths(&terrain);
            for (from, row) in lanes.iter().enumerate() {
                for (to, lane) in row.iter().enumerate().skip(from + 1) {
                    assert!(!lane.is_empty());
                    assert!(lane.iter().eq(lanes[to][from].iter().rev()));
                    for point in lane {
                        assert!(
                            terrain.tiles[point.y as usize * terrain.width + point.x as usize]
                                .is_sea()
                        );
                    }
                }
            }
        }
    }
}

pub fn docks() -> impl Iterator<Item = (Vec2, Vec2)> {
    PORTS.into_iter().enumerate().map(|(index, end)| {
        let offset = if index == 0 { -6.8 } else { 6.7 };
        (end + vec2(offset, 0.0), end)
    })
}

fn world_point(grid: Vec2) -> Vec2 {
    let [width, height] = super::island::settlements::SIZE.map(|n| n as f32);
    MAP.point() + grid * MAP.size() / vec2(width, height)
}

pub fn draw(demo: &Demo, island: &Island) {
    let Some(campaign) = demo.world.campaign() else {
        return;
    };
    if demo.show_routes {
        for from in 0..ISLAND_NAMES.len() {
            for to in from + 1..ISLAND_NAMES.len() {
                for point in dashes(from, to) {
                    let pos = world_point(point);
                    draw_rectangle(pos.x - 1.6, pos.y - 1.6, 3.2, 3.2, INK);
                }
            }
        }
    }
    for (start, end) in docks() {
        let (a, b) = (world_point(start), world_point(end));
        draw_line(a.x, a.y, b.x, b.y, 7.0, color_u8!(52, 42, 29, 255));
        draw_line(
            a.x,
            a.y - 1.0,
            b.x,
            b.y - 1.0,
            4.0,
            color_u8!(161, 110, 63, 255),
        );
        for i in 0..8 {
            let p = a.lerp(b, i as f32 / 7.0);
            draw_line(
                p.x,
                p.y - 3.0,
                p.x,
                p.y + 2.0,
                1.0,
                color_u8!(204, 154, 96, 255),
            );
        }
    }
    for cargo in campaign.sea_cargo() {
        let (point, west) = boat_position(cargo, campaign.day(), demo.remainder);
        let pos = world_point(point);
        let size = 25.0 / demo.view.zoom().max(1.0);
        let ripple = (get_time() as f32 * 5.0).sin();
        draw_ellipse_lines(
            pos.x,
            pos.y + size * 0.19,
            size * 0.45,
            size * 0.10,
            1.0,
            0.0,
            INK,
        );
        island.draw_cargo_boat(pos + vec2(0.0, ripple * size * 0.03), size, west);
    }
}

pub fn overlay(demo: &Demo, cursor: Vec2) {
    let Some(campaign) = demo.world.campaign() else {
        return;
    };
    let active = campaign.sea_cargo().len();
    let caption = if active > 0 {
        format!("Rutas · {active} en mar")
    } else {
        "Rutas marítimas".into()
    };
    button(&caption, TOGGLE, cursor, demo.show_routes);
}

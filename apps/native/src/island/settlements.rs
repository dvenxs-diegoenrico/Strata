use super::{civic, Building, Layout, Prop};
use std::collections::BTreeMap;
use strata_sim::demo_world::TOWN_COUNT;

const SOURCE_SIZE: [usize; 2] = [80, 60];
pub const SIZE: [usize; 2] = [108, 78];
const TOWNS: [[i32; 2]; TOWN_COUNT] = [[22, 42], [34, 49], [60, 39], [59, 20], [34, 31]];
const EAST: i32 = 48;
const SOUTH: i32 = 30;
const SHIFT: [[i32; 2]; 3] = [[0, 8], [24, 2], [24, 16]];

const fn region(x: i32, y: i32) -> usize {
    if x < EAST {
        0
    } else if y < SOUTH {
        1
    } else {
        2
    }
}

pub const fn archipelago_point([x, y]: [i32; 2]) -> [i32; 2] {
    let [dx, dy] = SHIFT[region(x, y)];
    [x + dx, y + dy]
}

pub const fn town_points() -> [(f32, f32); TOWN_COUNT] {
    let mut points = [(0.0, 0.0); TOWN_COUNT];
    let mut index = 0;
    while index < TOWN_COUNT {
        let [x, y] = archipelago_point(TOWNS[index]);
        points[index] = (
            (x as f32 + 0.5) / SIZE[0] as f32,
            (y as f32 + 0.5) / SIZE[1] as f32,
        );
        index += 1;
    }
    points
}

pub struct Landmark {
    pub point: [i32; 2],
    pub(crate) sprite: Option<&'static str>,
}

const MARKET: &str = "building_harbor_town_market-a_intact";
const WORKSHOP: &str = "building_highland_town_workshop-a_intact";
const FARM: &str = "building_terraced_village_farm-a_intact";
const CIVIC: &str = "building_riverine_institutions_civic-a_intact";
const HOUSE: [&str; 4] = [
    "building_coastal_village_house-a_intact",
    "building_highland_village_house-b_intact",
    "building_riverine_village_house-c_intact",
    "building_ashland_village_house-d_intact",
];

const fn place(x: i32, y: i32, sprite: Option<&'static str>) -> Landmark {
    Landmark {
        point: [x, y],
        sprite,
    }
}

pub const LANDMARKS: [Landmark; 15] = [
    place(23, 40, Some(MARKET)),
    place(37, 50, None),
    place(57, 37, Some(CIVIC)),
    place(62, 42, None),
    place(20, 44, Some(WORKSHOP)),
    place(61, 22, Some(HOUSE[1])),
    place(19, 46, None),
    place(31, 49, Some(FARM)),
    place(35, 47, Some(MARKET)),
    place(64, 45, Some(FARM)),
    place(57, 18, Some(WORKSHOP)),
    place(57, 16, None),
    place(33, 33, Some(CIVIC)),
    place(37, 31, Some(WORKSHOP)),
    place(32, 28, None),
];

type Cell = (usize, usize, usize, usize, usize, String);

struct Terrain<'a> {
    ids: &'a [String],
    cells: Vec<Cell>,
    road: Vec<bool>,
}

impl Terrain<'_> {
    fn index([x, y]: [i32; 2]) -> usize {
        y as usize * SOURCE_SIZE[0] + x as usize
    }

    fn id(&self, point: [i32; 2]) -> &str {
        &self.ids[self.cells[Self::index(point)].0]
    }

    fn paint(&mut self, point: [i32; 2], id: usize, uv: [usize; 4]) {
        self.cells[Self::index(point)] = (id, uv[0], uv[1], uv[2], uv[3], String::new());
    }

    fn land(&self, point: [i32; 2]) -> bool {
        let id = self.id(point);
        !id.starts_with("water") && !id.contains("sand-shallow") && !id.contains("lava")
    }

    fn path(&mut self, points: &[[i32; 2]]) {
        for pair in points.windows(2) {
            let [x, y] = pair[0];
            let [end_x, end_y] = pair[1];
            debug_assert!(x == end_x || y == end_y);
            for row in y.min(end_y)..=y.max(end_y) {
                for col in x.min(end_x)..=x.max(end_x) {
                    let point = [col, row];
                    if self.land(point) || self.id(point).contains("riverine_origins_river") {
                        self.road[Self::index(point)] = true;
                    }
                }
            }
        }
    }

    fn tile(&self, id: &str) -> usize {
        self.ids
            .iter()
            .position(|tile| tile == id)
            .expect("settlement terrain tile in atlas")
    }

    fn draw_roads(&mut self) {
        let horizontal = self.tile("terrain_riverine_village_road-ew_intact");
        let vertical = self.tile("terrain_riverine_village_road-ns_intact");
        let cross = self.tile("terrain_riverine_village_road-cross_intact");
        let bridge = self.tile("prop_riverine_village_bridge-ew_intact");
        for y in 1..SOURCE_SIZE[1] as i32 - 1 {
            for x in 1..SOURCE_SIZE[0] as i32 - 1 {
                let point = [x, y];
                if !self.road[Self::index(point)] {
                    continue;
                }
                let link = |p| self.road[Self::index(p)];
                let ew = link([x - 1, y]) || link([x + 1, y]);
                let ns = link([x, y - 1]) || link([x, y + 1]);
                let (id, uv) = if self.id(point).contains("riverine_origins_river") {
                    (bridge, if ew { [0, 1, 2, 3] } else { [3, 0, 1, 2] })
                } else {
                    (
                        if ew && ns {
                            cross
                        } else if ew {
                            horizontal
                        } else {
                            vertical
                        },
                        [0, 1, 2, 3],
                    )
                };
                self.paint(point, id, uv);
            }
        }
    }
}

pub(super) fn expand(mut layout: Layout) -> Layout {
    let [width, depth] = layout.size;
    assert_eq!([width * 2, depth * 2], SOURCE_SIZE);
    let mut terrain = Terrain {
        ids: &layout.tiles,
        cells: (0..SOURCE_SIZE[1])
            .flat_map(|y| {
                let old = &layout.cells;
                (0..SOURCE_SIZE[0]).map(move |x| old[(y / 2) * width + x / 2].clone())
            })
            .collect(),
        road: vec![false; SOURCE_SIZE[0] * SOURCE_SIZE[1]],
    };
    let meadow = terrain.tile("terrain_woodland_origins_meadow-a_base");
    let ash = terrain.tile("terrain_volcanic_origins_ash-a_base");
    let rock = terrain.tile("terrain_highland_origins_scree-a_base");
    let river = terrain.tile("water_riverine_origins_river-ns_base");
    let field = terrain.tile("terrain_farmland_village_fertile-a_base");
    let field_b = terrain.tile("terrain_farmland_village_fertile-b_base");
    for y in 0..SOURCE_SIZE[1] as i32 {
        for x in 0..SOURCE_SIZE[0] as i32 {
            let point = [x, y];
            let id = terrain.id(point);
            if id.contains("bridge") {
                terrain.paint(point, river, [0, 1, 2, 3]);
            } else if id.contains("village_road") {
                terrain.paint(point, meadow, [0, 1, 2, 3]);
            } else if (id.contains("meadow") || id.contains("scree") || id.contains("forest-a"))
                && (x + y * 3) % 4 == 0
            {
                let tile = terrain.cells[Terrain::index(point)].0;
                terrain.paint(point, tile, [1, 2, 3, 0]);
            }
        }
    }
    for (town, [x, y]) in TOWNS.into_iter().enumerate() {
        for dy in -4..=4 {
            for dx in -5..=5 {
                let point = [x + dx, y + dy];
                if terrain.land(point) {
                    let tile = match town {
                        1 if dx > 0 && dy >= 0 => {
                            if dy % 2 == 0 {
                                field
                            } else {
                                field_b
                            }
                        }
                        3 if dx < -1 && dy < 2 && (dx + dy).rem_euclid(3) != 0 => rock,
                        4 => ash,
                        _ => meadow,
                    };
                    terrain.paint(point, tile, [0, 1, 2, 3]);
                }
            }
        }
        let east = if town == 2 { x + 1 } else { x + 5 };
        terrain.path(&[[x - 5, y], [east, y]]);
        terrain.path(&[[x, y - 5], [x, y + 5]]);
        if town != 1 && town != 2 {
            terrain.path(&[[x - 4, y + 3], [x + 4, y + 3]]);
        }
    }
    terrain.path(&[[22, 42], [22, 39], [60, 39]]);
    terrain.path(&[[22, 42], [22, 47], [34, 47], [34, 49]]);
    terrain.path(&[[34, 49], [34, 31]]);
    terrain.path(&[[34, 31], [44, 31], [44, 27], [55, 27], [55, 22], [59, 22]]);
    terrain.path(&[[59, 20], [59, 25], [53, 25]]);
    terrain.path(&[[60, 39], [51, 39]]);
    terrain.path(&[[55, 42], [66, 42], [66, 46]]);
    terrain.path(&[[19, 46], [22, 46]]);
    terrain.path(&[[57, 16], [59, 16]]);
    terrain.draw_roads();

    let building = |[x, y]: [i32; 2], sprite: &str| Building {
        x: x as f32,
        y: y as f32,
        state: "intact".into(),
        sprites: BTreeMap::from([("intact".into(), sprite.into())]),
        chimney: false,
    };
    let mut buildings: Vec<_> = LANDMARKS
        .iter()
        .filter_map(|landmark| {
            landmark
                .sprite
                .map(|sprite| building(landmark.point, sprite))
        })
        .collect();
    for (town, [x, y]) in TOWNS.into_iter().enumerate() {
        for (index, [dx, dy]) in [
            [-4, -2],
            [-2, -2],
            [2, -2],
            [4, -2],
            [-4, 1],
            [-2, 1],
            [2, 1],
            [4, 1],
            [-4, 4],
            [-2, 4],
            [2, 4],
            [4, 4],
            [-5, -3],
            [4, -4],
            [-3, 2],
            [3, 2],
        ]
        .into_iter()
        .enumerate()
        {
            let point = [x + dx, y + dy];
            if terrain.land(point)
                && !terrain.road[Terrain::index(point)]
                && !LANDMARKS.iter().any(|landmark| landmark.point == point)
                && !(town == 1 && dx > 0 && dy > 0)
            {
                let preferred = [0, 0, 2, 1, 3][town];
                let style = if index % 4 == 0 {
                    (preferred + 1) % HOUSE.len()
                } else {
                    preferred
                };
                buildings.push(building(point, HOUSE[style]));
            }
        }
    }

    let mut civic_props = Vec::new();
    for (town, &centre) in TOWNS.iter().enumerate() {
        let (placed, extras) = civic::place(centre, &civic::PLANS[town], |p| {
            terrain.land(p)
                && !terrain.road[Terrain::index(p)]
                && !LANDMARKS.iter().any(|landmark| landmark.point == p)
                && !buildings
                    .iter()
                    .any(|b| b.x as i32 == p[0] && b.y as i32 == p[1])
        });
        buildings.extend(
            placed
                .into_iter()
                .map(|(point, sprite)| building(point, sprite)),
        );
        civic_props.extend(extras);
    }

    layout.props.retain_mut(|prop| {
        prop.x *= 2.0;
        prop.y *= 2.0;
        let point = [prop.x as i32, prop.y as i32];
        !terrain.road[Terrain::index(point)]
            && TOWNS
                .iter()
                .all(|&[x, y]| (prop.x - x as f32).abs() > 5.4 || (prop.y - y as f32).abs() > 4.4)
    });
    let meadow_name = "terrain_woodland_origins_meadow-a_base";
    for y in 15..56 {
        for x in 13..75 {
            let grain = (x * 1_019 + y * 577 + x * y * 13) % 101;
            if grain > 2
                || terrain.id([x, y]) != meadow_name
                || TOWNS
                    .iter()
                    .any(|&[tx, ty]| (x - tx).pow(2) + (y - ty).pow(2) < 50)
            {
                continue;
            }
            layout.props.push(Prop {
                x: x as f32 + 0.5,
                y: y as f32 + 0.5,
                s: 0.86 + grain as f32 * 0.12,
                sprite: if grain % 2 == 0 {
                    "vegetation_woodland_origins_tree-a_base"
                } else {
                    "vegetation_woodland_origins_tree-b_base"
                }
                .into(),
            });
        }
    }
    for (x, y, s) in [(18.5, 46.5, 0.9), (19.5, 47.5, 0.8), (23.5, 44.5, 0.62)] {
        layout.props.push(Prop {
            x,
            y,
            s,
            sprite: "prop_harbor_town_crate-a_intact".into(),
        });
    }
    for ([x, y], sprite) in civic_props {
        layout.props.push(Prop {
            x: x as f32 + 0.5,
            y: y as f32 + 0.5,
            s: 0.95,
            sprite: sprite.into(),
        });
    }
    let offset = |x: &mut f32, y: &mut f32| {
        let [dx, dy] = SHIFT[region(*x as i32, *y as i32)];
        *x += dx as f32;
        *y += dy as f32;
    };
    let deep = terrain.tile("water_coastal_origins_deep-a_base");
    let shallows = terrain.tile("water_coastal_origins_shallow-a_base");
    let beach = terrain.tile("terrain_coastal_origins_beach-a_base");
    let mut cells = vec![(deep, 0, 1, 2, 3, String::new()); SIZE[0] * SIZE[1]];
    for y in 0..SOURCE_SIZE[1] as i32 {
        for x in 0..SOURCE_SIZE[0] as i32 {
            let [nx, ny] = archipelago_point([x, y]);
            let target = ny as usize * SIZE[0] + nx as usize;
            let distance = cut_distance(x, y);
            let id = terrain.id([x, y]);
            cells[target] = if id.starts_with("water_coastal") || distance >= 3 {
                terrain.cells[Terrain::index([x, y])].clone()
            } else {
                let tile = match distance {
                    ..=-1 => deep,
                    0 => shallows,
                    _ => beach,
                };
                (tile, 0, 1, 2, 3, String::new())
            };
        }
    }
    layout.props.retain_mut(|prop| {
        if cut_distance(prop.x as i32, prop.y as i32) < 3 {
            return false;
        }
        offset(&mut prop.x, &mut prop.y);
        true
    });
    for house in &mut buildings {
        offset(&mut house.x, &mut house.y);
    }
    layout.volcano = [layout.volcano[0] * 2.0, layout.volcano[1] * 2.0 + 8.0];
    for boat in &mut layout.boats {
        boat.a = [boat.a[0] * 2.0, boat.a[1] * 2.0 + 8.0];
        boat.b = [boat.b[0] * 2.0, boat.b[1] * 2.0 + 8.0];
    }
    for point in layout
        .emitters
        .splash
        .iter_mut()
        .chain(layout.emitters.ash.iter_mut())
    {
        let (mut x, mut y) = (point[0] * 2.0, point[1] * 2.0);
        offset(&mut x, &mut y);
        *point = [x, y];
    }
    layout.boats.truncate(1);
    layout.size = SIZE;
    layout.cells = cells;
    layout.buildings = buildings;
    layout
}

fn cut_distance(x: i32, y: i32) -> i32 {
    let erosion = [1, 1, 2, 2, 3, 2, 1, 0, 0, 1][(y / 2) as usize % 10];
    if x < EAST {
        EAST - x - 1 - erosion
    } else {
        let vertical = if y < SOUTH { SOUTH - y - 1 } else { y - SOUTH };
        (x - EAST - erosion).min(vertical - (x / 4).rem_euclid(3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea_routes;
    use strata_sim::campaign::island_of;

    #[test]
    fn towns_keep_their_landmarks_and_routes_stay_on_water() {
        let layout = expand(serde_json::from_str(super::super::LAYOUT).unwrap());
        let salt_water = |x: usize, y: usize| {
            layout.tiles[layout.cells[y * SIZE[0] + x].0].starts_with("water_coastal")
        };
        for (town, point) in TOWNS.iter().enumerate() {
            assert_eq!(region(point[0], point[1]), island_of(town));
        }
        for point in TOWNS
            .into_iter()
            .chain(LANDMARKS.iter().map(|landmark| landmark.point))
        {
            let [x, y] = archipelago_point(point);
            assert!(!salt_water(x as usize, y as usize));
        }
        for from in 0..sea_routes::PORTS.len() {
            for to in from + 1..sea_routes::PORTS.len() {
                assert!(sea_routes::dashes(from, to)
                    .all(|point| salt_water(point.x as usize, point.y as usize)));
            }
        }
    }

    #[test]
    fn every_town_gets_its_civic_buildings_on_dry_land() {
        let layout = expand(serde_json::from_str(super::super::LAYOUT).unwrap());
        let dry = |x: f32, y: f32| {
            let tile = &layout.tiles[layout.cells[y as usize * SIZE[0] + x as usize].0];
            !tile.starts_with("water_coastal")
        };
        for (town, plan) in civic::PLANS.iter().enumerate() {
            for sprite in plan.buildings {
                let found: Vec<_> = layout
                    .buildings
                    .iter()
                    .filter(|b| b.sprites.values().any(|s| s == sprite))
                    .collect();
                assert!(!found.is_empty(), "town {town}: {sprite} was not placed");
                assert!(
                    found.iter().all(|b| dry(b.x, b.y)),
                    "{sprite} stands in the sea"
                );
            }
        }
        let mut cells: Vec<_> = layout
            .buildings
            .iter()
            .map(|b| (b.x as i32, b.y as i32))
            .collect();
        let before = cells.len();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), before, "two buildings share a tile");
    }

    #[test]
    fn emitters_follow_the_island_when_it_is_expanded() {
        let layout = expand(serde_json::from_str(super::super::LAYOUT).unwrap());
        assert!(!layout.emitters.splash.is_empty() && !layout.emitters.ash.is_empty());
        let inside = |p: &[f32; 2]| {
            p[0] >= 0.0 && p[1] >= 0.0 && p[0] < SIZE[0] as f32 && p[1] < SIZE[1] as f32
        };
        assert!(layout.emitters.splash.iter().all(inside));
        assert!(layout.emitters.ash.iter().all(inside));
        // The ash falls around the volcano, wherever the expansion moved it.
        for p in &layout.emitters.ash {
            assert!(
                (p[0] - layout.volcano[0]).abs() < 6.0 && (p[1] - layout.volcano[1]).abs() < 6.0
            );
        }
    }
}

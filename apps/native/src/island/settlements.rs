use super::{Building, Layout, Prop};
use std::collections::BTreeMap;
use strata_sim::demo_world::TOWN_COUNT;

pub const SIZE: [usize; 2] = [80, 60];
pub const TOWNS: [[i32; 2]; TOWN_COUNT] = [[22, 42], [34, 49], [60, 39], [59, 20], [34, 31]];

pub const fn town_points() -> [(f32, f32); TOWN_COUNT] {
    let mut points = [(0.0, 0.0); TOWN_COUNT];
    let mut index = 0;
    while index < TOWN_COUNT {
        points[index] = (
            (TOWNS[index][0] as f32 + 0.5) / SIZE[0] as f32,
            (TOWNS[index][1] as f32 + 0.5) / SIZE[1] as f32,
        );
        index += 1;
    }
    points
}

pub struct Landmark {
    pub point: [i32; 2],
    sprite: Option<&'static str>,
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
        y as usize * SIZE[0] + x as usize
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
        for y in 1..SIZE[1] as i32 - 1 {
            for x in 1..SIZE[0] as i32 - 1 {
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
    assert_eq!([width * 2, depth * 2], SIZE);
    let mut terrain = Terrain {
        ids: &layout.tiles,
        cells: (0..SIZE[1])
            .flat_map(|y| {
                let old = &layout.cells;
                (0..SIZE[0]).map(move |x| old[(y / 2) * width + x / 2].clone())
            })
            .collect(),
        road: vec![false; SIZE[0] * SIZE[1]],
    };
    let meadow = terrain.tile("terrain_woodland_origins_meadow-a_base");
    let ash = terrain.tile("terrain_volcanic_origins_ash-a_base");
    let rock = terrain.tile("terrain_highland_origins_scree-a_base");
    let river = terrain.tile("water_riverine_origins_river-ns_base");
    let field = terrain.tile("terrain_farmland_village_fertile-a_base");
    let field_b = terrain.tile("terrain_farmland_village_fertile-b_base");
    for y in 0..SIZE[1] as i32 {
        for x in 0..SIZE[0] as i32 {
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
    terrain.path(&[[59, 20], [59, 35], [60, 35], [60, 39]]);
    terrain.path(&[[55, 42], [66, 42], [66, 46]]);
    terrain.path(&[[19, 46], [22, 46]]);
    terrain.path(&[[57, 16], [59, 16]]);
    terrain.draw_roads();

    let building = |[x, y]: [i32; 2], sprite: &str| Building {
        x: x as f32,
        y: y as f32,
        state: "intact".into(),
        sprites: BTreeMap::from([("intact".into(), sprite.into())]),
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
    layout.volcano = layout.volcano.map(|n| n * 2.0);
    for boat in &mut layout.boats {
        boat.a = boat.a.map(|n| n * 2.0);
        boat.b = boat.b.map(|n| n * 2.0);
    }
    layout.size = SIZE;
    layout.cells = terrain.cells;
    layout.buildings = buildings;
    layout
}

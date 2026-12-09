use super::{data, hex_distance, Terrain};
use crate::rng::RngStreams;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Freshwater {
    #[default]
    None,
    River,
    Lake,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WaterAccess {
    pub river: Option<u8>,
    pub lake: Option<u8>,
}

impl Terrain {
    /// Distances from a hex to reachable freshwater, through at most four hexes.
    pub fn water_access(&self, index: usize) -> Option<WaterAccess> {
        let mut access = WaterAccess::default();
        if self.tiles.get(index)?.is_sea() {
            return Some(access);
        }
        let mut seen = vec![index];
        let mut queue = VecDeque::from([(index, 0)]);
        while let Some((cell, distance)) = queue.pop_front() {
            match self.tiles[cell].freshwater {
                Freshwater::River => {
                    access.river.get_or_insert(distance);
                }
                Freshwater::Lake => {
                    access.lake.get_or_insert(distance);
                }
                Freshwater::None => {}
            }
            if distance == 4 || (access.river.is_some() && access.lake.is_some()) {
                continue;
            }
            for neighbor in self.neighbors(cell) {
                if !self.tiles[neighbor].is_sea() && !seen.contains(&neighbor) {
                    seen.push(neighbor);
                    queue.push_back((neighbor, distance + 1));
                }
            }
        }
        Some(access)
    }

    pub(super) fn neighbors(&self, index: usize) -> impl Iterator<Item = usize> {
        let (width, height) = (self.width, self.height);
        let (x, y) = (index % width, index / width);
        let side = if y % 2 == 0 { -1 } else { 1 };
        [(-1, 0), (1, 0), (0, -1), (0, 1), (side, -1), (side, 1)]
            .into_iter()
            .filter_map(move |(dx, dy)| {
                let (x, y) = (x.checked_add_signed(dx)?, y.checked_add_signed(dy)?);
                (x < width && y < height).then_some(y * width + x)
            })
    }

    pub(super) fn add_watersheds(&mut self, seed: u32) {
        let mut ocean = vec![false; self.tiles.len()];
        let mut pending = VecDeque::new();
        for (index, tile) in self.tiles.iter().enumerate() {
            let (x, y) = (index % self.width, index / self.width);
            if tile.is_sea() && (x == 0 || y == 0 || x + 1 == self.width || y + 1 == self.height) {
                ocean[index] = true;
                pending.push_back(index);
            }
        }
        while let Some(index) = pending.pop_front() {
            for neighbor in self.neighbors(index) {
                if self.tiles[neighbor].is_sea() && !ocean[neighbor] {
                    ocean[neighbor] = true;
                    pending.push_back(neighbor);
                }
            }
        }
        for (tile, ocean) in self.tiles.iter_mut().zip(ocean) {
            if tile.is_sea() && !ocean {
                tile.elevation = self.sea_level + 1;
                tile.freshwater = Freshwater::Lake;
            }
        }
        self.carve_lakes(seed);
        self.route_rivers();
        self.mark_freshwater_access();
    }

    fn carve_lakes(&mut self, seed: u32) {
        // The interior buffer keeps basins from cutting through an isthmus to the sea.
        let mut distance = vec![u8::MAX; self.tiles.len()];
        let mut pending = VecDeque::new();
        for (index, tile) in self.tiles.iter().enumerate() {
            if tile.biome == 0 {
                distance[index] = 0;
                pending.push_back(index);
            }
        }
        while let Some(index) = pending.pop_front() {
            if distance[index] >= 8 {
                continue;
            }
            for neighbor in self.neighbors(index) {
                if distance[neighbor] == u8::MAX {
                    distance[neighbor] = distance[index] + 1;
                    pending.push_back(neighbor);
                }
            }
        }
        let mut streams = RngStreams::new(seed.into()).expect("world seed");
        let rng = streams.stream("hydrology.basins").expect("basin stream");
        let count = 1 + rng.next_int(3).expect("basin count");
        let mut candidates: Vec<_> = distance
            .iter()
            .enumerate()
            .filter_map(|(index, &steps)| (steps >= 8).then_some(index))
            .collect();
        let mut lakes = Vec::new();
        while lakes.len() < count as usize && !candidates.is_empty() {
            let pick = rng
                .next_int(candidates.len() as u64)
                .expect("lake candidate");
            let center = candidates.swap_remove(pick as usize);
            if lakes
                .iter()
                .any(|&other| hex_distance(other, center, self.width) < 16)
            {
                continue;
            }
            lakes.push(center);
            let radius = 1 + rng.next_int(3).expect("lake radius") as i32;
            let surface = (0..self.tiles.len())
                .filter(|&index| hex_distance(center, index, self.width) == radius + 1)
                .map(|index| self.tiles[index].elevation)
                .min()
                .unwrap_or(self.sea_level + 2)
                .saturating_sub(1)
                .max(self.sea_level + 1);
            for (index, tile) in self.tiles.iter_mut().enumerate() {
                if hex_distance(center, index, self.width) <= radius {
                    tile.elevation = surface;
                    tile.biome = 0;
                    tile.fertility = 0;
                    tile.freshwater = Freshwater::Lake;
                }
            }
        }
    }

    fn route_rivers(&mut self) {
        let mut frontier = BinaryHeap::new();
        let mut outlet = vec![None; self.tiles.len()];
        let mut order = Vec::new();
        for (index, tile) in self.tiles.iter().enumerate() {
            if tile.is_sea() {
                outlet[index] = Some(index);
                frontier.push(Reverse((self.sea_level, index)));
            }
        }
        // Priority flood routes water around sinks via the lowest spill to the coast.
        while let Some(Reverse((height, index))) = frontier.pop() {
            order.push(index);
            for neighbor in self.neighbors(index) {
                if outlet[neighbor].is_none() {
                    outlet[neighbor] = Some(index);
                    frontier.push(Reverse((
                        height.max(self.tiles[neighbor].elevation),
                        neighbor,
                    )));
                }
            }
        }
        let mut runoff: Vec<u32> = self
            .tiles
            .iter()
            .map(|tile| {
                if tile.biome > 0 {
                    3 + u32::from(tile.rainfall) / 64
                } else {
                    0
                }
            })
            .collect();
        for index in order.into_iter().rev() {
            let to = outlet[index].expect("connected drainage grid");
            if to != index {
                runoff[to] += runoff[index];
            }
            if self.tiles[index].biome > 0 && runoff[index] >= 180 {
                self.tiles[index].freshwater = Freshwater::River;
            }
        }
    }

    fn mark_freshwater_access(&mut self) {
        let mut distance = vec![None; self.tiles.len()];
        let mut queue = VecDeque::new();
        for (index, tile) in self.tiles.iter().enumerate() {
            if tile.freshwater != Freshwater::None {
                distance[index] = Some(0);
                queue.push_back((index, 0));
            }
        }
        while let Some((index, steps)) = queue.pop_front() {
            if steps == 4 {
                continue;
            }
            for neighbor in self.neighbors(index) {
                if self.tiles[neighbor].biome > 0 && distance[neighbor].is_none() {
                    distance[neighbor] = Some(steps + 1);
                    queue.push_back((neighbor, steps + 1));
                }
            }
        }
        for (index, steps) in distance.into_iter().enumerate() {
            let tile = self.tiles[index];
            let fish = match tile.freshwater {
                Freshwater::River => 34,
                Freshwater::Lake => 68,
                Freshwater::None
                    if tile.is_sea()
                        && self
                            .neighbors(index)
                            .any(|neighbor| self.tiles[neighbor].biome > 0) =>
                {
                    48
                }
                Freshwater::None => 0,
            };
            self.tiles[index].fish = fish;
            self.tiles[index].freshwater_distance = steps;
        }
    }

    pub(super) fn add_town_fisheries(&mut self) {
        let radius = data().0.map.towns.radius;
        for (index, tile) in self.tiles.iter().enumerate() {
            if tile.fish == 0 || tile.town > 0 {
                continue;
            }
            let owner = self
                .neighbors(index)
                .filter_map(|neighbor| self.tiles[neighbor].town.checked_sub(1).map(usize::from))
                .map(|town| (hex_distance(index, self.towns[town].tile, self.width), town))
                .filter(|(distance, _)| *distance <= radius)
                .min();
            if let Some((_, town)) = owner {
                self.towns[town].yields.fish += u32::from(tile.fish);
            }
        }
    }
}

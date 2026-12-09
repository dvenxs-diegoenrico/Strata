use macroquad::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use strata_sim::calendar::HOURS_PER_MONTH;
use strata_sim::demo_world::{LifeAction, World, TOWN_COUNT};

const ATLAS: &[u8] = include_bytes!("../../../assets/packed/sprites.png");
pub(crate) const SCREE: &str = "terrain_highland_origins_scree-a_base";
const LAYOUT: &str = include_str!("../../../assets/packed/island_layout.json");
const MANIFEST: &str = include_str!("../../../assets/packed/manifest.json");
const WALK: [[(u16, u16); 4]; 4] = [
    [(360, 144), (24, 168), (0, 168), (48, 168)],
    [(264, 168), (312, 168), (288, 168), (336, 168)],
    [(72, 216), (120, 216), (96, 216), (144, 216)],
    [(360, 216), (24, 240), (0, 240), (48, 240)],
];
const IDLE: [(u16, u16); 4] = [(240, 120), (264, 120), (312, 120), (336, 120)];
const SLEEP: [(u16, u16); 4] = [(72, 168), (360, 168), (168, 216), (72, 240)];
const CARRY: [(u16, u16); 4] = [(144, 168), (48, 192), (240, 216), (144, 240)];
const TIRED: [(u16, u16); 4] = [(240, 168), (144, 192), (336, 216), (240, 240)];
const PER_TOWN: usize = 32;
mod civic;
pub mod settlements;

#[derive(Deserialize)]
pub(crate) struct Layout {
    pub size: [usize; 2],
    pub tiles: Vec<String>,
    pub cells: Vec<(usize, usize, usize, usize, usize, String)>,
    pub props: Vec<Prop>,
    pub buildings: Vec<Building>,
    pub boats: Vec<Boat>,
    pub volcano: [f32; 2],
    #[serde(default)]
    pub emitters: Emitters,
}

/// Where the layout asks for splash and ash flipbooks (tile coordinates).
#[derive(Deserialize, Default)]
pub(crate) struct Emitters {
    #[serde(default)]
    pub splash: Vec<[f32; 2]>,
    #[serde(default)]
    pub ash: Vec<[f32; 2]>,
}

impl Layout {
    pub fn crop(&self, index: usize) -> Option<[usize; 2]> {
        let cell = &self.cells[index];
        let tile = &self.tiles[cell.0];
        // Keep the authored joins continuous across the four smaller tiles.
        if !cell.5.is_empty()
            && [
                "shallow",
                "beach",
                "grass-sand",
                "grass-forest",
                "grass-rock",
                "lava-edge",
                "river-",
            ]
            .iter()
            .any(|part| tile.contains(part))
        {
            Some([index % self.size[0] % 2, index / self.size[0] % 2])
        } else {
            None
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct Prop {
    pub x: f32,
    pub y: f32,
    pub s: f32,
    pub sprite: String,
}

#[derive(Deserialize)]
pub(crate) struct Building {
    pub x: f32,
    pub y: f32,
    pub state: String,
    pub sprites: BTreeMap<String, String>,
    #[serde(default)]
    pub chimney: bool,
}

#[derive(Deserialize)]
pub(crate) struct Boat {
    a: [f32; 2],
    b: [f32; 2],
    speed: f32,
    phase: f32,
}

impl Boat {
    pub fn position(&self, time: f32) -> (Vec2, bool) {
        let phase = (time * self.speed * 0.04 + self.phase).fract();
        let u = (1.0 - (phase * 2.0 - 1.0).abs()).clamp(0.0, 1.0);
        (Vec2::from(self.a).lerp(Vec2::from(self.b), u), phase > 0.5)
    }
}

#[derive(Deserialize)]
struct Manifest {
    assets: Vec<Asset>,
    animations: Vec<Animation>,
}

#[derive(Deserialize)]
struct Asset {
    id: String,
    sheet: String,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Deserialize)]
struct Animation {
    name: String,
    frames: Vec<String>,
    drive: String,
}

pub struct Island {
    atlas: Texture2D,
    scree: Image,
    layout: Layout,
    sources: BTreeMap<String, Rect>,
    cycles: BTreeMap<String, Vec<String>>,
    water_frames: [Vec<Mesh>; 4],
    props: Mesh,
    map: Rect,
    tile_size: Vec2,
    fields: Vec<(Vec2, usize)>,
    dry_ground: Vec<(Vec2, usize, Color)>,
}

impl Island {
    pub fn new(map: Rect) -> Self {
        let layout = Self::authored_layout();
        let manifest: Manifest = serde_json::from_str(MANIFEST).expect("valid Strata art manifest");
        let pixels = Image::from_file_with_format(ATLAS, Some(ImageFormat::Png))
            .expect("valid Strata sprite atlas");
        let atlas = Texture2D::from_image(&pixels);
        atlas.set_filter(FilterMode::Nearest);
        let sources: BTreeMap<_, _> = manifest
            .assets
            .into_iter()
            .filter(|asset| asset.sheet == "sprites.png")
            .map(|asset| (asset.id, Rect::new(asset.x, asset.y, asset.w, asset.h)))
            .collect();
        let scree = pixels.sub_image(sources[SCREE]);
        let cycles: BTreeMap<_, _> = manifest
            .animations
            .into_iter()
            .filter(|cycle| cycle.drive == "time" && !cycle.frames.is_empty())
            .map(|cycle| (cycle.name, cycle.frames))
            .collect();
        let origin = vec2(map.x, map.y);
        let tile_size = vec2(map.w / layout.size[0] as f32, map.h / layout.size[1] as f32);
        let water_frames = std::array::from_fn(|frame| {
            let mut mesh = blank(&atlas);
            let mut chunks = Vec::new();
            let east_west = super::EAST_WEST_TILES;
            let north_south = super::NORTH_SOUTH_TILES;
            let width = layout.size[0] as i32;
            let height = layout.size[1] as i32;
            for y in -north_south..height + north_south {
                for x in -east_west..width + east_west {
                    if (0..width).contains(&x) && (0..height).contains(&y) {
                        continue;
                    }
                    if mesh.vertices.len() >= 4_000 {
                        chunks.push(std::mem::replace(&mut mesh, blank(&atlas)));
                    }
                    let id = OPEN_SEA;
                    let frame_id = cycles
                        .get(id)
                        .map_or(id, |cycle| &cycle[frame % cycle.len()]);
                    let pos = origin + vec2(x as f32, y as f32) * tile_size;
                    quad(
                        &mut mesh,
                        &atlas,
                        Rect::new(pos.x, pos.y, tile_size.x, tile_size.y),
                        sources[frame_id],
                        [0, 1, 2, 3],
                    );
                }
            }
            for (index, &(tile, tl, tr, br, bl, _)) in layout.cells.iter().enumerate() {
                if mesh.vertices.len() >= 4_000 {
                    chunks.push(std::mem::replace(&mut mesh, blank(&atlas)));
                }
                let id = &layout.tiles[tile];
                let frame_id = cycles
                    .get(id)
                    .map_or(id, |cycle| &cycle[frame % cycle.len()]);
                let source = sources[frame_id];
                let grid = vec2(
                    (index % layout.size[0]) as f32,
                    (index / layout.size[0]) as f32,
                );
                let pos = origin + grid * tile_size;
                quad_uv(
                    &mut mesh,
                    &atlas,
                    Rect::new(pos.x, pos.y, tile_size.x, tile_size.y),
                    texture_uv(source, [tl, tr, br, bl], layout.crop(index)),
                );
            }
            chunks.push(mesh);
            chunks
        });

        let mut props = blank(&atlas);
        let mut objects: Vec<_> = layout
            .props
            .iter()
            .map(|prop| (prop.x, prop.y, prop.s, prop.sprite.as_str()))
            .collect();
        objects.extend(layout.buildings.iter().map(|house| {
            (
                house.x + 0.5,
                house.y + 0.5,
                1.0,
                house.sprites[&house.state].as_str(),
            )
        }));
        objects.sort_by(|left, right| left.1.total_cmp(&right.1));
        for (x, y, scale, id) in objects {
            if let Some(&source) = sources.get(id) {
                let center = origin + vec2(x, y) * tile_size;
                let size = tile_size * scale;
                quad(
                    &mut props,
                    &atlas,
                    Rect::new(
                        center.x - size.x / 2.0,
                        center.y - size.y / 2.0,
                        size.x,
                        size.y,
                    ),
                    source,
                    [0, 1, 2, 3],
                );
            }
        }
        let towns = super::TOWN_POINTS
            .map(|(x, y)| vec2(x * layout.size[0] as f32, y * layout.size[1] as f32));
        let mut fields = Vec::new();
        let mut dry_ground = Vec::new();
        for (index, cell) in layout.cells.iter().enumerate() {
            let local = vec2(
                (index % layout.size[0]) as f32,
                (index / layout.size[0]) as f32,
            );
            let sprite = &layout.tiles[cell.0];
            let pos = origin + local * tile_size;
            let center = local + Vec2::splat(0.5);
            if sprite.contains("village_fertile") {
                fields.push((pos, super::weather_fx::nearest(center, &towns).0));
            }
            if let Some((town, color)) = super::weather_fx::dry_ground(sprite, center, &towns) {
                dry_ground.push((pos, town, color));
            }
        }
        Self {
            atlas,
            scree,
            layout,
            sources,
            cycles,
            water_frames,
            props,
            map,
            tile_size,
            fields,
            dry_ground,
        }
    }

    pub fn draw(&self, time: f32) {
        for mesh in &self.water_frames[(time * 3.0) as usize % 4] {
            draw_mesh(mesh);
        }
        draw_mesh(&self.props);
        for boat in &self.layout.boats {
            let (xy, flip) = boat.position(time);
            let center = vec2(self.map.x, self.map.y) + xy * self.tile_size;
            if self.map.contains(center) {
                self.sprite(center, Rect::new(24.0, 72.0, 24.0, 24.0), 24.0, flip);
            }
        }
    }

    pub fn draw_season(&self, world: &World, time: f32) {
        let (overlay, field_color) = Season::at(world.calendar().month).colors();
        draw_rectangle(self.map.x, self.map.y, self.map.w, self.map.h, overlay);
        for &(field, town) in &self.fields {
            draw_rectangle(
                field.x,
                field.y,
                self.tile_size.x,
                self.tile_size.y,
                if world.towns()[town].drought() {
                    color_u8!(191, 105, 52, 143)
                } else {
                    field_color
                },
            );
        }
        for &(pos, town, color) in &self.dry_ground {
            if world.towns()[town].drought() {
                draw_rectangle(pos.x, pos.y, self.tile_size.x, self.tile_size.y, color);
                if (pos.x + pos.y * 3.7).rem_euclid(7.0) < 2.0 {
                    let crack = color_u8!(96, 59, 35, 135);
                    let step = self.tile_size * 0.18;
                    for (x, y) in [(1.0, 1.0), (2.0, 2.0), (2.0, 3.0), (3.0, 4.0), (4.0, 3.0)] {
                        draw_rectangle(
                            pos.x + x * step.x,
                            pos.y + y * step.y,
                            step.x,
                            step.y,
                            crack,
                        );
                    }
                }
            }
        }
        // Wet years show local rain streaks.
        for (index, town) in world.towns().iter().enumerate() {
            let (x, y) = super::TOWN_POINTS[index];
            let center = vec2(
                self.map.x + x * self.map.w,
                self.map.y + y * self.map.h + 23.0,
            );
            if !town.drought() && town.weather >= 117 {
                rain_at(center, time);
            }
        }
    }

    pub fn draw_walkers(
        &self,
        walkers: &[Walker],
        time: f32,
        cursor: Vec2,
        selected: Option<usize>,
    ) {
        for walker in walkers {
            let active = selected == Some(walker.id);
            if active || walker.hitbox().contains(cursor) {
                draw_ellipse_lines(
                    walker.pos.x,
                    walker.pos.y + 7.0,
                    10.0,
                    4.0,
                    2.0,
                    0.0,
                    super::GOLD,
                );
            }
            self.sprite(walker.pos, walker.frame(time), walker.size, walker.west);
        }
    }

    pub fn atlas(&self) -> &Texture2D {
        &self.atlas
    }

    pub fn scree(&self) -> &Image {
        &self.scree
    }

    pub fn draw_cargo_boat(&self, center: Vec2, size: f32, flip: bool) {
        self.sprite(
            center,
            self.frame("prop_coastal_village_boat-a_base", 0),
            size,
            flip,
        );
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub(crate) fn authored_layout() -> Layout {
        settlements::expand(serde_json::from_str(LAYOUT).expect("valid Strata island layout"))
    }

    pub fn frame(&self, id: &str, frame: usize) -> Rect {
        let id = self
            .cycles
            .get(id)
            .map_or(id, |cycle| &cycle[frame % cycle.len()]);
        self.sources[id]
    }

    pub(crate) fn sprite(&self, center: Vec2, source: Rect, size: f32, flip_x: bool) {
        draw_texture_ex(
            &self.atlas,
            center.x - size / 2.0,
            center.y - size / 2.0,
            WHITE,
            DrawTextureParams {
                source: Some(source),
                dest_size: Some(vec2(size, size)),
                flip_x,
                ..Default::default()
            },
        );
    }
}

pub struct Walker {
    pub id: usize,
    pub town: usize,
    pub pos: Vec2,
    pub activity: Activity,
    pub size: f32,
    skin: usize,
    pub west: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    Spring,
    Summer,
    Harvest,
    Winter,
}

impl Season {
    pub(crate) fn colors(self) -> (Color, Color) {
        match self {
            Self::Spring => (color_u8!(117, 157, 119, 10), color_u8!(126, 172, 78, 77)),
            Self::Summer => (color_u8!(241, 192, 101, 22), color_u8!(153, 179, 88, 90)),
            Self::Harvest => (color_u8!(196, 132, 73, 34), color_u8!(246, 174, 80, 104)),
            Self::Winter => (color_u8!(91, 128, 160, 47), color_u8!(125, 133, 139, 93)),
        }
    }

    pub fn at(month: u32) -> Self {
        match month {
            0..=2 => Self::Spring,
            3..=5 => Self::Summer,
            6..=8 => Self::Harvest,
            _ => Self::Winter,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Spring => "Primavera",
            Self::Summer => "Verano",
            Self::Harvest => "Cosecha",
            Self::Winter => "Invierno",
        }
    }
}

pub(crate) fn rain_at(center: Vec2, time: f32) {
    for n in 0..11 {
        let dx = (n as f32 * 31.0 + time * 31.0).rem_euclid(105.0) - 52.0;
        let dy = (n as f32 * 19.0 + time * 41.0).rem_euclid(46.0) - 23.0;
        draw_line(
            center.x + dx,
            center.y + dy,
            center.x + dx - 2.0,
            center.y + dy + 6.0,
            1.0,
            color_u8!(166, 211, 225, 135),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Activity {
    Walking,
    Harvest,
    Rest,
    Rations,
    CarryRations,
    Home,
    Social,
    Study,
    Play,
}

impl Activity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Walking => "Jornada de trabajo",
            Self::Harvest => "En la cosecha",
            Self::Rest => "Descansando",
            Self::Rations => "Con raciones escasas",
            Self::CarryRations => "Recogió grano del reparto",
            Self::Home => "En el vecindario",
            Self::Social => "Con otros vecinos",
            Self::Study => "Estudiando",
            Self::Play => "Jugando",
        }
    }
}

impl Walker {
    pub fn frame(&self, time: f32) -> Rect {
        let phase = ((time * 7.0) as usize + self.id) % 4;
        let (u, v) = match self.activity {
            Activity::Walking | Activity::Social | Activity::Play => WALK[self.skin][phase],
            Activity::Harvest if phase % 2 == 0 => CARRY[self.skin],
            Activity::Harvest => WALK[self.skin][phase],
            Activity::Rest => SLEEP[self.skin],
            Activity::Rations => TIRED[self.skin],
            Activity::CarryRations => CARRY[self.skin],
            Activity::Home | Activity::Study => IDLE[self.skin],
        };
        Rect::new(f32::from(u), f32::from(v), 24.0, 24.0)
    }

    pub fn hitbox(&self) -> Rect {
        let half = (self.size * 0.43).clamp(6.0, 12.0);
        Rect::new(self.pos.x - half, self.pos.y - half, half * 2.0, half * 2.0)
    }
}

#[derive(Default)]
pub struct Cast {
    residents: [[Option<usize>; PER_TOWN]; TOWN_COUNT],
    census: Option<(u32, u32, u32)>,
}

impl Cast {
    pub fn invalidate(&mut self) {
        self.census = None;
    }

    pub fn walkers(
        &mut self,
        world: &World,
        map: Rect,
        pins: [(f32, f32); TOWN_COUNT],
        time: f32,
        followed: Option<usize>,
    ) -> Vec<Walker> {
        self.walkers_at(world, map, pins, time, followed, 1.0)
    }

    pub fn walkers_at(
        &mut self,
        world: &World,
        map: Rect,
        pins: [(f32, f32); TOWN_COUNT],
        time: f32,
        followed: Option<usize>,
        zoom: f32,
    ) -> Vec<Walker> {
        let census = (
            world.births(),
            world.deaths(),
            world
                .campaign()
                .map_or(0, |campaign| campaign.relocations()),
        );
        if self.census != Some(census) {
            for (town, cast) in self.residents.iter_mut().enumerate() {
                *cast = [None; PER_TOWN];
                for (slot, id) in cast.iter_mut().zip(world.residents(town)) {
                    *slot = Some(id);
                }
            }
            self.census = Some(census);
        }
        let detail = if zoom >= 4.0 {
            32
        } else if zoom >= 2.7 {
            20
        } else if zoom >= 1.7 {
            10
        } else {
            2
        };
        let mut walkers = Vec::with_capacity(detail * TOWN_COUNT);
        let recent = world
            .life_orders()
            .iter()
            .rev()
            .take_while(|order| order.tick + HOURS_PER_MONTH >= world.tick())
            .find(|order| order.tick + HOURS_PER_MONTH == world.tick());
        for (town, residents) in self.residents.iter().enumerate() {
            let (x, y) = pins[town];
            let pin = vec2(map.x + map.w * x, map.y + map.h * y);
            let population = world.towns()[town].population as usize;
            let allowance = if detail > 2 {
                detail.min((population / 8).max(2))
            } else {
                detail
            };
            let mut visible = *residents;
            let visible = &mut visible[..allowance];
            if let Some(id) = followed.filter(|&id| {
                !visible.contains(&Some(id))
                    && world.person(id).town == town
                    && world.person(id).died.is_none()
            }) {
                visible[allowance - 1] = Some(id);
            }
            for (slot, &id) in visible.iter().enumerate() {
                let Some(id) = id else { continue };
                let phase =
                    time * (0.8 + 0.1 * (slot % 5) as f32) + town as f32 * 1.67 + slot as f32 * 1.1;
                let person = world.person(id);
                let age = person.age(world.month());
                let action = recent
                    .filter(|order| order.person == id)
                    .map(|order| order.action);
                let activity =
                    if let Some(life) = world.campaign().and_then(|campaign| campaign.life(id)) {
                        use strata_sim::campaign::Activity as Act;
                        if life.received_ration {
                            Activity::CarryRations
                        } else if life.hunger >= 40 {
                            Activity::Rations
                        } else if life.condition.is_some() || life.activity == Act::Rest {
                            Activity::Rest
                        } else {
                            match life.activity {
                                Act::Work | Act::Thrift => Activity::Harvest,
                                Act::Socialize | Act::Help | Act::Quarrel => Activity::Social,
                                Act::Study | Act::Learn => Activity::Study,
                                Act::Play => Activity::Play,
                                Act::Spend | Act::Loaf | Act::Chore => Activity::Walking,
                                Act::Pray | Act::Rest => Activity::Home,
                            }
                        }
                    } else {
                        match action {
                            Some(LifeAction::Rest) => Activity::Rest,
                            Some(LifeAction::Help) => Activity::Harvest,
                            None if world.towns()[town].shortage >= 15 => Activity::Rations,
                            None if (16..70).contains(&age)
                                && matches!(world.calendar().month, 6..=8) =>
                            {
                                Activity::Harvest
                            }
                            None if (16..70).contains(&age) => Activity::Walking,
                            None => Activity::Home,
                        }
                    };
                let moving = matches!(
                    activity,
                    Activity::Walking
                        | Activity::Harvest
                        | Activity::Social
                        | Activity::Play
                        | Activity::CarryRations
                );
                let (swing, bob) = if moving {
                    (
                        phase.sin() * if slot < 2 { 13.0 } else { 5.0 },
                        phase.cos() * 4.0,
                    )
                } else {
                    (0.0, 0.0)
                };
                let offset = if slot < 2 {
                    vec2((slot as f32 - 0.5) * 41.0, 24.0)
                } else {
                    let local = slot - 2;
                    vec2(
                        ((local % 6) as f32 - 2.5) * 19.0,
                        (local / 6) as f32 * 17.0 - 23.0,
                    )
                };
                let destination = if world.campaign().is_some() {
                    match activity {
                        Activity::Harvest => vec2(-9.0, 19.0),
                        Activity::Social => vec2(11.0, 3.0),
                        Activity::Study => vec2(18.0, -4.0),
                        Activity::Rations => vec2(-8.0, 0.0),
                        Activity::CarryRations => vec2(-14.0, 9.0),
                        _ => Vec2::ZERO,
                    }
                } else {
                    Vec2::ZERO
                };
                walkers.push(Walker {
                    id,
                    town,
                    pos: pin + (offset + destination + vec2(swing, bob)) * 0.48,
                    skin: usize::from(!person.female) + 2 * (id % 2),
                    west: moving && phase.cos() < 0.0,
                    size: (if age < 13 && activity != Activity::Rest {
                        22.0
                    } else {
                        28.0
                    }) * 0.52
                        * (2.7 / zoom).min(1.0),
                    activity,
                });
            }
        }
        walkers.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
        walkers
    }
}

pub(crate) fn blank(atlas: &Texture2D) -> Mesh {
    Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: Some(atlas.clone()),
    }
}

pub(crate) const OPEN_SEA: &str = "water_coastal_origins_deep-a_base";

pub(crate) fn quad(
    mesh: &mut Mesh,
    atlas: &Texture2D,
    dest: Rect,
    source: Rect,
    transform: [usize; 4],
) {
    quad_uv(mesh, atlas, dest, texture_uv(source, transform, None));
}

fn quad_uv(mesh: &mut Mesh, atlas: &Texture2D, dest: Rect, source: [Vec2; 4]) {
    let base = mesh.vertices.len() as u16;
    let dst = corners(dest);
    for (position, sample) in dst.into_iter().zip(source) {
        mesh.vertices.push(Vertex::new(
            position.0,
            position.1,
            0.0,
            sample.x / atlas.width(),
            sample.y / atlas.height(),
            WHITE,
        ));
    }
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub(crate) fn texture_uv(source: Rect, order: [usize; 4], crop: Option<[usize; 2]>) -> [Vec2; 4] {
    // Inset half a texel to avoid sampling the next tile at the atlas boundary.
    let full = corners(Rect::new(
        source.x + 0.5,
        source.y + 0.5,
        source.w - 1.0,
        source.h - 1.0,
    ));
    let [tl, tr, br, bl] = order.map(|index| Vec2::from(full[index]));
    if let Some([x, y]) = crop {
        let sub = |u: f32, v: f32| {
            let (u, v) = ((x as f32 + u) * 0.5, (y as f32 + v) * 0.5);
            tl.lerp(tr, u).lerp(bl.lerp(br, u), v)
        };
        [sub(0.0, 0.0), sub(1.0, 0.0), sub(1.0, 1.0), sub(0.0, 1.0)]
    } else {
        [tl, tr, br, bl]
    }
}

fn corners(r: Rect) -> [(f32, f32); 4] {
    [
        (r.x, r.y),
        (r.x + r.w, r.y),
        (r.x + r.w, r.y + r.h),
        (r.x, r.y + r.h),
    ]
}

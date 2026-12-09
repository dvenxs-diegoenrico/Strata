use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams, UniformDesc,
    UniformType,
};
use macroquad::prelude::*;

use super::daylight::{self, Light, Phase};
use super::{button, draw_followed_marker, label, sea_routes, Demo, BACK, MAP, TEXT, TOWN_POINTS};
use crate::island::{Island, Season, Walker};
use strata_sim::demo_world::World;
use strata_sim::terrain::Terrain;

mod atmosphere;
mod scene;
use atmosphere::Atmosphere;
use scene::{blank, corners, quad, uv, Scene};

pub const TOGGLE: Rect = Rect::new(195.0, 113.0, 116.0, 27.0);
pub const LIGHT: Rect = Rect::new(39.0, 699.0, 111.0, 29.0);
const FIELDS: Rect = Rect::new(159.0, 699.0, 111.0, 29.0);
const INTERIOR: Rect = Rect::new(279.0, 699.0, 111.0, 29.0);
pub const ROTATE: Rect = Rect::new(399.0, 699.0, 86.0, 29.0);
pub const TERRAIN: Rect = Rect::new(494.0, 699.0, 122.0, 29.0);
const CONTROLS: [Rect; 4] = [LIGHT, FIELDS, INTERIOR, ROTATE];
const OWNER: [Color; 5] = [
    color_u8!(196, 167, 90, 255),
    color_u8!(175, 183, 102, 255),
    color_u8!(121, 178, 189, 255),
    color_u8!(193, 151, 119, 255),
    color_u8!(187, 124, 113, 255),
];
const WATER: Color = color_u8!(47, 74, 92, 255);
const OPENING_ANGLE: f32 = -0.63;
const OPENING_SPAN: f32 = 88.0;

pub enum Pick {
    None,
    Town(usize),
    Place(usize),
    Resident { id: usize, town: usize },
}

struct ResidentMarker {
    id: usize,
    town: usize,
    rect: Rect,
}

struct Drag {
    start: Vec2,
    focus: Vec3,
    moved: bool,
}

pub struct Relief {
    angle: f32,
    span: f32,
    focus: Vec3,
    /// `None` follows the day cycle; `Some` pins one phase.
    pinned: Option<Phase>,
    light: Light,
    fields: bool,
    interior: bool,
    generated: bool,
    terrain_locked: bool,
    seed_size: Vec2,
    illustrated_scene: Option<Scene>,
    generated_scene: Option<Scene>,
    pixels: Option<Material>,
    atmosphere: Option<Atmosphere>,
    anchors: Vec<Vec2>,
    places: Vec<Vec2>,
    residents: Vec<ResidentMarker>,
    drag: Option<Drag>,
    projection: Option<Mat4>,
    focus_pending: Option<usize>,
}

impl Relief {
    pub fn new(terrain: &Terrain, generated: bool) -> Self {
        let seed_size = vec2(terrain.width as f32, terrain.height as f32);
        Self {
            angle: OPENING_ANGLE,
            span: if generated {
                Self::world_span(seed_size)
            } else {
                OPENING_SPAN
            },
            focus: Vec3::ZERO,
            pinned: None,
            light: daylight::at(daylight::clock(0.0)),
            fields: false,
            interior: false,
            generated,
            terrain_locked: false,
            seed_size,
            illustrated_scene: None,
            generated_scene: None,
            pixels: None,
            atmosphere: None,
            anchors: Vec::new(),
            places: Vec::new(),
            residents: Vec::new(),
            drag: None,
            projection: None,
            focus_pending: None,
        }
    }

    pub fn seeded(terrain: &Terrain) -> Self {
        Self {
            terrain_locked: true,
            ..Self::new(terrain, true)
        }
    }

    fn over_control(&self, point: Vec2) -> bool {
        CONTROLS.iter().any(|rect| rect.contains(point))
            || (!self.terrain_locked && TERRAIN.contains(point))
    }

    fn world_span(size: Vec2) -> f32 {
        size.max_element() * 1.10
    }

    pub fn input(&mut self, cursor: Vec2, scale: f32) {
        if !MAP.contains(cursor) {
            return;
        }
        for (phase, key) in
            Phase::ALL
                .into_iter()
                .zip([KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4])
        {
            if is_key_pressed(key) {
                self.pinned = Some(phase);
            }
        }
        if is_key_pressed(KeyCode::F5) {
            self.pinned = None;
        }
        let (horizontal, vertical) = mouse_wheel();
        if vertical != 0.0 {
            self.zoom_by(vertical.signum());
        }
        self.rotate(horizontal * 0.12);
        let delta = -mouse_delta_position() * vec2(screen_width(), screen_height()) / (2.0 * scale);
        if is_mouse_button_down(MouseButton::Right) {
            self.rotate(delta.x * 0.006);
        }
    }

    pub fn begin_drag(&mut self, cursor: Vec2) -> bool {
        if self.over_control(cursor) {
            return false;
        }
        self.drag = Some(Drag {
            start: cursor,
            focus: self.focus,
            moved: false,
        });
        true
    }

    pub fn drag_to(&mut self, cursor: Vec2) {
        if let Some(drag) = &mut self.drag {
            let delta = cursor - drag.start;
            drag.moved |= delta.length_squared() >= 16.0;
            if drag.moved {
                let right = vec3(self.angle.cos(), 0.0, -self.angle.sin());
                let forward = vec3(self.angle.sin(), 0.0, self.angle.cos());
                let translation = -right * delta.x - forward * delta.y * std::f32::consts::SQRT_2;
                let limits = if self.generated {
                    vec3(self.seed_size.x * 0.5, 8.0, self.seed_size.y * 0.5)
                } else {
                    vec3(58.0, 8.0, 43.0)
                };
                self.focus = (drag.focus + translation * self.span / MAP.h).clamp(-limits, limits);
            }
        }
    }

    pub fn finish_drag(&mut self, cursor: Vec2) -> bool {
        self.drag_to(cursor);
        self.drag.take().is_some_and(|drag| !drag.moved) && MAP.contains(cursor)
    }

    /// Row of the palette LUT for the light of the last drawn frame.
    pub fn lut_row(&self) -> u32 {
        self.light.phase.lut_row()
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn pinch(&mut self, ratio: f32) {
        self.span = (self.span / ratio).clamp(8.0, self.opening_span() * 1.22);
    }

    pub fn zoom_by(&mut self, steps: f32) {
        self.pinch(1.20_f32.powf(steps));
    }

    pub fn zoom(&self) -> f32 {
        self.opening_span() / self.span
    }

    pub fn illustrated(&self) -> bool {
        !self.generated
    }

    fn opening_span(&self) -> f32 {
        if self.generated {
            Self::world_span(self.seed_size)
        } else {
            OPENING_SPAN
        }
    }

    pub fn reset(&mut self) {
        self.span = self.opening_span();
        self.focus = Vec3::ZERO;
        self.angle = OPENING_ANGLE;
        self.focus_pending = None;
    }

    pub fn focus_town(&mut self, town: usize) {
        if let Some(scene) = if self.generated {
            self.generated_scene.as_ref()
        } else {
            self.illustrated_scene.as_ref()
        } {
            self.focus = scene.point(scene.towns[town]) + Vec3::Y * 0.35;
            self.span = 14.0;
        } else {
            self.focus_pending = Some(town);
        }
    }

    pub fn refresh_terrain(&mut self) {
        self.generated_scene = None;
        self.projection = None;
    }

    pub fn pick_cell(&self, cursor: Vec2) -> Option<usize> {
        let scene = self.generated_scene.as_ref()?;
        let inverse = self.projection?.inverse();
        let unit = (cursor - MAP.point()) / MAP.size();
        let x = unit.x * 2.0 - 1.0;
        let y = 1.0 - unit.y * 2.0;
        let unproject = |z| inverse.project_point3(vec3(x, y, z));
        scene.pick_cell(unproject(-1.0), unproject(1.0))
    }

    pub fn cell_cursor(&self, tile: usize) -> Option<Vec2> {
        let scene = self.generated_scene.as_ref()?;
        let point = project(self.projection?, scene.point(scene.cell_center(tile)));
        (MAP.contains(point) && !self.over_control(point)).then_some(point)
    }

    pub fn focus_place(&mut self, index: usize) {
        let place = &super::places::ALL[index];
        if self.generated {
            self.focus_town(place.town);
        } else if let Some(scene) = &self.illustrated_scene {
            self.focus = scene.point(place.normalized() * scene.size) + Vec3::Y * 0.40;
            self.span = 14.0;
        }
    }

    fn rotate(&mut self, amount: f32) {
        self.angle = (self.angle + amount).rem_euclid(std::f32::consts::TAU);
    }

    pub fn click_control(&mut self, cursor: Vec2) -> bool {
        if LIGHT.contains(cursor) {
            self.pinned = match self.pinned {
                None => Some(Phase::Dawn),
                Some(Phase::Dawn) => Some(Phase::Noon),
                Some(Phase::Noon) => Some(Phase::Sunset),
                Some(Phase::Sunset) => Some(Phase::Night),
                Some(Phase::Night) => None,
            };
        } else if FIELDS.contains(cursor) {
            self.fields = !self.fields;
        } else if INTERIOR.contains(cursor) {
            self.interior = !self.interior;
        } else if ROTATE.contains(cursor) {
            self.rotate(std::f32::consts::FRAC_PI_4);
        } else if !self.terrain_locked && TERRAIN.contains(cursor) {
            self.generated = !self.generated;
            self.reset();
        } else {
            return false;
        }
        true
    }

    pub fn click(&mut self, cursor: Vec2) -> Pick {
        if self.click_control(cursor) {
            return Pick::None;
        }
        if let Some(index) = self.place_at(cursor) {
            return Pick::Place(index);
        } else if let Some(town) = self.anchors.iter().enumerate().find_map(|(town, &point)| {
            visible_pin(point)
                .filter(|rect| rect.contains(cursor))
                .map(|_| town)
        }) {
            return Pick::Town(town);
        } else if let Some(walker) = self.resident_at(cursor) {
            return Pick::Resident {
                id: walker.id,
                town: walker.town,
            };
        }
        Pick::None
    }

    pub fn draw(
        &mut self,
        target: &RenderTarget,
        island: &Island,
        walkers: &[Walker],
        demo: ReliefView<'_>,
    ) {
        let scene = if self.generated {
            self.generated_scene.get_or_insert_with(|| {
                let campaign = demo
                    .world
                    .campaign()
                    .expect("generated terrain requires a campaign");
                Scene::seeded(
                    island,
                    campaign.terrain(),
                    demo.world.seed(),
                    campaign.uses_archipelago(),
                    !demo
                        .planner
                        .is_some_and(super::settlement_ui::Planner::is_founding),
                )
            })
        } else {
            self.illustrated_scene
                .get_or_insert_with(|| Scene::illustrated(island))
        };
        if let Some(town) = self.focus_pending.take() {
            self.focus = scene.point(scene.towns[town]) + Vec3::Y * 0.35;
            self.span = 14.0;
        }
        let horizontal = vec3(self.angle.sin(), 0.0, self.angle.cos());
        let right = vec3(self.angle.cos(), 0.0, -self.angle.sin());
        let upright = (Vec3::Y - horizontal * 0.29).normalize();
        let distance = if self.generated {
            self.seed_size.max_element().max(80.0)
        } else {
            80.0
        };
        let camera = Camera3D {
            position: self.focus + (horizontal + Vec3::Y).normalize() * distance,
            target: self.focus,
            up: Vec3::Y,
            fovy: self.span,
            aspect: Some(MAP.w / MAP.h),
            projection: Projection::Orthographics,
            z_far: distance + self.seed_size.max_element().max(100.0),
            render_target: Some(target.clone()),
            ..Default::default()
        };
        let matrix = camera.matrix();
        self.projection = self.generated.then_some(matrix);
        let material = self.pixels.get_or_insert_with(pixel_material);
        self.light = self
            .pinned
            .map_or_else(|| daylight::at(daylight::clock(demo.time)), Light::fixed);
        let atmosphere = self.atmosphere.get_or_insert_with(Atmosphere::new);
        let season = atmosphere.tone(&demo);
        let tone = vec4(
            self.light.tone[0] * season[0],
            self.light.tone[1] * season[1],
            self.light.tone[2] * season[2],
            1.0,
        );
        material.set_uniform("SceneTone", tone);
        set_camera(&camera);
        clear_background(Color::new(
            WATER.r * tone.x,
            WATER.g * tone.y,
            WATER.b * tone.z,
            1.0,
        ));
        gl_use_material(material);
        let animation = (demo.time * 3.0) as usize % 4;
        for mesh in &scene.frame[animation] {
            draw_mesh(mesh);
        }
        if self.fields {
            draw_mesh(&scene.territories);
        }
        for (town, patch) in demo.world.towns().iter().zip(&scene.dry_ground) {
            if town.drought() {
                draw_mesh(patch);
            }
        }
        if let (Some(planner), Some(game)) = (demo.planner, demo.world.campaign()) {
            if self.generated {
                draw_planner(scene, planner, game);
            }
        }

        if Season::at(demo.world.calendar().month) == Season::Winter {
            draw_mesh(&scene.snow);
        }

        let atlas = island.atlas();
        let sun = atmosphere::sun(self.light.phase);
        let mut sprites = blank(Some(atlas));
        let mut shadows = blank(None);
        let mut furniture = blank(Some(atlas));
        let selected_site = scene.towns[demo.town];
        for prop in &scene.scenery {
            let p = scene.point(prop.local);
            if prop.building && self.interior && prop.local.distance(selected_site) < 4.25 {
                let floor = corners(vec2(p.x - 0.5, p.z - 0.5), p.y + 0.032);
                quad(
                    &mut furniture,
                    floor,
                    uv(atlas, Scene::floor_sprite(island), [0, 1, 2, 3]),
                    WHITE,
                );
                let crate_src = island.frame("prop_harbor_town_crate-a_intact", 0);
                card(
                    &mut sprites,
                    atlas,
                    crate_src,
                    p + vec3(-0.23, 0.04, 0.14),
                    right,
                    upright,
                    0.48,
                    false,
                );
                card(
                    &mut sprites,
                    atlas,
                    crate_src,
                    p + vec3(0.23, 0.04, -0.19),
                    right,
                    upright,
                    0.38,
                    true,
                );
                continue;
            }
            sun_shadow(
                &mut shadows,
                p,
                prop.size * 0.4,
                color_u8!(21, 27, 22, 93),
                sun,
            );
            card(
                &mut sprites,
                atlas,
                prop.source,
                p + Vec3::Y * 0.025,
                right,
                upright,
                prop.size,
                false,
            );
        }
        if let Some(game) = demo.world.campaign().filter(|_| self.generated) {
            for work in game.works() {
                let local = scene.cell_center(work.tile);
                let sprite =
                    super::settlement_ui::work_sprite(work.kind, game.day() >= work.ready_day);
                card(
                    &mut sprites,
                    atlas,
                    island.frame(sprite, 0),
                    scene.point(local) + Vec3::Y * 0.03,
                    right,
                    upright,
                    1.48,
                    false,
                );
            }
        }
        if scene.illustrated {
            let boat_sprite = island.frame("prop_coastal_village_boat-a_base", 0);
            let mut lanes = blank(None);
            if demo.show_routes {
                for from in 0..sea_routes::PORTS.len() {
                    for to in from + 1..sea_routes::PORTS.len() {
                        for point in sea_routes::dashes(from, to) {
                            let p = scene.point(point);
                            let square = corners(vec2(p.x, p.z) - Vec2::splat(0.5), 0.09);
                            let points = square.map(|corner| {
                                vec3(
                                    p.x + (corner.x - p.x) * 0.48,
                                    corner.y,
                                    p.z + (corner.z - p.z) * 0.48,
                                )
                            });
                            quad(&mut lanes, points, [Vec2::ZERO; 4], sea_routes::INK);
                        }
                    }
                }
            }
            for (start, end) in sea_routes::docks() {
                let a = scene.point(start);
                let b = scene.point(end);
                let z = a.z;
                let y = 0.34;
                quad(
                    &mut lanes,
                    [
                        vec3(a.x.min(b.x), y, z - 0.30),
                        vec3(a.x.max(b.x), y, z - 0.30),
                        vec3(a.x.max(b.x), y, z + 0.30),
                        vec3(a.x.min(b.x), y, z + 0.30),
                    ],
                    [Vec2::ZERO; 4],
                    color_u8!(160, 108, 61, 255),
                );
            }
            draw_mesh(&lanes);
            for boat in &island.layout().boats {
                let (point, west) = boat.position(demo.time);
                card(
                    &mut sprites,
                    atlas,
                    boat_sprite,
                    scene.point(point),
                    right,
                    upright,
                    1.52,
                    west,
                );
            }
            if let Some(campaign) = demo.world.campaign() {
                for cargo in campaign.sea_cargo() {
                    let (point, west) =
                        sea_routes::boat_position(cargo, campaign.day(), demo.partial_day);
                    let bob = (get_time() as f32 * 5.0).sin() * 0.055;
                    card(
                        &mut sprites,
                        atlas,
                        boat_sprite,
                        scene.point(point) + Vec3::Y * bob,
                        right,
                        upright,
                        2.2,
                        west,
                    );
                }
            }
        } else if let (Some(lanes), Some(campaign)) = (&scene.sea_lanes, demo.world.campaign()) {
            if demo.show_routes {
                let mut mesh = blank(None);
                for (from, row) in lanes.iter().enumerate() {
                    for lane in row.iter().skip(from + 1) {
                        for &point in lane {
                            let p = scene.point(point);
                            let points =
                                corners(vec2(p.x, p.z) - Vec2::splat(0.5), 0.09).map(|corner| {
                                    vec3(
                                        p.x + (corner.x - p.x) * 0.42,
                                        corner.y,
                                        p.z + (corner.z - p.z) * 0.42,
                                    )
                                });
                            quad(&mut mesh, points, [Vec2::ZERO; 4], sea_routes::INK);
                        }
                    }
                }
                draw_mesh(&mesh);
            }
            let boat = island.frame("prop_coastal_village_boat-a_base", 0);
            for cargo in campaign.sea_cargo() {
                use strata_sim::campaign::island_of;
                let lane = &lanes[island_of(cargo.from)][island_of(cargo.to)];
                if let Some((point, west)) =
                    sea_routes::voyage_position(lane, cargo, campaign.day(), demo.partial_day)
                {
                    card(
                        &mut sprites,
                        atlas,
                        boat,
                        scene.point(point) + Vec3::Y * 0.055,
                        right,
                        upright,
                        2.2,
                        west,
                    );
                }
            }
        }

        self.residents.clear();
        let mut hits = Vec::new();
        for walker in walkers {
            let delta = if let Some(map) = demo.seeded_map {
                (walker.pos - map.towns[walker.town]) / (map.grid.radius * 1.6)
            } else {
                let village = Vec2::from(TOWN_POINTS[walker.town]);
                let [width, depth] = crate::island::settlements::SIZE.map(|n| n as f32);
                ((walker.pos - MAP.point()) / MAP.size() - village) * vec2(width, depth)
            };
            let point = scene.walker_point(walker.town, delta);
            let base = scene.point(point) + Vec3::Y * 0.034;
            let size = 1.14 * (walker.size / 24.0).max(0.65);
            let active = demo.followed == Some(walker.id);
            if active {
                shadow(&mut shadows, base, 0.42, color_u8!(226, 177, 85, 190));
            } else {
                sun_shadow(&mut shadows, base, 0.26, color_u8!(21, 27, 22, 105), sun);
            }
            card(
                &mut sprites,
                atlas,
                walker.frame(demo.time),
                base,
                right,
                upright,
                size,
                walker.west,
            );

            let above = base + upright * size * 0.52;
            let p = project(matrix, above);
            let width = (MAP.h / self.span * size * 0.60).max(10.0);
            if MAP.contains(p) && !scene.hidden_by_ground(above, horizontal) {
                hits.push((
                    (camera.position - above).length_squared(),
                    ResidentMarker {
                        id: walker.id,
                        town: walker.town,
                        rect: Rect::new(p.x - width / 2.0, p.y - width * 0.58, width, width * 1.10),
                    },
                ));
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.residents
            .extend(hits.into_iter().map(|(_, marker)| marker));

        if self.light.glow > 0.02 {
            for &site in &scene.towns {
                lanterns(&mut shadows, scene.point(site), self.light.glow);
            }
        }
        draw_mesh(&furniture);
        draw_mesh(&shadows);
        draw_mesh(&sprites);
        atmosphere.draw(scene, island, &demo, right, upright);
        gl_use_default_material();
        self.anchors = scene
            .towns
            .iter()
            .map(|&pos| project(matrix, scene.point(pos) + Vec3::Y * 1.45))
            .collect();
        self.places.clear();
        if scene.illustrated {
            self.places.extend(super::places::ALL.iter().map(|place| {
                let p = scene.point(place.normalized() * scene.size);
                project(matrix, p + Vec3::Y * 1.40)
            }));
        }
    }

    fn resident_at(&self, cursor: Vec2) -> Option<&ResidentMarker> {
        self.residents
            .iter()
            .find(|marker| marker.rect.contains(cursor))
    }

    pub fn resident_target(&self) -> Option<(Vec2, usize)> {
        self.residents.iter().find_map(|marker| {
            let point = marker.rect.center();
            let label = self
                .anchors
                .iter()
                .any(|&p| visible_pin(p).is_some_and(|pin| pin.contains(point)));
            (!label
                && self.place_at(point).is_none()
                && !self.over_control(point)
                && self
                    .resident_at(point)
                    .is_some_and(|hit| hit.id == marker.id))
            .then_some((point, marker.id))
        })
    }

    pub fn anchor(&self, town: usize) -> Option<Vec2> {
        self.anchors.get(town).map(|&point| point + vec2(0.0, 15.0))
    }

    pub fn overlay(&self, demo: &Demo, cursor: Vec2) {
        let found = !demo
            .planner
            .as_ref()
            .is_some_and(super::settlement_ui::Planner::is_founding);
        for (town, &point) in self.anchors.iter().enumerate() {
            if town == 0 && !found {
                continue;
            }
            if let Some(rect) = visible_pin(point) {
                button(super::TOWN_NAMES[town], rect, cursor, demo.town == town);
                if demo.planner.is_none() {
                    super::weather_fx::town_badge(demo, town, rect, cursor);
                }
            }
        }
        self.draw_controls(demo.world.seed(), cursor);
        if demo.planner.is_some() {
            return;
        }
        if let Some(marker) = self
            .residents
            .iter()
            .find(|resident| self.zoom() >= 1.5 && Some(resident.id) == demo.followed)
        {
            let p = vec2(marker.rect.center().x, marker.rect.y - 7.0);
            draw_followed_marker(demo, marker.id, p);
        }
        if self.zoom() >= 2.3 {
            for (index, &point) in self.places.iter().enumerate() {
                if MAP.contains(point) && !self.over_control(point) {
                    super::places::draw_relief_marker(
                        index,
                        point,
                        demo.place == Some(index),
                        cursor,
                    );
                }
            }
        }
        if MAP.contains(cursor)
            && self.place_at(cursor).is_none()
            && !self.over_control(cursor)
            && !self
                .anchors
                .iter()
                .any(|&point| visible_pin(point).is_some_and(|rect| rect.contains(cursor)))
        {
            if let Some(marker) = self.resident_at(cursor) {
                let x = cursor.x.min(MAP.x + MAP.w - 155.0);
                let y = (cursor.y - 30.0).max(MAP.y + 4.0);
                draw_rectangle(x, y, 150.0, 27.0, BACK);
                label(
                    &demo.world.person(marker.id).name(marker.id),
                    x + 7.0,
                    y + 19.0,
                    16.0,
                    TEXT,
                );
            }
        }
        if let Some(burst) = &demo.burst {
            if let Some(&anchor) = self.anchors.get(burst.town) {
                if MAP.contains(anchor) {
                    super::blessings::draw_at(burst, anchor + vec2(0.0, 21.0));
                }
            }
        }
    }

    fn draw_controls(&self, seed: u32, cursor: Vec2) {
        button(
            self.pinned.map_or("Ciclo", Phase::name),
            LIGHT,
            cursor,
            false,
        );
        button("Territorios", FIELDS, cursor, self.fields);
        button("Interiores", INTERIOR, cursor, self.interior);
        button("Girar", ROTATE, cursor, false);
        if !self.terrain_locked {
            button(
                if self.generated {
                    "Por semilla"
                } else {
                    "Ilustrado"
                },
                TERRAIN,
                cursor,
                self.generated,
            );
        }
        label(
            &format!("Semilla {seed}"),
            MAP.x + 15.0,
            MAP.y + MAP.h - 72.0,
            16.0,
            TEXT,
        );
    }

    fn place_at(&self, cursor: Vec2) -> Option<usize> {
        (self.zoom() >= 2.3 && MAP.contains(cursor)).then_some(())?;
        self.places
            .iter()
            .position(|point| MAP.contains(*point) && point.distance(cursor) <= 10.0)
    }
}

pub struct ReliefView<'a> {
    pub world: &'a World,
    pub town: usize,
    pub followed: Option<usize>,
    pub time: f32,
    pub partial_day: f32,
    pub show_routes: bool,
    pub seeded_map: Option<&'a super::seeded_map::SeededMap>,
    pub planner: Option<&'a super::settlement_ui::Planner>,
}

fn draw_planner(
    scene: &Scene,
    planner: &super::settlement_ui::Planner,
    game: &strata_sim::campaign::Campaign,
) {
    let mut mesh = blank(None);
    let inset = |tile, amount: f32, lift| {
        let p = scene.point(scene.cell_center(tile));
        corners(vec2(p.x, p.z) - Vec2::splat(0.5), p.y + lift)
            .map(|corner| vec3(p.x, corner.y, p.z).lerp(corner, amount))
    };
    for tile in planner.available_tiles(game) {
        quad(
            &mut mesh,
            inset(tile, 0.92, 0.032),
            [Vec2::ZERO; 4],
            color_u8!(193, 232, 154, 126),
        );
        if mesh.vertices.len() >= 3_800 {
            draw_mesh(&mesh);
            mesh.vertices.clear();
            mesh.indices.clear();
        }
    }
    if let Some((tile, color)) = planner.selection(game) {
        let outer = inset(tile, 0.98, 0.048);
        let inner = inset(tile, 0.79, 0.048);
        for i in 0..4 {
            let next = (i + 1) % 4;
            quad(
                &mut mesh,
                [outer[i], outer[next], inner[next], inner[i]],
                [Vec2::ZERO; 4],
                color,
            );
        }
    }
    draw_mesh(&mesh);
}

fn pixel_material() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: "
                #version 100
                attribute vec3 position;
                attribute vec2 texcoord;
                attribute vec4 color0;
                uniform mat4 Model;
                uniform mat4 Projection;
                varying lowp vec4 color;
                varying mediump vec2 uv;
                void main() {
                    gl_Position = Projection * Model * vec4(position, 1.0);
                    uv = texcoord;
                    color = color0 / 255.0;
                }
            ",
            fragment: "
                #version 100
                precision mediump float;
                varying lowp vec4 color;
                varying mediump vec2 uv;
                uniform sampler2D Texture;
                uniform vec4 SceneTone;
                void main() {
                    vec4 texel = texture2D(Texture, uv);
                    if (texel.a < 0.5) discard;
                    gl_FragColor = texel * color * SceneTone;
                }
            ",
        },
        MaterialParams {
            uniforms: vec![UniformDesc::new("SceneTone", UniformType::Float4)],
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .expect("Strata pixel material")
}

fn project(matrix: Mat4, position: Vec3) -> Vec2 {
    let clip = matrix * position.extend(1.0);
    let ndc = clip.truncate() / clip.w;
    MAP.point() + vec2(0.5 + ndc.x * 0.5, 0.5 - ndc.y * 0.5) * MAP.size()
}

fn visible_pin(point: Vec2) -> Option<Rect> {
    let rect = Rect::new(point.x - 53.0, point.y - 22.0, 106.0, 23.0);
    (MAP.contains(rect.point()) && MAP.contains(rect.point() + rect.size())).then_some(rect)
}

/// A shadow stretched away from the sun: the ellipse is lengthened along the sun's direction
/// and pushed out with it, and its strength follows the light of the hour.
fn sun_shadow(mesh: &mut Mesh, p: Vec3, radius: f32, color: Color, sun: atmosphere::Sun) {
    let along = sun.direction;
    let center = p + vec3(along.x, 0.0, along.y) * radius * 0.45 * sun.length + Vec3::Y * 0.014;
    let color = Color {
        a: color.a * sun.strength,
        ..color
    };
    let index = mesh.vertices.len() as u16;
    mesh.vertices
        .push(Vertex::new(center.x, center.y, center.z, 0.0, 0.0, color));
    let across = vec2(-along.y, along.x);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let offset =
            along * (a.cos() * radius * sun.length.max(0.7)) + across * (a.sin() * radius * 0.77);
        mesh.vertices.push(Vertex::new(
            center.x + offset.x,
            center.y,
            center.z + offset.y,
            0.0,
            0.0,
            color,
        ));
        mesh.indices
            .extend([index, index + 1 + i, index + 1 + (i + 1) % 8]);
    }
}

fn shadow(mesh: &mut Mesh, p: Vec3, radius: f32, color: Color) {
    let center = p + vec3(0.09, 0.014, 0.09);
    let index = mesh.vertices.len() as u16;
    mesh.vertices
        .push(Vertex::new(center.x, center.y, center.z, 0.0, 0.0, color));
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        mesh.vertices.push(Vertex::new(
            center.x + a.cos() * radius,
            center.y,
            center.z + a.sin() * radius * 0.77,
            0.0,
            0.0,
            color,
        ));
        mesh.indices
            .extend([index, index + 1 + i, index + 1 + (i + 1) % 8]);
    }
}

fn card(
    mesh: &mut Mesh,
    atlas: &Texture2D,
    source: Rect,
    foot: Vec3,
    right: Vec3,
    up: Vec3,
    size: f32,
    flip: bool,
) {
    let half = right * size * 0.5;
    let bottom = foot - up * size * 0.06;
    let top = bottom + up * size;
    let order = if flip { [1, 0, 3, 2] } else { [0, 1, 2, 3] };
    quad(
        mesh,
        [top - half, top + half, bottom + half, bottom - half],
        uv(atlas, source, order),
        WHITE,
    );
}

/// Three lanterns around a town. Each is a warm pool of light on the ground and
/// a bright lamp head above it; both fade in with `glow` (0 by day, 1 at night).
fn lanterns(mesh: &mut Mesh, centre: Vec3, glow: f32) {
    for post in lantern_posts(centre) {
        shadow(mesh, post, 0.62, Color::new(0.96, 0.78, 0.40, 0.30 * glow));
        shadow(
            mesh,
            post + Vec3::Y * 0.42,
            0.07,
            Color::new(1.0, 0.90, 0.55, glow),
        );
    }
}

fn lantern_posts(centre: Vec3) -> [Vec3; 3] {
    std::array::from_fn(|k| {
        let angle = k as f32 * 2.094 + 0.5;
        centre + vec3(angle.cos() * 1.4, 0.0, angle.sin() * 1.4)
    })
}

#[cfg(test)]
mod lantern_tests {
    use super::*;

    #[test]
    fn three_distinct_posts_surround_the_town_at_equal_distance() {
        let centre = vec3(4.0, 0.5, -2.0);
        let posts = lantern_posts(centre);
        for (i, a) in posts.iter().enumerate() {
            assert!(((*a - centre).length() - 1.4).abs() < 1e-4);
            for b in &posts[i + 1..] {
                assert!((*a - *b).length() > 1.0);
            }
        }
    }

    #[test]
    fn lanterns_add_nothing_to_the_buffer_limits() {
        let mut mesh = blank(None);
        lanterns(&mut mesh, Vec3::ZERO, 1.0);
        // 3 posts x 2 discs x (1 centre + 8 rim) vertices, 8 triangles each.
        assert_eq!(mesh.vertices.len(), 54);
        assert_eq!(mesh.indices.len(), 144);
        assert!(mesh
            .indices
            .iter()
            .all(|&i| usize::from(i) < mesh.vertices.len()));
    }
}

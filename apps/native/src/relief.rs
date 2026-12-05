use macroquad::prelude::*;
use strata_sim::{demo_world::World, terrain::Terrain};

use super::{button, label, Demo, GOLD, MAP, MUTED};

pub const TOGGLE: Rect = Rect::new(195.0, 113.0, 112.0, 27.0);
const LIGHT: Rect = Rect::new(39.0, 699.0, 119.0, 29.0);
const FIELDS: Rect = Rect::new(167.0, 699.0, 111.0, 29.0);
const INTERIOR: Rect = Rect::new(287.0, 699.0, 111.0, 29.0);
const ROTATE: Rect = Rect::new(407.0, 699.0, 95.0, 29.0);
const LIGHT_NAMES: [&str; 4] = ["Amanecer", "Mediodía", "Ocaso", "Noche"];
const TINT: [Color; 4] = [
    color_u8!(232, 206, 171, 255),
    WHITE,
    color_u8!(228, 160, 114, 255),
    color_u8!(104, 145, 192, 255),
];
const OWNER: [Color; 5] = [
    color_u8!(196, 167, 90, 255),
    color_u8!(175, 183, 102, 255),
    color_u8!(121, 178, 189, 255),
    color_u8!(193, 151, 119, 255),
    color_u8!(187, 124, 113, 255),
];
const BIOME: [Color; 10] = [
    color_u8!(65, 101, 119, 255),
    color_u8!(130, 123, 117, 255),
    color_u8!(191, 210, 209, 255),
    color_u8!(155, 163, 141, 255),
    color_u8!(196, 169, 114, 255),
    color_u8!(155, 151, 107, 255),
    color_u8!(82, 113, 70, 255),
    color_u8!(105, 133, 92, 255),
    color_u8!(74, 111, 80, 255),
    color_u8!(126, 151, 101, 255),
];

pub struct Relief {
    camera_angle: f32,
    distance: f32,
    focus: Vec3,
    light: usize,
    fields: bool,
    interior: bool,
    regions: Vec<Mesh>,
    land: Vec<Mesh>,
    sites: Vec<Vec3>,
    anchors: Vec<Vec2>,
}

impl Relief {
    pub fn new(terrain: &Terrain) -> Self {
        Self {
            camera_angle: -0.7,
            distance: 63.0,
            focus: Vec3::ZERO,
            light: 1,
            fields: false,
            interior: false,
            regions: mesh(terrain, true),
            land: mesh(terrain, false),
            sites: terrain
                .towns
                .iter()
                .map(|town| {
                    let mut p = tile_pos(terrain, town.tile);
                    p.y += top(terrain, town.tile);
                    p
                })
                .collect(),
            anchors: Vec::new(),
        }
    }

    pub fn input(&mut self, cursor: Vec2, scale: f32) {
        if !MAP.contains(cursor) {
            return;
        }
        for (light, key) in [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4]
            .into_iter()
            .enumerate()
        {
            if is_key_pressed(key) {
                self.light = light;
            }
        }
        let (x, y) = mouse_wheel();
        self.distance = (self.distance - y * 5.0).clamp(16.0, 115.0);
        self.camera_angle += x * 0.12;
        let delta = -mouse_delta_position() * vec2(screen_width(), screen_height()) / (2.0 * scale);
        if is_mouse_button_down(MouseButton::Right) {
            self.camera_angle += delta.x * 0.003;
        } else if is_mouse_button_down(MouseButton::Middle) {
            let right = vec3(self.camera_angle.cos(), 0.0, -self.camera_angle.sin());
            let forward = vec3(self.camera_angle.sin(), 0.0, self.camera_angle.cos());
            self.focus += right * (delta.x * 0.012) + forward * (delta.y * 0.012);
            self.focus = self.focus.clamp(Vec3::splat(-28.0), Vec3::splat(28.0));
        }
    }

    pub fn pinch(&mut self, ratio: f32) {
        self.distance = (self.distance / ratio).clamp(16.0, 115.0);
    }

    pub fn click(&mut self, cursor: Vec2) -> Option<usize> {
        if LIGHT.contains(cursor) {
            self.light = (self.light + 1) % TINT.len();
        }
        if FIELDS.contains(cursor) {
            self.fields = !self.fields;
        }
        if INTERIOR.contains(cursor) {
            self.interior = !self.interior;
        }
        if ROTATE.contains(cursor) {
            self.camera_angle += std::f32::consts::FRAC_PI_4;
        }
        self.anchors
            .iter()
            .enumerate()
            .find_map(|(town, &point)| pin(point).contains(cursor).then_some(town))
    }

    pub fn draw(&mut self, target: &RenderTarget, world: &World, selected: usize, time: f32) {
        let offset = vec3(self.camera_angle.sin(), 0.85, self.camera_angle.cos()).normalize()
            * self.distance;
        let camera = Camera3D {
            position: self.focus + offset,
            target: self.focus,
            up: Vec3::Y,
            aspect: Some(MAP.w / MAP.h),
            render_target: Some(target.clone()),
            ..Default::default()
        };
        set_camera(&camera);
        let tint = TINT[self.light];
        clear_background(shade(BIOME[0], tint, 0.72));
        draw_plane(
            Vec3::ZERO,
            vec2(150.0, 150.0),
            None,
            shade(BIOME[0], tint, 0.78),
        );
        for piece in if self.fields {
            &self.regions
        } else {
            &self.land
        } {
            draw_mesh(piece);
        }
        self.anchors.clear();
        for (i, &pos) in self.sites.iter().enumerate() {
            let roofs = [color_u8!(153, 79, 62, 255), color_u8!(171, 110, 61, 255)];
            let walls = shade(color_u8!(206, 183, 136, 255), tint, 1.0);
            let count = (world.towns()[i].population as usize / 48).clamp(1, 8);
            for j in 0..count {
                let base = pos
                    + vec3(
                        (j % 3) as f32 * 0.52 - 0.52,
                        0.0,
                        (j / 3) as f32 * 0.49 - 0.42,
                    );
                let open = i == selected && self.interior;
                let height = if open { 0.09 } else { 0.35 };
                draw_cube(
                    base + Vec3::Y * height * 0.5,
                    vec3(0.42, height, 0.41),
                    None,
                    walls,
                );
                if open {
                    draw_cube(
                        base + vec3(-0.06, 0.14, 0.07),
                        vec3(0.18, 0.15, 0.22),
                        None,
                        shade(roofs[1], tint, 1.0),
                    );
                } else {
                    let roof = shade(roofs[j % 2], tint, 1.0);
                    draw_cube(base + Vec3::Y * 0.38, vec3(0.48, 0.12, 0.47), None, roof);
                    if self.light == 3 {
                        draw_cube(
                            base + vec3(0.0, 0.18, 0.21),
                            vec3(0.1, 0.10, 0.015),
                            None,
                            GOLD,
                        );
                    }
                }
            }
            for (j, id) in world.residents(i).take(8).enumerate() {
                let phase = time * 1.8 + j as f32 * 1.9;
                let busy = world
                    .campaign()
                    .and_then(|campaign| campaign.life(id))
                    .is_some_and(|life| life.activity.works());
                let spread = if busy { 0.95 } else { 0.65 };
                let position = pos + vec3(phase.cos() * spread, 0.08, phase.sin() * spread);
                draw_cube(
                    position,
                    vec3(0.08, 0.16, 0.08),
                    None,
                    shade(OWNER[i], tint, 1.2),
                );
            }
            let clip = camera.matrix() * (pos + Vec3::Y * 0.8).extend(1.0);
            self.anchors.push(if clip.w > 0.0 {
                vec2(
                    MAP.x + (1.0 + clip.x / clip.w) * MAP.w / 2.0,
                    MAP.y + (1.0 - clip.y / clip.w) * MAP.h / 2.0,
                )
            } else {
                vec2(-500.0, -500.0)
            });
        }
    }

    pub fn overlay(&self, demo: &Demo, cursor: Vec2) {
        let tint = TINT[self.light];
        if self.light != 1 {
            draw_rectangle(
                MAP.x,
                MAP.y,
                MAP.w,
                MAP.h,
                Color::new(
                    tint.r * 0.19,
                    tint.g * 0.19,
                    tint.b * 0.23,
                    if self.light == 3 { 0.40 } else { 0.17 },
                ),
            );
        }
        for (town, &point) in self.anchors.iter().enumerate() {
            if MAP.contains(point) {
                button(
                    super::TOWN_NAMES[town],
                    pin(point),
                    cursor,
                    demo.town == town,
                );
            }
        }
        button(LIGHT_NAMES[self.light], LIGHT, cursor, false);
        button("Territorios", FIELDS, cursor, self.fields);
        button("Interiores", INTERIOR, cursor, self.interior);
        button("Girar", ROTATE, cursor, false);
        label(
            "Botón derecho para girar · rueda para acercar",
            38.0,
            679.0,
            16.0,
            MUTED,
        );
    }
}

fn pin(point: Vec2) -> Rect {
    Rect::new(point.x - 50.0, point.y - 25.0, 100.0, 23.0)
}

fn top(terrain: &Terrain, id: usize) -> f32 {
    f32::from(
        terrain.tiles[id]
            .elevation
            .saturating_sub(terrain.sea_level),
    ) / 12.0
        + 0.04
}

fn tile_pos(terrain: &Terrain, id: usize) -> Vec3 {
    let row = id / terrain.width;
    let col = id % terrain.width;
    vec3(
        col as f32 + (row % 2) as f32 * 0.5 - terrain.width as f32 / 2.0,
        0.0,
        (row as f32 - terrain.height as f32 / 2.0) * 0.8660254,
    )
}

fn shade(a: Color, b: Color, multiplier: f32) -> Color {
    Color::new(
        (a.r * b.r * multiplier).min(1.0),
        (a.g * b.g * multiplier).min(1.0),
        (a.b * b.b * multiplier).min(1.0),
        1.0,
    )
}

fn mesh(terrain: &Terrain, territories: bool) -> Vec<Mesh> {
    let mut output = Vec::new();
    let mut mesh = blank();
    for (id, tile) in terrain.tiles.iter().enumerate() {
        if tile.biome == 0 {
            continue;
        }
        if mesh.vertices.len() > 4_000 {
            output.push(std::mem::replace(&mut mesh, blank()));
        }
        let p = tile_pos(terrain, id);
        let elevation = top(terrain, id);
        let color = if territories && tile.town > 0 {
            OWNER[tile.town as usize - 1]
        } else {
            BIOME[tile.biome as usize]
        };
        let up = shade(color, WHITE, 0.84 + f32::from(tile.fertility) / 400.0);
        let corners: [Vec3; 6] = std::array::from_fn(|i| {
            let angle = (i as f32 + 0.5) * std::f32::consts::TAU / 6.0;
            p + vec3(angle.cos() * 0.579, elevation, angle.sin() * 0.579)
        });
        for i in 0..6 {
            let a = corners[i];
            let b = corners[(i + 1) % 6];
            face(&mut mesh, [p + Vec3::Y * elevation, b, a], up);
            let edge = shade(color, WHITE, 0.57 + i as f32 * 0.055);
            let c = vec3(a.x, 0.0, a.z);
            let d = vec3(b.x, 0.0, b.z);
            face(&mut mesh, [a, b, c], edge);
            face(&mut mesh, [c, b, d], edge);
        }
    }
    if !mesh.vertices.is_empty() {
        output.push(mesh);
    }
    output
}

fn blank() -> Mesh {
    Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: None,
    }
}

fn face(mesh: &mut Mesh, points: [Vec3; 3], color: Color) {
    let index = mesh.vertices.len() as u16;
    mesh.vertices
        .extend(points.map(|p| Vertex::new(p.x, p.y, p.z, 0.0, 0.0, color)));
    mesh.indices.extend([index, index + 1, index + 2]);
}

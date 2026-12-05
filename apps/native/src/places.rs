use macroquad::prelude::*;
use strata_sim::demo_world::{World, TOWN_NAMES};

use super::{button, label, map_camera::MapCamera, BACK, EDGE, MAP, MUTED, TEXT};

pub const OPEN: Rect = Rect::new(1100.0, 138.0, 127.0, 31.0);
pub const CLOSE: Rect = Rect::new(1145.0, 123.0, 82.0, 28.0);
pub const PREV: Rect = Rect::new(1137.0, 358.0, 40.0, 28.0);
pub const NEXT: Rect = Rect::new(1187.0, 358.0, 40.0, 28.0);
pub const ACTION: Rect = Rect::new(879.0, 355.0, 174.0, 32.0);
pub const TOWN_PANORAMA: Rect = Rect::new(879.0, 182.0, 348.0, 104.0);

pub fn town_focus(town: usize) -> Rect {
    let (x, y) = [
        (10.1, 23.0),
        (16.0, 24.8),
        (29.3, 21.5),
        (28.4, 10.0),
        (15.3, 10.1),
    ][town];
    let width = 211.0;
    let height = width * TOWN_PANORAMA.h / TOWN_PANORAMA.w;
    let (x, y) = (MAP.x + x * MAP.w / 40.0, MAP.y + y * MAP.h / 30.0);
    Rect::new(x - width / 2.0, y - height / 2.0, width, height)
}

pub fn town_accent(town: usize) -> Color {
    [
        color_u8!(143, 201, 222, 255),
        color_u8!(183, 211, 128, 255),
        color_u8!(122, 211, 185, 255),
        color_u8!(190, 196, 225, 255),
        color_u8!(245, 161, 117, 255),
    ][town]
}

pub fn town_panorama(town: usize, texture: &Texture2D) {
    let rect = TOWN_PANORAMA;
    draw_texture_ex(
        texture,
        rect.x,
        rect.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(rect.size()),
            flip_y: true,
            ..Default::default()
        },
    );
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, EDGE);
    draw_rectangle(rect.x, rect.y, 3.0, rect.h, town_accent(town));
    draw_rectangle(
        rect.x + rect.w - 104.0,
        rect.y + rect.h - 24.0,
        103.0,
        23.0,
        BACK,
    );
    label(
        "Acercar mapa",
        rect.x + rect.w - 97.0,
        rect.y + rect.h - 8.0,
        15.0,
        TEXT,
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Market,
    Bless,
    Follow,
    Town,
}

pub struct Place {
    pub name: &'static str,
    category: &'static str,
    location: (f32, f32),
    badge: (f32, f32),
    pub town: usize,
    accent: Color,
    pub action: Action,
}

pub const ALL: [Place; 6] = [
    Place {
        name: "Mercado",
        category: "COMERCIO",
        location: (17.5, 20.5),
        badge: (0.0, -21.0),
        town: 0,
        accent: color_u8!(235, 182, 99, 255),
        action: Action::Market,
    },
    Place {
        name: "Campos de cultivo",
        category: "COSECHA",
        location: (14.4, 24.7),
        badge: (-31.0, 3.0),
        town: 1,
        accent: color_u8!(174, 204, 122, 255),
        action: Action::Bless,
    },
    Place {
        name: "Casa del consejo",
        category: "VIDA CÍVICA",
        location: (22.5, 22.5),
        badge: (0.0, -21.0),
        town: 2,
        accent: color_u8!(185, 189, 230, 255),
        action: Action::Town,
    },
    Place {
        name: "Puente del río",
        category: "RIBERA",
        location: (31.5, 21.5),
        badge: (30.0, 27.0),
        town: 2,
        accent: color_u8!(133, 205, 217, 255),
        action: Action::Town,
    },
    Place {
        name: "Taller",
        category: "OFICIOS",
        location: (14.5, 20.5),
        badge: (16.0, 15.0),
        town: 0,
        accent: color_u8!(240, 161, 126, 255),
        action: Action::Town,
    },
    Place {
        name: "Barrio de las casas",
        category: "VECINDARIO",
        location: (23.5, 20.5),
        badge: (0.0, -21.0),
        town: 3,
        accent: color_u8!(212, 174, 209, 255),
        action: Action::Follow,
    },
];

impl Place {
    fn point(&self) -> Vec2 {
        vec2(
            MAP.x + self.location.0 * MAP.w / 40.0,
            MAP.y + self.location.1 * MAP.h / 30.0,
        )
    }

    pub fn marker(&self) -> Rect {
        let point = self.point() + Vec2::from(self.badge);
        Rect::new(point.x - 10.0, point.y - 10.0, 20.0, 20.0)
    }

    pub fn focus(&self) -> Rect {
        let center = self.point();
        Rect::new(center.x - 89.5, center.y - 39.0, 179.0, 65.0)
    }

    fn detail(&self, world: &World) -> (String, String, &'static str) {
        let town = &world.towns()[self.town];
        match self.name {
            "Mercado" => (
                format!("{} monedas por ración", town.market.price()),
                town.last_market
                    .map_or("El mercado abre el próximo mes.".into(), |report| {
                        format!(
                            "Última venta: {} de {} raciones",
                            report.trade.sold, report.trade.demand
                        )
                    }),
                "Ver compras",
            ),
            "Campos de cultivo" => (
                town.last_market
                    .map_or("La primera cosecha está por llegar.".into(), |report| {
                        format!("Última cosecha: {} raciones", report.trade.produced)
                    }),
                format!("Reserva de {} raciones en el pueblo", town.grain),
                "Bendecir cosecha",
            ),
            "Casa del consejo" => (
                format!(
                    "{} habitantes en {}",
                    town.population, TOWN_NAMES[self.town]
                ),
                format!("La isla suma {} habitantes", world.population()),
                "Abrir padrón",
            ),
            "Puente del río" => (
                "El camino cruza hacia la costa".into(),
                "El agua corre bajo el paso de madera.".into(),
                "Ver Ribera",
            ),
            "Taller" => (
                "Techo de piedra y chimenea".into(),
                "El taller da al camino del mercado.".into(),
                "Ver Puerto",
            ),
            _ => (
                format!("{} vecinos en {}", town.population, TOWN_NAMES[self.town]),
                "Elige a alguien para conocer su historia.".into(),
                "Seguir a un vecino",
            ),
        }
    }
}

pub fn hovered_marker(camera: &MapCamera, cursor: Vec2) -> Option<usize> {
    ALL.iter().position(|place| {
        camera
            .overlay(place.marker())
            .is_some_and(|r| r.contains(cursor))
    })
}

pub fn markers(camera: &MapCamera, selected: Option<usize>, cursor: Vec2) {
    let hovered = hovered_marker(camera, cursor);
    for (index, place) in ALL.iter().enumerate() {
        let Some(r) = camera.overlay(place.marker()) else {
            continue;
        };
        let center = r.center();
        let active = selected == Some(index) || hovered == Some(index);
        if active {
            let point = camera.screen(place.point());
            if MAP.contains(point) {
                draw_line(center.x, center.y, point.x, point.y, 2.0, place.accent);
                draw_rectangle_lines(
                    point.x - 13.0,
                    point.y - 13.0,
                    26.0,
                    26.0,
                    2.0,
                    place.accent,
                );
            }
        }
        draw_circle(
            center.x,
            center.y,
            10.0,
            if active { place.accent } else { BACK },
        );
        draw_circle_lines(center.x, center.y, 10.0, 1.5, place.accent);
        label(
            &(index + 1).to_string(),
            center.x - 3.8,
            center.y + 4.5,
            15.0,
            if active { BACK } else { place.accent },
        );
    }
    if let Some(index) = hovered {
        let place = &ALL[index];
        let pin = camera
            .overlay(place.marker())
            .expect("a hovered marker is visible");
        let x = (pin.center().x - 74.0).clamp(MAP.x, MAP.x + MAP.w - 148.0);
        let y = (pin.y - 27.0).max(MAP.y);
        draw_rectangle(x, y, 148.0, 23.0, BACK);
        label(place.name, x + 8.0, y + 17.0, 15.0, TEXT);
    }
}

pub fn card(index: usize, world: &World, preview: &Texture2D, notice: Option<&str>, cursor: Vec2) {
    let place = &ALL[index];
    let (detail, footnote, caption) = place.detail(world);
    label(place.category, 879.0, 142.0, 15.0, place.accent);
    button("Cerrar", CLOSE, cursor, false);
    label(place.name, 879.0, 176.0, 30.0, TEXT);
    draw_texture_ex(
        preview,
        879.0,
        185.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(348.0, 126.0)),
            flip_y: true,
            ..Default::default()
        },
    );
    draw_rectangle_lines(879.0, 185.0, 348.0, 126.0, 1.0, EDGE);
    draw_rectangle(879.0, 185.0, 3.0, 126.0, place.accent);
    label(&detail, 879.0, 330.0, 17.0, TEXT);
    label(
        notice.unwrap_or(&footnote),
        879.0,
        349.0,
        16.0,
        if notice.is_some() {
            place.accent
        } else {
            MUTED
        },
    );
    button(caption, ACTION, cursor, false);
    label(
        &format!("{} / {}", index + 1, ALL.len()),
        1083.0,
        377.0,
        15.0,
        MUTED,
    );
    button("<", PREV, cursor, false);
    button(">", NEXT, cursor, false);
}

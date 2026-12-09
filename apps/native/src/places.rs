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
    let (x, y) = super::TOWN_POINTS[town];
    let center = MAP.point() + MAP.size() * vec2(x, y + 0.018);
    let width = 131.0;
    let height = width * TOWN_PANORAMA.h / TOWN_PANORAMA.w;
    Rect::new(
        center.x - width / 2.0,
        center.y - height / 2.0,
        width,
        height,
    )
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
    Census,
    Focus,
}

pub struct Place {
    id: usize,
    pub name: &'static str,
    category: &'static str,
    pub town: usize,
    description: &'static str,
    pub action: Action,
}

const fn place(
    id: usize,
    town: usize,
    name: &'static str,
    category: &'static str,
    description: &'static str,
    action: Action,
) -> Place {
    Place {
        id,
        name,
        category,
        town,
        description,
        action,
    }
}

pub const ALL: [Place; 15] = [
    place(
        0,
        0,
        "Mercado",
        "COMERCIO",
        "Los hogares compran el grano aquí.",
        Action::Market,
    ),
    place(
        1,
        1,
        "Campos de cultivo",
        "COSECHA",
        "Los cultivos alimentan la reserva del pueblo.",
        Action::Bless,
    ),
    place(
        2,
        2,
        "Casa del consejo",
        "VIDA CÍVICA",
        "Desde aquí puedes consultar el padrón.",
        Action::Census,
    ),
    place(
        3,
        2,
        "Puente del río",
        "CAMINO",
        "El camino cruza el río hacia los huertos.",
        Action::Focus,
    ),
    place(
        4,
        0,
        "Taller del puerto",
        "OFICIOS",
        "El taller da al camino del muelle.",
        Action::Focus,
    ),
    place(
        5,
        3,
        "Barrio de las casas",
        "VECINDARIO",
        "Las casas se levantan junto al monte.",
        Action::Follow,
    ),
    place(
        6,
        0,
        "Muelle",
        "COSTA",
        "Las cajas marcan el embarcadero.",
        Action::Focus,
    ),
    place(
        7,
        1,
        "Granja de piedra",
        "COSECHA",
        "La granja está al borde de los campos.",
        Action::Focus,
    ),
    place(
        8,
        1,
        "Granero",
        "ABASTO",
        "Mira el precio del grano y cuánto se compra.",
        Action::Market,
    ),
    place(
        9,
        2,
        "Huertos de la ribera",
        "COSECHA",
        "Las parcelas se extienden al sur del río.",
        Action::Focus,
    ),
    place(
        10,
        3,
        "Taller de canteros",
        "OFICIOS",
        "El taller está junto a la ladera de piedra.",
        Action::Focus,
    ),
    place(
        11,
        3,
        "Mirador de la cumbre",
        "CAMINO ALTO",
        "Desde aquí se ve el bosque de la isla.",
        Action::Focus,
    ),
    place(
        12,
        4,
        "Plaza de Cenizal",
        "VIDA CÍVICA",
        "Las casas rodean el camino de ceniza.",
        Action::Census,
    ),
    place(
        13,
        4,
        "Hornos de ceniza",
        "OFICIOS",
        "El taller queda al pie del volcán.",
        Action::Focus,
    ),
    place(
        14,
        4,
        "Sendero del cráter",
        "VOLCÁN",
        "El sendero bordea las laderas del cráter.",
        Action::Focus,
    ),
];

pub fn indices(town: usize) -> impl DoubleEndedIterator<Item = usize> {
    ALL.iter()
        .enumerate()
        .filter(move |(_, place)| place.town == town)
        .map(|(id, _)| id)
}

pub fn adjacent(index: usize, forward: bool) -> usize {
    let town = ALL[index].town;
    if forward {
        indices(town)
            .find(|&id| id > index)
            .or_else(|| indices(town).next())
    } else {
        indices(town)
            .rfind(|&id| id < index)
            .or_else(|| indices(town).next_back())
    }
    .expect("every village has places")
}

impl Place {
    pub fn normalized(&self) -> Vec2 {
        use super::island::settlements::{archipelago_point, LANDMARKS};
        let [x, y] = archipelago_point(LANDMARKS[self.id].point);
        let [width, depth] = super::island::settlements::SIZE;
        vec2(
            (x as f32 + 0.5) / width as f32,
            (y as f32 + 0.5) / depth as f32,
        )
    }

    pub(crate) fn point(&self) -> Vec2 {
        MAP.point() + MAP.size() * self.normalized()
    }

    pub fn marker(&self) -> Rect {
        marker_at(self.point())
    }

    pub fn focus(&self) -> Rect {
        let center = self.point();
        Rect::new(center.x - 49.0, center.y - 20.0, 98.0, 36.0)
    }

    fn detail(&self, world: &World) -> (String, &'static str) {
        let town = &world.towns()[self.town];
        match self.action {
            Action::Market => (
                format!("{} monedas por ración", town.market.price()),
                "Ver compras",
            ),
            Action::Bless => (format!("{} de grano en almacén", town.grain), "Bendiciones"),
            Action::Census => (
                format!(
                    "{} habitantes en {}",
                    town.population, TOWN_NAMES[self.town]
                ),
                "Abrir padrón",
            ),
            Action::Follow => (
                format!("{} vecinos en {}", town.population, TOWN_NAMES[self.town]),
                "Seguir a un vecino",
            ),
            Action::Focus => (TOWN_NAMES[self.town].into(), "Acercar mapa"),
        }
    }
}

fn marker_at(point: Vec2) -> Rect {
    Rect::new(point.x - 10.0, point.y - 17.0, 20.0, 20.0)
}

pub fn hovered_marker(
    camera: &MapCamera,
    cursor: Vec2,
    point: impl Fn(usize) -> Option<Vec2>,
) -> Option<usize> {
    (camera.zoom() >= 2.3).then_some(())?;
    (0..ALL.len()).find(|&index| {
        point(index)
            .and_then(|point| camera.overlay(marker_at(point)))
            .is_some_and(|r| r.contains(cursor))
    })
}

pub fn markers(
    camera: &MapCamera,
    selected: Option<usize>,
    cursor: Vec2,
    coordinates: impl Fn(usize) -> Option<Vec2>,
) {
    if camera.zoom() < 2.3 {
        return;
    }
    let hovered = hovered_marker(camera, cursor, &coordinates);
    for (index, place) in ALL.iter().enumerate() {
        let Some(point) = coordinates(index) else {
            continue;
        };
        let Some(r) = camera.overlay(marker_at(point)) else {
            continue;
        };
        let center = r.center();
        let active = selected == Some(index) || hovered == Some(index);
        if active {
            let point = camera.screen(point);
            if MAP.contains(point) {
                draw_line(
                    center.x,
                    center.y,
                    point.x,
                    point.y,
                    2.0,
                    town_accent(place.town),
                );
                draw_rectangle_lines(
                    point.x - 13.0,
                    point.y - 13.0,
                    26.0,
                    26.0,
                    2.0,
                    town_accent(place.town),
                );
            }
        }
        draw_circle(
            center.x,
            center.y,
            10.0,
            if active {
                town_accent(place.town)
            } else {
                BACK
            },
        );
        draw_circle_lines(center.x, center.y, 10.0, 1.5, town_accent(place.town));
        label(
            &(index + 1).to_string(),
            center.x - 3.8,
            center.y + 4.5,
            15.0,
            if active {
                BACK
            } else {
                town_accent(place.town)
            },
        );
    }
    if let Some(index) = hovered {
        let place = &ALL[index];
        let pin = coordinates(index)
            .and_then(|point| camera.overlay(marker_at(point)))
            .expect("a hovered marker is visible");
        let x = (pin.center().x - 74.0).clamp(MAP.x, MAP.x + MAP.w - 148.0);
        let y = (pin.y - 27.0).max(MAP.y);
        draw_rectangle(x, y, 148.0, 23.0, BACK);
        label(place.name, x + 8.0, y + 17.0, 15.0, TEXT);
    }
}

pub fn draw_relief_marker(index: usize, point: Vec2, selected: bool, cursor: Vec2) {
    let place = &ALL[index];
    let accent = town_accent(place.town);
    let hovered = point.distance(cursor) <= 10.0;
    draw_circle(
        point.x,
        point.y,
        10.0,
        if selected || hovered { accent } else { BACK },
    );
    draw_circle_lines(point.x, point.y, 10.0, 1.5, accent);
    draw_rectangle(
        point.x - 2.0,
        point.y - 2.0,
        4.0,
        4.0,
        if selected || hovered { BACK } else { accent },
    );
    if hovered {
        let x = (point.x - 76.0).clamp(MAP.x, MAP.x + MAP.w - 152.0);
        let y = (point.y - 34.0).max(MAP.y);
        draw_rectangle(x, y, 152.0, 22.0, BACK);
        label(place.name, x + 7.0, y + 16.0, 15.0, TEXT);
    }
}

pub fn card(
    index: usize,
    world: &World,
    preview: &Texture2D,
    notice: Option<&str>,
    cursor: Vec2,
    seeded: bool,
) {
    let place = &ALL[index];
    let (detail, caption) = place.detail(world);
    label(place.category, 879.0, 142.0, 15.0, town_accent(place.town));
    button("Cerrar", CLOSE, cursor, false);
    label(place.name, 879.0, 176.0, 27.0, TEXT);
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
    draw_rectangle(879.0, 185.0, 3.0, 126.0, town_accent(place.town));
    label(&detail, 879.0, 330.0, 17.0, TEXT);
    if let Some(text) =
        notice.or_else(|| (!seeded || place.action != Action::Focus).then_some(place.description))
    {
        label(
            text,
            879.0,
            349.0,
            16.0,
            if notice.is_some() {
                town_accent(place.town)
            } else {
                MUTED
            },
        );
    }
    button(caption, ACTION, cursor, false);
    label(
        &format!(
            "{} / {}",
            indices(place.town).take_while(|&id| id != index).count() + 1,
            indices(place.town).count()
        ),
        1083.0,
        377.0,
        15.0,
        MUTED,
    );
    button("<", PREV, cursor, false);
    button(">", NEXT, cursor, false);
}

use macroquad::prelude::*;
use strata_sim::demo_world::Decree;

use super::{button, label, BACK, EDGE, GOLD, HEIGHT, MUTED, PANEL, TEXT, UI_FONT, WIDTH};

pub const OPEN: Rect = Rect::new(220.0, 29.0, 87.0, 36.0);
const CLOSE: Rect = Rect::new(994.0, 147.0, 110.0, 38.0);
const PREVIOUS: Rect = Rect::new(824.0, 674.0, 125.0, 40.0);
const NEXT: Rect = Rect::new(967.0, 674.0, 137.0, 40.0);
const CONTENT_X: f32 = 422.0;
const CONTENT_WIDTH: f32 = 654.0;
const CONTENT_BOTTOM: f32 = 645.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Starting,
    Map,
    People,
    Market,
    Blessings,
    Chronicle,
}

impl Page {
    pub const ALL: [Self; 6] = [
        Self::Starting,
        Self::Map,
        Self::People,
        Self::Market,
        Self::Blessings,
        Self::Chronicle,
    ];

    fn tab(self) -> &'static str {
        match self {
            Self::Starting => "Primeros pasos",
            Self::Map => "Mapa y tiempo",
            Self::People => "Habitantes",
            Self::Market => "Pueblos y mercado",
            Self::Blessings => "Bendiciones",
            Self::Chronicle => "Crónica y metas",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Starting => "Tu primera partida",
            Self::Map => "Recorre la isla",
            Self::People => "Sigue a un habitante",
            Self::Market => "Entiende el abasto",
            Self::Blessings => "Intervén en un pueblo",
            Self::Chronicle => "Sigue la historia de la isla",
        }
    }

    pub fn adjacent(self, offset: isize) -> Option<Self> {
        Self::ALL
            .get((self as usize).checked_add_signed(offset)?)
            .copied()
    }

    pub fn click(self, cursor: Vec2) -> Option<Self> {
        if CLOSE.contains(cursor) {
            return None;
        }
        if let Some(page) = Self::ALL
            .into_iter()
            .find(|page| tab_rect(*page).contains(cursor))
        {
            return Some(page);
        }
        if PREVIOUS.contains(cursor) {
            return self.adjacent(-1).or(Some(self));
        }
        if NEXT.contains(cursor) {
            return self.adjacent(1).or(Some(self));
        }
        Some(self)
    }

    pub fn draw(self, cursor: Vec2, daily: bool, title_screen: bool) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, color_u8!(3, 7, 7, 190));
        draw_rectangle(144.0, 121.0, 992.0, 622.0, PANEL);
        draw_rectangle_lines(144.0, 121.0, 992.0, 622.0, 2.0, EDGE);
        draw_rectangle(146.0, 123.0, 988.0, 82.0, BACK);
        draw_line(144.0, 205.0, 1136.0, 205.0, 1.0, EDGE);
        draw_line(393.0, 206.0, 393.0, 654.0, 1.0, EDGE);

        label("Guía de juego", 176.0, 164.0, 32.0, TEXT);
        if !title_screen {
            label("Simulación en pausa", 177.0, 187.0, 16.0, GOLD);
        }
        button("Cerrar", CLOSE, cursor, false);
        for page in Self::ALL {
            button(page.tab(), tab_rect(page), cursor, self == page);
        }
        label(self.title(), CONTENT_X, 255.0, 30.0, TEXT);
        let bottom = match self.sections(daily) {
            Some(sections) => sections
                .into_iter()
                .fold(298.0, |y, (heading, body)| section(heading, body, y)),
            None => blessings_page(daily),
        };
        debug_assert!(
            bottom <= CONTENT_BOTTOM,
            "Guide content overflow on {self:?}"
        );

        draw_line(176.0, 655.0, 1104.0, 655.0, 1.0, EDGE);
        label(
            "G o Esc para cerrar · Flechas para cambiar de tema",
            176.0,
            699.0,
            16.0,
            MUTED,
        );
        if self.adjacent(-1).is_some() {
            button("Anterior", PREVIOUS, cursor, false);
        }
        if self.adjacent(1).is_some() {
            button("Siguiente", NEXT, cursor, false);
        }
    }

    fn sections(self, daily: bool) -> Option<[(&'static str, &'static str); 3]> {
        match self {
            Self::Starting => Some([
                ("1. Haz tu primera jugada", "Nueva partida abre una guía práctica. Lee el abasto, avanza un día y prueba una actividad personal. Puedes pulsar Jugar libre si prefieres explorar por tu cuenta."),
                ("2. Empieza con el abasto", "La campaña empieza en pausa. Pulsa un pueblo y abre Abasto para ver su reserva. Envía grano de otro pueblo o abre un reparto. Avanza un día y compara cuánto alimento se cubrió."),
                ("3. Elige a quién seguir", "Pulsa una figura o abre Padrón y busca a alguien. Usa Pausar y +1 mes para observar cambios a tu ritmo. Guarda tu partida desde la barra superior."),
            ]),
            Self::Map => Some([
                ("Mapa 2D", "Pulsa el panorama de un pueblo para acercarte o Lugares para abrir sus fichas. Acerca y arrastra el mapa para explorar. Islas vuelve a encuadrar el archipiélago. Ubicar centra la vida que sigues."),
                ("Relieve y población", if daily {
                    "Las partidas nuevas abren el mapa 2D de la vista previa. Relieve 3D muestra el mismo terreno. Usa Girar o el botón derecho para rotar. Abasto muestra cuánto cambia la cosecha según el terreno."
                } else {
                    "Habitantes cuenta a toda la isla. El mapa ilustrado muestra más figuras al acercarte y puedes buscar al resto en Padrón."
                }),
                ("Avanza a tu ritmo", if daily {
                    "Espacio pausa o continúa. Las teclas 1–4 cambian el ritmo. Una crisis sostenida puede pausar el avance lento una vez por episodio. En avance rápido aparece un aviso. Configúralo en Abasto."
                } else {
                    "Abajo están los controles del tiempo. Espacio pausa o continúa, 1-3 cambian la velocidad y +1 mes avanza manualmente."
                }),
            ]),
            Self::People => Some([
                ("Busca, sigue y guarda varios nombres", "Abre Padrón (P) y elige Toda la isla. Busca por nombre o número. Añadir a seguidos guarda a esa persona en la pestaña Seguidos (S). Seguir en el mapa abre su ficha en el panel lateral."),
                ("Conoce su hogar y su familia", if daily {
                    "Familia muestra sus vínculos y Ver ficha sus necesidades. Si fallece la persona que sigues, la Despedida te permite leer su historia en Crónica y elegir a un descendiente vivo."
                } else {
                    "El panel muestra su edad, generación, pareja y descendientes. Familia abre sus vínculos. Si tiene un hijo vivo, puedes pasar a seguirlo con Seguir hijo."
                }),
                ("Elige su próxima actividad", if daily {
                    "Selecciona una actividad para leer qué hace y cuánto cuesta, si aplica. Confírmala cuando estés listo. Ir a la decisión avanza a la próxima jornada y muestra el resultado."
                } else {
                    "Esta partida usa reglas mensuales. Puedes dejar preparada una actividad para el próximo mes. Trabajar está disponible según la edad."
                }),
            ]),
            Self::Market => Some([
                ("Grano, precio y raciones", if daily {
                    "Los hogares cobran salarios y compran raciones según la edad de sus miembros. Se compra a diario y el precio cambia cada semana según la reserva y la demanda."
                } else {
                    "Esta partida liquida el mercado por mes y agrupa las cuentas por pueblo. La cosecha, el precio y las compras determinan cuántas raciones se sirven."
                }),
                ("¿Por qué falta alimento?", "Abasto distingue la falta de grano de la falta de monedas. ¿Por qué? resume la cosecha, los salarios y el precio del último mes. Consulta la ficha de un habitante para ver cómo le afecta el hambre."),
                ("Elige cómo responder", if daily {
                    "Desde Abasto puedes repartir raciones o traer grano. Si zarpa de otra isla, avanza los días indicados para recibirlo. En Clima puedes regar o trasladar el hogar durante una sequía."
                } else {
                    "Consulta la cosecha, los salarios y el precio antes de intervenir con un decreto."
                }),
            ]),
            Self::Chronicle => Some([
                ("Abre la crónica", if daily {
                    "Crónica (C) alterna entre sucesos de la isla y la vida seguida. Selecciona un evento y pulsa Ver la causa cuando aparezca. En Ver ficha también puedes abrir el Historial personal."
                } else {
                    "La crónica del panel lateral resume nacimientos, muertes, censos y cambios de mercado. ¿Por qué? abre el informe del último mes para el pueblo seleccionado."
                }),
                ("Las metas de los cien años", if daily {
                    "Llega al final con al menos 500 habitantes, registra siete generaciones, encadena 25 años sin hambruna y alcanza el nivel T3 de salud pública. Estudiar aporta al conocimiento médico al cierre del año."
                } else {
                    "Llega al final con al menos 500 habitantes, registra siete generaciones y encadena 25 años sin hambruna."
                }),
                ("Guarda y retoma", "Guardar conserva la campaña, tu ficha activa y la lista de seguidos. Cargar recupera la última partida guardada. Menú vuelve a la pantalla principal."),
            ]),
            Self::Blessings => None,
        }
    }
}

fn tab_rect(page: Page) -> Rect {
    Rect::new(176.0, 232.0 + page as usize as f32 * 60.0, 190.0, 44.0)
}

fn blessings_page(daily: bool) -> f32 {
    let rules = [
        (
            Decree::Bless,
            "Cosecha",
            "Aumenta la producción de grano en un 45 %.",
        ),
        (
            Decree::Shelter,
            "Resguardo",
            "Reduce el riesgo de muerte natural.",
        ),
        (
            Decree::Families,
            "Familias",
            if daily {
                "Aumenta la probabilidad de concepción cuando se cumplen las condiciones."
            } else {
                "Aumenta la probabilidad de un nacimiento elegible."
            },
        ),
        (
            Decree::Drought,
            "Retener lluvias",
            if daily {
                "Reduce la cosecha. El río protege al pueblo y un lago atenúa el impacto."
            } else {
                "Reduce a la mitad la producción de grano del pueblo."
            },
        ),
    ];
    let mut y = 286.0;
    for (decree, name, effect) in rules {
        let points = if decree == Decree::Drought {
            "Recibes 2 puntos".into()
        } else {
            let cost = decree.cost();
            format!(
                "Cuesta {cost} {}",
                if cost == 1 { "punto" } else { "puntos" }
            )
        };
        label(name, CONTENT_X, y, 20.0, GOLD);
        label(
            &format!("{points} · {} meses", decree.duration()),
            CONTENT_X + 230.0,
            y,
            17.0,
            TEXT,
        );
        label(effect, CONTENT_X, y + 24.0, 18.0, MUTED);
        y += 62.0;
    }
    let bottom = paragraph(
        "Cada pueblo admite un decreto activo. La providencia se comparte entre los pueblos, aumenta cada tres años y tiene un límite de nueve puntos.",
        y + 6.0,
    );
    bottom
}

fn section(heading: &str, body: &str, y: f32) -> f32 {
    label(heading, CONTENT_X, y, 20.0, GOLD);
    let bottom = paragraph(body, y + 27.0);
    bottom + 17.0
}

fn paragraph(text: &str, mut y: f32) -> f32 {
    let mut line = String::new();
    for word in text.split_whitespace() {
        let previous = line.len();
        if previous != 0 {
            line.push(' ');
        }
        line.push_str(word);
        if previous != 0
            && UI_FONT.with(|font| measure_text(&line, Some(font), 18, 1.0).width) > CONTENT_WIDTH
        {
            label(&line[..previous], CONTENT_X, y, 18.0, MUTED);
            y += 23.0;
            line.drain(..previous + 1);
        }
    }
    if !line.is_empty() {
        label(&line, CONTENT_X, y, 18.0, MUTED);
    }
    y + 23.0
}

pub fn exercise(demo: &mut super::Demo) {
    demo.click(super::menu::GUIDE.center(), &[]);
    assert_eq!(demo.guide, Some(Page::Starting));
    demo.click(super::menu::NEW.center(), &[]);
    assert!(demo.title && !demo.started);
    demo.click(NEXT.center(), &[]);
    assert_eq!(demo.guide, Some(Page::Map));
    demo.click(tab_rect(Page::Chronicle).center(), &[]);
    assert_eq!(demo.guide, Some(Page::Chronicle));
    demo.click(CLOSE.center(), &[]);
    assert!(demo.guide.is_none());

    demo.click(super::menu::NEW.center(), &[]);
    assert!(!demo.title && demo.started && demo.speed == 0);
    demo.click(super::tutorial::FREE.center(), &[]);
    demo.click(super::PAUSE.center(), &[]);
    assert_eq!(demo.speed, 1);
    let speed = demo.speed;
    let tick = demo.world.tick();
    demo.click(OPEN.center(), &[]);
    assert_eq!(demo.guide, Some(Page::Starting));
    assert!(!demo.wants_map_input());
    demo.click(super::STEP.center(), &[]);
    demo.advance();
    assert_eq!(demo.world.tick(), tick);
    demo.click(CLOSE.center(), &[]);
    assert_eq!(demo.speed, speed);

    demo.click(super::BLESS.center(), &[]);
    demo.open_guide();
    assert_eq!(demo.guide, Some(Page::Blessings));
    demo.click(CLOSE.center(), &[]);
    assert!(demo.choose_blessing);
    demo.click(super::blessings::CLOSE.center(), &[]);
    demo.click(OPEN.center(), &[]);
    assert_eq!(demo.guide, Some(Page::Starting));
}

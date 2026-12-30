//! Guía: how to move around the 3D island and open the panels.
use crate::sheet::{Item, Sheet, Tone};

/// Keys and what they do, in the order the guide lists them.
pub const CONTROLS: [(&str, &str); 20] = [
    ("W A S D o flechas", "mover la cámara sobre el terreno"),
    ("Q y E, o arrastrar", "girar alrededor del centro"),
    (
        "Re Pág y Av Pág, o arrastrar con el botón derecho",
        "mirar al cielo y volver a la isla",
    ),
    (
        "Rueda del ratón",
        "acercar y alejar, de la isla a una persona",
    ),
    ("Espacio", "pausar o seguir"),
    ("1 a 4", "velocidad del tiempo"),
    ("V", "la vida que sigues"),
    ("B", "decretos y bendiciones"),
    ("C", "crónica de la isla"),
    ("H", "historias"),
    ("F", "linaje y estadísticas"),
    ("P", "censo"),
    ("O", "gobierno y sus órdenes"),
    ("G", "esta guía"),
    ("N", "colorear la tierra por dueños"),
    ("M", "quitar o poner el sonido"),
    ("F5", "guardar la partida"),
    ("F9", "cargar la partida guardada"),
    ("Esc", "cerrar el panel, o volver al menú"),
    ("Intro", "en el menú, empezar o seguir"),
];

pub fn sheet() -> Sheet {
    let mut sheet = Sheet::new("Guía");
    sheet.subtitle = "Cómo moverte por la isla".into();
    sheet.left.push(Item::Heading("Controles".into()));
    for (keys, what) in CONTROLS {
        sheet
            .left
            .push(Item::Line(format!("{keys}: {what}"), Tone::Plain));
    }
    sheet.right.push(Item::Heading("En un panel".into()));
    for text in [
        "Tab cambia de pestaña.",
        "Las flechas izquierda y derecha pasan de página.",
        "Pulsa una fila para abrirla.",
        "Sin panel, pulsa un campo o una casa para ver de quién es.",
        "Mientras hay un panel abierto la cámara se queda quieta.",
    ] {
        sheet.right.push(Item::Line(text.into(), Tone::Muted));
    }
    sheet.right.push(Item::Gap);
    sheet.right.push(Item::Heading("Antes de jugar".into()));
    sheet.right.push(Item::Line(
        "Este juego habla del duelo y, rara vez, del suicidio.".into(),
        Tone::Muted,
    ));
    sheet
}

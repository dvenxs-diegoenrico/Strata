//! La primera jugada: una bienvenida y dos pasos sobre la vida seguida (elegir una actividad y
//! ver su resultado), como la guía del juego de macroquad. El paso del abasto llega con su panel.
use crate::sheet::{Action, Item, Sheet, Tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Welcome,
    Activity,
    Scheduled,
    Result,
}

/// The player's answers to the guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Take the first turn with the guide.
    Start,
    /// Play without the guide.
    Free,
    Next,
    Skip,
}

/// The strip at the foot of the screen during a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strip {
    pub heading: &'static str,
    pub first: &'static str,
    pub second: &'static str,
    pub next: Option<&'static str>,
    pub skip: bool,
}

pub fn welcome() -> Sheet {
    let mut sheet = Sheet::new("Guía a los cinco pueblos");
    sheet.subtitle = "PRIMERA PARTIDA".into();
    for (text, tone) in [
        ("La gente trabaja, forma familias y envejece.", Tone::Plain),
        (
            "Tú decides cómo ayudar a un pueblo o a un habitante.",
            Tone::Plain,
        ),
    ] {
        sheet.line(text, tone);
    }
    sheet.left.push(Item::Gap);
    sheet
        .left
        .push(Item::Heading("Tu meta al cabo de 100 años".into()));
    for text in [
        "500 habitantes vivos · 7 generaciones",
        "25 años seguidos sin hambruna · Medicina T3",
    ] {
        sheet.line(text, Tone::Muted);
    }
    sheet.left.push(Item::Gap);
    sheet.line(
        "Primero, toma una decisión por la vida que sigues.",
        Tone::Accent,
    );
    sheet.buttons = vec![
        ("Hacer primera jugada".into(), Action::Tour(Step::Start)),
        ("Jugar libre".into(), Action::Tour(Step::Free)),
    ];
    sheet
}

impl Stage {
    /// The strip for this step. `life_open` says whether the life panel is on screen.
    pub fn strip(self, life_open: bool) -> Option<Strip> {
        let back = (!life_open).then_some("Volver a la ficha");
        Some(match self {
            Self::Welcome => return None,
            Self::Activity => Strip {
                heading: "1 DE 2 · ELIGE UNA ACTIVIDAD",
                first: "Cada opción explica su efecto antes de que la confirmes.",
                second: "Prueba Descansar para recuperar energía o elige otra actividad.",
                next: back,
                skip: true,
            },
            Self::Scheduled => Strip {
                heading: "2 DE 2 · VE EL RESULTADO",
                first: "La actividad se hará en la próxima jornada de esta persona.",
                second: "Pulsa Ir a la decisión y lee qué cambió en su ficha.",
                next: back,
                skip: true,
            },
            Self::Result => Strip {
                heading: "PRIMERA JUGADA COMPLETA",
                first: "Ya puedes intervenir en un pueblo o seguir otra vida.",
                second: "Pulsa Espacio para dejar correr el reloj, o B para los decretos.",
                next: Some("Jugar"),
                skip: false,
            },
        })
    }

    /// Where the guide goes after the player's answer, and whether the life panel should open.
    pub fn step(self, step: Step, life_open: bool) -> (Option<Self>, bool) {
        match (self, step) {
            (_, Step::Skip | Step::Free) => (None, false),
            (Self::Welcome, Step::Start) => (Some(Self::Activity), true),
            (Self::Result, Step::Next) => (None, false),
            (stage @ (Self::Activity | Self::Scheduled), Step::Next) if !life_open => {
                (Some(stage), true)
            }
            (stage, _) => (Some(stage), false),
        }
    }

    /// The guide moves on when the player confirms an activity, and again when its turn comes.
    pub fn after(self, command: crate::Command) -> Self {
        match (self, command) {
            (Self::Activity, crate::Command::Decide(..)) => Self::Scheduled,
            (Self::Scheduled, crate::Command::Turn(_)) => Self::Result,
            (stage, _) => stage,
        }
    }
}

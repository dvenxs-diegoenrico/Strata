//! The colors of everything written over the game: panels, menus, captions, names on the map and
//! the lab. One set, so that a warning, a good piece of news or a name looks the same everywhere.
use bevy::prelude::Color;

/// The paper of the panels, and of what lies over the view with the game still seen through.
pub const PANEL: Color = Color::srgb_u8(24, 36, 35);
pub(crate) const BACK: Color = Color::srgba_u8(16, 24, 24, 242);
pub(crate) const VEIL: Color = Color::srgba_u8(24, 36, 35, 215);
pub(crate) const SHADE: Color = Color::srgba(0.0, 0.0, 0.0, 0.68);
pub(crate) const EDGE: Color = Color::srgb_u8(55, 72, 63);
pub(crate) const HOVER: Color = Color::srgba_u8(82, 112, 87, 110);
pub(crate) const BAR_BACK: Color = Color::srgb_u8(30, 26, 22);

pub(crate) const TEXT: Color = Color::srgb_u8(244, 235, 207);
pub(crate) const MUTED: Color = Color::srgb_u8(180, 194, 176);
pub(crate) const GOLD: Color = Color::srgb_u8(240, 190, 103);

/// What news is told in: danger, good, sickness and water.
pub(crate) const ALARM: Color = Color::srgb_u8(230, 108, 86);
pub(crate) const GOOD: Color = Color::srgb_u8(151, 203, 142);
pub(crate) const SICK: Color = Color::srgb_u8(196, 158, 214);
pub(crate) const WATER: Color = Color::srgb_u8(138, 186, 206);

/// The brass plates of the lab's bench, and what is engraved on them.
pub(crate) const BRASS: Color = Color::srgb_u8(178, 143, 77);
pub(crate) const BRIGHT: Color = GOLD;
pub(crate) const PAPER: Color = Color::srgb_u8(232, 222, 199);
pub(crate) const ENGRAVED: Color = Color::srgb_u8(33, 28, 23);

#[cfg(test)]
mod tests {
    /// A color written anywhere else would drift from these.
    #[test]
    fn no_other_file_makes_up_a_color_for_words() {
        for (file, text) in [
            ("panels", include_str!("panels.rs")),
            ("game", include_str!("game.rs")),
            ("names", include_str!("names.rs")),
            ("tags", include_str!("seats/tags.rs")),
            ("caption", include_str!("seats/caption.rs")),
            ("overlay", include_str!("lab/overlay.rs")),
            ("verdicts", include_str!("lab/verdicts.rs")),
            ("ask", include_str!("lab/ask.rs")),
            ("cover", include_str!("cover/screen.rs")),
            ("warnings", include_str!("warnings.rs")),
        ] {
            assert!(!text.contains("Color::srgb"), "{file}");
        }
    }
}

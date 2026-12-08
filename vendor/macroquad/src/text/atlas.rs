use crate::{get_context, get_quad_context, math::Rect, texture::Image, Color};

use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct Sprite {
    pub rect: Rect,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
pub enum SpriteKey {
    Texture(miniquad::TextureId),
    Id(u64),
}
pub struct Atlas {
    texture: miniquad::TextureId,
    image: Image,
    pub sprites: HashMap<SpriteKey, Sprite>,
    cursor: Cursor,

    pub dirty: bool,

    filter: miniquad::FilterMode,

    unique_id: u64,
}

/// STRATA PATCH: row-packing cursor, split out of `Atlas` so it can be tested without a GL
/// context. See `vendor/macroquad/STRATA_PATCH.md`.
#[derive(Debug, Default, Clone, Copy)]
struct Cursor {
    x: u16,
    y: u16,
    max_line_height: u16,
}

impl Cursor {
    /// Returns where a `w` x `h` sprite goes in an atlas `atlas_w` wide and advances the cursor.
    fn place(&mut self, atlas_w: u16, w: u16, h: u16) -> (u16, u16) {
        let gap = Atlas::GAP;
        // STRATA PATCH: upstream checks `x + w < atlas_w`, ignoring the GAP the glyph is placed
        // at (`x + GAP`). A glyph ending 1..=GAP px short of the edge passed the check, then
        // overflowed and forced a needless atlas doubling.
        let x = if self.x as usize + gap as usize + w as usize <= atlas_w as usize {
            if h > self.max_line_height {
                self.max_line_height = h;
            }
            let res = self.x + gap;
            self.x += w + gap * 2;
            res
        } else {
            self.y += self.max_line_height + gap * 2;
            self.x = w + gap;
            self.max_line_height = h;
            gap
        };
        (x, self.y)
    }
}

impl Drop for Atlas {
    fn drop(&mut self) {
        let ctx = &mut get_context().quad_context;
        ctx.delete_texture(self.texture);
    }
}

impl Atlas {
    // pixel gap between glyphs in the atlas
    const GAP: u16 = 2;
    // well..
    const UNIQUENESS_OFFSET: u64 = 100000;

    pub fn new(ctx: &mut dyn miniquad::RenderingBackend, filter: miniquad::FilterMode) -> Atlas {
        let image = Image::gen_image_color(512, 512, Color::new(0.0, 0.0, 0.0, 0.0));
        let texture = ctx.new_texture_from_rgba8(image.width, image.height, &image.bytes);
        ctx.texture_set_filter(
            texture,
            miniquad::FilterMode::Nearest,
            miniquad::MipmapFilterMode::None,
        );

        Atlas {
            image,
            texture,
            cursor: Cursor::default(),
            dirty: false,
            sprites: HashMap::new(),
            filter,
            unique_id: Self::UNIQUENESS_OFFSET,
        }
    }

    pub fn new_unique_id(&mut self) -> SpriteKey {
        self.unique_id += 1;

        SpriteKey::Id(self.unique_id)
    }

    pub fn set_filter(&mut self, filter_mode: miniquad::FilterMode) {
        let ctx = get_quad_context();
        self.filter = filter_mode;
        ctx.texture_set_filter(self.texture, filter_mode, miniquad::MipmapFilterMode::None);
    }

    pub fn get(&self, key: SpriteKey) -> Option<Sprite> {
        self.sprites.get(&key).cloned()
    }

    pub const fn width(&self) -> u16 {
        self.image.width
    }

    pub const fn height(&self) -> u16 {
        self.image.height
    }

    pub fn texture(&mut self) -> miniquad::TextureId {
        let ctx = get_quad_context();
        if self.dirty {
            self.dirty = false;
            let (texture_width, texture_height) = ctx.texture_size(self.texture);
            if texture_width != self.image.width as _ || texture_height != self.image.height as _ {
                ctx.delete_texture(self.texture);

                self.texture = ctx.new_texture_from_rgba8(
                    self.image.width,
                    self.image.height,
                    &self.image.bytes[..],
                );
                ctx.texture_set_filter(self.texture, self.filter, miniquad::MipmapFilterMode::None);
            }

            ctx.texture_update(self.texture, &self.image.bytes);
        }

        self.texture
    }

    pub fn get_uv_rect(&self, key: SpriteKey) -> Option<Rect> {
        let ctx = get_quad_context();
        self.get(key).map(|sprite| {
            let (w, h) = ctx.texture_size(self.texture);

            Rect::new(
                sprite.rect.x / w as f32,
                sprite.rect.y / h as f32,
                sprite.rect.w / w as f32,
                sprite.rect.h / h as f32,
            )
        })
    }

    pub fn cache_sprite(&mut self, key: SpriteKey, sprite: Image) {
        let (width, height) = (sprite.width as usize, sprite.height as usize);

        let (x, y) = self
            .cursor
            .place(self.image.width, width as u16, height as u16);

        // texture bounds exceeded
        if y + sprite.height > self.image.height || x + sprite.width > self.image.width {
            // reset glyph cache state
            let sprites = self.sprites.drain().collect::<Vec<_>>();
            self.cursor = Cursor::default();

            let old_image = self.image.clone();

            // increase font texture size
            // note: if we tried to fit gigantic texture into a small atlas,
            // new_width will still be not enough. But its fine, it will
            // be regenerated on the recursion call.
            let new_width = self.image.width * 2;
            let new_height = self.image.height * 2;

            self.image =
                Image::gen_image_color(new_width, new_height, Color::new(0.0, 0.0, 0.0, 0.0));

            // recache all previously cached symbols
            for (key, sprite) in sprites {
                let image = old_image.sub_image(sprite.rect);
                self.cache_sprite(key, image);
            }

            // cache the new sprite
            self.cache_sprite(key, sprite);
        } else {
            self.dirty = true;

            for j in 0..height {
                for i in 0..width {
                    self.image.set_pixel(
                        x as u32 + i as u32,
                        y as u32 + j as u32,
                        sprite.get_pixel(i as u32, j as u32),
                    );
                }
            }

            self.sprites.insert(
                key,
                Sprite {
                    rect: Rect::new(x as f32, y as f32, width as f32, height as f32),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mimics `cache_sprite`: places sprites, doubles the atlas when one does not fit
    /// (restarting the whole packing like the real code) and returns (atlas_w, atlas_h, rects).
    fn pack(sprites: &[(u16, u16)]) -> (u16, u16, Vec<(u16, u16, u16, u16)>) {
        let (mut aw, mut ah) = (512u16, 512u16);
        'retry: loop {
            let mut c = Cursor::default();
            let mut rects = Vec::new();
            for &(w, h) in sprites {
                let (x, y) = c.place(aw, w, h);
                if y + h > ah || x + w > aw {
                    aw *= 2;
                    ah *= 2;
                    continue 'retry;
                }
                rects.push((x, y, w, h));
            }
            return (aw, ah, rects);
        }
    }

    #[test]
    fn row_boundary_does_not_double_atlas() {
        // cursor.x + w = 511 passes the old check, but the glyph lands at x = cursor.x + GAP
        // and ends at 513 > 512, which used to force a needless doubling.
        let mut c = Cursor {
            x: 435,
            y: 0,
            max_line_height: 10,
        };
        let (x, y) = c.place(512, 76, 10);
        assert!(
            x as usize + 76 <= 512,
            "glyph at x={x} overflows a 512-wide row"
        );
        assert!(y > 0, "glyph should have wrapped to the next row");
    }

    #[test]
    fn atlas_does_not_grow_when_glyphs_fit() {
        // 300 glyphs of 10..=23 px: total area incl. gaps is well under 512x512.
        let sprites: Vec<(u16, u16)> = (0..300u32)
            .map(|i| (10 + (i * 7 % 14) as u16, 12 + (i * 5 % 8) as u16))
            .collect();
        let area: usize = sprites
            .iter()
            .map(|&(w, h)| (w as usize + 4) * (h as usize + 4))
            .sum();
        assert!(area < 512 * 512 / 2, "test setup: area {area}");
        let (aw, ah, rects) = pack(&sprites);
        assert_eq!(
            (aw, ah),
            (512, 512),
            "atlas grew despite half-empty texture"
        );
        for (i, a) in rects.iter().enumerate() {
            assert!(a.0 + a.2 <= aw && a.1 + a.3 <= ah);
            for b in &rects[i + 1..] {
                let apart =
                    a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1;
                assert!(apart, "overlap {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn uniform_glyph_rows_never_double_a_mostly_empty_atlas() {
        // Any glyph width, 40 glyphs: far less than the 512x512 texture, so it must never grow.
        for w in 4..=70u16 {
            let (aw, ah, _) = pack(&vec![(w, 12); 40]);
            assert_eq!((aw, ah), (512, 512), "width {w} doubled the atlas");
        }
    }

    #[test]
    fn exact_row_edge_wraps_instead_of_overflowing() {
        // Sweep every starting column near the edge: a placement never exceeds the row.
        for start in 400..512u16 {
            for w in 1..80u16 {
                let mut c = Cursor {
                    x: start,
                    y: 0,
                    max_line_height: 8,
                };
                let (x, _) = c.place(512, w, 8);
                assert!(x as usize + w as usize <= 512, "start={start} w={w} x={x}");
            }
        }
    }
}

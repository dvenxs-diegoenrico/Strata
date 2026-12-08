//! Palette-name canvas (port of `canvas.py`). Pixels are palette colour *names* (or `None` = transparent).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// A palette colour name. Literals are `'static`; names built at run time go through [`name`].
pub type Name = &'static str;

/// Intern a run-time colour name (leaks one small string per distinct name, bounded by the palette size).
pub fn name(s: &str) -> Name {
    static POOL: OnceLock<Mutex<HashMap<String, Name>>> = OnceLock::new();
    let mut pool = POOL.get_or_init(Default::default).lock().expect("pool");
    if let Some(n) = pool.get(s) {
        return n;
    }
    let leaked: Name = Box::leak(s.to_string().into_boxed_str());
    pool.insert(s.to_string(), leaked);
    leaked
}

/// Python `round()` (banker's rounding) to an int.
pub fn pyround(x: f64) -> i32 {
    x.round_ties_even() as i32
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub g: Vec<Option<Name>>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Canvas {
            w,
            h,
            g: vec![None; (w * h) as usize],
        }
    }

    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.w && y >= 0 && y < self.h
    }

    fn i(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Name> {
        if self.inside(x, y) {
            self.g[self.i(x, y)]
        } else {
            None
        }
    }

    pub fn px(&mut self, x: i32, y: i32, c: Name) {
        self.set(x, y, Some(c));
    }

    pub fn set(&mut self, x: i32, y: i32, c: Option<Name>) {
        if self.inside(x, y) {
            let i = self.i(x, y);
            self.g[i] = c;
        }
    }

    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Name) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.px(x, y, c);
            }
        }
    }

    pub fn clear_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, None);
            }
        }
    }

    pub fn hline(&mut self, x0: i32, x1: i32, y: i32, c: Name) {
        self.rect(x0, y, x1, y, c);
    }

    pub fn vline(&mut self, x: i32, y0: i32, y1: i32, c: Name) {
        self.rect(x, y0, x, y1, c);
    }

    pub fn fill(&mut self, c: Name) {
        self.rect(0, 0, self.w - 1, self.h - 1, c);
    }

    pub fn disc(&mut self, cx: f64, cy: f64, r: f64, c: Name) {
        for y in 0..self.h {
            for x in 0..self.w {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                if dx * dx + dy * dy <= r * r {
                    let i = self.i(x, y);
                    self.g[i] = Some(c);
                }
            }
        }
    }

    /// `disc(.., None)`: punch a transparent hole.
    pub fn disc_clear(&mut self, cx: f64, cy: f64, r: f64) {
        for y in 0..self.h {
            for x in 0..self.w {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                if dx * dx + dy * dy <= r * r {
                    let i = self.i(x, y);
                    self.g[i] = None;
                }
            }
        }
    }

    pub fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, c: Name) {
        for y in 0..self.h {
            for x in 0..self.w {
                let (dx, dy) = ((x as f64 - cx) / rx, (y as f64 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    let i = self.i(x, y);
                    self.g[i] = Some(c);
                }
            }
        }
    }

    pub fn stamp(&mut self, other: &Canvas, ox: i32, oy: i32) {
        for y in 0..other.h {
            for x in 0..other.w {
                if let Some(c) = other.g[other.i(x, y)] {
                    self.px(ox + x, oy + y, c);
                }
            }
        }
    }

    /// Selective outline: transparent pixels touching the art take `c`.
    pub fn outline(&mut self, c: Name) {
        let mut add = vec![];
        for y in 0..self.h {
            for x in 0..self.w {
                if self.g[self.i(x, y)].is_some() {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if self.inside(nx, ny) {
                        if let Some(n) = self.g[self.i(nx, ny)] {
                            if n != c {
                                add.push((x, y));
                                break;
                            }
                        }
                    }
                }
            }
        }
        for (x, y) in add {
            self.px(x, y, c);
        }
    }

    /// Selective outline (sel-out): lit edges take the dark partner of the hugged material, shadow edges stay ink.
    pub fn outline_sel(&mut self, partner: impl Fn(&str) -> Name) {
        let mut add: Vec<(i32, i32, Name)> = vec![];
        for y in 0..self.h {
            for x in 0..self.w {
                if self.g[self.i(x, y)].is_some() {
                    continue;
                }
                let mut lit: Vec<Name> = vec![];
                let mut shade = false;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if !self.inside(nx, ny) {
                        continue;
                    }
                    let Some(n) = self.g[self.i(nx, ny)] else {
                        continue;
                    };
                    if dx == 1 || dy == 1 {
                        lit.push(n);
                    } else {
                        shade = true;
                    }
                }
                if shade {
                    add.push((x, y, "ink"));
                } else if let Some(first) = lit.first() {
                    add.push((x, y, partner(first)));
                }
            }
        }
        for (x, y, c) in add {
            self.px(x, y, c);
        }
    }

    /// Remove opaque 2x2 checkerboards (in place, same scan order as the reference).
    pub fn despeckle(&mut self) {
        for _ in 0..6 {
            let mut changed = false;
            for y in 0..self.h - 1 {
                for x in 0..self.w - 1 {
                    let (a, b) = (self.g[self.i(x, y)], self.g[self.i(x + 1, y)]);
                    let (c, d) = (self.g[self.i(x, y + 1)], self.g[self.i(x + 1, y + 1)]);
                    if a.is_none() || b.is_none() || c.is_none() || d.is_none() {
                        continue;
                    }
                    if a == d && b == c && a != b {
                        let i = self.i(x + 1, y + 1);
                        self.g[i] = c;
                        changed = true;
                    }
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// Absorb single stray pixels (all 4 neighbours opaque and different) into the left neighbour.
    pub fn merge_isolated(&mut self) {
        for y in 1..self.h - 1 {
            for x in 1..self.w - 1 {
                let v = self.g[self.i(x, y)];
                let nb = [
                    self.g[self.i(x - 1, y)],
                    self.g[self.i(x + 1, y)],
                    self.g[self.i(x, y - 1)],
                    self.g[self.i(x, y + 1)],
                ];
                if v.is_some() && nb.iter().all(|n| n.is_some()) && nb.iter().all(|o| *o != v) {
                    let i = self.i(x, y);
                    self.g[i] = nb[0];
                }
            }
        }
    }

    pub fn used(&self) -> Vec<Name> {
        let mut v: Vec<Name> = self.g.iter().flatten().copied().collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// Opaque 2x2 a/b/b/a blocks (noisy dithering).
pub fn checkerboard_count(c: &Canvas) -> usize {
    let mut n = 0;
    for y in 0..c.h - 1 {
        for x in 0..c.w - 1 {
            let (a, b, cc, d) = (
                c.get(x, y),
                c.get(x + 1, y),
                c.get(x, y + 1),
                c.get(x + 1, y + 1),
            );
            if a.is_some()
                && b.is_some()
                && cc.is_some()
                && d.is_some()
                && a == d
                && b == cc
                && a != b
            {
                n += 1;
            }
        }
    }
    n
}

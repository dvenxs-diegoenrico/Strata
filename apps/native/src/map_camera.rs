use macroquad::prelude::*;

pub struct MapCamera {
    bounds: Rect,
    island: Rect,
    center: Vec2,
    zoom: f32,
    drag: Option<Drag>,
}

struct Drag {
    start: Vec2,
    last: Vec2,
    moved: bool,
}

impl MapCamera {
    pub fn new(bounds: Rect, island: Rect) -> Self {
        Self {
            bounds,
            island,
            center: bounds.center(),
            zoom: 1.0,
            drag: None,
        }
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn visible(&self) -> Rect {
        let size = self.bounds.size() / self.zoom;
        Rect::new(
            self.center.x - size.x / 2.0,
            self.center.y - size.y / 2.0,
            size.x,
            size.y,
        )
    }

    pub fn world(&self, screen: Vec2) -> Vec2 {
        self.center + (screen - self.bounds.center()) / self.zoom
    }

    pub fn screen(&self, world: Vec2) -> Vec2 {
        self.bounds.center() + (world - self.center) * self.zoom
    }

    pub fn overlay(&self, rect: Rect) -> Option<Rect> {
        let center = self.screen(rect.center());
        let mapped = Rect::new(
            center.x - rect.w / 2.0,
            center.y - rect.h / 2.0,
            rect.w,
            rect.h,
        );
        (self.bounds.contains(vec2(mapped.x, mapped.y))
            && self
                .bounds
                .contains(vec2(mapped.x + mapped.w, mapped.y + mapped.h)))
        .then_some(mapped)
    }

    pub fn zoom_at(&mut self, notch: f32, point: Vec2) {
        let anchor = self.world(point);
        self.zoom =
            (self.zoom * 1.24_f32.powf(notch.clamp(-4.0, 4.0))).clamp(self.fit_zoom(), 10.0);
        self.center = anchor - (point - self.bounds.center()) / self.zoom;
        self.clamp();
    }

    pub fn focus(&mut self, center: Vec2) {
        self.zoom = self.zoom.max(4.1);
        self.center = center;
        self.clamp();
    }

    pub fn reset(&mut self) {
        self.zoom = self.fit_zoom();
        self.center = self.island.center();
        self.drag = None;
    }

    pub fn begin(&mut self, point: Vec2) {
        self.drag = Some(Drag {
            start: point,
            last: point,
            moved: false,
        });
    }

    pub fn update(&mut self, point: Vec2) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        if !drag.moved && point.distance_squared(drag.start) < 36.0 {
            return;
        }
        drag.moved = true;
        self.center -= (point - drag.last) / self.zoom;
        drag.last = point;
        self.clamp();
    }

    pub fn end(&mut self, point: Vec2) -> bool {
        self.update(point);
        self.drag
            .take()
            .is_some_and(|drag| !drag.moved && self.bounds.contains(point))
    }

    pub fn cancel(&mut self) {
        self.drag = None;
    }

    fn clamp(&mut self) {
        let half = self.bounds.size() / (2.0 * self.zoom);
        let x_min = self.island.x + half.x;
        let y_min = self.island.y + half.y;
        self.center.x = self
            .center
            .x
            .clamp(x_min, (self.island.x + self.island.w - half.x).max(x_min));
        self.center.y = self
            .center
            .y
            .clamp(y_min, (self.island.y + self.island.h - half.y).max(y_min));
    }

    fn fit_zoom(&self) -> f32 {
        (self.bounds.w / self.island.w).min(self.bounds.h / self.island.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_preserves_the_pointer_anchor_and_drag_consumes_clicks() {
        let map = Rect::new(26.0, 149.0, 800.0, 600.0);
        let mut camera = MapCamera::new(map, map);
        let point = map.center() + vec2(71.0, 31.0);
        camera.zoom_at(3.0, point);
        assert!(camera.world(point).distance(point) < 0.01);
        camera.begin(point);
        let before = camera.visible();
        assert!(!camera.end(point + vec2(90.0, 30.0)));
        assert!(camera.visible().x < before.x);
        camera.begin(point);
        assert!(camera.end(point));
        camera.reset();
        assert_eq!(camera.visible(), map);
    }
}

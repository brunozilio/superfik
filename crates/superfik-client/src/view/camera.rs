//! The canvas camera: two-finger panning and pinch zoom anchored at the
//! pointer. Canvas content is laid out in canvas coordinates; the screen
//! shows `(canvas + pan) * zoom`. Pure and tested.

use superfik_motion::{Spring, SpringConfig};
use superfik_render::{Point, Rect};

pub const MIN_ZOOM: f32 = 0.4;
pub const MAX_ZOOM: f32 = 2.5;
/// Zoom factor for one keyboard step (⌘+ / ⌘−).
pub const KEY_STEP: f32 = 1.2;
/// Zoom snaps to steps this fine, so text rasterised at each zoom level
/// is reused instead of filling the glyph atlas during a pinch.
const ZOOM_STEPS: f32 = 50.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub pan: Point,
    /// The zoom in use, snapped to steps.
    pub zoom: f32,
    /// Unsnapped zoom, so many tiny pinch deltas still add up.
    raw: f32,
    /// Springs carrying the pan to a target a view asked for (a card brought
    /// into view); a gesture drops them so it never fights the glide.
    glide: Option<(Spring, Spring)>,
    /// Extra pan to the right making room for something open off a node
    /// (a picker, a sheet) that would otherwise show under the sidebar.
    /// The target is set afresh every frame from what is open, never kept:
    /// closing it brings the view back. The spring carries the view there,
    /// so it glides instead of jumping.
    shift: Spring,
    room: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self::at(Point::default(), 1.0)
    }
}

impl Camera {
    /// The pan in effect: the user's pan plus the room made this frame.
    pub fn offset(&self) -> Point {
        Point::new(self.pan.x + self.shift.value, self.pan.y)
    }

    /// Canvas position under the screen point `screen` (logical px).
    pub fn to_canvas(&self, screen: Point) -> Point {
        let pan = self.offset();
        Point::new(screen.x / self.zoom - pan.x, screen.y / self.zoom - pan.y)
    }

    /// Where a canvas rect shows on screen (logical px).
    pub fn to_screen(&self, rect: Rect) -> Rect {
        let pan = self.offset();
        Rect::new((rect.x + pan.x) * self.zoom, (rect.y + pan.y) * self.zoom, rect.w * self.zoom, rect.h * self.zoom)
    }

    /// The canvas rect covered by the screen rect `screen` (logical px).
    pub fn rect_to_canvas(&self, screen: Rect) -> Rect {
        let a = self.to_canvas(Point::new(screen.x, screen.y));
        let b = self.to_canvas(Point::new(screen.right(), screen.bottom()));
        Rect::from_points(a, b)
    }

    /// Makes room for the canvas x `canvas_x` to show right of the screen
    /// x `screen_x` without moving the user's pan: the view steps right by
    /// what is missing this frame and glides back when nothing is missing
    /// or nothing asks (`None`). (Panels open off a node against the
    /// sidebar; the nodes themselves may pass under it.)
    pub fn make_room(&mut self, canvas_x: Option<f32>, screen_x: f32) {
        self.room = canvas_x.map_or(0.0, |x| (screen_x / self.zoom - x - self.pan.x).max(0.0));
    }

    /// Keeps the canvas x `canvas_x` from showing left of the screen x
    /// `screen_x`: a pan or zoom that would carry it there is stopped at
    /// the line. (The content's right edge, a little beside the sidebar:
    /// nodes pass under it, fading, but the canvas never disappears.)
    pub fn fence(&mut self, canvas_x: f32, screen_x: f32) {
        let least = screen_x / self.zoom - canvas_x;
        if self.pan.x < least {
            self.pan.x = least;
            if let Some((x, _)) = &mut self.glide {
                *x = Spring::new(least, SpringConfig::LAYOUT);
                x.set_target(least);
            }
        }
    }

    /// Moves the canvas with the fingers by a screen-space delta.
    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.glide = None;
        self.pan = Point::new(self.pan.x + dx / self.zoom, self.pan.y + dy / self.zoom);
    }

    /// Scales by `factor`, keeping the canvas point under `screen` fixed.
    pub fn zoom_at(&mut self, factor: f32, screen: Point) {
        self.glide = None;
        let anchor = self.to_canvas(screen);
        self.raw = (self.raw * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        self.zoom = (self.raw * ZOOM_STEPS).round() / ZOOM_STEPS;
        self.pan = Point::new(screen.x / self.zoom - anchor.x, screen.y / self.zoom - anchor.y);
    }

    /// A camera at rest at `pan` and `zoom` (clamped to the range).
    pub fn at(pan: Point, zoom: f32) -> Self {
        let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        Self { pan, zoom, raw: zoom, glide: None, shift: Spring::new(0.0, SpringConfig::LAYOUT), room: 0.0 }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Glides the pan so canvas rect `rect` sits in the middle of screen
    /// `area`, keeping the zoom.
    pub fn centre_on(&mut self, rect: Rect, area: Rect) {
        let target =
            Point::new(area.center().x / self.zoom - rect.center().x, area.center().y / self.zoom - rect.center().y);
        let spring = |value: f32, to: f32| {
            let mut spring = Spring::new(value, SpringConfig::LAYOUT);
            spring.set_target(to);
            spring
        };
        self.glide = Some((spring(self.pan.x, target.x), spring(self.pan.y, target.y)));
    }

    /// Brings canvas rect `rect` into `area` (screen, logical px) with
    /// `margin` around it, without losing `keep` (the rest of the canvas)
    /// off the side: the camera zooms out first when both do not fit side
    /// by side, then glides the pan the least it takes. Nothing moves when
    /// `rect` is already in view.
    pub fn reveal(&mut self, rect: Rect, keep: Rect, area: Rect, margin: f32) {
        let shown = self.to_screen(rect).inset(-margin);
        let inside =
            shown.x >= area.x && shown.y >= area.y && shown.right() <= area.right() && shown.bottom() <= area.bottom();
        if inside {
            return;
        }
        let x = rect.x.min(keep.x);
        let both = Rect::new(x, rect.y, rect.right().max(keep.right()) - x, rect.h);
        let fits = ((area.w - margin * 2.0) / both.w).min((area.h - margin * 2.0) / both.h);
        if fits < self.zoom {
            let zoom = ((fits * ZOOM_STEPS).floor() / ZOOM_STEPS).clamp(MIN_ZOOM, MAX_ZOOM);
            // Zoom about the area's centre, so what is in view stays.
            let center = Point::new(area.x + area.w * 0.5, area.y + area.h * 0.5);
            let anchor = self.to_canvas(center);
            self.zoom = zoom;
            self.raw = zoom;
            self.pan = Point::new(center.x / zoom - anchor.x, center.y / zoom - anchor.y);
        }
        self.glide_into(rect, area, margin);
    }

    /// Glides the pan the least it takes to bring `rect` into `area`; a
    /// rect too large for it is aligned to its top-left.
    fn glide_into(&mut self, rect: Rect, area: Rect, margin: f32) {
        let shown = self.to_screen(rect);
        let shift = |start: f32, length: f32, from: f32, size: f32| {
            let (low, high) = (from + margin, from + size - margin);
            if length > high - low || start < low {
                low - start
            } else if start + length > high {
                high - (start + length)
            } else {
                0.0
            }
        };
        let dx = shift(shown.x, shown.w, area.x, area.w) / self.zoom;
        let dy = shift(shown.y, shown.h, area.y, area.h) / self.zoom;
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        let spring = |value: f32, by: f32| {
            let mut spring = Spring::new(value, SpringConfig::LAYOUT);
            spring.set_target(value + by);
            spring
        };
        self.glide = Some((spring(self.pan.x, dx), spring(self.pan.y, dy)));
    }

    pub fn step(&mut self, dt: f32) {
        self.shift.set_target(self.room);
        self.shift.step(dt);
        if let Some((x, y)) = &mut self.glide {
            x.step(dt);
            y.step(dt);
            self.pan = Point::new(x.value, y.value);
            if x.is_settled() && y.is_settled() {
                self.pan = Point::new(x.target, y.target);
                self.glide = None;
            }
        }
    }

    /// Ends a glide in flight where it was heading. Test seam only.
    #[cfg(test)]
    pub fn settle(&mut self) {
        if let Some((x, y)) = self.glide.take() {
            self.pan = Point::new(x.target, y.target);
        }
    }

    pub fn is_animating(&self) -> bool {
        self.glide.is_some() || !self.shift.is_settled()
    }
}

#[cfg(test)]
mod tests;

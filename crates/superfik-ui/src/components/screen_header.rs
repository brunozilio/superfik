//! The header of the full-window screens (review, plugins): below the
//! window's traffic lights, a back chip at the left edge, the screen's
//! title beside it and its actions laid right to left from the right edge.

use superfik_render::{Point, Rect};

use crate::components::Chip;
use crate::icons;
use crate::painter::Painter;
use crate::theme::{metrics, typography};

#[derive(Debug, Clone, Copy)]
pub struct ScreenHeader<'a> {
    pub back: &'a str,
    pub back_hovered: bool,
}

/// Where the header's parts went.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenHeaderLayout {
    pub bar: Rect,
    pub back: Rect,
    /// Vertical centre of the bar, for the actions.
    pub center_y: f32,
    /// Where the title starts.
    pub title_x: f32,
    /// Right edge for the rightmost action.
    pub actions_right: f32,
}

impl ScreenHeader<'_> {
    /// The bar of a screen covering `area`.
    pub fn bar(area: Rect) -> Rect {
        Rect::new(area.x, area.y + metrics::TITLEBAR_HEIGHT, area.w, metrics::SCREEN_HEADER)
    }

    /// The area under the header, inset by the screen padding at the sides
    /// and bottom.
    pub fn body(area: Rect) -> Rect {
        let top = Self::bar(area).bottom();
        let pad = metrics::SCREEN_PADDING;
        Rect::new(area.x + pad, top, area.w - pad * 2.0, area.bottom() - top - pad)
    }

    /// Paints the back chip; the caller lays out its actions from
    /// `actions_right` leftwards, then calls [`ScreenHeader::title`].
    pub fn paint(&self, p: &mut Painter, area: Rect) -> ScreenHeaderLayout {
        let bar = Self::bar(area);
        let center_y = bar.center().y;
        let chip =
            Chip { icon: icons::ARROW_LEFT, label: self.back, active: false, hovered: self.back_hovered, tint: None };
        let back = chip.paint(p, Point::new(bar.x + metrics::SCREEN_PADDING, center_y - metrics::CHIP_HEIGHT * 0.5));
        ScreenHeaderLayout {
            bar,
            back,
            center_y,
            title_x: back.right() + metrics::SCREEN_TITLE_GAP,
            actions_right: bar.right() - metrics::SCREEN_PADDING,
        }
    }

    /// The title from `layout.title_x` up to `right`, cut to fit.
    pub fn title(p: &mut Painter, layout: &ScreenHeaderLayout, title: &str, right: f32) {
        let width = (right - metrics::SCREEN_TITLE_GAP - layout.title_x).max(0.0);
        p.label_fit(title, typography::MODEL, layout.title_x, layout.center_y, width, p.palette().text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_starts_under_the_bar_inside_the_padding() {
        let area = Rect::new(0.0, 0.0, 1200.0, 800.0);
        let bar = ScreenHeader::bar(area);
        let body = ScreenHeader::body(area);
        assert_eq!(bar.y, metrics::TITLEBAR_HEIGHT);
        assert_eq!(body.y, bar.bottom());
        assert_eq!(body.x, metrics::SCREEN_PADDING);
        assert_eq!(body.right(), 1200.0 - metrics::SCREEN_PADDING);
    }
}

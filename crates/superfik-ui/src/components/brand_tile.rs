//! The brand tile: a plugin's or provider's artwork on a rounded tile.

use superfik_render::{Fill, Point, Quad, Rect};

use crate::Painter;
use crate::brands::Brand;
use crate::theme::metrics;

/// Official artwork on a plain light surface, or a coloured initial for
/// plugins without artwork.
#[derive(Debug, Clone, Copy)]
pub struct BrandTile<'a> {
    pub brand: Brand,
    pub name: &'a str,
}

impl BrandTile<'_> {
    pub fn paint(&self, p: &mut Painter, rect: Rect) {
        let c = self.brand.color;
        let white = superfik_render::Color::hex(0xffffff);
        let radius = rect.w * metrics::STORE_TILE_RADIUS;
        if self.brand.own_colours {
            p.quad(Quad::new(rect, radius, white));
        } else {
            p.quad(
                Quad::new(rect, radius, c)
                    .fill(Fill { top: c.mix(white, 0.14), bottom: c })
                    .border(c.mix(superfik_render::Color::hex(0x000000), 0.25).faded(0.5), 1.0),
            );
        }
        match self.brand.mark {
            Some(mark) => {
                let tint = (!self.brand.own_colours).then_some(white);
                let size = if self.brand.own_colours { metrics::STORE_BRAND_MARK } else { metrics::STORE_MARK };
                p.icon_at(mark, rect.center(), rect.w * size, tint);
            }
            None => {
                let initial = match self.brand.monogram {
                    Some(letters) => letters.to_owned(),
                    None => self.name.chars().take(1).collect::<String>().to_uppercase(),
                };
                let size = rect.w * metrics::STORE_MONOGRAM;
                let style = superfik_render::TextStyle::new(size, size * 1.2, superfik_render::FontWeight::SemiBold);
                let layout = p.layout(&initial, style, None);
                let origin = Point::new(rect.center().x - layout.width * 0.5, rect.center().y - layout.height * 0.5);
                p.text(&layout, origin, white);
            }
        }
    }
}

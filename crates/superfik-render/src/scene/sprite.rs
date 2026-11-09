//! Textured primitives: images, icons and text glyphs.

use cosmic_text::CacheKey;

use crate::color::Color;
use crate::geometry::Rect;
use crate::icons::Icon;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSprite {
    pub image: ImageId,
    pub rect: Rect,
    pub radius: f32,
    pub opacity: f32,
    pub blur: f32,
    pub clip: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconSprite {
    pub icon: Icon,
    pub rect: Rect,
    /// `Some` recolours the icon (monochrome glyphs); `None` keeps its art.
    pub tint: Option<Color>,
    pub opacity: f32,
    pub clip: Rect,
}

/// A glyph already shaped and positioned in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphSprite {
    /// Rasterization key at the device scale.
    pub key: CacheKey,
    /// Pen position in device pixels (integer-snapped by the shaper).
    pub x: i32,
    pub y: i32,
    pub color: Color,
    /// Blur radius in logical pixels (0 = sharp).
    pub blur: f32,
    pub clip: Rect,
}

/// A whole SVG document drawn into `rect`, rasterized at the device scale
/// (`crate::pictures`).
#[derive(Debug, Clone, PartialEq)]
pub struct PictureSprite {
    pub picture: crate::pictures::Picture,
    pub rect: Rect,
    pub radius: f32,
    pub opacity: f32,
    pub clip: Rect,
}

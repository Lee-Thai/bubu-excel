//! Drawing primitives on a krilla surface, in points with y going down.

use bubu_model::{BorderLine, LineStyle};
use krilla::color::rgb;
use krilla::geom::{Path, PathBuilder, Point, Rect};
use krilla::paint::{Fill, FillRule, Stroke, StrokeDash};
use krilla::surface::Surface;
use krilla::text::TextDirection;

use crate::fonts::Face;

pub const BLACK: (u8, u8, u8) = (0, 0, 0);
pub const GRIDLINE: (u8, u8, u8) = (0xD4, 0xD4, 0xD4);

/// "#RRGGBB" -> rgb, None for anything else.
pub fn parse_color(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

fn color((r, g, b): (u8, u8, u8)) -> rgb::Color {
    rgb::Color::new(r, g, b)
}

fn rect_path(x: f64, y: f64, w: f64, h: f64) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.push_rect(Rect::from_xywh(x as f32, y as f32, w as f32, h as f32)?);
    pb.finish()
}

pub fn fill_rect(s: &mut Surface, x: f64, y: f64, w: f64, h: f64, c: (u8, u8, u8)) {
    if let Some(path) = rect_path(x, y, w, h) {
        s.set_stroke(None);
        s.set_fill(Some(Fill {
            paint: color(c).into(),
            ..Default::default()
        }));
        s.draw_path(&path);
    }
}

pub fn line(
    s: &mut Surface,
    from: (f64, f64),
    to: (f64, f64),
    width: f64,
    c: (u8, u8, u8),
    dash: Option<Vec<f32>>,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(from.0 as f32, from.1 as f32);
    pb.line_to(to.0 as f32, to.1 as f32);
    let Some(path) = pb.finish() else { return };
    s.set_fill(None);
    s.set_stroke(Some(Stroke {
        paint: color(c).into(),
        width: width as f32,
        dash: dash.map(|array| StrokeDash { array, offset: 0.0 }),
        ..Default::default()
    }));
    s.draw_path(&path);
    s.set_stroke(None);
}

/// Draws a cell border from `a` to `b`. `normal` points into the cell, for the
/// second line of a double border.
pub fn border(s: &mut Surface, b: &BorderLine, a: (f64, f64), to: (f64, f64), normal: (f64, f64)) {
    let c = b.color.as_deref().and_then(parse_color).unwrap_or(BLACK);
    let (width, dash): (f64, Option<Vec<f32>>) = match b.style {
        LineStyle::Thin => (0.5, None),
        LineStyle::Medium => (1.0, None),
        LineStyle::Thick => (1.5, None),
        LineStyle::Double => (0.4, None),
        LineStyle::Dotted => (0.5, Some(vec![0.75, 0.75])),
        // Excel prints a hair line as the thinnest solid line.
        LineStyle::Hair => (0.25, None),
        LineStyle::DashDotDot => (0.5, Some(vec![6.0, 1.5, 1.5, 1.5, 1.5, 1.5])),
        LineStyle::Dashed => (0.5, Some(vec![2.25, 0.75])),
        LineStyle::MediumDashed => (1.0, Some(vec![6.0, 2.25])),
        LineStyle::DashDot => (0.5, Some(vec![6.0, 1.5, 1.5, 1.5])),
        LineStyle::MediumDashDot | LineStyle::SlantDashDot => (1.0, Some(vec![6.0, 1.5, 1.5, 1.5])),
        LineStyle::MediumDashDotDot => (1.0, Some(vec![6.0, 1.5, 1.5, 1.5, 1.5, 1.5])),
    };
    line(s, a, to, width, c, dash);
    if b.style == LineStyle::Double {
        let (nx, ny) = (normal.0 * 1.2, normal.1 * 1.2);
        line(s, (a.0 + nx, a.1 + ny), (to.0 + nx, to.1 + ny), width, c, None);
    }
}

/// Clips what follows to a rectangle until `s.pop()`.
pub fn push_clip(s: &mut Surface, x: f64, y: f64, w: f64, h: f64) -> bool {
    match rect_path(x, y, w.max(0.01), h.max(0.01)) {
        Some(path) => {
            s.push_clip_path(&path, &FillRule::NonZero);
            true
        }
        None => false,
    }
}

/// Text with its baseline at `y`.
pub fn text(s: &mut Surface, face: &Face, size: f64, x: f64, y: f64, t: &str, c: (u8, u8, u8)) {
    if t.is_empty() {
        return;
    }
    s.set_stroke(None);
    s.set_fill(Some(Fill {
        paint: color(c).into(),
        ..Default::default()
    }));
    let at = Point::from_xy(x as f32, y as f32);
    match face.glyphs(t) {
        Some(glyphs) => s.draw_glyphs(at, &glyphs, face.font.clone(), t, size as f32, false),
        None => s.draw_text(at, face.font.clone(), size as f32, t, false, TextDirection::Auto),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colours() {
        assert_eq!(parse_color("#FF0080"), Some((255, 0, 128)));
        assert_eq!(parse_color("red"), None);
    }
}

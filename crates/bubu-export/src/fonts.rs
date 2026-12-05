//! Fonts for the PDF: the cell's font from the system when installed, else
//! one of the usual fonts that has every character of the text (Vietnamese
//! included). Fonts are embedded (subset) in the PDF, so it prints the same
//! on any machine.

use std::collections::HashMap;
use std::sync::Arc;

use fontdb::{Database, Family, Query, Stretch, Style, Weight, ID};
use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

use crate::{ExportError, Result};

/// Tried in order when the cell's font is missing or lacks a character.
const FALLBACKS: &[&str] = &[
    "Arial",
    "Helvetica Neue",
    "Helvetica",
    "Segoe UI",
    "Tahoma",
    "Times New Roman",
    "Liberation Sans",
    "DejaVu Sans",
    "Arial Unicode MS",
    "Noto Sans",
];

/// Metric-compatible stand-ins for Office fonts often missing outside Windows.
fn alias(family: &str) -> Option<&'static str> {
    match family.to_ascii_lowercase().as_str() {
        "calibri" => Some("Carlito"),
        "cambria" => Some("Caladea"),
        "arial" => Some("Liberation Sans"),
        "times new roman" => Some("Liberation Serif"),
        "courier new" => Some("Liberation Mono"),
        _ => None,
    }
}

/// A font face ready to draw and measure.
#[derive(Clone)]
pub struct Face {
    data: Arc<Vec<u8>>,
    index: u32,
    pub font: Font,
    /// Ascent and descent (positive) for a 1pt size.
    pub ascent: f64,
    pub descent: f64,
}

impl Face {
    fn load(db: &Database, id: ID) -> Option<Face> {
        let (data, index) = db.with_face_data(id, |d, i| (Arc::new(d.to_vec()), i))?;
        let font = Font::new(data.clone().into(), index)?;
        let r = FontRef::from_index(&data, index).ok()?;
        let m = r.metrics(Size::unscaled(), LocationRef::default());
        let upem = f64::from(m.units_per_em.max(1));
        Some(Face {
            ascent: f64::from(m.ascent) / upem,
            descent: f64::from(m.descent).abs() / upem,
            data,
            index,
            font,
        })
    }

    fn font_ref(&self) -> Option<FontRef<'_>> {
        FontRef::from_index(&self.data, self.index).ok()
    }

    /// Whether every visible character of `text` has a glyph.
    pub fn covers(&self, text: &str) -> bool {
        let Some(r) = self.font_ref() else { return false };
        let map = r.charmap();
        text.chars()
            .filter(|c| !c.is_whitespace() && !c.is_control())
            .all(|c| map.map(c).is_some())
    }

    /// Width of `text` at `size` points.
    pub fn width(&self, text: &str, size: f64) -> f64 {
        let Some(r) = self.font_ref() else { return 0.0 };
        let map = r.charmap();
        let metrics = r.glyph_metrics(Size::new(size as f32), LocationRef::default());
        text.chars()
            .map(|c| {
                let gid = map.map(c).unwrap_or_default();
                f64::from(metrics.advance_width(gid).unwrap_or(0.0))
            })
            .sum()
    }

    /// Glyphs of `text` placed one after another by their advance widths, or
    /// None when the text needs shaping (combining marks, scripts that join
    /// letters) or a glyph is missing.
    /// Shaping every cell rebuilds the font's shaping tables each time, which
    /// made long exports slow; plain text (precomposed Vietnamese included)
    /// lays out the same without it, and matches what `width` measures.
    pub fn glyphs(&self, text: &str) -> Option<Vec<KrillaGlyph>> {
        let r = self.font_ref()?;
        let map = r.charmap();
        let upem = f32::from(
            r.metrics(Size::unscaled(), LocationRef::default())
                .units_per_em
                .max(1),
        );
        let metrics = r.glyph_metrics(Size::unscaled(), LocationRef::default());
        text.char_indices()
            .map(|(i, c)| {
                if needs_shaping(c) {
                    return None;
                }
                let gid = map.map(c)?;
                let advance = metrics.advance_width(gid).unwrap_or(0.0) / upem;
                let range = i..i + c.len_utf8();
                Some(KrillaGlyph::new(
                    GlyphId::new(gid.to_u32()),
                    advance,
                    0.0,
                    0.0,
                    0.0,
                    range,
                    None,
                ))
            })
            .collect()
    }
}

/// Whether `c` needs shaping: combining marks, and scripts other than Latin,
/// Greek and Cyrillic (Arabic, Thai, Indic... join or reorder letters).
fn needs_shaping(c: char) -> bool {
    let simple = matches!(c as u32,
        0x0000..=0x02FF | 0x0370..=0x052F | 0x1E00..=0x1FFF | 0x2000..=0x20CF | 0x2100..=0x2BFF);
    !simple
}

/// System fonts, loaded once per export.
pub struct FontBook {
    db: Database,
    loaded: HashMap<ID, Option<Face>>,
    queries: HashMap<(String, bool, bool), Option<ID>>,
}

impl FontBook {
    pub fn system() -> Self {
        let mut db = Database::new();
        db.load_system_fonts();
        // On a Mac, Office keeps Calibri, Cambria... inside its apps.
        for app in ["Microsoft Excel", "Microsoft Word", "Microsoft PowerPoint"] {
            let dir = std::path::PathBuf::from(format!("/Applications/{app}.app/Contents/Resources/DFonts"));
            if dir.is_dir() {
                db.load_fonts_dir(dir);
                break;
            }
        }
        Self {
            db,
            loaded: HashMap::new(),
            queries: HashMap::new(),
        }
    }

    fn find(&mut self, family: &str, bold: bool, italic: bool) -> Option<Face> {
        let key = (family.to_lowercase(), bold, italic);
        let id = match self.queries.get(&key) {
            Some(id) => *id,
            None => {
                let families = [Family::Name(family)];
                let query = Query {
                    families: &families,
                    weight: if bold { Weight::BOLD } else { Weight::NORMAL },
                    stretch: Stretch::Normal,
                    style: if italic { Style::Italic } else { Style::Normal },
                };
                let id = self.db.query(&query);
                self.queries.insert(key, id);
                id
            }
        }?;
        let db = &self.db;
        self.loaded
            .entry(id)
            .or_insert_with(|| Face::load(db, id))
            .clone()
    }

    /// The face to draw `text` in a cell font: the font itself, its stand-in,
    /// else the first fallback that covers the text.
    pub fn face(&mut self, family: &str, bold: bool, italic: bool, text: &str) -> Result<Face> {
        let mut first = None;
        let wanted = std::iter::once(family).chain(alias(family));
        for name in wanted.chain(FALLBACKS.iter().copied()) {
            if let Some(face) = self.find(name, bold, italic) {
                if face.covers(text) {
                    return Ok(face);
                }
                first.get_or_insert(face);
            }
        }
        if let Some(face) = first {
            return Ok(face);
        }
        // No usual font at all: any installed face.
        let ids: Vec<ID> = self.db.faces().map(|f| f.id).collect();
        for id in ids {
            let db = &self.db;
            if let Some(face) = self
                .loaded
                .entry(id)
                .or_insert_with(|| Face::load(db, id))
                .clone()
            {
                return Ok(face);
            }
        }
        Err(ExportError::NoFont)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_skips_shaping_and_keeps_widths() {
        let face = FontBook::system()
            .face("Arial", false, false, "Tổng cộng")
            .unwrap();
        let text = "Tổng cộng: 1.234,50 ₫";
        let glyphs = face
            .glyphs(text)
            .expect("precomposed Vietnamese needs no shaping");
        assert_eq!(glyphs.len(), text.chars().count());
        let sum: f64 = glyphs.iter().map(|g| f64::from(g.x_advance) * 11.0).sum();
        assert!((sum - face.width(text, 11.0)).abs() < 0.01);
        // Decomposed marks and joining scripts still go through the shaper.
        assert!(face.glyphs("Tô\u{0309}ng").is_none());
        assert!(face.glyphs("مرحبا").is_none());
    }
}

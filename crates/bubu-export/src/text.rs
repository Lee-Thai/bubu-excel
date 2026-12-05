//! Placing a cell's text: wrapping, "####" for numbers that do not fit,
//! horizontal and vertical alignment.

use bubu_model::{HAlign, VAlign};

use crate::fonts::Face;

/// Space between the cell edge and its text, in points (2px).
pub const PAD: f64 = 1.5;

/// Splits text into lines no wider than `width` (words first, then characters).
pub fn wrap(face: &Face, size: f64, text: &str, width: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if face.width(&candidate, size) <= width || line.is_empty() && face.width(word, size) <= width {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            // A word wider than the cell is cut between characters.
            for c in word.chars() {
                let mut next = line.clone();
                next.push(c);
                if !line.is_empty() && face.width(&next, size) > width {
                    lines.push(std::mem::take(&mut line));
                    line.push(c);
                } else {
                    line = next;
                }
            }
        }
        lines.push(line);
    }
    lines
}

/// "#" repeated to fill `width`, Excel's sign for a number that does not fit.
pub fn hashes(face: &Face, size: f64, width: f64) -> String {
    let one = face.width("#", size).max(0.1);
    "#".repeat(((width / one).floor() as usize).max(1))
}

/// The alignment used when the format says General: numbers right, booleans
/// and errors centred, text left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Number,
    Text,
    Other,
}

pub fn h_align(align: HAlign, kind: Kind) -> HAlign {
    match (align, kind) {
        (HAlign::General, Kind::Number) => HAlign::Right,
        (HAlign::General, Kind::Other) => HAlign::Center,
        (HAlign::General | HAlign::Fill | HAlign::Justify | HAlign::Distributed, _) => HAlign::Left,
        (HAlign::CenterContinuous, _) => HAlign::Center,
        (a, _) => a,
    }
}

/// Left edge of a line of width `w` in the box `x..x+width`.
pub fn line_x(align: HAlign, x: f64, width: f64, w: f64) -> f64 {
    match align {
        HAlign::Right => x + width - PAD - w,
        HAlign::Center => x + (width - w) / 2.0,
        _ => x + PAD,
    }
}

/// Baseline of the first of `lines` lines in the box `y..y+height`.
pub fn first_baseline(align: VAlign, face: &Face, size: f64, y: f64, height: f64, lines: usize) -> f64 {
    let line_h = line_height(face, size);
    let block = line_h * lines as f64;
    let top = match align {
        VAlign::Top => y + PAD / 2.0,
        VAlign::Center | VAlign::Justify | VAlign::Distributed => y + (height - block) / 2.0,
        VAlign::Bottom => y + height - PAD / 2.0 - block,
    };
    top + face.ascent * size
}

pub fn line_height(face: &Face, size: f64) -> f64 {
    (face.ascent + face.descent) * size
}

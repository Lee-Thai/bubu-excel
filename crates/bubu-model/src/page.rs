//! Page setup of a sheet, as Excel stores it: paper, orientation, scaling,
//! margins (in inches), centring, gridlines and manual page breaks. The print
//! area and the rows/columns repeated on every page are defined names in the
//! workbook, kept by the engine.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

/// The paper sizes offered, with Excel's `paperSize` codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Paper {
    #[default]
    A4,
    A3,
    A5,
    Letter,
    Legal,
}

impl Paper {
    pub const ALL: [Paper; 5] = [Paper::A4, Paper::A3, Paper::A5, Paper::Letter, Paper::Legal];

    /// Excel's `paperSize` code.
    pub fn code(self) -> u32 {
        match self {
            Paper::Letter => 1,
            Paper::Legal => 5,
            Paper::A3 => 8,
            Paper::A4 => 9,
            Paper::A5 => 11,
        }
    }

    /// The paper of an Excel code; None for one not offered.
    pub fn from_code(code: u32) -> Option<Paper> {
        Paper::ALL.into_iter().find(|p| p.code() == code)
    }

    /// Width and height in points, portrait.
    pub fn size_pt(self) -> (f64, f64) {
        let mm = |w: f64, h: f64| (w * 72.0 / 25.4, h * 72.0 / 25.4);
        match self {
            Paper::A4 => mm(210.0, 297.0),
            Paper::A3 => mm(297.0, 420.0),
            Paper::A5 => mm(148.0, 210.0),
            Paper::Letter => (612.0, 792.0),
            Paper::Legal => (612.0, 1008.0),
        }
    }
}

/// How the sheet is scaled on paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Scaling {
    /// Percent of the normal size (Excel allows 10 to 400).
    Percent { percent: u32 },
    /// As large as possible while fitting this many pages across and down;
    /// 0 means no limit in that direction.
    Fit { wide: u32, tall: u32 },
}

impl Default for Scaling {
    fn default() -> Self {
        Scaling::Percent { percent: 100 }
    }
}

/// Margins in inches, as stored in xlsx (`pageMargins`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub header: f64,
    pub footer: f64,
}

impl Default for Margins {
    /// Excel's "Normal" margins.
    fn default() -> Self {
        Margins {
            left: 0.7,
            right: 0.7,
            top: 0.75,
            bottom: 0.75,
            header: 0.3,
            footer: 0.3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSetup {
    pub paper: Paper,
    pub orientation: Orientation,
    pub scaling: Scaling,
    pub margins: Margins,
    pub center_horizontally: bool,
    pub center_vertically: bool,
    pub gridlines: bool,
    /// Manual breaks: a new page starts after each of these rows (1-based), ascending.
    pub row_breaks: Vec<u32>,
    /// Manual breaks: a new page starts after each of these columns (1-based), ascending.
    pub col_breaks: Vec<u32>,
    /// Excel header and footer codes (`&L`, `&C`, `&R`, `&P`, `&N`...). A sheet
    /// with no `<headerFooter>` in its file gets DEFAULT_FOOTER; the user can
    /// change or clear it in the page setup dialog.
    #[serde(default)]
    pub header: String,
    #[serde(default)]
    pub footer: String,
    /// Number of the first page; None for automatic (1).
    pub first_page_number: Option<u32>,
}

/// Footer of a sheet that has none in its file: "Trang 1 / 5" centred.
pub const DEFAULT_FOOTER: &str = "&CTrang &P / &N";

impl Default for PageSetup {
    fn default() -> Self {
        Self {
            paper: Paper::default(),
            orientation: Orientation::default(),
            scaling: Scaling::default(),
            margins: Margins::default(),
            center_horizontally: false,
            center_vertically: false,
            gridlines: false,
            row_breaks: Vec::new(),
            col_breaks: Vec::new(),
            header: String::new(),
            footer: DEFAULT_FOOTER.to_string(),
            first_page_number: None,
        }
    }
}

impl PageSetup {
    /// Paper width and height in points, turned for the orientation.
    pub fn paper_pt(&self) -> (f64, f64) {
        let (w, h) = self.paper.size_pt();
        match self.orientation {
            Orientation::Portrait => (w, h),
            Orientation::Landscape => (h, w),
        }
    }
}

/// Rows and columns printed at the top and left of every page (1-based, inclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintTitles {
    pub rows: Option<(u32, u32)>,
    pub cols: Option<(u32, u32)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_landscape_is_wider_than_tall() {
        let setup = PageSetup {
            orientation: Orientation::Landscape,
            ..Default::default()
        };
        let (w, h) = setup.paper_pt();
        assert!((w - 841.89).abs() < 0.01 && (h - 595.28).abs() < 0.01);
        assert_eq!(Paper::from_code(9), Some(Paper::A4));
        assert_eq!(Paper::from_code(70), None);
    }
}

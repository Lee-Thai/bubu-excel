//! Cell formatting, independent of the engine. Colours are "#RRGGBB" strings,
//! already resolved from theme colours and tints. Serialised in camelCase for the UI.

use serde::{Deserialize, Deserializer, Serialize};

/// For `Option<Option<T>>` fields: a missing field is None (leave as is),
/// `null` is Some(None) (remove).
fn set_or_clear<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HAlign {
    #[default]
    General,
    Left,
    Center,
    Right,
    Fill,
    Justify,
    CenterContinuous,
    Distributed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VAlign {
    Top,
    Center,
    #[default]
    Bottom,
    Justify,
    Distributed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LineStyle {
    Thin,
    Medium,
    Thick,
    Double,
    Dotted,
    Hair,
    Dashed,
    MediumDashed,
    DashDot,
    MediumDashDot,
    DashDotDot,
    MediumDashDotDot,
    SlantDashDot,
}

impl LineStyle {
    /// The style named in xlsx (`<left style="...">`); None for "none" or an unknown name.
    pub fn from_xlsx(name: &str) -> Option<LineStyle> {
        Some(match name {
            "thin" => LineStyle::Thin,
            "medium" => LineStyle::Medium,
            "thick" => LineStyle::Thick,
            "double" => LineStyle::Double,
            "dotted" => LineStyle::Dotted,
            "hair" => LineStyle::Hair,
            "dashed" => LineStyle::Dashed,
            "mediumDashed" => LineStyle::MediumDashed,
            "dashDot" => LineStyle::DashDot,
            "mediumDashDot" => LineStyle::MediumDashDot,
            "dashDotDot" => LineStyle::DashDotDot,
            "mediumDashDotDot" => LineStyle::MediumDashDotDot,
            "slantDashDot" => LineStyle::SlantDashDot,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BorderLine {
    pub style: LineStyle,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Borders {
    pub left: Option<BorderLine>,
    pub right: Option<BorderLine>,
    pub top: Option<BorderLine>,
    pub bottom: Option<BorderLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellStyle {
    pub font_name: String,
    /// Font size in points.
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: Option<String>,
    pub fill: Option<String>,
    pub h_align: HAlign,
    pub v_align: VAlign,
    pub wrap: bool,
    /// Excel number format code ("general", "#,##0", "dd/mm/yyyy"...).
    pub num_fmt: String,
    pub borders: Borders,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            font_name: "Calibri".into(),
            font_size: 11.0,
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            color: None,
            fill: None,
            h_align: HAlign::General,
            v_align: VAlign::Bottom,
            wrap: false,
            num_fmt: "general".into(),
            borders: Borders::default(),
        }
    }
}

/// A formatting change: only the `Some` fields are applied, everything else on
/// the cell is kept (so theme colours and other settings survive untouched).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StylePatch {
    pub font_name: Option<String>,
    pub font_size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    /// Some(None) removes the colour.
    #[serde(default, deserialize_with = "set_or_clear")]
    pub color: Option<Option<String>>,
    #[serde(default, deserialize_with = "set_or_clear")]
    pub fill: Option<Option<String>>,
    pub h_align: Option<HAlign>,
    pub v_align: Option<VAlign>,
    pub wrap: Option<bool>,
    pub num_fmt: Option<String>,
    #[serde(default, deserialize_with = "set_or_clear")]
    pub border_left: Option<Option<BorderLine>>,
    #[serde(default, deserialize_with = "set_or_clear")]
    pub border_right: Option<Option<BorderLine>>,
    #[serde(default, deserialize_with = "set_or_clear")]
    pub border_top: Option<Option<BorderLine>>,
    #[serde(default, deserialize_with = "set_or_clear")]
    pub border_bottom: Option<Option<BorderLine>>,
}

//! Conditional formatting as the UI sees it: the kinds of rule the dialog can
//! create, plus a description of the others found in files (kept and drawn,
//! but not editable). Colours are "#RRGGBB". Serialised in camelCase.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CompareOp {
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
    Between,
    NotBetween,
}

/// What a rule tests. Values and formulas are written as in a cell, in English
/// (`100`, `$B$1`, `=$C2>0`); a formula is relative to the top-left cell of the range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CondRule {
    /// Values that appear more than once in the range (text ignoring case).
    Duplicate,
    /// Values that appear only once.
    Unique,
    /// Numbers compared with one value, or two for Between / NotBetween.
    Compare {
        op: CompareOp,
        value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        value2: Option<String>,
    },
    /// Cells for which the formula is TRUE.
    Formula { formula: String },
    /// A bar across the cell, as long as the number relative to the range.
    DataBar { color: String },
    /// A rule from a file that the dialog does not edit (colour scale, icons...).
    Other { name: String },
}

/// The formatting a rule applies to the cells it matches.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CondHighlight {
    pub fill: Option<String>,
    pub font_color: Option<String>,
    #[serde(default)]
    pub bold: bool,
}

/// One rule of a sheet, as listed in the dialog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CondFormat {
    /// Identifies the rule for deletion; changes when rules are added or deleted.
    pub index: usize,
    /// "A1:B10 D2:D20"
    pub range: String,
    pub rule: CondRule,
    /// None for data bars and the rules listed as Other.
    pub highlight: Option<CondHighlight>,
}

/// A data bar to draw in a cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataBar {
    pub color: String,
    pub negative_color: String,
    /// Where the bar ends, 0..1 of the cell width: the number's place between
    /// the smallest and largest of the range. The bar runs from `axis` to here.
    pub value: f64,
    /// Where zero is, 0..1 of the cell width (0 when the range has no negatives).
    pub axis: f64,
    pub gradient: bool,
    pub show_value: bool,
}

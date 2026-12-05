//! Conditional formatting: IronCalc reads, evaluates and saves the rules; this
//! converts them to and from bubu-model's `CondRule` for the UI, and gives the
//! look of a cell with its rules applied (docs/decisions/0017).

use bubu_model::{
    column_to_letters, CellAddr, CellRange, CellStyle, CompareOp, CondFormat, CondHighlight, CondRule,
    DataBar,
};
use ironcalc::base::cf_types::{CfRule, CfRuleInput, ValueOperator};
use ironcalc::base::types::{Color, Dxf, DxfFont, Fill};

use crate::style::{color_to, LAST_COL, LAST_ROW};
use crate::{Engine, EngineError, Result};

fn op_to(op: CompareOp) -> ValueOperator {
    match op {
        CompareOp::Greater => ValueOperator::GreaterThan,
        CompareOp::GreaterOrEqual => ValueOperator::GreaterThanOrEqual,
        CompareOp::Less => ValueOperator::LessThan,
        CompareOp::LessOrEqual => ValueOperator::LessThanOrEqual,
        CompareOp::Equal => ValueOperator::Equal,
        CompareOp::NotEqual => ValueOperator::NotEqual,
        CompareOp::Between => ValueOperator::Between,
        CompareOp::NotBetween => ValueOperator::NotBetween,
    }
}

fn op_from(op: &ValueOperator) -> CompareOp {
    match op {
        ValueOperator::GreaterThan => CompareOp::Greater,
        ValueOperator::GreaterThanOrEqual => CompareOp::GreaterOrEqual,
        ValueOperator::LessThan => CompareOp::Less,
        ValueOperator::LessThanOrEqual => CompareOp::LessOrEqual,
        ValueOperator::Equal => CompareOp::Equal,
        ValueOperator::NotEqual => CompareOp::NotEqual,
        ValueOperator::Between => CompareOp::Between,
        ValueOperator::NotBetween => CompareOp::NotBetween,
    }
}

/// "A1:B10", "C3", "B1:B1048576". Rows and columns from 1.
pub(crate) fn range_ref(r: &CellRange) -> String {
    let first = format!("{}{}", column_to_letters(r.first_col), r.first_row);
    if r.first_row == r.last_row && r.first_col == r.last_col {
        return first;
    }
    let last_row = r.last_row.min(LAST_ROW);
    let last_col = r.last_col.min(LAST_COL);
    format!("{first}:{}{last_row}", column_to_letters(last_col))
}

/// A formula as IronCalc stores it in a rule: without the leading "=".
fn bare(formula: &str) -> String {
    formula.trim().trim_start_matches('=').trim().to_string()
}

fn dxf_of(h: &CondHighlight) -> Dxf {
    let font_color = color_to(&h.font_color);
    let font = (h.bold || font_color != Color::None).then(|| DxfFont {
        b: h.bold.then_some(true),
        color: font_color,
        ..Default::default()
    });
    let fill = color_to(&h.fill);
    Dxf {
        font,
        fill: (fill != Color::None).then_some(Fill { color: fill }),
        ..Default::default()
    }
}

fn rule_input(rule: &CondRule, h: &CondHighlight) -> Result<CfRuleInput> {
    let format = dxf_of(h);
    let input = match rule {
        CondRule::Duplicate => CfRuleInput::DuplicateValues {
            format,
            stop_if_true: false,
        },
        CondRule::Unique => CfRuleInput::UniqueValues {
            format,
            stop_if_true: false,
        },
        CondRule::Compare { op, value, value2 } => {
            let two = matches!(op, CompareOp::Between | CompareOp::NotBetween);
            if bare(value).is_empty() || (two && value2.as_deref().map(bare).unwrap_or_default().is_empty()) {
                return Err(EngineError::Engine("thiếu giá trị để so sánh".into()));
            }
            CfRuleInput::CellIs {
                operator: op_to(*op),
                formula: bare(value),
                formula2: if two { value2.as_deref().map(bare) } else { None },
                format,
                stop_if_true: false,
            }
        }
        CondRule::Formula { formula } => {
            if bare(formula).is_empty() {
                return Err(EngineError::Engine("thiếu công thức".into()));
            }
            CfRuleInput::Formula {
                formula: bare(formula),
                format,
                stop_if_true: false,
            }
        }
        CondRule::DataBar { color } => {
            let positive = color_to(&Some(color.clone()));
            if positive == Color::None {
                return Err(EngineError::Engine(format!("màu không hợp lệ: {color}")));
            }
            CfRuleInput::DataBar {
                min: None,
                max: None,
                positive_color: positive,
                negative_color: Color::Rgb("#FF0000".into()),
                is_gradient: true,
                show_value: true,
            }
        }
        CondRule::Other { .. } => {
            return Err(EngineError::Engine("không tạo được loại quy tắc này".into()));
        }
    };
    Ok(input)
}

fn name_of(rule: &CfRule) -> &'static str {
    match rule {
        CfRule::ColorScale { .. } => "colorScale",
        CfRule::Text { .. } => "text",
        CfRule::TimePeriod { .. } => "timePeriod",
        CfRule::Blanks { .. } => "blanks",
        CfRule::NotBlanks { .. } => "notBlanks",
        CfRule::Errors { .. } => "errors",
        CfRule::NoErrors { .. } => "noErrors",
        CfRule::AboveAverage { .. } => "aboveAverage",
        CfRule::BelowAverage { .. } => "belowAverage",
        CfRule::Top10 { .. } => "top10",
        CfRule::Bottom10 { .. } => "bottom10",
        CfRule::IconSet { .. } => "iconSet",
        CfRule::IconRating { .. } => "iconRating",
        _ => "other",
    }
}

impl Engine {
    /// How a cell looks with the conditional formatting of the last
    /// recalculation applied: its style, and a data bar if a rule draws one.
    pub fn cell_look(&self, addr: CellAddr) -> Result<(CellStyle, Option<DataBar>)> {
        let ext = self
            .model()
            .get_extended_style_for_cell(addr.sheet, addr.row as i32, addr.col as i32)
            .map_err(EngineError::Engine)?;
        let bar = ext.data_bar.map(|b| DataBar {
            color: self.rgb(&b.positive_color).unwrap_or_else(|| "#638EC6".into()),
            negative_color: self.rgb(&b.negative_color).unwrap_or_else(|| "#FF0000".into()),
            value: b.value,
            axis: b.axis_position,
            gradient: b.is_gradient,
            show_value: b.show_value,
        });
        Ok((self.style_view(&ext.style), bar))
    }

    /// The rules of a sheet, highest priority first.
    pub fn conditional_formats(&self, sheet: u32) -> Result<Vec<CondFormat>> {
        let list = self
            .user
            .get_conditional_formatting_list(sheet)
            .map_err(EngineError::Engine)?;
        let mut out = Vec::with_capacity(list.len());
        for view in list {
            let highlight = self
                .user
                .get_dxf_for_conditional_formatting(sheet, view.index as u32)
                .map_err(EngineError::Engine)?
                .map(|dxf| CondHighlight {
                    fill: dxf.fill.as_ref().and_then(|f| self.rgb(&f.color)),
                    font_color: dxf.font.as_ref().and_then(|f| self.rgb(&f.color)),
                    bold: dxf.font.as_ref().and_then(|f| f.b).unwrap_or(false),
                });
            let rule = match &view.cf_rule {
                CfRule::DuplicateValues { .. } => CondRule::Duplicate,
                CfRule::UniqueValues { .. } => CondRule::Unique,
                CfRule::CellIs {
                    operator,
                    formula,
                    formula2,
                    ..
                } => CondRule::Compare {
                    op: op_from(operator),
                    value: formula.clone(),
                    value2: formula2.clone(),
                },
                CfRule::Formula { formula, .. } => CondRule::Formula {
                    formula: format!("={formula}"),
                },
                CfRule::DataBar { positive_color, .. } => CondRule::DataBar {
                    color: self.rgb(positive_color).unwrap_or_else(|| "#638EC6".into()),
                },
                other => CondRule::Other {
                    name: name_of(other).into(),
                },
            };
            let highlight = match rule {
                CondRule::DataBar { .. } | CondRule::Other { .. } => None,
                _ => highlight,
            };
            out.push(CondFormat {
                index: view.index,
                range: view.range,
                rule,
                highlight,
            });
        }
        Ok(out)
    }

    /// Adds a rule over `ranges` (all on one sheet), as one undo step.
    pub fn add_conditional_format(
        &mut self,
        ranges: &[CellRange],
        rule: &CondRule,
        highlight: &CondHighlight,
    ) -> Result<()> {
        let Some(sheet) = ranges.first().map(|r| r.sheet) else {
            return Ok(());
        };
        let input = rule_input(rule, highlight)?;
        let sqref = ranges.iter().map(range_ref).collect::<Vec<_>>().join(" ");
        self.user
            .add_conditional_formatting(sheet, &sqref, input)
            .map_err(EngineError::Engine)?;
        self.cf_stale = true;
        Ok(())
    }

    /// Deletes the rule `index` (from `conditional_formats`) of a sheet.
    pub fn delete_conditional_format(&mut self, sheet: u32, index: usize) -> Result<()> {
        self.user
            .delete_conditional_formatting(sheet, index as u32)
            .map_err(EngineError::Engine)?;
        self.cf_stale = true;
        Ok(())
    }

    /// Re-applies the rules to the current values (after a partial recalculation,
    /// which leaves them as they were).
    pub(crate) fn refresh_conditional_formats(&mut self) {
        self.cf_stale = false;
        self.model_mut().evaluate_conditional_formatting();
    }
}

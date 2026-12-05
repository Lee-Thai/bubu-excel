//! Checks a formula before it is written to a cell, so the app can explain the
//! problem instead of silently storing #ERROR! or #REF! (Sprint 5 error dialogs).

use bubu_model::{CellAddr, CellValue, ErrorKind};
use ironcalc::base::expressions::parser::Node;

use crate::Engine;

/// Why a typed formula should not be accepted as is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormulaProblem {
    /// The formula does not parse. (IronCalc's error positions are not reliable,
    /// so none is reported.)
    Syntax,
    /// The formula refers to a sheet that does not exist.
    MissingSheet(String),
    /// The cell is part of a legacy (Ctrl+Shift+Enter) array of several cells,
    /// which Excel only lets you change as a whole.
    PartOfArray,
}

impl Engine {
    /// Checks what the user typed into `addr` without changing the workbook.
    /// Text that is not a formula never has a problem.
    pub fn check_input(&mut self, addr: CellAddr, input: &str) -> Option<FormulaProblem> {
        if self.in_legacy_array(addr) {
            return Some(FormulaProblem::PartOfArray);
        }
        let body = input.strip_prefix('=')?;
        if body.trim().is_empty() {
            return None;
        }
        let node = self
            .model_mut()
            .parse_formula(addr.sheet, addr.row as i32, addr.col as i32, body)
            .ok()?;
        let sheets: Vec<String> = self.sheet_names().iter().map(|n| n.to_lowercase()).collect();
        find_problem(&node, &sheets)
    }

    /// Whether the cell's formula is part of a circular reference (after recalculation).
    pub fn is_circular(&self, addr: CellAddr) -> bool {
        matches!(self.value(addr), Ok(CellValue::Error(ErrorKind::Circ)))
    }
}

fn find_problem(node: &Node, sheets: &[String]) -> Option<FormulaProblem> {
    match node {
        Node::ParseErrorKind { .. } => Some(FormulaProblem::Syntax),
        Node::WrongReferenceKind {
            sheet_name: Some(name),
            ..
        }
        | Node::WrongRangeKind {
            sheet_name: Some(name),
            ..
        } if !sheets.contains(&name.to_lowercase()) => Some(FormulaProblem::MissingSheet(name.clone())),
        _ => children(node).into_iter().find_map(|c| find_problem(c, sheets)),
    }
}

fn children(node: &Node) -> Vec<&Node> {
    match node {
        Node::FunctionKind { args, .. } | Node::NamedFunctionKind { args, .. } => args.iter().collect(),
        Node::LambdaCallKind { lambda, args } => {
            std::iter::once(lambda.as_ref()).chain(args.iter()).collect()
        }
        Node::LambdaDefKind { body, .. } => vec![body],
        Node::OpConcatenateKind { left, right }
        | Node::OpSumKind { left, right, .. }
        | Node::OpProductKind { left, right, .. }
        | Node::OpPowerKind { left, right }
        | Node::CompareKind { left, right, .. }
        | Node::OpRangeKind { left, right } => vec![left, right],
        Node::UnaryKind { right, .. } => vec![right],
        Node::ImplicitIntersection { child, .. } | Node::SpillRangeOperator { child } => vec![child],
        _ => Vec::new(),
    }
}

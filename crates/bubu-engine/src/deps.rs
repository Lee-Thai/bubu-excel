//! Dependency graph between formula cells, so that after each edit only the
//! affected cells are recalculated (see docs/decisions/0006-ironcalc-vendored.md).
//!
//! Built from the formula trees IronCalc has already parsed (`parsed_formulas`).
//! Cells whose references cannot be known in advance (OFFSET, INDIRECT, defined
//! names, TODAY...) are treated as "always recalculate" so nothing is ever missed.

use std::collections::{HashMap, HashSet, VecDeque};

use ironcalc::base::expressions::parser::Node;
use ironcalc::base::Model;

/// Cell position as IronCalc sees it: (sheet, row, column), rows and columns from 1.
pub(crate) type Pos = (u32, i32, i32);

/// Ranges wider than this many columns go in one shared list instead of per-column buckets.
const WIDE_COLS: i32 = 64;
const LAST_ROW: i32 = 1_048_576;
const LAST_COL: i32 = 16_384;

/// Functions whose result changes over time or that read cells not named in their arguments.
const VOLATILE: &[&str] = &[
    "Today",
    "Now",
    "Rand",
    "Randbetween",
    "Offset",
    "Indirect",
    "Cell",
    "Info",
];
/// Functions giving a different result on every calculation (date/time, random): not compared with Excel.
const TIME_OR_RANDOM: &[&str] = &["Today", "Now", "Rand", "Randbetween"];

/// Formulas reading the same [first, last] rows of one column (`DepGraph::spans`).
struct SpanGroup {
    row1: i32,
    row2: i32,
    ids: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    sheet: u32,
    row1: i32,
    col1: i32,
    row2: i32,
    col2: i32,
}

impl Rect {
    fn contains(&self, (sheet, row, col): Pos) -> bool {
        self.sheet == sheet
            && (self.row1..=self.row2).contains(&row)
            && (self.col1..=self.col2).contains(&col)
    }
}

#[derive(Default)]
pub(crate) struct DepGraph {
    /// Formula cells by id.
    formulas: Vec<Pos>,
    ids: HashMap<Pos, u32>,
    /// Single-cell references: cell read -> formulas reading it.
    point: HashMap<Pos, Vec<u32>>,
    /// Narrow ranges, bucketed by (sheet, column): indexes into `spans`. Formulas
    /// reading the same rows share one group (a ledger has thousands of
    /// `COUNTIF($B:$B,B2)`), so a group is checked, and its formulas queued,
    /// once per edit instead of once per changed cell.
    columns: HashMap<(u32, i32), Vec<u32>>,
    spans: Vec<SpanGroup>,
    span_ids: HashMap<(u32, i32, i32, i32), u32>,
    /// Wide ranges.
    wide: Vec<(Rect, u32)>,
    /// Formulas that must always be recalculated.
    volatile: Vec<u32>,
    /// Formulas using date/time or random numbers.
    time_or_random: Vec<u32>,
}

impl DepGraph {
    pub(crate) fn build(model: &Model) -> Self {
        let mut graph = DepGraph::default();
        for (sheet, ws) in model.workbook.worksheets.iter().enumerate() {
            let sheet = sheet as u32;
            let Some(parsed) = model.parsed_formulas.get(sheet as usize) else {
                continue;
            };
            for (row, col, cell) in ws.sheet_data.cells() {
                let Some(index) = cell.get_formula() else {
                    continue;
                };
                let Some((node, _)) = parsed.get(index as usize) else {
                    continue;
                };
                let pos = (sheet, row, col);
                let id = graph.formulas.len() as u32;
                graph.formulas.push(pos);
                graph.ids.insert(pos, id);
                let mut refs = Refs {
                    at: pos,
                    rects: Vec::new(),
                    volatile: false,
                    time_or_random: false,
                };
                refs.walk(node);
                if refs.volatile {
                    graph.volatile.push(id);
                }
                if refs.time_or_random {
                    graph.time_or_random.push(id);
                }
                for rect in refs.rects {
                    graph.add(rect, id);
                }
            }
        }
        graph
    }

    fn add(&mut self, r: Rect, id: u32) {
        if r.row1 == r.row2 && r.col1 == r.col2 {
            self.point.entry((r.sheet, r.row1, r.col1)).or_default().push(id);
        } else if r.col2 - r.col1 < WIDE_COLS {
            for col in r.col1..=r.col2 {
                let key = (r.sheet, col, r.row1, r.row2);
                let group = match self.span_ids.get(&key) {
                    Some(&g) => g,
                    None => {
                        let g = self.spans.len() as u32;
                        self.spans.push(SpanGroup {
                            row1: r.row1,
                            row2: r.row2,
                            ids: Vec::new(),
                        });
                        self.span_ids.insert(key, g);
                        self.columns.entry((r.sheet, col)).or_default().push(g);
                        g
                    }
                };
                self.spans[group as usize].ids.push(id);
            }
        } else {
            self.wide.push((r, id));
        }
    }

    pub(crate) fn formula_count(&self) -> usize {
        self.formulas.len()
    }

    /// The formulas reading `pos`. Span groups already in `fired` were queued
    /// earlier in the same closure and are skipped.
    fn dependents(&self, pos: Pos, out: &mut Vec<u32>, fired: &mut [bool]) {
        if let Some(ids) = self.point.get(&pos) {
            out.extend_from_slice(ids);
        }
        if let Some(groups) = self.columns.get(&(pos.0, pos.2)) {
            for &g in groups {
                let span = &self.spans[g as usize];
                if !fired[g as usize] && (span.row1..=span.row2).contains(&pos.1) {
                    fired[g as usize] = true;
                    out.extend_from_slice(&span.ids);
                }
            }
        }
        out.extend(self.wide.iter().filter(|(r, _)| r.contains(pos)).map(|w| w.1));
    }

    /// Formula cells to recalculate when the `changed` cells change: the cells themselves (if they
    /// are formulas), every direct or indirect dependent, and the "always recalculate" cells.
    pub(crate) fn dirty(&self, changed: &[Pos]) -> Vec<Pos> {
        self.closure(&self.volatile, changed)
    }

    /// Formula cells using date/time or random numbers, or depending (indirectly) on such a cell.
    pub(crate) fn time_or_random(&self) -> HashSet<Pos> {
        self.closure(&self.time_or_random, &[]).into_iter().collect()
    }

    /// The `seeds` formulas, the `changed` cells (if formulas) and every cell depending on them.
    fn closure(&self, seeds: &[u32], changed: &[Pos]) -> Vec<Pos> {
        let mut marked: HashSet<u32> = HashSet::new();
        let mut queue: VecDeque<Pos> = changed.iter().copied().collect();
        let mut next = Vec::new();
        let mut fired = vec![false; self.spans.len()];
        for &id in seeds {
            if marked.insert(id) {
                queue.push_back(self.formulas[id as usize]);
            }
        }
        for pos in changed {
            if let Some(&id) = self.ids.get(pos) {
                marked.insert(id);
            }
        }
        while let Some(pos) = queue.pop_front() {
            next.clear();
            self.dependents(pos, &mut next, &mut fired);
            for &id in &next {
                if marked.insert(id) {
                    queue.push_back(self.formulas[id as usize]);
                }
            }
        }
        let mut out: Vec<Pos> = marked.into_iter().map(|id| self.formulas[id as usize]).collect();
        out.sort_unstable();
        out
    }
}

/// Collects the ranges a formula reads, with relative references resolved to absolute ones.
struct Refs {
    at: Pos,
    rects: Vec<Rect>,
    volatile: bool,
    time_or_random: bool,
}

impl Refs {
    fn resolve(&self, row: i32, col: i32, abs_row: bool, abs_col: bool) -> (i32, i32) {
        let r = if abs_row { row } else { row + self.at.1 };
        let c = if abs_col { col } else { col + self.at.2 };
        (r.clamp(1, LAST_ROW), c.clamp(1, LAST_COL))
    }

    /// The range of a reference node (cell or range), None if it is not a reference.
    fn rect_of(&self, node: &Node) -> Option<Rect> {
        match node {
            Node::ReferenceKind {
                sheet_index,
                absolute_row,
                absolute_column,
                row,
                column,
                ..
            } => {
                let (r, c) = self.resolve(*row, *column, *absolute_row, *absolute_column);
                Some(Rect {
                    sheet: *sheet_index,
                    row1: r,
                    col1: c,
                    row2: r,
                    col2: c,
                })
            }
            Node::RangeKind {
                sheet_index,
                absolute_row1,
                absolute_column1,
                row1,
                column1,
                absolute_row2,
                absolute_column2,
                row2,
                column2,
                ..
            } => {
                let (ra, ca) = self.resolve(*row1, *column1, *absolute_row1, *absolute_column1);
                let (rb, cb) = self.resolve(*row2, *column2, *absolute_row2, *absolute_column2);
                Some(Rect {
                    sheet: *sheet_index,
                    row1: ra.min(rb),
                    col1: ca.min(cb),
                    row2: ra.max(rb),
                    col2: ca.max(cb),
                })
            }
            _ => None,
        }
    }

    fn walk(&mut self, node: &Node) {
        match node {
            Node::ReferenceKind { .. } | Node::RangeKind { .. } => {
                if let Some(r) = self.rect_of(node) {
                    self.rects.push(r);
                }
            }
            Node::FunctionKind { kind, args } => {
                let name = format!("{kind:?}");
                if VOLATILE.contains(&name.as_str()) {
                    self.volatile = true;
                }
                if TIME_OR_RANDOM.contains(&name.as_str()) {
                    self.time_or_random = true;
                }
                // SUMIF/AVERAGEIF(range, criteria, sum_range): Excel stretches sum_range
                // to the size of the criteria range.
                if matches!(name.as_str(), "Sumif" | "Averageif") && args.len() == 3 {
                    if let (Some(a), Some(s)) = (self.rect_of(&args[0]), self.rect_of(&args[2])) {
                        self.rects.push(Rect {
                            sheet: s.sheet,
                            row1: s.row1,
                            col1: s.col1,
                            row2: (s.row1 + (a.row2 - a.row1)).max(s.row2).min(LAST_ROW),
                            col2: (s.col1 + (a.col2 - a.col1)).max(s.col2).min(LAST_COL),
                        });
                    }
                }
                args.iter().for_each(|a| self.walk(a));
            }
            Node::NamedFunctionKind { args, .. } => args.iter().for_each(|a| self.walk(a)),
            Node::LambdaCallKind { lambda, args } => {
                self.walk(lambda);
                args.iter().for_each(|a| self.walk(a));
            }
            Node::LambdaDefKind { body, .. } => self.walk(body),
            Node::OpConcatenateKind { left, right }
            | Node::OpSumKind { left, right, .. }
            | Node::OpProductKind { left, right, .. }
            | Node::OpPowerKind { left, right }
            | Node::CompareKind { left, right, .. } => {
                self.walk(left);
                self.walk(right);
            }
            Node::UnaryKind { right, .. } => self.walk(right),
            Node::ImplicitIntersection { child, .. } => self.walk(child),
            // Dynamic ranges (A1:INDEX(...)), defined names, tables, spill ranges:
            // the cells read are not known in advance, so always recalculate.
            Node::OpRangeKind { left, right } => {
                self.volatile = true;
                self.walk(left);
                self.walk(right);
            }
            Node::SpillRangeOperator { child } => {
                self.volatile = true;
                self.walk(child);
            }
            Node::DefinedNameKind(_) | Node::TableNameKind(_) => self.volatile = true,
            Node::BooleanKind(_)
            | Node::NumberKind(_)
            | Node::StringKind(_)
            | Node::WrongReferenceKind { .. }
            | Node::WrongRangeKind { .. }
            | Node::ArrayKind(_)
            | Node::NamedVariableKind { .. }
            | Node::ErrorKind(_)
            | Node::ParseErrorKind { .. }
            | Node::EmptyArgKind => {}
        }
    }
}

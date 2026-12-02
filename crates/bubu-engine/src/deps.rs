//! Đồ thị phụ thuộc giữa các ô công thức, để sau mỗi lần sửa chỉ tính lại
//! những ô bị ảnh hưởng (xem docs/decisions/0006-ironcalc-vendored.md).
//!
//! Đồ thị dựng từ cây công thức IronCalc đã phân tích (`parsed_formulas`).
//! Ô nào có tham chiếu không xác định được trước (OFFSET, INDIRECT, tên định
//! nghĩa, TODAY...) thì coi là "luôn tính lại" để không bao giờ thiếu.

use std::collections::{HashMap, HashSet, VecDeque};

use ironcalc::base::expressions::parser::Node;
use ironcalc::base::Model;

/// Vị trí ô theo IronCalc: (sheet, hàng, cột), hàng cột tính từ 1.
pub(crate) type Pos = (u32, i32, i32);

/// Vùng rộng hơn số cột này thì không chia theo cột mà để chung một danh sách.
const WIDE_COLS: i32 = 64;
const LAST_ROW: i32 = 1_048_576;
const LAST_COL: i32 = 16_384;

/// Hàm cho kết quả đổi theo thời gian hoặc đọc ô không nằm trong đối số.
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
/// Hàm cho kết quả khác nhau mỗi lần tính (ngày giờ, ngẫu nhiên): không so với Excel.
const TIME_OR_RANDOM: &[&str] = &["Today", "Now", "Rand", "Randbetween"];

/// Đoạn hàng [đầu, cuối] trong một cột mà một công thức đọc.
type RowSpan = (i32, i32, u32);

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
    /// Ô công thức theo id.
    formulas: Vec<Pos>,
    ids: HashMap<Pos, u32>,
    /// Tham chiếu một ô: ô bị đọc -> các công thức đọc nó.
    point: HashMap<Pos, Vec<u32>>,
    /// Vùng hẹp, chia theo (sheet, cột): (hàng đầu, hàng cuối, công thức).
    columns: HashMap<(u32, i32), Vec<RowSpan>>,
    /// Vùng rộng.
    wide: Vec<(Rect, u32)>,
    /// Công thức luôn phải tính lại.
    volatile: Vec<u32>,
    /// Công thức dùng ngày giờ hoặc số ngẫu nhiên.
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
                self.columns
                    .entry((r.sheet, col))
                    .or_default()
                    .push((r.row1, r.row2, id));
            }
        } else {
            self.wide.push((r, id));
        }
    }

    pub(crate) fn formula_count(&self) -> usize {
        self.formulas.len()
    }

    fn dependents(&self, pos: Pos, out: &mut Vec<u32>) {
        if let Some(ids) = self.point.get(&pos) {
            out.extend_from_slice(ids);
        }
        if let Some(spans) = self.columns.get(&(pos.0, pos.2)) {
            out.extend(
                spans
                    .iter()
                    .filter(|(r1, r2, _)| (*r1..=*r2).contains(&pos.1))
                    .map(|s| s.2),
            );
        }
        out.extend(self.wide.iter().filter(|(r, _)| r.contains(pos)).map(|w| w.1));
    }

    /// Các ô công thức cần tính lại khi các ô `changed` đổi: chính chúng (nếu là
    /// công thức), mọi ô phụ thuộc trực tiếp hay gián tiếp, và ô "luôn tính lại".
    pub(crate) fn dirty(&self, changed: &[Pos]) -> Vec<Pos> {
        self.closure(&self.volatile, changed)
    }

    /// Ô công thức dùng ngày giờ, số ngẫu nhiên, hoặc phụ thuộc (gián tiếp) vào ô như vậy.
    pub(crate) fn time_or_random(&self) -> HashSet<Pos> {
        self.closure(&self.time_or_random, &[]).into_iter().collect()
    }

    /// Công thức `seeds`, ô `changed` (nếu là công thức) và mọi ô phụ thuộc vào chúng.
    fn closure(&self, seeds: &[u32], changed: &[Pos]) -> Vec<Pos> {
        let mut marked: HashSet<u32> = HashSet::new();
        let mut queue: VecDeque<Pos> = changed.iter().copied().collect();
        let mut next = Vec::new();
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
            self.dependents(pos, &mut next);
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

/// Gom các vùng mà một công thức đọc, đã đổi tham chiếu tương đối thành tuyệt đối.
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

    /// Vùng của một nút tham chiếu (ô hoặc vùng), None nếu không phải tham chiếu.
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
                // SUMIF/AVERAGEIF(vùng, điều kiện, vùng_tính): Excel nới vùng_tính
                // cho bằng kích thước vùng điều kiện.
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
            // Vùng ghép động (A1:INDEX(...)), tên định nghĩa, bảng, vùng tràn:
            // không biết trước ô nào bị đọc nên luôn tính lại.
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

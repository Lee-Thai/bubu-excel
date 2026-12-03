//! Copy and paste (see docs/decisions/0010-clipboard.md).
//!
//! Copying produces tab-separated text (what Excel and LibreOffice read) and an HTML
//! table whose numbers carry their exact value (`sdval`, read by LibreOffice), and keeps
//! IronCalc's copy of the cells. Pasting text that is still that copy pastes the cells
//! themselves (formulas shifted, formatting); any other text is pasted as values.

use bubu_model::{CellAddr, CellRange, CellValue};
use ironcalc::base::expressions::types::Area;
use ironcalc::base::Clipboard;

use crate::style::{LAST_COL, LAST_ROW};
use crate::{Engine, EngineError, Result, FILL_MARK};

/// What Paste Special pastes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteMode {
    /// Everything: formulas and formatting.
    All,
    /// The computed values only, keeping the target's formatting.
    Values,
    /// Formulas (references shifted) without formatting.
    Formulas,
    /// Formatting only.
    Formats,
}

/// The copied cells in the formats other programs read.
#[derive(Debug, Clone, PartialEq)]
pub struct Copied {
    pub text: String,
    pub html: String,
}

pub(crate) struct Held {
    clip: Clipboard,
    text: String,
    cut: bool,
}

fn quote_tsv(s: &str) -> String {
    if s.contains(['\t', '\n', '\r', '"']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Line endings and trailing blanks differ between programs.
fn normalize(s: &str) -> String {
    s.replace("\r\n", "\n").trim_end().to_string()
}

impl Engine {
    /// Copies (or cuts) the range. A cut only takes effect when pasted, like Excel.
    pub fn copy(&mut self, range: &CellRange, cut: bool) -> Result<Copied> {
        let (max_row, max_col) = self.used_extent(range.sheet)?;
        let last_row = if range.last_row >= LAST_ROW {
            max_row.max(range.first_row)
        } else {
            range.last_row
        };
        let last_col = if range.last_col >= LAST_COL {
            max_col.max(range.first_col)
        } else {
            range.last_col
        };
        let range = CellRange::new(range.sheet, range.first_row, range.first_col, last_row, last_col);
        let clip = self
            .user
            .copy_area(&Self::area(&range))
            .map_err(EngineError::Engine)?;
        let (r0, c0, r1, c1) = clip.range();
        let mut lines = Vec::new();
        let mut html = String::from("<html><head><meta charset=\"utf-8\"></head><body><table>");
        for row in r0..=r1 {
            let mut cells = Vec::new();
            html.push_str("<tr>");
            for col in c0..=c1 {
                let addr = CellAddr::new(range.sheet, row as u32, col as u32);
                let shown = self
                    .cell_display(addr)?
                    .text
                    .replace(FILL_MARK, " ")
                    .trim()
                    .to_string();
                match self.value(addr)? {
                    CellValue::Number(n) => {
                        let fmt = self.cell_style(addr)?.num_fmt;
                        html.push_str(&format!(
                            "<td sdval=\"{n}\" sdnum=\"1033;0;{}\">{}</td>",
                            escape_html(&fmt),
                            escape_html(&shown)
                        ));
                    }
                    // "@" keeps text such as "01234" from being read as a number.
                    CellValue::Text(_) => html.push_str(&format!(
                        "<td sdnum=\"1033;0;@\">{}</td>",
                        escape_html(&shown).replace('\n', "<br>")
                    )),
                    _ => html.push_str(&format!("<td>{}</td>", escape_html(&shown))),
                }
                cells.push(quote_tsv(&shown));
            }
            html.push_str("</tr>");
            lines.push(cells.join("\t"));
        }
        html.push_str("</table></body></html>");
        let text = lines.join("\n");
        self.held = Some(Held {
            clip,
            text: normalize(&text),
            cut,
        });
        Ok(Copied { text, html })
    }

    /// Forgets the copied cells (Esc, or the user edited a cell after a cut).
    pub fn forget_copy(&mut self) {
        self.held = None;
    }

    /// Pastes at `target`: the cells copied in this app if `text` is still their copy,
    /// otherwise `text` as values. A selection that is a whole multiple of the copied
    /// size is filled with repeated copies, like Excel. Returns the pasted range.
    pub fn paste(&mut self, target: &CellRange, text: &str, mode: PasteMode) -> Result<Option<CellRange>> {
        let ours = self.held.as_ref().is_some_and(|h| h.text == normalize(text));
        if ours {
            let held = self.held.take().expect("checked above");
            let out = self.grouped(|e| e.paste_held(target, &held, mode));
            // A cut moves the cells once; a copy can be pasted again.
            if !held.cut {
                self.held = Some(held);
            }
            return out.map(Some);
        }
        if mode == PasteMode::Formats || text.is_empty() {
            return Ok(None);
        }
        let area = Area {
            sheet: target.sheet,
            row: target.first_row as i32,
            column: target.first_col as i32,
            width: 1,
            height: 1,
        };
        self.user
            .paste_text_at(&area, &text.replace("\r\n", "\n"))
            .map_err(EngineError::Engine)?;
        let rows = text
            .replace("\r\n", "\n")
            .trim_end_matches('\n')
            .split('\n')
            .count()
            .max(1) as u32;
        let cols = text.lines().map(|l| l.split('\t').count()).max().unwrap_or(1) as u32;
        let pasted = CellRange::new(
            target.sheet,
            target.first_row,
            target.first_col,
            target.first_row + rows - 1,
            target.first_col + cols - 1,
        );
        self.note_range(&pasted);
        Ok(Some(pasted))
    }

    fn paste_held(&mut self, target: &CellRange, held: &Held, mode: PasteMode) -> Result<CellRange> {
        let (r0, c0, r1, c1) = held.clip.range();
        let (h, w) = ((r1 - r0 + 1) as u32, (c1 - c0 + 1) as u32);
        let (th, tw) = (
            target.last_row - target.first_row + 1,
            target.last_col - target.first_col + 1,
        );
        // Repeat when the selection is a whole multiple of the copy (never for a cut).
        let (ny, nx) = if !held.cut && th % h == 0 && tw % w == 0 {
            (th / h, tw / w)
        } else {
            (1, 1)
        };
        for y in 0..ny {
            for x in 0..nx {
                let (row, col) = (target.first_row + y * h, target.first_col + x * w);
                self.paste_one(target.sheet, row, col, held, mode)?;
            }
        }
        if held.cut {
            let source = CellRange::new(held.clip.sheet(), r0 as u32, c0 as u32, r1 as u32, c1 as u32);
            self.note_range(&source);
        }
        let pasted = CellRange::new(
            target.sheet,
            target.first_row,
            target.first_col,
            target.first_row + ny * h - 1,
            target.first_col + nx * w - 1,
        );
        self.note_range(&pasted);
        Ok(pasted)
    }

    fn paste_one(&mut self, sheet: u32, row: u32, col: u32, held: &Held, mode: PasteMode) -> Result<()> {
        if mode == PasteMode::All {
            return self
                .user
                .paste_at(sheet, row as i32, col as i32, &held.clip, held.cut)
                .map_err(EngineError::Engine);
        }
        let (r0, c0, r1, c1) = held.clip.range();
        let src_sheet = held.clip.sheet();
        let mut styles = Vec::new();
        for sr in r0..=r1 {
            for sc in c0..=c1 {
                let (tr, tc) = (row as i32 + sr - r0, col as i32 + sc - c0);
                let to = CellAddr::new(sheet, tr as u32, tc as u32);
                let Some((content, style)) = held.clip.cell(sr, sc) else {
                    continue;
                };
                match mode {
                    PasteMode::Formats => styles.push((sheet, tr, tc, style.clone())),
                    PasteMode::Formulas => {
                        let input = if content.starts_with('=') {
                            self.user
                                .shift_formula(content, sheet, (sr, sc), (tr, tc))
                                .map_err(EngineError::Engine)?
                        } else {
                            content.to_string()
                        };
                        self.put(to, &input)?;
                    }
                    PasteMode::Values => {
                        let from = CellAddr::new(src_sheet, sr as u32, sc as u32);
                        let input = match self.value(from)? {
                            CellValue::Empty => String::new(),
                            CellValue::Number(n) => n.to_string(),
                            CellValue::Bool(b) => if b { "TRUE" } else { "FALSE" }.to_string(),
                            CellValue::Error(e) => e.code().to_string(),
                            CellValue::Text(t) => {
                                // Keep text that looks like a number or formula as text.
                                if t.starts_with(['=', '\'']) || t.trim().parse::<f64>().is_ok() {
                                    format!("'{t}")
                                } else {
                                    t
                                }
                            }
                        };
                        self.put(to, &input)?;
                    }
                    PasteMode::All => unreachable!(),
                }
            }
        }
        if !styles.is_empty() {
            self.user.set_cells_style(&styles).map_err(EngineError::Engine)?;
        }
        Ok(())
    }

    /// Writes an input, or clears the cell for an empty one.
    fn put(&mut self, addr: CellAddr, input: &str) -> Result<()> {
        if input.is_empty() {
            self.clear_range(&CellRange::new(
                addr.sheet, addr.row, addr.col, addr.row, addr.col,
            ))
        } else {
            self.set_input(addr, input)
        }
    }

    /// Marks every cell of the range as changed (formulas may have been added or removed).
    fn note_range(&mut self, range: &CellRange) {
        self.graph = None;
        for row in range.first_row..=range.last_row {
            for col in range.first_col..=range.last_col {
                self.changed.push((range.sheet, row as i32, col as i32));
            }
        }
    }
}

impl Engine {
    /// Fill handle: extends `source` over `to` (which contains it and grows it in one
    /// direction), continuing series like Excel (1, 2 → 3, 4; formulas shifted).
    pub fn auto_fill(&mut self, source: &CellRange, to: &CellRange) -> Result<()> {
        let area = Self::area(source);
        let result = if to.first_col == source.first_col && to.last_col == source.last_col {
            let row = if to.last_row > source.last_row {
                to.last_row
            } else {
                to.first_row
            };
            if row == source.last_row || row == source.first_row {
                return Ok(());
            }
            self.user.auto_fill_rows(&area, row as i32)
        } else if to.first_row == source.first_row && to.last_row == source.last_row {
            let col = if to.last_col > source.last_col {
                to.last_col
            } else {
                to.first_col
            };
            if col == source.last_col || col == source.first_col {
                return Ok(());
            }
            self.user.auto_fill_columns(&area, col as i32)
        } else {
            return Err(EngineError::Engine(
                "vùng kéo điền phải cùng hàng hoặc cùng cột".into(),
            ));
        };
        result.map_err(EngineError::Engine)?;
        self.note_range(to);
        Ok(())
    }
}

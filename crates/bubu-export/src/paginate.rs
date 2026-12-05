//! Splitting a printed range into pages like Excel: scale or fit to pages,
//! manual page breaks, rows and columns repeated on every page, pages
//! numbered down then over.

use bubu_model::{CellRange, PageSetup, PrintTitles, Scaling};

/// A visible row or column and its size in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub index: u32,
    pub size: f64,
}

/// One printed page: rows and columns in print order, titles first.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub rows: Vec<Item>,
    pub cols: Vec<Item>,
}

impl Page {
    pub fn width(&self) -> f64 {
        self.cols.iter().map(|c| c.size).sum()
    }
    pub fn height(&self) -> f64 {
        self.rows.iter().map(|r| r.size).sum()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Paged {
    /// Factor applied to the sheet (1.0 = 100%).
    pub scale: f64,
    pub pages: Vec<Page>,
}

/// The space for the sheet on a page (paper minus margins), in points.
pub fn printable(setup: &PageSetup) -> (f64, f64) {
    let (w, h) = setup.paper_pt();
    let m = &setup.margins;
    (
        (w - (m.left + m.right) * 72.0).max(36.0),
        (h - (m.top + m.bottom) * 72.0).max(36.0),
    )
}

/// Visible items of `first..=last`, sizes from `size` (0 means hidden).
pub fn items(first: u32, last: u32, size: impl Fn(u32) -> f64) -> Vec<Item> {
    (first..=last)
        .map(|index| Item {
            index,
            size: size(index),
        })
        .filter(|i| i.size > 0.0)
        .collect()
}

/// Pages of `range`. `rows`/`cols` give each row's height and column's width (0 = hidden).
pub fn paginate(
    range: &CellRange,
    setup: &PageSetup,
    titles: &PrintTitles,
    rows: impl Fn(u32) -> f64,
    cols: impl Fn(u32) -> f64,
) -> Paged {
    let body_rows = items(range.first_row, range.last_row, &rows);
    let body_cols = items(range.first_col, range.last_col, &cols);
    let title_rows = titles.rows.map(|(a, b)| items(a, b, &rows)).unwrap_or_default();
    let title_cols = titles.cols.map(|(a, b)| items(a, b, &cols)).unwrap_or_default();
    let (avail_w, avail_h) = printable(setup);
    let split = |scale: f64, manual: bool| {
        let rb: &[u32] = if manual { &setup.row_breaks } else { &[] };
        let cb: &[u32] = if manual { &setup.col_breaks } else { &[] };
        (
            split_axis(&body_rows, &title_rows, avail_h / scale, rb),
            split_axis(&body_cols, &title_cols, avail_w / scale, cb),
        )
    };
    let (scale, (row_chunks, col_chunks)) = match setup.scaling {
        Scaling::Percent { percent } => {
            let s = f64::from(percent.clamp(10, 400)) / 100.0;
            (s, split(s, true))
        }
        // Fitting ignores manual breaks, as in Excel.
        Scaling::Fit { wide, tall } => {
            let fits = |(r, c): &(Vec<Vec<Item>>, Vec<Vec<Item>>)| {
                (wide == 0 || c.len() <= wide as usize) && (tall == 0 || r.len() <= tall as usize)
            };
            let mut percent = 100u32;
            let mut chunks = split(1.0, false);
            while !fits(&chunks) && percent > 10 {
                percent -= 1;
                chunks = split(f64::from(percent) / 100.0, false);
            }
            (f64::from(percent) / 100.0, chunks)
        }
    };
    let mut pages = Vec::new();
    for cols in &col_chunks {
        for rows in &row_chunks {
            pages.push(Page {
                rows: rows.clone(),
                cols: cols.clone(),
            });
        }
    }
    Paged { scale, pages }
}

/// Splits `body` into chunks no longer than `avail`, each preceded by `titles`
/// when it starts after them, breaking after each index in `breaks` too.
fn split_axis(body: &[Item], titles: &[Item], avail: f64, breaks: &[u32]) -> Vec<Vec<Item>> {
    let title_end = titles.last().map(|t| t.index);
    let title_size: f64 = titles.iter().map(|t| t.size).sum();
    let mut chunks: Vec<Vec<Item>> = Vec::new();
    let mut current: Vec<Item> = Vec::new();
    let mut used = 0.0;
    let mut body_len = 0;
    let start = |item: &Item, current: &mut Vec<Item>, used: &mut f64| {
        if title_end.is_some_and(|end| item.index > end) {
            current.extend_from_slice(titles);
            *used = title_size;
        }
    };
    for (i, item) in body.iter().enumerate() {
        let manual = i > 0 && breaks.iter().any(|&b| body[i - 1].index <= b && item.index > b);
        let full = body_len > 0 && used + item.size > avail + 0.01;
        if manual || full {
            chunks.push(std::mem::take(&mut current));
            used = 0.0;
            body_len = 0;
        }
        if body_len == 0 {
            start(item, &mut current, &mut used);
        }
        current.push(*item);
        used += item.size;
        body_len += 1;
    }
    if body_len > 0 {
        chunks.push(current);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use bubu_model::Orientation;

    use super::*;

    fn landscape() -> PageSetup {
        PageSetup {
            orientation: Orientation::Landscape,
            ..Default::default()
        }
    }

    #[test]
    fn splits_rows_and_columns_down_then_over() {
        // A4 portrait printable: 595.3 - 100.8 wide, 841.9 - 108 high.
        let setup = PageSetup::default();
        let range = CellRange::new(0, 1, 1, 100, 12);
        let p = paginate(&range, &setup, &PrintTitles::default(), |_| 15.0, |_| 48.0);
        assert_eq!(p.scale, 1.0);
        // 733.9 / 15 = 48 rows a page -> 3 pages down; 494.5 / 48 = 10 columns -> 2 across.
        assert_eq!(p.pages.len(), 6);
        assert_eq!(p.pages[0].rows.len(), 48);
        assert_eq!(p.pages[1].rows[0].index, 49);
        assert_eq!(p.pages[3].cols[0].index, 11);
    }

    #[test]
    fn repeats_titles_and_skips_hidden_rows() {
        let range = CellRange::new(0, 1, 1, 100, 3);
        let titles = PrintTitles {
            rows: Some((1, 2)),
            cols: None,
        };
        let hidden = |r: u32| if r == 5 { 0.0 } else { 15.0 };
        let p = paginate(&range, &PageSetup::default(), &titles, hidden, |_| 48.0);
        assert!(p.pages[0].rows.iter().all(|r| r.index != 5));
        assert_eq!(p.pages[1].rows[0].index, 1);
        assert_eq!(p.pages[1].rows[1].index, 2);
        assert!(p.pages.iter().all(|pg| pg.height() <= 733.95));
    }

    #[test]
    fn manual_breaks_and_fit_to_one_page_wide() {
        let range = CellRange::new(0, 1, 1, 40, 20);
        let mut setup = landscape();
        setup.row_breaks = vec![10];
        let p = paginate(&range, &setup, &PrintTitles::default(), |_| 15.0, |_| 48.0);
        assert_eq!(p.pages[0].rows.last().unwrap().index, 10);
        setup.scaling = Scaling::Fit { wide: 1, tall: 1 };
        let p = paginate(&range, &setup, &PrintTitles::default(), |_| 15.0, |_| 48.0);
        assert_eq!(p.pages.len(), 1);
        // 20 columns of 48pt into 741.9pt.
        assert_eq!(p.scale, 0.77);
    }

    #[test]
    fn titles_print_on_the_first_page_of_a_later_area() {
        let range = CellRange::new(0, 10, 1, 20, 2);
        let titles = PrintTitles {
            rows: Some((1, 1)),
            cols: None,
        };
        let p = paginate(&range, &PageSetup::default(), &titles, |_| 15.0, |_| 48.0);
        assert_eq!(p.pages[0].rows[0].index, 1);
        assert_eq!(p.pages[0].rows[1].index, 10);
    }
}

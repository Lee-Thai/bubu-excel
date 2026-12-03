//! Sheet default column width and row height (`<sheetFormatPr>`), which
//! IronCalc reads but does not keep. The grid needs them to size columns and
//! rows that have no size of their own exactly like Excel.

use std::collections::HashMap;
use std::io::Cursor;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::restore::{attr, read_part, sheet_parts, Zip};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetDefaults {
    /// Default column width in xlsx character units (as in `<col width>`).
    pub col_width: Option<f64>,
    /// Default row height in points.
    pub row_height: Option<f64>,
}

/// Sheet name -> defaults, for every sheet of the xlsx package `bytes`.
pub fn sheet_defaults(bytes: &[u8]) -> Result<HashMap<String, SheetDefaults>, String> {
    let mut zip = Zip::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for (name, path) in sheet_parts(&mut zip)? {
        let Some(xml) = read_part(&mut zip, &path)? else {
            continue;
        };
        let mut reader = Reader::from_str(&xml);
        let mut found = SheetDefaults::default();
        loop {
            match reader.read_event().map_err(|e| e.to_string())? {
                Event::Empty(e) | Event::Start(e) if e.local_name().as_ref() == "sheetFormatPr" => {
                    let num = |k| {
                        attr(&e, k)
                            .and_then(|v: String| v.parse::<f64>().ok())
                            .filter(|v| *v > 0.0)
                    };
                    found = SheetDefaults {
                        col_width: num("defaultColWidth"),
                        row_height: num("defaultRowHeight"),
                    };
                    break;
                }
                // sheetFormatPr comes before the cell data: stop there.
                Event::Start(e) if e.local_name().as_ref() == "sheetData" => break,
                Event::Eof => break,
                _ => {}
            }
        }
        out.insert(name, found);
    }
    Ok(out)
}

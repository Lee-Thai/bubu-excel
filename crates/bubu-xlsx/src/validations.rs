//! Data validation in the file: `<dataValidations>` of each worksheet. IronCalc
//! neither reads nor writes it; the engine keeps the rules (bubu-engine
//! validation.rs), they are read here when the file opens and written back on
//! save. Rules kept by Excel 2010+ in `<extLst>` (x14) are not read.

use std::collections::HashMap;
use std::io::Cursor;

use bubu_engine::Engine;
use bubu_model::{value_from_xlsx, value_to_xlsx, CompareOp, ErrorStyle, Validation, ValidationKind};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::restore::{attr, read_part, sheet_parts, Zip};

fn kind_from(s: &str) -> Option<ValidationKind> {
    Some(match s {
        "none" => ValidationKind::Any,
        "list" => ValidationKind::List,
        "whole" => ValidationKind::Whole,
        "decimal" => ValidationKind::Decimal,
        "date" => ValidationKind::Date,
        "time" => ValidationKind::Time,
        "textLength" => ValidationKind::TextLength,
        "custom" => ValidationKind::Custom,
        _ => return None,
    })
}

fn kind_to(k: ValidationKind) -> &'static str {
    match k {
        ValidationKind::Any => "none",
        ValidationKind::List => "list",
        ValidationKind::Whole => "whole",
        ValidationKind::Decimal => "decimal",
        ValidationKind::Date => "date",
        ValidationKind::Time => "time",
        ValidationKind::TextLength => "textLength",
        ValidationKind::Custom => "custom",
    }
}

fn op_from(s: &str) -> CompareOp {
    match s {
        "notBetween" => CompareOp::NotBetween,
        "equal" => CompareOp::Equal,
        "notEqual" => CompareOp::NotEqual,
        "greaterThan" => CompareOp::Greater,
        "greaterThanOrEqual" => CompareOp::GreaterOrEqual,
        "lessThan" => CompareOp::Less,
        "lessThanOrEqual" => CompareOp::LessOrEqual,
        _ => CompareOp::Between,
    }
}

fn op_to(op: CompareOp) -> &'static str {
    match op {
        CompareOp::Between => "between",
        CompareOp::NotBetween => "notBetween",
        CompareOp::Equal => "equal",
        CompareOp::NotEqual => "notEqual",
        CompareOp::Greater => "greaterThan",
        CompareOp::GreaterOrEqual => "greaterThanOrEqual",
        CompareOp::Less => "lessThan",
        CompareOp::LessOrEqual => "lessThanOrEqual",
    }
}

fn flag(e: &quick_xml::events::BytesStart, key: &str) -> bool {
    attr(e, key).is_some_and(|v| v == "1" || v == "true")
}

/// The rules of one worksheet XML; rules of an unknown type are skipped.
pub(crate) fn read_validations(xml: &str) -> Result<Vec<Validation>, String> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    // The rule being read, and which formula's text comes next.
    let mut current: Option<Validation> = None;
    let mut formula: Option<u8> = None;
    let mut texts = (String::new(), String::new());
    loop {
        let ev = reader.read_event().map_err(|e| e.to_string())?;
        match &ev {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "dataValidation" => {
                let kind = kind_from(attr(e, "type").as_deref().unwrap_or("none"));
                texts = (String::new(), String::new());
                current = kind.map(|kind| Validation {
                    range: attr(e, "sqref").unwrap_or_default(),
                    kind,
                    op: op_from(attr(e, "operator").as_deref().unwrap_or("between")),
                    allow_blank: flag(e, "allowBlank"),
                    // showDropDown="1" means the ▾ is hidden.
                    dropdown: !flag(e, "showDropDown"),
                    show_input: flag(e, "showInputMessage"),
                    prompt_title: attr(e, "promptTitle").unwrap_or_default(),
                    prompt: attr(e, "prompt").unwrap_or_default(),
                    show_error: flag(e, "showErrorMessage"),
                    error_style: match attr(e, "errorStyle").as_deref() {
                        Some("warning") => ErrorStyle::Warning,
                        Some("information") => ErrorStyle::Information,
                        _ => ErrorStyle::Stop,
                    },
                    error_title: attr(e, "errorTitle").unwrap_or_default(),
                    error: attr(e, "error").unwrap_or_default(),
                    ..Default::default()
                });
                // <dataValidation .../> has no formulas and no end tag.
                if matches!(ev, Event::Empty(_)) {
                    out.extend(current.take());
                }
            }
            Event::Start(e) => {
                formula = match e.name().as_ref() {
                    "formula1" => Some(1),
                    "formula2" => Some(2),
                    _ => None,
                };
            }
            Event::Text(t) if formula.is_some() => {
                let text = quick_xml::escape::unescape(t).map_err(|e| e.to_string())?;
                let target = if formula == Some(1) {
                    &mut texts.0
                } else {
                    &mut texts.1
                };
                target.push_str(&text);
            }
            Event::GeneralRef(r) if formula.is_some() => {
                let ch = match r.as_ref() {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                };
                let target = if formula == Some(1) {
                    &mut texts.0
                } else {
                    &mut texts.1
                };
                target.push_str(ch);
            }
            Event::End(e) => match e.name().as_ref() {
                "formula1" | "formula2" => formula = None,
                "dataValidation" => {
                    if let Some(mut v) = current.take() {
                        v.value1 = value_from_xlsx(v.kind, &texts.0);
                        v.value2 = value_from_xlsx(v.kind, &texts.1);
                        out.push(v);
                    }
                }
                "dataValidations" => return Ok(out),
                _ => {}
            },
            Event::Eof => return Ok(out),
            _ => {}
        }
    }
}

/// Sheet name → validation rules, for the sheets of the package `bytes` that have some.
pub fn read_package_validations(bytes: &[u8]) -> Result<HashMap<String, Vec<Validation>>, String> {
    let mut zip = Zip::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for (name, path) in sheet_parts(&mut zip)? {
        if let Some(xml) = read_part(&mut zip, &path)? {
            let rules = read_validations(&xml)?;
            if !rules.is_empty() {
                out.insert(name, rules);
            }
        }
    }
    Ok(out)
}

/// Gives the engine the validation rules of the file it was opened from (`bytes`).
pub fn load_validations(engine: &mut Engine, bytes: &[u8]) -> Result<(), String> {
    let mut found = read_package_validations(bytes)?;
    for (i, sheet) in engine.sheets().into_iter().enumerate() {
        if let Some(rules) = found.remove(&sheet.name) {
            engine
                .load_validations(i as u32, rules)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `<dataValidations>` XML for the rules of a sheet, or None for no rules.
pub(crate) fn validations_xml(rules: &[Validation]) -> Option<String> {
    let mut items = String::new();
    let mut count = 0;
    for v in rules {
        let mut tag = format!("<dataValidation type=\"{}\"", kind_to(v.kind));
        let bounded = !matches!(
            v.kind,
            ValidationKind::Any | ValidationKind::List | ValidationKind::Custom
        );
        if bounded && v.op != CompareOp::Between {
            tag.push_str(&format!(" operator=\"{}\"", op_to(v.op)));
        }
        if v.error_style != ErrorStyle::Stop {
            let style = if v.error_style == ErrorStyle::Warning {
                "warning"
            } else {
                "information"
            };
            tag.push_str(&format!(" errorStyle=\"{style}\""));
        }
        let flags = [
            ("allowBlank", v.allow_blank),
            ("showDropDown", v.kind == ValidationKind::List && !v.dropdown),
            ("showInputMessage", v.show_input),
            ("showErrorMessage", v.show_error),
        ];
        for (name, on) in flags {
            if on {
                tag.push_str(&format!(" {name}=\"1\""));
            }
        }
        for (name, text) in [
            ("errorTitle", &v.error_title),
            ("error", &v.error),
            ("promptTitle", &v.prompt_title),
            ("prompt", &v.prompt),
        ] {
            if !text.is_empty() {
                tag.push_str(&format!(" {name}=\"{}\"", escape(text)));
            }
        }
        tag.push_str(&format!(" sqref=\"{}\">", escape(&v.range)));
        if v.kind != ValidationKind::Any {
            if let Some(f) = value_to_xlsx(v.kind, &v.value1) {
                tag.push_str(&format!("<formula1>{}</formula1>", escape(&f)));
            }
            let two = matches!(v.op, CompareOp::Between | CompareOp::NotBetween);
            if bounded && two {
                if let Some(f) = value_to_xlsx(v.kind, &v.value2) {
                    tag.push_str(&format!("<formula2>{}</formula2>", escape(&f)));
                }
            }
        }
        tag.push_str("</dataValidation>");
        items.push_str(&tag);
        count += 1;
    }
    (count > 0).then(|| format!("<dataValidations count=\"{count}\">{items}</dataValidations>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Validation> {
        vec![
            Validation {
                range: "A2:A100 C2".into(),
                kind: ValidationKind::List,
                value1: "Có,Không,\"Tạm\" & <khác>".into(),
                error_title: "Sai mã".into(),
                error: "Chọn trong danh sách".into(),
                prompt: "Chọn".into(),
                ..Default::default()
            },
            Validation {
                range: "B2:B9".into(),
                kind: ValidationKind::Date,
                op: CompareOp::Between,
                value1: "01/01/2024".into(),
                value2: "=$Z$1".into(),
                error_style: ErrorStyle::Warning,
                allow_blank: false,
                show_input: false,
                ..Default::default()
            },
            Validation {
                range: "D2:D9".into(),
                kind: ValidationKind::Whole,
                op: CompareOp::Greater,
                value1: "0".into(),
                dropdown: false,
                show_error: false,
                ..Default::default()
            },
            Validation {
                range: "E2".into(),
                kind: ValidationKind::List,
                value1: "=DanhMuc!$A$2:$A$50".into(),
                dropdown: false,
                ..Default::default()
            },
        ]
    }

    #[test]
    fn reads_back_what_it_writes() {
        let rules = sample();
        let xml = validations_xml(&rules).unwrap();
        let mut back = read_validations(&format!("<worksheet>{xml}</worksheet>")).unwrap();
        // The ▾ setting only exists for lists.
        back[2].dropdown = false;
        assert_eq!(back, rules);
        assert!(validations_xml(&[]).is_none());
    }

    #[test]
    fn reads_what_excel_writes() {
        let xml = r#"<worksheet><dataValidations count="2"><dataValidation type="list" allowBlank="1" showInputMessage="1" showErrorMessage="1" xr:uid="{X}" sqref="B2:B5"><formula1>"Nam,Nữ"</formula1></dataValidation><dataValidation type="whole" operator="greaterThanOrEqual" showErrorMessage="1" errorTitle="Lỗi" error="Số &gt;= 1" sqref="C2:C5"><formula1>1</formula1></dataValidation><dataValidation type="unknown" sqref="D1"/></dataValidations></worksheet>"#;
        let rules = read_validations(xml).unwrap();
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].value1, "Nam,Nữ");
        assert!(rules[0].dropdown && rules[0].allow_blank && rules[0].show_error);
        assert_eq!(rules[1].op, CompareOp::GreaterOrEqual);
        assert_eq!(rules[1].error, "Số >= 1");
        assert_eq!(rules[1].value1, "1");
    }
}

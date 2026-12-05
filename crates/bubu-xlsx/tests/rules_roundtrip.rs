//! Conditional formatting and data validation survive opening, editing and
//! saving, and are written where the schema wants them (fake data only).

use std::io::Read;
use std::path::PathBuf;

use bubu_model::{CellAddr, CellRange, CompareOp, CondHighlight, CondRule, Validation, ValidationKind};
use bubu_xlsx::{open_workbook, save_workbook};
use rust_xlsxwriter::{ConditionalFormatDuplicate, DataValidation, DataValidationRule, Format, Workbook};

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("bubu-rules-{tag}-{}.xlsx", std::process::id()))
}

fn sample(path: &PathBuf) {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (r, code) in ["KH01", "KH02", "KH01", "KH03"].iter().enumerate() {
        ws.write_string(r as u32 + 1, 0, *code).unwrap();
        ws.write_number(r as u32 + 1, 1, (r + 1) as f64 * 10.0).unwrap();
    }
    ws.write_url(0, 5, "https://example.com").unwrap();
    let dup = ConditionalFormatDuplicate::new().set_format(Format::new().set_background_color("FFC7CE"));
    ws.add_conditional_format(1, 0, 100, 0, &dup).unwrap();
    let list = DataValidation::new()
        .allow_list_strings(&["Có", "Không"])
        .unwrap()
        .set_error_title("Sai")
        .unwrap()
        .set_error_message("Chọn Có hoặc Không")
        .unwrap();
    ws.add_data_validation(1, 2, 50, 2, &list).unwrap();
    let whole = DataValidation::new().allow_whole_number(DataValidationRule::GreaterThan(0));
    ws.add_data_validation(1, 1, 50, 1, &whole).unwrap();
    wb.save(path).unwrap();
}

fn sheet_xml(path: &PathBuf) -> String {
    let file = std::fs::File::open(path).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let mut xml = String::new();
    zip.by_name("xl/worksheets/sheet1.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

#[test]
fn rules_survive_a_save() {
    let (orig, saved) = (temp("orig"), temp("saved"));
    sample(&orig);
    let mut e = open_workbook(&orig).unwrap();
    e.recalculate();

    // Read from the file.
    let rules = e.validations(0);
    assert_eq!(rules.len(), 2);
    let list = e.validation_at(CellAddr::new(0, 3, 3)).unwrap();
    assert_eq!(
        (list.kind, list.value1.as_str()),
        (ValidationKind::List, "Có,Không")
    );
    assert_eq!(list.error, "Chọn Có hoặc Không");
    assert!(e.check_validation(CellAddr::new(0, 3, 3), "có").is_none());
    assert!(e.check_validation(CellAddr::new(0, 3, 3), "Chưa").is_some());
    assert!(e.check_validation(CellAddr::new(0, 3, 2), "-1").is_some());
    let cf = e.conditional_formats(0).unwrap();
    assert_eq!(cf.len(), 1);
    assert_eq!(cf[0].rule, CondRule::Duplicate);
    assert!(e.cell_look(CellAddr::new(0, 2, 1)).unwrap().0.fill.is_some());
    assert!(e.cell_look(CellAddr::new(0, 3, 1)).unwrap().0.fill.is_none());

    // Edited, then saved over a copy of the original.
    let date = Validation {
        kind: ValidationKind::Date,
        op: CompareOp::GreaterOrEqual,
        value1: "01/01/2024".into(),
        ..Default::default()
    };
    e.set_validation(&[CellRange::new(0, 1, 4, 20, 4)], Some(&date))
        .unwrap();
    e.set_validation(&[CellRange::new(0, 40, 2, 50, 2)], None)
        .unwrap();
    let bars = CondRule::DataBar {
        color: "#638EC6".into(),
    };
    e.add_conditional_format(&[CellRange::new(0, 2, 2, 5, 2)], &bars, &CondHighlight::default())
        .unwrap();
    e.recalculate_changed();
    save_workbook(&e, Some(&orig), &saved).unwrap();

    let mut back = open_workbook(&saved).unwrap();
    back.recalculate();
    let rules = back.validations(0);
    assert_eq!(rules, e.validations(0));
    assert_eq!(
        back.validation_at(CellAddr::new(0, 39, 2)).unwrap().kind,
        ValidationKind::Whole
    );
    assert!(back.validation_at(CellAddr::new(0, 45, 2)).is_none());
    assert_eq!(
        back.validation_at(CellAddr::new(0, 5, 4)).unwrap().value1,
        "01/01/2024"
    );
    assert_eq!(back.conditional_formats(0).unwrap().len(), 2);
    assert!(back.cell_look(CellAddr::new(0, 3, 2)).unwrap().1.is_some());

    // Schema order: conditional formatting, data validation, hyperlinks, margins.
    let xml = sheet_xml(&saved);
    let at = |tag: &str| xml.find(tag).unwrap_or_else(|| panic!("{tag} missing"));
    assert!(at("<conditionalFormatting") < at("<dataValidations"));
    assert!(at("<dataValidations") < at("<hyperlinks"));
    assert_eq!(xml.matches("<dataValidations").count(), 1);

    std::fs::remove_file(&orig).ok();
    std::fs::remove_file(&saved).ok();
}

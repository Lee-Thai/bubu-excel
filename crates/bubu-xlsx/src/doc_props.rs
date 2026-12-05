//! docProps/core.xml fixes. IronCalc writes `<dcterms:created>` empty when the
//! opened file had no creation date; an empty W3CDTF date is invalid, so Excel
//! reports unreadable content and repairs the file.

/// core.xml without empty `dcterms:created` / `dcterms:modified` elements
/// (both are optional).
pub(crate) fn without_empty_dates(mut xml: String) -> String {
    for tag in ["dcterms:created", "dcterms:modified"] {
        let close = format!("</{tag}>");
        let mut from = 0;
        while let Some(rel) = xml[from..].find(&format!("<{tag}")) {
            let start = from + rel;
            let Some(gt) = xml[start..].find('>').map(|i| start + i) else {
                break;
            };
            if xml[..gt].ends_with('/') {
                xml.replace_range(start..=gt, "");
                continue;
            }
            match xml[gt..].find(&close).map(|i| gt + i) {
                Some(end) if xml[gt + 1..end].trim().is_empty() => {
                    xml.replace_range(start..end + close.len(), "");
                }
                _ => from = gt,
            }
        }
    }
    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_empty_dates_only() {
        let core = "<cp:coreProperties><dcterms:created xsi:type=\"dcterms:W3CDTF\"></dcterms:created>\
                    <dcterms:modified xsi:type=\"dcterms:W3CDTF\">2026-12-05T13:03:49Z</dcterms:modified>\
                    </cp:coreProperties>";
        assert_eq!(
            without_empty_dates(core.into()),
            "<cp:coreProperties><dcterms:modified xsi:type=\"dcterms:W3CDTF\">2026-12-05T13:03:49Z</dcterms:modified>\
             </cp:coreProperties>"
        );
        let empty_tag = "<a><dcterms:created/></a>";
        assert_eq!(without_empty_dates(empty_tag.into()), "<a></a>");
    }
}

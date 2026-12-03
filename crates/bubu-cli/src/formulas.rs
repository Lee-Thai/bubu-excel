//! Extracts function names from formula text (skipping "..." strings and '...' sheet names).

/// Upper-case function names with the _xlfn./_xlws. prefixes removed.
pub fn function_names(formula: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut ident = String::new();
    let mut quote: Option<char> = None;
    for ch in formula.chars() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                ident.clear();
            }
            c if c.is_ascii_alphanumeric() || c == '_' || c == '.' => ident.push(c),
            '(' => {
                if let Some(name) = clean(&ident) {
                    names.push(name);
                }
                ident.clear();
            }
            _ => ident.clear(),
        }
    }
    names
}

fn clean(ident: &str) -> Option<String> {
    let up = ident.to_ascii_uppercase();
    let name = up.trim_start_matches("_XLFN.").trim_start_matches("_XLWS.");
    let starts_alpha = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
    starts_alpha.then(|| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_names() {
        assert_eq!(function_names("=SUM(A1:A3)+round(B1,0)"), vec!["SUM", "ROUND"]);
        assert_eq!(
            function_names("=_xlfn.XLOOKUP(A1,'Sheet (2)'!A:A,B:B)"),
            vec!["XLOOKUP"]
        );
        assert_eq!(function_names("=IF(A1=\"x(y)\",1,0)"), vec!["IF"]);
        assert_eq!(function_names("=(A1+B1)*2"), Vec::<String>::new());
        assert_eq!(function_names("=ERROR.TYPE(A1)"), vec!["ERROR.TYPE"]);
    }
}

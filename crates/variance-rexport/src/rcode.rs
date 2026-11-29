//! R literals: strings, numbers, vectors, and a small template substitution.

/// R string literal (double quotes, escapes).
pub fn rstr(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:04x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// R numeric literal with every digit needed to read back the same double.
pub fn rnum(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        if x > 0.0 { "Inf".into() } else { "-Inf".into() }
    } else if x == x.trunc() && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        let a = x.abs();
        if (1e-4..1e15).contains(&a) { format!("{x}") } else { format!("{x:e}") }
    }
}

/// R vector of strings.
pub fn rstr_vec(v: &[String]) -> String {
    let items: Vec<String> = v.iter().map(|s| rstr(s)).collect();
    format!("c({})", items.join(", "))
}

/// R numeric vector.
pub fn rnum_vec(v: &[f64]) -> String {
    let items: Vec<String> = v.iter().map(|&x| rnum(x)).collect();
    format!("c({})", items.join(", "))
}

/// R integer vector (1-based or 0-based values formatted as integers).
pub fn rint_vec(v: &[usize]) -> String {
    let items: Vec<String> = v.iter().map(|x| format!("{x}L")).collect();
    format!("c({})", items.join(", "))
}

/// Replaces each `@name@` of a template by its value.
pub fn fill(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("@{k}@"), v);
    }
    out
}

/// Number for a CSV file: shortest decimal form that reads back the same double, with a
/// decimal comma when asked.
pub fn csv_num(x: f64, decimal_comma: bool) -> String {
    let a = x.abs();
    let s = if x == x.trunc() && a < 1e15 {
        format!("{}", x as i64)
    } else if (1e-4..1e15).contains(&a) {
        format!("{x}")
    } else {
        format!("{x:e}")
    };
    if decimal_comma { s.replace('.', ",") } else { s }
}

/// Text field of a CSV file (quoted when it contains a separator, a quote or a line break).
pub fn csv_text(s: &str, sep: char) -> String {
    if s.contains(sep) || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_back_exactly() {
        for x in [0.1, -2.5, 1e-20, 123456.789, 1e300, 2.0f64.sqrt(), 1e9 + 0.25, 3.0] {
            let s = rnum(x);
            assert_eq!(s.parse::<f64>().unwrap(), x, "{s}");
            let c = csv_num(x, false);
            assert_eq!(c.parse::<f64>().unwrap(), x, "{c}");
        }
        assert_eq!(rnum(f64::NAN), "NaN");
        assert_eq!(rnum(f64::NEG_INFINITY), "-Inf");
        assert_eq!(rnum(42.0), "42");
        assert_eq!(csv_num(0.5, true), "0,5");
    }

    #[test]
    fn strings_are_escaped() {
        assert_eq!(rstr("a \"b\" \\ c"), "\"a \\\"b\\\" \\\\ c\"");
        assert_eq!(csv_text("a,b", ','), "\"a,b\"");
        assert_eq!(csv_text("a;b", ','), "a;b");
        assert_eq!(fill("x <- @v@ + @v@", &[("v", "1")]), "x <- 1 + 1");
    }
}

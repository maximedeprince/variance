//! Script parser: comments, commands with arguments, loops and inline data blocks.

use crate::ScriptError;

/// A parsed statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// `ForEach <n>` … `Next`.
    ForCount {
        /// Number of iterations.
        count: usize,
        /// Body.
        body: Vec<Stmt>,
        /// Line.
        line: usize,
    },
    /// `ForEach <file pattern>` … `Next`.
    ForFiles {
        /// Pattern such as `*.txt`.
        pattern: String,
        /// Body.
        body: Vec<Stmt>,
        /// Line.
        line: usize,
    },
    /// `ForEachSheet` … `Next`.
    ForSheets {
        /// Body.
        body: Vec<Stmt>,
        /// Line.
        line: usize,
    },
    /// Any other command.
    Command {
        /// Command name (lower case).
        name: String,
        /// Arguments (quotes removed).
        args: Vec<String>,
        /// Inline data (for `InsertData`).
        data: Option<String>,
        /// Line.
        line: usize,
    },
}

/// Splits arguments separated by commas and/or spaces, honouring double quotes.
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut had_quotes = false;
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                had_quotes = true;
            }
            ',' | ' ' | '\t' if !quoted => {
                if !cur.is_empty() || had_quotes {
                    out.push(std::mem::take(&mut cur));
                }
                had_quotes = false;
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() || had_quotes {
        out.push(cur);
    }
    out
}

/// Removes `//` line comments and `/* … */` block comments outside quotes, keeping 1-based
/// line numbers.
fn strip_comments(src: &str) -> Vec<(usize, String)> {
    let mut lines = Vec::new();
    let mut in_block = false;
    for (i, raw) in src.lines().enumerate() {
        let mut line = String::new();
        let mut chars = raw.chars().peekable();
        let mut quoted = false;
        while let Some(c) = chars.next() {
            if in_block {
                if c == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    in_block = false;
                }
                continue;
            }
            if c == '"' {
                quoted = !quoted;
            }
            if !quoted && c == '/' && chars.peek() == Some(&'/') {
                break;
            }
            if !quoted && c == '/' && chars.peek() == Some(&'*') {
                chars.next();
                in_block = true;
                continue;
            }
            line.push(c);
        }
        lines.push((i + 1, line.trim().to_string()));
    }
    lines
}

/// Parses a script.
///
/// # Errors
///
/// [`ScriptError`] on unmatched `ForEach` / `Next` loops or missing loop arguments.
pub fn parse(src: &str) -> Result<Vec<Stmt>, ScriptError> {
    let lines = strip_comments(src);
    let mut pos = 0;
    let stmts = parse_block(&lines, &mut pos, false)?;
    Ok(stmts)
}

/// Parses statements until end of input or a matching `Next` (when `in_loop` is true).
fn parse_block(
    lines: &[(usize, String)],
    pos: &mut usize,
    in_loop: bool,
) -> Result<Vec<Stmt>, ScriptError> {
    let mut out = Vec::new();
    while *pos < lines.len() {
        let (line, text) = &lines[*pos];
        *pos += 1;
        if text.is_empty() {
            continue;
        }
        let (head, rest) = text
            .split_once(char::is_whitespace)
            .map_or((text.as_str(), ""), |(a, b)| (a, b.trim()));
        let name = head.to_ascii_lowercase();
        match name.as_str() {
            "next" => {
                if !in_loop {
                    return Err(ScriptError::new(*line, "Next without ForEach"));
                }
                return Ok(out);
            }
            "foreach" => {
                let arg = split_args(rest).into_iter().next().unwrap_or_default();
                let start = *line;
                let body = parse_block(lines, pos, true)?;
                if let Ok(n) = arg.parse::<usize>() {
                    out.push(Stmt::ForCount { count: n, body, line: start });
                } else if arg.is_empty() {
                    return Err(ScriptError::new(
                        start,
                        "ForEach needs a number of loops or a file pattern",
                    ));
                } else {
                    out.push(Stmt::ForFiles { pattern: arg, body, line: start });
                }
            }
            "foreachsheet" => {
                let start = *line;
                let body = parse_block(lines, pos, true)?;
                out.push(Stmt::ForSheets { body, line: start });
            }
            "insertdata" | "insertdatalink" => {
                let mut data = String::new();
                let mut started = false;
                while *pos < lines.len() {
                    let (_, t) = &lines[*pos];
                    *pos += 1;
                    if t.eq_ignore_ascii_case("<data>") {
                        started = true;
                        continue;
                    }
                    if t.eq_ignore_ascii_case("</data>") {
                        break;
                    }
                    if started {
                        data.push_str(t);
                        data.push('\n');
                    }
                }
                out.push(Stmt::Command {
                    name,
                    args: split_args(rest),
                    data: Some(data),
                    line: *line,
                });
            }
            _ => out.push(Stmt::Command { name, args: split_args(rest), data: None, line: *line }),
        }
    }
    if in_loop {
        return Err(ScriptError::new(lines.last().map_or(1, |l| l.0), "ForEach without Next"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_loops_comments_and_data() {
        let src = "/* header\ncomment */\nSetPath \"C:\\data, files\"\nForEach 3 // loop\n  GoTo R 1\n  WTable \"Param\", 2, 1\nNext\nInsertData 1, 1\n<data>\n1\t2\n3\t4\n</data>\n";
        let s = parse(src).unwrap();
        assert_eq!(s.len(), 3);
        match &s[0] {
            Stmt::Command { name, args, .. } => {
                assert_eq!(name, "setpath");
                assert_eq!(args, &vec!["C:\\data, files".to_string()]);
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(&s[1], Stmt::ForCount { count: 3, body, .. } if body.len() == 2));
        assert!(matches!(&s[2], Stmt::Command { data: Some(d), .. } if d == "1\t2\n3\t4\n"));
        assert!(parse("ForEach 2\nBeep\n").is_err());
        assert!(parse("Next").is_err());
    }
}

//! Lexer and recursive-descent parser.

use crate::ExprError;
use crate::ast::{BinOp, Expr, Stmt, lookup};

/// A token of the equation language.
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(&'static str),
    Newline,
    Eof,
}

/// A token and the position (line, column) where it starts.
#[derive(Debug, Clone)]
struct Token {
    tok: Tok,
    line: usize,
    col: usize,
}

/// Splits the source into tokens, dropping blanks and comments (`;` or `//` to the end of the line,
/// `/* … */`); the list ends with `Eof`.
fn lex(src: &str) -> Result<Vec<Token>, ExprError> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let (mut i, mut line, mut col) = (0usize, 1usize, 1usize);
    while i < chars.len() {
        let c = chars[i];
        let (l0, c0) = (line, col);
        match c {
            '\n' => {
                out.push(Token { tok: Tok::Newline, line, col });
                i += 1;
                line += 1;
                col = 1;
            }
            ' ' | '\t' | '\r' => {
                i += 1;
                col += 1;
            }
            ';' => i = line_end(&chars, i),
            '/' if chars.get(i + 1) == Some(&'/') => i = line_end(&chars, i),
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    if chars[i] == '\n' {
                        line += 1;
                        col = 1;
                    }
                    i += 1;
                }
                i += 2;
            }
            '0'..='9' | '.' => {
                let end = number_end(&chars, i);
                let text: String = chars[i..end].iter().collect();
                let v: f64 = text
                    .parse()
                    .map_err(|_| ExprError::new(format!("invalid number '{text}'"), l0, c0))?;
                col += end - i;
                i = end;
                out.push(Token { tok: Tok::Num(v), line: l0, col: c0 });
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                col += i - start;
                out.push(Token { tok: word(text), line: l0, col: c0 });
            }
            _ => {
                let Some((op, n)) = operator(&chars, i) else {
                    return Err(ExprError::new(format!("unexpected character '{c}'"), l0, c0));
                };
                out.push(Token { tok: Tok::Op(op), line: l0, col: c0 });
                i += n;
                col += n;
            }
        }
    }
    out.push(Token { tok: Tok::Eof, line, col });
    Ok(out)
}

/// End of a comment that starts at `i` and runs to the end of the line (the newline is not
/// part of it).
fn line_end(chars: &[char], mut i: usize) -> usize {
    while i < chars.len() && chars[i] != '\n' {
        i += 1;
    }
    i
}

/// End of the number that starts at `start`: digits and points, then an exponent when one
/// follows (`e` or `E`, an optional sign and at least one digit).
fn number_end(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
        i += 1;
    }
    if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
        let save = i;
        i += 1;
        if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
            i += 1;
        }
        if i < chars.len() && chars[i].is_ascii_digit() {
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
        } else {
            i = save;
        }
    }
    i
}

/// A keyword operator (AND, OR, NOT, in any case) or a name.
fn word(text: String) -> Tok {
    match text.to_ascii_uppercase().as_str() {
        "AND" => Tok::Op("AND"),
        "OR" => Tok::Op("OR"),
        "NOT" => Tok::Op("NOT"),
        _ => Tok::Ident(text),
    }
}

/// The operator at `i` and its length in characters, two-character operators first.
/// Alternative spellings give the canonical operator (`!=` is `<>`, `&&` is `AND`…).
fn operator(chars: &[char], i: usize) -> Option<(&'static str, usize)> {
    let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
    match two.as_str() {
        "<=" => Some(("<=", 2)),
        ">=" => Some((">=", 2)),
        "<>" | "!=" => Some(("<>", 2)),
        "==" => Some(("=", 2)),
        "&&" => Some(("AND", 2)),
        "||" => Some(("OR", 2)),
        _ => match chars[i] {
            '+' => Some(("+", 1)),
            '-' => Some(("-", 1)),
            '*' => Some(("*", 1)),
            '/' => Some(("/", 1)),
            '^' => Some(("^", 1)),
            // Square brackets are accepted as parentheses.
            '(' | '[' => Some(("(", 1)),
            ')' | ']' => Some((")", 1)),
            ',' => Some((",", 1)),
            '=' => Some(("=", 1)),
            '<' => Some(("<", 1)),
            '>' => Some((">", 1)),
            '\'' => Some(("'", 1)),
            '!' => Some(("NOT", 1)),
            _ => None,
        },
    }
}

/// Recursive-descent parser over the tokens. Each method parses one level of precedence, from the
/// lowest (OR) to the highest (numbers, names, calls and parentheses).
struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    /// The current token.
    fn peek(&self) -> &Token {
        &self.toks[self.pos]
    }

    /// The current token, moving past it (the final `Eof` is never passed).
    fn next(&mut self) -> Token {
        let t = self.toks[self.pos].clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    /// Whether the current token is the operator `op`.
    fn is_op(&self, op: &str) -> bool {
        matches!(&self.peek().tok, Tok::Op(o) if *o == op)
    }

    /// Moves past the operator `op`, which must come next.
    fn expect_op(&mut self, op: &str) -> Result<(), ExprError> {
        if self.is_op(op) {
            self.next();
            Ok(())
        } else {
            let t = self.peek();
            Err(ExprError::new(format!("expected '{op}'"), t.line, t.col))
        }
    }

    /// Moves past blank lines.
    fn skip_newlines(&mut self) {
        while self.peek().tok == Tok::Newline {
            self.next();
        }
    }

    /// `name = expression` or `name' = expression` (a derivative), alone on its line.
    fn statement(&mut self) -> Result<Stmt, ExprError> {
        let t = self.next();
        let Tok::Ident(name) = t.tok else {
            return Err(ExprError::new(
                "a statement must start with a variable name (e.g. Y = …)",
                t.line,
                t.col,
            ));
        };
        let derivative = if self.is_op("'") {
            self.next();
            true
        } else {
            false
        };
        self.expect_op("=")?;
        let expr = self.expr()?;
        match self.peek().tok {
            Tok::Newline | Tok::Eof => {}
            _ => {
                let t = self.peek();
                return Err(ExprError::new("unexpected text after the expression", t.line, t.col));
            }
        }
        Ok(Stmt { target: name, derivative, expr, line: t.line })
    }

    /// `a OR b`, the lowest precedence.
    fn expr(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.and()?;
        while self.is_op("OR") {
            self.next();
            let rhs = self.and()?;
            lhs = Expr::Bin(BinOp::Or, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// `a AND b`.
    fn and(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.not()?;
        while self.is_op("AND") {
            self.next();
            let rhs = self.not()?;
            lhs = Expr::Bin(BinOp::And, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// `NOT a`.
    fn not(&mut self) -> Result<Expr, ExprError> {
        if self.is_op("NOT") {
            self.next();
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.comparison()
    }

    /// `a < b`, `a <= b`, `a = b`, `a <> b`… (not chained).
    fn comparison(&mut self) -> Result<Expr, ExprError> {
        let lhs = self.additive()?;
        let op = match &self.peek().tok {
            Tok::Op("<") => BinOp::Lt,
            Tok::Op(">") => BinOp::Gt,
            Tok::Op("<=") => BinOp::Le,
            Tok::Op(">=") => BinOp::Ge,
            Tok::Op("=") => BinOp::Eq,
            Tok::Op("<>") => BinOp::Ne,
            _ => return Ok(lhs),
        };
        self.next();
        let rhs = self.additive()?;
        Ok(Expr::Bin(op, Box::new(lhs), Box::new(rhs)))
    }

    /// `a + b` and `a - b`, left to right.
    fn additive(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.multiplicative()?;
        loop {
            let op = match &self.peek().tok {
                Tok::Op("+") => BinOp::Add,
                Tok::Op("-") => BinOp::Sub,
                _ => return Ok(lhs),
            };
            self.next();
            let rhs = self.multiplicative()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
    }

    /// `a * b` and `a / b`, left to right.
    fn multiplicative(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.unary()?;
        loop {
            let op = match &self.peek().tok {
                Tok::Op("*") => BinOp::Mul,
                Tok::Op("/") => BinOp::Div,
                _ => return Ok(lhs),
            };
            self.next();
            let rhs = self.unary()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
    }

    /// A sign before an operand: `-a`, `+a`.
    fn unary(&mut self) -> Result<Expr, ExprError> {
        if self.is_op("-") {
            self.next();
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        if self.is_op("+") {
            self.next();
            return self.unary();
        }
        self.power()
    }

    /// `a ^ b`, right-associative, the exponent taking its own sign (`2^-1`).
    fn power(&mut self) -> Result<Expr, ExprError> {
        let base = self.primary()?;
        if self.is_op("^") {
            self.next();
            let exp = self.unary()?;
            return Ok(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    /// A number, a name, a function call, `IF(condition, then, else)` or a parenthesized
    /// expression.
    fn primary(&mut self) -> Result<Expr, ExprError> {
        let t = self.next();
        match t.tok {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::Op("(") => {
                let e = self.expr()?;
                self.expect_op(")")?;
                Ok(e)
            }
            Tok::Ident(name) => {
                if self.is_op("(") {
                    self.next();
                    let mut args = Vec::new();
                    if !self.is_op(")") {
                        loop {
                            args.push(self.expr()?);
                            if self.is_op(",") {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect_op(")")?;
                    if name.eq_ignore_ascii_case("IF") {
                        if args.len() != 3 {
                            return Err(ExprError::new(
                                "IF needs three arguments: IF(condition, then, else)",
                                t.line,
                                t.col,
                            ));
                        }
                        let mut it = args.into_iter();
                        let (c, a, b) = (
                            it.next().unwrap_or(Expr::Num(0.0)),
                            it.next().unwrap_or(Expr::Num(0.0)),
                            it.next().unwrap_or(Expr::Num(0.0)),
                        );
                        return Ok(Expr::If(Box::new(c), Box::new(a), Box::new(b)));
                    }
                    let Some((f, (lo, hi))) = lookup(&name) else {
                        return Err(ExprError::new(
                            format!("unknown function '{name}'"),
                            t.line,
                            t.col,
                        ));
                    };
                    if args.len() < lo || args.len() > hi {
                        return Err(ExprError::new(
                            format!("wrong number of arguments for '{name}'"),
                            t.line,
                            t.col,
                        ));
                    }
                    Ok(Expr::Call(f, args))
                } else if name.eq_ignore_ascii_case("PI") {
                    Ok(Expr::Num(std::f64::consts::PI))
                } else {
                    Ok(Expr::Name(name, t.line, t.col))
                }
            }
            Tok::Eof | Tok::Newline => {
                Err(ExprError::new("unexpected end of expression", t.line, t.col))
            }
            Tok::Op(o) => Err(ExprError::new(format!("unexpected '{o}'"), t.line, t.col)),
        }
    }
}

/// Parses a program made of statements (one per line).
pub(crate) fn parse_program(src: &str) -> Result<Vec<Stmt>, ExprError> {
    let mut p = Parser { toks: lex(src)?, pos: 0 };
    let mut stmts = Vec::new();
    loop {
        p.skip_newlines();
        if p.peek().tok == Tok::Eof {
            break;
        }
        stmts.push(p.statement()?);
    }
    if stmts.is_empty() {
        return Err(ExprError::new("the equation is empty", 1, 1));
    }
    Ok(stmts)
}

/// Parses a single expression (no assignment).
pub(crate) fn parse_expression(src: &str) -> Result<Expr, ExprError> {
    let mut p = Parser { toks: lex(src)?, pos: 0 };
    p.skip_newlines();
    let e = p.expr()?;
    p.skip_newlines();
    if p.peek().tok != Tok::Eof {
        let t = p.peek();
        return Err(ExprError::new("unexpected text after the expression", t.line, t.col));
    }
    Ok(e)
}

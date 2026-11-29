//! Abstract syntax tree.

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

/// Built-in functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    /// Absolute value.
    Abs,
    /// Square root.
    Sqrt,
    /// Exponential.
    Exp,
    /// Natural logarithm.
    Ln,
    /// Base-10 logarithm.
    Log10,
    /// Base-2 logarithm.
    Log2,
    /// Sine.
    Sin,
    /// Cosine.
    Cos,
    /// Tangent.
    Tan,
    /// Arc sine.
    Asin,
    /// Arc cosine.
    Acos,
    /// Arc tangent.
    Atan,
    /// Two-argument arc tangent.
    Atan2,
    /// Hyperbolic sine.
    Sinh,
    /// Hyperbolic cosine.
    Cosh,
    /// Hyperbolic tangent.
    Tanh,
    /// Truncation toward zero.
    Int,
    /// Floor.
    Floor,
    /// Ceiling.
    Ceil,
    /// Rounding (optionally to k decimals).
    Round,
    /// Minimum of the arguments.
    Min,
    /// Maximum of the arguments.
    Max,
    /// Sign (−1, 0, 1).
    Sign,
    /// Gamma function.
    Gamma,
    /// Log-gamma.
    GammaLn,
    /// Error function.
    Erf,
    /// Complementary error function.
    Erfc,
    /// Cumulative standard normal distribution.
    Zdist,
    /// Two-tailed P value of t with df.
    Tdist,
    /// Upper-tail P value of chi-square with df.
    Chidist,
    /// Upper-tail P value of F with (df1, df2).
    Fdist,
    /// Radians to degrees.
    Deg,
    /// Degrees to radians.
    Rad,
}

/// Name, function and arity (min, max; `usize::MAX` = variadic).
pub(crate) const FUNCTIONS: &[(&str, Func, (usize, usize))] = &[
    ("ABS", Func::Abs, (1, 1)),
    ("SQRT", Func::Sqrt, (1, 1)),
    ("EXP", Func::Exp, (1, 1)),
    ("LN", Func::Ln, (1, 1)),
    ("LOG", Func::Log10, (1, 1)),
    ("LOG10", Func::Log10, (1, 1)),
    ("LOG2", Func::Log2, (1, 1)),
    ("SIN", Func::Sin, (1, 1)),
    ("COS", Func::Cos, (1, 1)),
    ("TAN", Func::Tan, (1, 1)),
    ("ASIN", Func::Asin, (1, 1)),
    ("ARCSIN", Func::Asin, (1, 1)),
    ("ACOS", Func::Acos, (1, 1)),
    ("ARCCOS", Func::Acos, (1, 1)),
    ("ATAN", Func::Atan, (1, 1)),
    ("ARCTAN", Func::Atan, (1, 1)),
    ("ATAN2", Func::Atan2, (2, 2)),
    ("ARCTAN2", Func::Atan2, (2, 2)),
    ("SINH", Func::Sinh, (1, 1)),
    ("COSH", Func::Cosh, (1, 1)),
    ("TANH", Func::Tanh, (1, 1)),
    ("INT", Func::Int, (1, 1)),
    ("FLOOR", Func::Floor, (1, 1)),
    ("CEIL", Func::Ceil, (1, 1)),
    ("ROUND", Func::Round, (1, 2)),
    ("MIN", Func::Min, (2, usize::MAX)),
    ("MAX", Func::Max, (2, usize::MAX)),
    ("SIGN", Func::Sign, (1, 1)),
    ("SGN", Func::Sign, (1, 1)),
    ("GAMMA", Func::Gamma, (1, 1)),
    ("GAMMALN", Func::GammaLn, (1, 1)),
    ("ERF", Func::Erf, (1, 1)),
    ("ERFC", Func::Erfc, (1, 1)),
    ("ZDIST", Func::Zdist, (1, 1)),
    ("TDIST", Func::Tdist, (2, 2)),
    ("CHIDIST", Func::Chidist, (2, 2)),
    ("FDIST", Func::Fdist, (3, 3)),
    ("DEG", Func::Deg, (1, 1)),
    ("RAD", Func::Rad, (1, 1)),
];

/// Looks a function up by (case-insensitive) name.
pub(crate) fn lookup(name: &str) -> Option<(Func, (usize, usize))> {
    let up = name.to_ascii_uppercase();
    FUNCTIONS.iter().find(|(n, _, _)| *n == up).map(|(_, f, a)| (*f, *a))
}

/// Parsed expression with symbolic names.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    Num(f64),
    Name(String, usize, usize),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
}

/// A statement `target = expr` (or `target' = expr` for derivatives).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Stmt {
    pub target: String,
    pub derivative: bool,
    pub expr: Expr,
    pub line: usize,
}

/// Compiled expression with resolved variable slots.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Node {
    Const(f64),
    Slot(usize),
    Neg(Box<Node>),
    Not(Box<Node>),
    Bin(BinOp, Box<Node>, Box<Node>),
    Call(Func, Vec<Node>),
    If(Box<Node>, Box<Node>, Box<Node>),
}

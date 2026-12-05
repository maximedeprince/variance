//! Translates compiled [`Program`](crate::Program) and [`Equation`](crate::Equation) ASTs
//! into clean, self-contained base-R functions for verification and export.

use crate::ast::{BinOp, Func, Node};
use crate::{Equation, EquationKind, Program};

/// Formats a floating-point constant as an R numeric literal.
fn r_num(v: f64) -> String {
    if !v.is_finite() {
        return if v.is_nan() {
            "NaN".into()
        } else if v.is_sign_positive() {
            "Inf".into()
        } else {
            "-Inf".into()
        };
    }
    let s = format!("{v:.17}");
    if s.contains('.') {
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" { "0".into() } else { trimmed.to_string() }
    } else {
        s
    }
}

/// Converts a slot index into a safe R variable name (`in_0`, `p[1]`, `v_0`…).
fn slot_expr(prog: &Program, slot: usize, input_names: &[&str], param_vec: &str) -> String {
    let n_in = prog.inputs().len();
    let n_par = prog.parameters().len();
    if slot < n_in {
        input_names.get(slot).map_or_else(|| format!("in_{slot}"), |s| (*s).to_string())
    } else if slot < n_in + n_par {
        format!("{param_vec}[{}]", slot - n_in + 1)
    } else {
        format!("v_{}", slot - n_in - n_par)
    }
}

/// Renders one AST node as an R expression evaluated on scalar inputs.
fn emit_node(node: &Node, prog: &Program, input_names: &[&str], param_vec: &str) -> String {
    match node {
        Node::Const(v) => r_num(*v),
        Node::Slot(s) => slot_expr(prog, *s, input_names, param_vec),
        Node::Neg(a) => format!("(-{})", emit_node(a, prog, input_names, param_vec)),
        Node::Not(a) => {
            let e = emit_node(a, prog, input_names, param_vec);
            format!("as.numeric(!isTRUE(({e}) != 0))")
        }
        Node::If(c, a, b) => {
            let cond = emit_node(c, prog, input_names, param_vec);
            let t = emit_node(a, prog, input_names, param_vec);
            let f = emit_node(b, prog, input_names, param_vec);
            format!("(if (isTRUE(({cond}) != 0)) ({t}) else ({f}))")
        }
        Node::Bin(op, a, b) => emit_bin(*op, a, b, prog, input_names, param_vec),
        Node::Call(f, args) => emit_call(*f, args, prog, input_names, param_vec),
    }
}

/// Renders a binary operation node as an R expression.
fn emit_bin(
    op: BinOp,
    a: &Node,
    b: &Node,
    prog: &Program,
    input_names: &[&str],
    param_vec: &str,
) -> String {
    let x = emit_node(a, prog, input_names, param_vec);
    let y = emit_node(b, prog, input_names, param_vec);
    match op {
        BinOp::Add => format!("({x} + {y})"),
        BinOp::Sub => format!("({x} - {y})"),
        BinOp::Mul => format!("({x} * {y})"),
        BinOp::Div => format!("({x} / {y})"),
        BinOp::Pow => format!("(({x})^({y}))"),
        BinOp::Lt => format!("as.numeric({x} < {y})"),
        BinOp::Gt => format!("as.numeric({x} > {y})"),
        BinOp::Le => format!("as.numeric({x} <= {y})"),
        BinOp::Ge => format!("as.numeric({x} >= {y})"),
        BinOp::Eq => format!("as.numeric({x} == {y})"),
        BinOp::Ne => format!("as.numeric({x} != {y})"),
        BinOp::And => format!("as.numeric(isTRUE(({x}) != 0) && isTRUE(({y}) != 0))"),
        BinOp::Or => format!("as.numeric(isTRUE(({x}) != 0) || isTRUE(({y}) != 0))"),
    }
}

/// Renders a built-in function call as an R expression using base R primitives only.
fn emit_call(
    func: Func,
    args: &[Node],
    prog: &Program,
    input_names: &[&str],
    param_vec: &str,
) -> String {
    let a: Vec<String> = args.iter().map(|n| emit_node(n, prog, input_names, param_vec)).collect();
    match func {
        Func::Abs => format!("abs({})", a[0]),
        Func::Sqrt => format!("sqrt({})", a[0]),
        Func::Exp => format!("exp({})", a[0]),
        Func::Ln => format!("log({})", a[0]),
        Func::Log10 => format!("log10({})", a[0]),
        Func::Log2 => format!("log2({})", a[0]),
        Func::Sin => format!("sin({})", a[0]),
        Func::Cos => format!("cos({})", a[0]),
        Func::Tan => format!("tan({})", a[0]),
        Func::Asin => format!("asin({})", a[0]),
        Func::Acos => format!("acos({})", a[0]),
        Func::Atan => format!("atan({})", a[0]),
        Func::Atan2 => format!("atan2({}, {})", a[0], a[1]),
        Func::Sinh => format!("sinh({})", a[0]),
        Func::Cosh => format!("cosh({})", a[0]),
        Func::Tanh => format!("tanh({})", a[0]),
        Func::Int => format!("trunc({})", a[0]),
        Func::Floor => format!("floor({})", a[0]),
        Func::Ceil => format!("ceiling({})", a[0]),
        Func::Round => {
            if a.len() == 2 {
                format!(
                    "(sign(({0}) * 10^trunc({1})) * floor(abs(({0}) * 10^trunc({1})) + 0.5) / 10^trunc({1}))",
                    a[0], a[1]
                )
            } else {
                format!("(sign({0}) * floor(abs({0}) + 0.5))", a[0])
            }
        }
        Func::Min => format!("min({})", a.join(", ")),
        Func::Max => format!("max({})", a.join(", ")),
        Func::Sign => format!("sign({})", a[0]),
        Func::Gamma => format!("gamma({})", a[0]),
        Func::GammaLn => format!("lgamma({})", a[0]),
        Func::Erf => format!("(2 * pnorm(({}) * sqrt(2)) - 1)", a[0]),
        Func::Erfc => format!("(2 * pnorm(-({}) * sqrt(2)))", a[0]),
        Func::Zdist => format!("pnorm({})", a[0]),
        Func::Tdist => format!("(2 * pt(-abs({}), {}))", a[0], a[1]),
        Func::Chidist => format!("pchisq({}, {}, lower.tail = FALSE)", a[0], a[1]),
        Func::Fdist => format!("pf({}, {}, {}, lower.tail = FALSE)", a[0], a[1], a[2]),
        Func::Deg => format!("(({}) * 180 / pi)", a[0]),
        Func::Rad => format!("(({}) * pi / 180)", a[0]),
    }
}

impl Program {
    /// Emits R statements evaluating this program on scalar `input_names` and parameter vector
    /// `param_vec`, returning the expression of the result variable.
    #[must_use]
    pub fn to_r_body(&self, input_names: &[&str], param_vec: &str) -> String {
        let mut lines = Vec::new();
        for (slot, node) in self.statements() {
            let lhs = slot_expr(self, *slot, input_names, param_vec);
            let rhs = emit_node(node, self, input_names, param_vec);
            lines.push(format!("  {lhs} <- {rhs}"));
        }
        let res = slot_expr(self, self.result_slot_index(), input_names, param_vec);
        lines.push(format!("  {res}"));
        lines.join("\n")
    }
}

impl Equation {
    /// Emits a self-contained base-R function `fn_name(x, p)` evaluating this equation on any
    /// numeric vector `x` and numeric parameter vector `p` (ordered like [`Equation::parameters`]).
    ///
    /// Supports explicit, implicit (the root of `y − f(x, y)` nearest to 0, found as Variance
    /// finds it: brackets `[0, w]` then `[−w, 0]` doubled from `w = 1`, then `uniroot`), and
    /// differential (`Y' = ...`, integrated with classical 4th-order Runge-Kutta) equations.
    #[must_use]
    pub fn to_r_function(&self, fn_name: &str) -> String {
        let body = self.program_ref().to_r_body(&["x", "y"], "p");
        match self.kind() {
            EquationKind::Explicit => format!(
                "{fn_name}_one <- function(x, p) {{\n  y <- 0\n{body}\n}}\n\
                 {fn_name} <- function(x, p) vapply(x, function(xi) {fn_name}_one(xi, p), 0.0)"
            ),
            EquationKind::Implicit => format!(
                "{fn_name}_rhs <- function(x, y, p) {{\n{body}\n}}\n\
                 {fn_name}_one <- function(x, p) {{\n\
                   g <- function(y) y - {fn_name}_rhs(x, y, p)\n\
                   if (isTRUE(suppressWarnings(g(0)) == 0)) return(0)\n\
                   w <- 1\n\
                   for (k in 1:80) {{\n\
                     for (ab in list(c(0, w), c(-w, 0))) {{\n\
                       fa <- suppressWarnings(g(ab[1])); fb <- suppressWarnings(g(ab[2]))\n\
                       if (is.finite(fa) && is.finite(fb) && fa * fb <= 0) {{\n\
                         return(stats::uniroot(g, ab, tol = 1e-12, maxiter = 200)$root)\n\
                       }}\n\
                     }}\n\
                     w <- w * 2\n\
                   }}\n\
                   NaN\n\
                 }}\n\
                 {fn_name} <- function(x, p) vapply(x, function(xi) {fn_name}_one(xi, p), 0.0)"
            ),
            EquationKind::Differential => {
                let y0_idx = self.parameter_index("Y0").map_or(1, |i| i + 1);
                let x0_expr = self
                    .parameter_index("X0")
                    .map_or_else(|| "0".to_string(), |i| format!("p[{}]", i + 1));
                format!(
                    "{fn_name}_ode <- function(x, y, p) {{\n{body}\n}}\n\
                     {fn_name}_one <- function(x_target, p) {{\n\
                       x0 <- {x0_expr}; y <- p[{y0_idx}]\n\
                       if (!is.finite(x_target) || !is.finite(x0) || !is.finite(y)) return(NaN)\n\
                       if (x_target == x0) return(y)\n\
                       steps <- 200L\n\
                       h <- (x_target - x0) / steps; x <- x0\n\
                       for (i in seq_len(steps)) {{\n\
                         k1 <- {fn_name}_ode(x, y, p)\n\
                         k2 <- {fn_name}_ode(x + 0.5 * h, y + 0.5 * h * k1, p)\n\
                         k3 <- {fn_name}_ode(x + 0.5 * h, y + 0.5 * h * k2, p)\n\
                         k4 <- {fn_name}_ode(x + h, y + h * k3, p)\n\
                         y <- y + (h / 6) * (k1 + 2 * k2 + 2 * k3 + k4); x <- x + h\n\
                         if (!is.finite(y)) return(NaN)\n\
                       }}\n\
                       y\n\
                     }}\n\
                     {fn_name} <- function(x, p) vapply(x, function(xi) {fn_name}_one(xi, p), 0.0)"
                )
            }
        }
    }
}

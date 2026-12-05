//! Translates compiled [`Program`](crate::Program) and [`Equation`](crate::Equation) ASTs
//! into clean, self-contained Python (`NumPy` / `SciPy`) functions for verification and export.

use crate::ast::{BinOp, Func, Node};
use crate::{Equation, EquationKind, Program};

/// Formats a floating-point constant as a Python `float` literal.
fn py_num(v: f64) -> String {
    if !v.is_finite() {
        return if v.is_nan() {
            "float('nan')".into()
        } else if v.is_sign_positive() {
            "float('inf')".into()
        } else {
            "float('-inf')".into()
        };
    }
    let s = format!("{v:.17}");
    let out = if s.contains('.') {
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" { "0".to_string() } else { trimmed.to_string() }
    } else {
        s
    };
    if out.contains('.') || out.contains('e') || out.contains('E') {
        out
    } else {
        format!("{out}.0")
    }
}

/// Converts a slot index into a safe Python variable name (`in_0`, `p[0]`, `v_0`…).
fn slot_expr(prog: &Program, slot: usize, input_names: &[&str], param_vec: &str) -> String {
    let n_in = prog.inputs().len();
    let n_par = prog.parameters().len();
    if slot < n_in {
        input_names.get(slot).map_or_else(|| format!("in_{slot}"), |s| (*s).to_string())
    } else if slot < n_in + n_par {
        format!("{param_vec}[{}]", slot - n_in)
    } else {
        format!("v_{}", slot - n_in - n_par)
    }
}

/// Whether `node` calls a `scipy.special` function (`gamma`, `gammaln`, `erf`, `erfc`).
fn node_uses_special(node: &Node) -> bool {
    match node {
        Node::Const(_) | Node::Slot(_) => false,
        Node::Neg(a) | Node::Not(a) => node_uses_special(a),
        Node::Bin(_, a, b) => node_uses_special(a) || node_uses_special(b),
        Node::If(c, a, b) => node_uses_special(c) || node_uses_special(a) || node_uses_special(b),
        Node::Call(f, args) => {
            matches!(f, Func::Gamma | Func::GammaLn | Func::Erf | Func::Erfc)
                || args.iter().any(node_uses_special)
        }
    }
}

/// Renders one AST node as a `NumPy`-compatible Python expression.
fn emit_node(node: &Node, prog: &Program, input_names: &[&str], param_vec: &str) -> String {
    match node {
        Node::Const(v) => py_num(*v),
        Node::Slot(s) => slot_expr(prog, *s, input_names, param_vec),
        Node::Neg(a) => format!("(-{})", emit_node(a, prog, input_names, param_vec)),
        Node::Not(a) => {
            let e = emit_node(a, prog, input_names, param_vec);
            format!("np.where(({e} != 0.0) & ~np.isnan({e}), 0.0, 1.0)")
        }
        Node::If(c, a, b) => {
            let cond = emit_node(c, prog, input_names, param_vec);
            let t = emit_node(a, prog, input_names, param_vec);
            let f = emit_node(b, prog, input_names, param_vec);
            format!("np.where(({cond} != 0.0) & ~np.isnan({cond}), {t}, {f})")
        }
        Node::Bin(op, a, b) => emit_bin(*op, a, b, prog, input_names, param_vec),
        Node::Call(f, args) => emit_call(*f, args, prog, input_names, param_vec),
    }
}

/// Renders a binary operation node as a `NumPy`-compatible Python expression.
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
        BinOp::Div => format!("np.true_divide({x}, {y})"),
        BinOp::Pow => format!("np.power({x}, {y})"),
        BinOp::Lt => format!("np.where({x} < {y}, 1.0, 0.0)"),
        BinOp::Gt => format!("np.where({x} > {y}, 1.0, 0.0)"),
        BinOp::Le => format!("np.where({x} <= {y}, 1.0, 0.0)"),
        BinOp::Ge => format!("np.where({x} >= {y}, 1.0, 0.0)"),
        BinOp::Eq => format!("np.where({x} == {y}, 1.0, 0.0)"),
        BinOp::Ne => format!("np.where({x} != {y}, 1.0, 0.0)"),
        BinOp::And => {
            format!(
                "np.where((({x} != 0.0) & ~np.isnan({x})) & (({y} != 0.0) & ~np.isnan({y})), 1.0, 0.0)"
            )
        }
        BinOp::Or => {
            format!(
                "np.where((({x} != 0.0) & ~np.isnan({x})) | (({y} != 0.0) & ~np.isnan({y})), 1.0, 0.0)"
            )
        }
    }
}

/// Renders a built-in function call as a `NumPy`/`SciPy` Python expression.
fn emit_call(
    func: Func,
    args: &[Node],
    prog: &Program,
    input_names: &[&str],
    param_vec: &str,
) -> String {
    let a: Vec<String> = args.iter().map(|n| emit_node(n, prog, input_names, param_vec)).collect();
    match func {
        Func::Abs => format!("np.abs({})", a[0]),
        Func::Sqrt => format!("np.sqrt({})", a[0]),
        Func::Exp => format!("np.exp({})", a[0]),
        Func::Ln => format!("np.log({})", a[0]),
        Func::Log10 => format!("np.log10({})", a[0]),
        Func::Log2 => format!("np.log2({})", a[0]),
        Func::Sin => format!("np.sin({})", a[0]),
        Func::Cos => format!("np.cos({})", a[0]),
        Func::Tan => format!("np.tan({})", a[0]),
        Func::Asin => format!("np.arcsin({})", a[0]),
        Func::Acos => format!("np.arccos({})", a[0]),
        Func::Atan => format!("np.arctan({})", a[0]),
        Func::Atan2 => format!("np.arctan2({}, {})", a[0], a[1]),
        Func::Sinh => format!("np.sinh({})", a[0]),
        Func::Cosh => format!("np.cosh({})", a[0]),
        Func::Tanh => format!("np.tanh({})", a[0]),
        Func::Int => format!("np.trunc({})", a[0]),
        Func::Floor => format!("np.floor({})", a[0]),
        Func::Ceil => format!("np.ceil({})", a[0]),
        Func::Round => {
            if a.len() == 2 {
                format!(
                    "np.true_divide(np.sign(({0}) * np.power(10.0, np.trunc({1}))) \
                     * np.floor(np.abs(({0}) * np.power(10.0, np.trunc({1}))) + 0.5), \
                     np.power(10.0, np.trunc({1})))",
                    a[0], a[1]
                )
            } else {
                format!("(np.sign({0}) * np.floor(np.abs({0}) + 0.5))", a[0])
            }
        }
        // Folded from ±∞ with fmin/fmax, which skip NaN: like Variance, MIN(NaN, NaN) is +∞.
        Func::Min => a
            .into_iter()
            .fold("float('inf')".to_string(), |acc, item| format!("np.fmin({acc}, {item})")),
        Func::Max => a
            .into_iter()
            .fold("float('-inf')".to_string(), |acc, item| format!("np.fmax({acc}, {item})")),
        Func::Sign => format!("np.where(({0}) > 0.0, 1.0, np.where(({0}) < 0.0, -1.0, 0.0))", a[0]),
        Func::Gamma => format!("special.gamma({})", a[0]),
        Func::GammaLn => format!("special.gammaln({})", a[0]),
        Func::Erf => format!("special.erf({})", a[0]),
        Func::Erfc => format!("special.erfc({})", a[0]),
        Func::Zdist => format!("stats.norm.cdf({})", a[0]),
        Func::Tdist => format!("(2.0 * stats.t.sf(np.abs({}), {}))", a[0], a[1]),
        Func::Chidist => format!("stats.chi2.sf({}, {})", a[0], a[1]),
        Func::Fdist => format!("stats.f.sf({}, {}, {})", a[0], a[1], a[2]),
        Func::Deg => format!("np.degrees({})", a[0]),
        Func::Rad => format!("np.radians({})", a[0]),
    }
}

impl Program {
    /// Emits indented Python statements evaluating this program on `input_names` and parameter
    /// sequence `param_vec`, assigning the final value to `_res`.
    #[must_use]
    pub fn to_py_body(&self, input_names: &[&str], param_vec: &str, indent: usize) -> String {
        let pad = " ".repeat(indent);
        let mut lines = Vec::new();
        for (slot, node) in self.statements() {
            let lhs = slot_expr(self, *slot, input_names, param_vec);
            let rhs = emit_node(node, self, input_names, param_vec);
            lines.push(format!("{pad}{lhs} = {rhs}"));
        }
        let res = slot_expr(self, self.result_slot_index(), input_names, param_vec);
        lines.push(format!("{pad}_res = {res}"));
        lines.join("\n")
    }

    /// Whether any statement in this program references a `scipy.special` function.
    pub(crate) fn uses_scipy_special(&self) -> bool {
        self.statements().iter().any(|(_, n)| node_uses_special(n))
    }
}

impl Equation {
    /// Emits a self-contained Python (`NumPy`/`SciPy`) function `fn_name(x, p)` evaluating this
    /// equation on a scalar or 1-D `NumPy` array `x` and parameter sequence `p` (ordered like
    /// [`Equation::parameters`]).
    ///
    /// Supports explicit (vectorized `NumPy`), implicit (the root of `y − f(x, y)` nearest to 0,
    /// found as Variance finds it: brackets `[0, w]` then `[−w, 0]` doubled from `w = 1`, then
    /// `scipy.optimize.brentq`), and differential (`Y' = ...`, integrated with classical
    /// 4th-order Runge-Kutta) equations.
    #[must_use]
    pub fn to_py_function(&self, fn_name: &str) -> String {
        let mut prefix = String::new();
        if self.program_ref().uses_scipy_special() {
            prefix.push_str("from scipy import special\n");
        }
        let body = self.program_ref().to_py_body(&["x", "y"], "p", 4);
        match self.kind() {
            EquationKind::Explicit => format!(
                "{prefix}def {fn_name}(x, p):\n\
                 \x20   x = np.asarray(x, dtype=float)\n\
                 \x20   y = 0.0\n\
                 {body}\n\
                 \x20   if x.ndim == 0:\n\
                 \x20       return float(_res)\n\
                 \x20   if isinstance(_res, np.ndarray) and _res.shape == x.shape:\n\
                 \x20       return _res\n\
                 \x20   return np.broadcast_to(np.asarray(_res, dtype=float), x.shape).copy()"
            ),
            EquationKind::Implicit => format!(
                "{prefix}from scipy import optimize\n\
                 def {fn_name}_rhs(x, y, p):\n\
                 {body}\n\
                 \x20   return float(_res)\n\
                 def {fn_name}_one(x, p):\n\
                 \x20   g = lambda y: y - {fn_name}_rhs(x, y, p)\n\
                 \x20   if g(0.0) == 0.0:\n\
                 \x20       return 0.0\n\
                 \x20   w = 1.0\n\
                 \x20   for _ in range(80):\n\
                 \x20       for a, b in ((0.0, w), (-w, 0.0)):\n\
                 \x20           fa, fb = g(a), g(b)\n\
                 \x20           if math.isfinite(fa) and math.isfinite(fb) and fa * fb <= 0.0:\n\
                 \x20               return float(optimize.brentq(g, a, b, xtol=1e-12, maxiter=200, disp=False))\n\
                 \x20       w *= 2.0\n\
                 \x20   return float('nan')\n\
                 def {fn_name}(x, p):\n\
                 \x20   p = np.asarray(p, dtype=float)\n\
                 \x20   x_arr = np.asarray(x, dtype=float)\n\
                 \x20   if x_arr.ndim == 0:\n\
                 \x20       return {fn_name}_one(float(x_arr), p)\n\
                 \x20   return np.array([{fn_name}_one(float(xi), p) for xi in x_arr], dtype=float)"
            ),
            EquationKind::Differential => {
                let y0_idx = self.parameter_index("Y0").unwrap_or(0);
                let x0_expr = self
                    .parameter_index("X0")
                    .map_or_else(|| "0.0".to_string(), |i| format!("float(p[{i}])"));
                format!(
                    "{prefix}def {fn_name}_ode(x, y, p):\n\
                     {body}\n\
                     \x20   return float(_res)\n\
                     def {fn_name}_one(x_target, p):\n\
                     \x20   x0, y = {x0_expr}, float(p[{y0_idx}])\n\
                     \x20   if not (math.isfinite(x_target) and math.isfinite(x0) and math.isfinite(y)):\n\
                     \x20       return float('nan')\n\
                     \x20   if x_target == x0:\n\
                     \x20       return y\n\
                     \x20   steps = 200\n\
                     \x20   h = (x_target - x0) / steps\n\
                     \x20   x = x0\n\
                     \x20   for _ in range(steps):\n\
                     \x20       k1 = {fn_name}_ode(x, y, p)\n\
                     \x20       k2 = {fn_name}_ode(x + 0.5 * h, y + 0.5 * h * k1, p)\n\
                     \x20       k3 = {fn_name}_ode(x + 0.5 * h, y + 0.5 * h * k2, p)\n\
                     \x20       k4 = {fn_name}_ode(x + h, y + h * k3, p)\n\
                     \x20       y += (h / 6.0) * (k1 + 2.0 * k2 + 2.0 * k3 + k4)\n\
                     \x20       x += h\n\
                     \x20       if not math.isfinite(y):\n\
                     \x20           return float('nan')\n\
                     \x20   return y\n\
                     def {fn_name}(x, p):\n\
                     \x20   p = np.asarray(p, dtype=float)\n\
                     \x20   x_arr = np.asarray(x, dtype=float)\n\
                     \x20   if x_arr.ndim == 0:\n\
                     \x20       return {fn_name}_one(float(x_arr), p)\n\
                     \x20   return np.array([{fn_name}_one(float(xi), p) for xi in x_arr], dtype=float)"
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_explicit_implicit_and_differential_python() {
        let eq = Equation::parse(
            "Span = Top - Bottom\nY = Bottom + Span/(1+10^((LogEC50-X)*HillSlope))",
        )
        .unwrap();
        let py = eq.to_py_function("model_fn");
        assert!(py.contains("def model_fn(x, p):"));
        assert!(py.contains("p[0]"));
        assert!(py.contains("np.power(10.0,"));

        let imp = Equation::parse("Y = A - Y").unwrap();
        let py_imp = imp.to_py_function("model_fn");
        assert!(py_imp.contains("optimize.brentq"));

        let ode = Equation::parse("Y' = -K * Y").unwrap();
        let py_ode = ode.to_py_function("model_fn");
        assert!(py_ode.contains("def model_fn_ode(x, y, p):"));
        assert!(py_ode.contains("steps = 200"));
    }
}

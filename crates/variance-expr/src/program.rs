//! Compilation (name resolution) and the [`Program`] / [`Equation`] types.

use crate::ExprError;
use crate::ast::{Expr, Node, Stmt};
use crate::eval::eval;
use crate::parser::{parse_expression, parse_program};
use serde::{Deserialize, Serialize};
use variance_stats::roots::find_root_expanding;

/// A compiled program: a list of assignments evaluated in order.
///
/// Slots are laid out as `[inputs…, parameters…, locals…]`.
#[derive(Debug, Clone)]
pub struct Program {
    source: String,
    inputs: Vec<String>,
    params: Vec<String>,
    locals: Vec<String>,
    stmts: Vec<(usize, Node)>,
    /// Slot whose value is the program result.
    result_slot: usize,
    /// Whether the result statement assigns a derivative (`Y' = …`).
    derivative: bool,
    /// Inputs that are read before being assigned.
    reads_inputs: Vec<bool>,
}

/// Resolves the names of the statements to slots while a program is compiled.
struct Resolver<'a> {
    inputs: &'a [String],
    params: Vec<String>,
    assigned: Vec<bool>,
    reads_inputs: Vec<bool>,
    allow_params: bool,
}

impl Resolver<'_> {
    /// Names are compared without regard to case.
    fn key(s: &str) -> String {
        s.to_ascii_uppercase()
    }

    /// Position of `name` in `list`, ignoring case.
    fn find(list: &[String], name: &str) -> Option<usize> {
        let k = Self::key(name);
        list.iter().position(|n| Self::key(n) == k)
    }

    /// Slot of parameter `i`: after the inputs.
    fn slot_of_param(&self, i: usize) -> usize {
        self.inputs.len() + i
    }

    /// Compiles an expression, replacing each name by its slot. Unknown names become parameters
    /// when allowed; locals get a temporary slot, patched once the parameters are known.
    fn resolve(&mut self, e: &Expr, all_locals: &[String]) -> Result<Node, ExprError> {
        Ok(match e {
            Expr::Num(v) => Node::Const(*v),
            Expr::Name(name, line, col) => {
                if let Some(l) = Self::find(all_locals, name) {
                    if !self.assigned[l] {
                        // A name assigned later that shadows an input is read as the input.
                        if let Some(i) = Self::find(self.inputs, name) {
                            self.reads_inputs[i] = true;
                            return Ok(Node::Slot(i));
                        }
                        return Err(ExprError::new(
                            format!("'{name}' is used before being assigned"),
                            *line,
                            *col,
                        ));
                    }
                    return Ok(Node::Slot(usize::MAX - l)); // patched once params are known
                }
                if let Some(i) = Self::find(self.inputs, name) {
                    self.reads_inputs[i] = true;
                    return Ok(Node::Slot(i));
                }
                if let Some(p) = Self::find(&self.params, name) {
                    return Ok(Node::Slot(self.slot_of_param(p)));
                }
                if !self.allow_params {
                    return Err(ExprError::new(format!("unknown name '{name}'"), *line, *col));
                }
                self.params.push(name.clone());
                Node::Slot(self.slot_of_param(self.params.len() - 1))
            }
            Expr::Neg(a) => Node::Neg(Box::new(self.resolve(a, all_locals)?)),
            Expr::Not(a) => Node::Not(Box::new(self.resolve(a, all_locals)?)),
            Expr::Bin(op, a, b) => Node::Bin(
                *op,
                Box::new(self.resolve(a, all_locals)?),
                Box::new(self.resolve(b, all_locals)?),
            ),
            Expr::Call(f, args) => Node::Call(
                *f,
                args.iter().map(|a| self.resolve(a, all_locals)).collect::<Result<_, _>>()?,
            ),
            Expr::If(c, a, b) => Node::If(
                Box::new(self.resolve(c, all_locals)?),
                Box::new(self.resolve(a, all_locals)?),
                Box::new(self.resolve(b, all_locals)?),
            ),
        })
    }
}

/// Gives the locals their final slots, after the inputs and the parameters.
fn patch(node: &mut Node, local_base: usize) {
    match node {
        Node::Slot(s) if *s > usize::MAX / 2 => *s = local_base + (usize::MAX - *s),
        Node::Neg(a) | Node::Not(a) => patch(a, local_base),
        Node::Bin(_, a, b) => {
            patch(a, local_base);
            patch(b, local_base);
        }
        Node::Call(_, args) => args.iter_mut().for_each(|a| patch(a, local_base)),
        Node::If(c, a, b) => {
            patch(c, local_base);
            patch(a, local_base);
            patch(b, local_base);
        }
        _ => {}
    }
}

impl Program {
    /// Compiles a multi-statement program. `inputs` are the names provided by the caller
    /// (e.g. `["X"]` or `["X", "Y", "K"]`); `result` is the variable whose final value is
    /// returned (normally `"Y"`). Unknown names become parameters.
    ///
    /// # Errors
    ///
    /// Returns an [`ExprError`] when the text does not parse, when a name is read before it is
    /// assigned, when a variable other than `result` is a derivative, or when `result` is never
    /// assigned.
    pub fn compile(src: &str, inputs: &[&str], result: &str) -> Result<Program, ExprError> {
        let stmts = parse_program(src)?;
        Self::from_statements(src, &stmts, inputs, result, true)
    }

    /// Compiles a single expression; the result is the expression value.
    ///
    /// # Errors
    ///
    /// Returns an [`ExprError`] when the text is not a valid expression.
    pub fn compile_expression(src: &str, inputs: &[&str]) -> Result<Program, ExprError> {
        let expr = parse_expression(src)?;
        let stmts = vec![Stmt { target: "__RESULT".into(), derivative: false, expr, line: 1 }];
        Self::from_statements(src, &stmts, inputs, "__RESULT", true)
    }

    /// Compiles parsed statements whose result is the variable `result`.
    fn from_statements(
        src: &str,
        stmts: &[Stmt],
        inputs: &[&str],
        result: &str,
        allow_params: bool,
    ) -> Result<Program, ExprError> {
        let inputs: Vec<String> = inputs.iter().map(ToString::to_string).collect();
        // Every assigned name (except inputs re-assigned) is a local.
        let mut locals: Vec<String> = Vec::new();
        for s in stmts {
            if Resolver::find(&locals, &s.target).is_none() {
                locals.push(s.target.clone());
            }
        }
        if Resolver::find(&locals, result).is_none() {
            return Err(ExprError::new(
                format!("the equation must define {result} (e.g. {result} = …)"),
                1,
                1,
            ));
        }
        let mut r = Resolver {
            inputs: &inputs,
            params: Vec::new(),
            assigned: vec![false; locals.len()],
            reads_inputs: vec![false; inputs.len()],
            allow_params,
        };
        let mut compiled = Vec::with_capacity(stmts.len());
        let mut derivative = false;
        for s in stmts {
            let node = r.resolve(&s.expr, &locals)?;
            let l = Resolver::find(&locals, &s.target).unwrap_or(0);
            r.assigned[l] = true;
            if Resolver::key(&s.target) == Resolver::key(result) {
                derivative = s.derivative;
            } else if s.derivative {
                return Err(ExprError::new(
                    "only the result variable can be a derivative (Y' = …)",
                    s.line,
                    1,
                ));
            }
            compiled.push((l, node));
        }
        let local_base = inputs.len() + r.params.len();
        let stmts: Vec<(usize, Node)> = compiled
            .into_iter()
            .map(|(l, mut n)| {
                patch(&mut n, local_base);
                (local_base + l, n)
            })
            .collect();
        let result_slot = local_base + Resolver::find(&locals, result).unwrap_or(0);
        Ok(Program {
            source: src.to_string(),
            params: r.params,
            reads_inputs: r.reads_inputs,
            inputs,
            locals,
            stmts,
            result_slot,
            derivative,
        })
    }

    /// Source text.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Parameter names, in order of first appearance.
    pub fn parameters(&self) -> &[String] {
        &self.params
    }

    /// Input names.
    pub fn inputs(&self) -> &[String] {
        &self.inputs
    }

    /// Intermediate variable names.
    pub fn locals(&self) -> &[String] {
        &self.locals
    }

    /// Whether input `name` is read by the program before being assigned.
    pub fn reads_input(&self, name: &str) -> bool {
        self.inputs
            .iter()
            .position(|n| n.eq_ignore_ascii_case(name))
            .is_some_and(|i| self.reads_inputs[i])
    }

    /// Whether the result is a derivative (`Y' = …`).
    pub fn is_derivative(&self) -> bool {
        self.derivative
    }

    /// Number of slots: inputs, parameters and locals.
    fn n_slots(&self) -> usize {
        self.inputs.len() + self.params.len() + self.locals.len()
    }

    /// Compiled `(target_slot, expression)` statements in execution order.
    pub(crate) fn statements(&self) -> &[(usize, Node)] {
        &self.stmts
    }

    /// Slot holding the final return value.
    pub(crate) fn result_slot_index(&self) -> usize {
        self.result_slot
    }

    /// Evaluates the program with a reusable buffer.
    pub fn eval_with(&self, buf: &mut Vec<f64>, inputs: &[f64], params: &[f64]) -> f64 {
        buf.clear();
        buf.resize(self.n_slots(), f64::NAN);
        buf[..inputs.len().min(self.inputs.len())]
            .copy_from_slice(&inputs[..inputs.len().min(self.inputs.len())]);
        let pb = self.inputs.len();
        let np = params.len().min(self.params.len());
        buf[pb..pb + np].copy_from_slice(&params[..np]);
        for (slot, node) in &self.stmts {
            let v = eval(node, buf);
            buf[*slot] = v;
        }
        buf[self.result_slot]
    }

    /// Evaluates the program.
    pub fn eval(&self, inputs: &[f64], params: &[f64]) -> f64 {
        let mut buf = Vec::with_capacity(self.n_slots());
        self.eval_with(&mut buf, inputs, params)
    }
}

/// Kind of a model equation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EquationKind {
    /// `Y = f(X, parameters)`.
    Explicit,
    /// `Y = f(X, Y, parameters)`, solved numerically for Y.
    Implicit,
    /// `Y' = f(X, Y, parameters)` with initial value `Y0` at `X0`.
    Differential,
}

/// A regression model equation (X → Y).
#[derive(Debug, Clone)]
pub struct Equation {
    program: Program,
    kind: EquationKind,
    /// Indices of Y0 and X0 among parameters (differential equations).
    y0: Option<usize>,
    x0: Option<usize>,
}

impl Equation {
    /// Parses and classifies an equation.
    ///
    /// # Errors
    ///
    /// Returns an [`ExprError`] when the text is not a valid equation (see [`Program::compile`]),
    /// for instance when it does not define Y.
    pub fn parse(src: &str) -> Result<Equation, ExprError> {
        let mut program = Program::compile(src, &["X", "Y"], "Y")?;
        if program.is_derivative() {
            // The initial condition (Y0 at X0) is always made of parameters, even when the
            // right-hand side does not mention them.
            let has =
                |p: &Program, n: &str| p.parameters().iter().any(|q| q.eq_ignore_ascii_case(n));
            let mut prefix = String::new();
            if !has(&program, "Y0") {
                prefix.push_str("VAR_INITIAL_Y = Y0\n");
            }
            if !has(&program, "X0") {
                prefix.push_str("VAR_INITIAL_X = X0\n");
            }
            if !prefix.is_empty() {
                program = Program::compile(&format!("{prefix}{src}"), &["X", "Y"], "Y")?;
                program.source = src.to_string();
            }
        }
        let kind = if program.is_derivative() {
            EquationKind::Differential
        } else if program.reads_input("Y") {
            EquationKind::Implicit
        } else {
            EquationKind::Explicit
        };
        let find = |n: &str| program.parameters().iter().position(|p| p.eq_ignore_ascii_case(n));
        let (y0, x0) = (find("Y0"), find("X0"));
        if kind == EquationKind::Differential && y0.is_none() {
            return Err(ExprError::new(
                "a differential equation needs the initial value parameter Y0",
                1,
                1,
            ));
        }
        Ok(Equation { program, kind, y0, x0 })
    }

    /// Equation kind.
    pub fn kind(&self) -> EquationKind {
        self.kind
    }

    /// Parameter names.
    pub fn parameters(&self) -> &[String] {
        self.program.parameters()
    }

    /// Source text.
    pub fn source(&self) -> &str {
        self.program.source()
    }

    /// Index of a parameter by (case-insensitive) name.
    pub fn parameter_index(&self, name: &str) -> Option<usize> {
        self.parameters().iter().position(|p| p.eq_ignore_ascii_case(name))
    }

    /// Compiled inner [`Program`] for R code generation.
    pub(crate) fn program_ref(&self) -> &Program {
        &self.program
    }

    /// Evaluates Y at `x`.
    pub fn eval(&self, x: f64, params: &[f64]) -> f64 {
        let mut buf = Vec::new();
        match self.kind {
            EquationKind::Explicit => self.program.eval_with(&mut buf, &[x, f64::NAN], params),
            EquationKind::Implicit => {
                let g = |y: f64| y - self.program.eval_with(&mut Vec::new(), &[x, y], params);
                find_root_expanding(g, 0.0, 1.0).unwrap_or(f64::NAN)
            }
            EquationKind::Differential => self.integrate(x, params, &mut buf),
        }
    }

    /// Value at `x` of a differential equation, integrated by Runge-Kutta 4 from its initial
    /// condition (`Y0` at `X0`).
    fn integrate(&self, x: f64, params: &[f64], buf: &mut Vec<f64>) -> f64 {
        let y0 = self.y0.map_or(0.0, |i| params[i]);
        let x0 = self.x0.map_or(0.0, |i| params[i]);
        if x == x0 {
            return y0;
        }
        let steps = 200usize;
        let h = (x - x0) / steps as f64;
        let mut f = |xx: f64, yy: f64| self.program.eval_with(buf, &[xx, yy], params);
        let (mut xc, mut yc) = (x0, y0);
        for _ in 0..steps {
            let k1 = f(xc, yc);
            let k2 = f(xc + h / 2.0, yc + h * k1 / 2.0);
            let k3 = f(xc + h / 2.0, yc + h * k2 / 2.0);
            let k4 = f(xc + h, yc + h * k3);
            yc += h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4);
            xc += h;
            if !yc.is_finite() {
                return f64::NAN;
            }
        }
        yc
    }
}

impl variance_stats::nonlin::Model for Equation {
    fn eval(&self, x: f64, params: &[f64]) -> f64 {
        Equation::eval(self, x, params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_with_intermediates_and_case_insensitive_names() {
        let src = "; 4PL\nSpan = Top - Bottom\nY = Bottom + Span/(1+10^((LogEC50-X)*HillSlope)) ; comment\n";
        let eq = Equation::parse(src).unwrap();
        assert_eq!(eq.kind(), EquationKind::Explicit);
        assert_eq!(eq.parameters(), &["Top", "Bottom", "LogEC50", "HillSlope"]);
        let y = eq.eval(-6.0, &[100.0, 0.0, -6.0, 1.0]);
        assert!((y - 50.0).abs() < 1e-12);
        let eq2 =
            Equation::parse("Y=Bottom + (X^Hillslope)*(Top-Bottom)/(X^HillSlope + EC50^HillSlope)")
                .unwrap();
        assert_eq!(eq2.parameters().len(), 4);
    }

    #[test]
    fn if_and_comparisons() {
        let eq = Equation::parse("Y = IF(X<X0, Y0, Plateau+(Y0-Plateau)*exp(-K*(X-X0)))").unwrap();
        assert_eq!(eq.eval(0.0, &[1.0, 10.0, 2.0, 0.5]), 10.0);
        let sinc = Equation::parse(
            "Y=IF(X=0,Amplitude,Amplitude*sin(2*pi*X/Wavelength)/(2*pi*X/Wavelength) )",
        )
        .unwrap();
        assert_eq!(sinc.eval(0.0, &[3.0, 1.0]), 3.0);
    }

    #[test]
    fn implicit_equation() {
        // Y = 2 - Y  ->  Y = 1
        let eq = Equation::parse("Y = A - Y").unwrap();
        assert_eq!(eq.kind(), EquationKind::Implicit);
        assert!((eq.eval(0.0, &[2.0]) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn differential_equation() {
        let eq = Equation::parse("Y' = -K*Y").unwrap();
        assert_eq!(eq.kind(), EquationKind::Differential);
        let k = eq.parameter_index("K").unwrap();
        let y0 = eq.parameter_index("Y0").unwrap();
        let mut p = vec![0.0; eq.parameters().len()];
        p[k] = 0.5;
        p[y0] = 10.0;
        assert!((eq.eval(2.0, &p) - 10.0 * (-1.0f64).exp()).abs() < 1e-8);
    }

    #[test]
    fn transforms_and_errors() {
        let t = Program::compile("Y = Y*K + X", &["X", "Y", "K"], "Y").unwrap();
        assert_eq!(t.eval(&[1.0, 2.0, 3.0], &[]), 7.0);
        assert!(Equation::parse("Y = foo(X)").is_err());
        assert!(Equation::parse("Z = X").is_err());
        assert!(Equation::parse("Y = (X + 1").is_err());
        assert_eq!(crate::eval_constant("2^-1*4 + -2^2").unwrap(), -2.0);
        assert_eq!(crate::eval_constant("max(1, 5, 3) + round(2.345, 2)").unwrap(), 7.35);
    }
}

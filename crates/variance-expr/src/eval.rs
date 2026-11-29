//! Evaluation of compiled nodes.

use crate::ast::{BinOp, Func, Node};
use variance_stats::dist::{chi2_sf, f_sf, t_p_two};
use variance_stats::special;

/// Truth of a value in a condition: nonzero and not NaN.
fn truth(v: f64) -> bool {
    v != 0.0 && !v.is_nan()
}

/// A truth value as a number: 1 or 0.
fn b2f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

/// Evaluates a node against the slot values.
pub(crate) fn eval(node: &Node, slots: &[f64]) -> f64 {
    match node {
        Node::Const(v) => *v,
        Node::Slot(i) => slots[*i],
        Node::Neg(a) => -eval(a, slots),
        Node::Not(a) => b2f(!truth(eval(a, slots))),
        Node::If(c, a, b) => {
            if truth(eval(c, slots)) {
                eval(a, slots)
            } else {
                eval(b, slots)
            }
        }
        Node::Bin(op, a, b) => {
            let x = eval(a, slots);
            // Short-circuit logical operators.
            match op {
                BinOp::And => return b2f(truth(x) && truth(eval(b, slots))),
                BinOp::Or => return b2f(truth(x) || truth(eval(b, slots))),
                _ => {}
            }
            let y = eval(b, slots);
            match op {
                BinOp::Add => x + y,
                BinOp::Sub => x - y,
                BinOp::Mul => x * y,
                BinOp::Div => x / y,
                BinOp::Pow => pow(x, y),
                BinOp::Lt => b2f(x < y),
                BinOp::Gt => b2f(x > y),
                BinOp::Le => b2f(x <= y),
                BinOp::Ge => b2f(x >= y),
                BinOp::Eq => b2f(x == y),
                BinOp::Ne => b2f(x != y),
                BinOp::And | BinOp::Or => unreachable!(),
            }
        }
        Node::Call(f, args) => call(*f, args, slots),
    }
}

/// `x^y`, with `powi` for integer exponents below 64 in absolute value.
fn pow(x: f64, y: f64) -> f64 {
    if y == y.trunc() && y.abs() < 64.0 { x.powi(y as i32) } else { x.powf(y) }
}

/// Value of the function `f` at its evaluated arguments.
fn call(f: Func, args: &[Node], slots: &[f64]) -> f64 {
    let a = |i: usize| eval(&args[i], slots);
    match f {
        Func::Abs => a(0).abs(),
        Func::Sqrt => a(0).sqrt(),
        Func::Exp => a(0).exp(),
        Func::Ln => a(0).ln(),
        Func::Log10 => a(0).log10(),
        Func::Log2 => a(0).log2(),
        Func::Sin => a(0).sin(),
        Func::Cos => a(0).cos(),
        Func::Tan => a(0).tan(),
        Func::Asin => a(0).asin(),
        Func::Acos => a(0).acos(),
        Func::Atan => a(0).atan(),
        Func::Atan2 => a(0).atan2(a(1)),
        Func::Sinh => a(0).sinh(),
        Func::Cosh => a(0).cosh(),
        Func::Tanh => a(0).tanh(),
        Func::Int => a(0).trunc(),
        Func::Floor => a(0).floor(),
        Func::Ceil => a(0).ceil(),
        Func::Round => {
            if args.len() == 2 {
                let m = 10f64.powi(a(1) as i32);
                (a(0) * m).round() / m
            } else {
                a(0).round()
            }
        }
        Func::Min => args.iter().map(|n| eval(n, slots)).fold(f64::INFINITY, f64::min),
        Func::Max => args.iter().map(|n| eval(n, slots)).fold(f64::NEG_INFINITY, f64::max),
        Func::Sign => {
            let v = a(0);
            if v > 0.0 {
                1.0
            } else if v < 0.0 {
                -1.0
            } else {
                0.0
            }
        }
        Func::Gamma => special::gamma(a(0)),
        Func::GammaLn => special::ln_gamma(a(0)),
        Func::Erf => special::erf(a(0)),
        Func::Erfc => special::erfc(a(0)),
        Func::Zdist => special::norm_cdf(a(0)),
        Func::Tdist => t_p_two(a(0), a(1)),
        Func::Chidist => chi2_sf(a(0), a(1)),
        Func::Fdist => f_sf(a(0), a(1), a(2)),
        Func::Deg => a(0).to_degrees(),
        Func::Rad => a(0).to_radians(),
    }
}

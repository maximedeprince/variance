# variance-expr

The equation language of Variance: the models of nonlinear regression, user-defined
transforms, functions to plot and simulations.

```text
; Comments start with a semicolon (or //)
Span = Top - Bottom
Y = Bottom + Span/(1 + 10^((LogEC50 - X)*HillSlope))
```

Every unknown name is a parameter; intermediate variables, `IF(condition, then, else)`,
implicit equations (Y on both sides, solved by root finding) and differential equations
(`Y' = …`, integrated by Runge-Kutta 4) are supported. The crate documentation lists the
functions and operators.

## How it works

| Module | Role |
|---|---|
| `parser` | Tokens, then a recursive-descent parser building the syntax tree (`ast`) |
| `program` | Compilation: names become slots of a flat array (inputs, parameters, locals); `Program` and `Equation` |
| `eval` | Evaluation of the compiled tree at given slot values |
| `rcode`, `pycode` | Translation of compiled `Program` / `Equation` models (explicit, implicit, and ODE) into standalone R and Python (`NumPy` / `SciPy`) functions for `variance-rexport` and `variance-pyexport` |

`Equation` implements the `Model` trait of `variance-stats::nonlin`, so that the
nonlinear regression fits any equation of the language.

## Tests

```bash
cargo test -p variance-expr
```

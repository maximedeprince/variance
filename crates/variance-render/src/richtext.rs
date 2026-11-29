//! Rich text and mathematical typesetting in graphs: superscripts `^{…}`, subscripts `_{…}`,
//! common LaTeX commands (`\alpha`, `\pm`, `\leq`, `\mu`…), stacked fractions `\frac{a}{b}`,
//! radicals `\sqrt{x}` and `\sqrt[n]{x}`, and overlines `\bar{x}` / `\overline{…}`.
//!
//! Expressions are laid out into ordinary [`DisplayList`] text and line primitives so that
//! screen rendering and every vector/raster export backend produce identical output.

use crate::display::{DisplayList, Font, HAlign, Stroke, Tag, VAlign};
use crate::metrics::{ASCENT, DESCENT, text_width};
use variance_core::style::Color;

/// LaTeX commands replaced by Unicode characters.
const COMMANDS: &[(&str, &str)] = &[
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("varepsilon", "ε"),
    ("zeta", "ζ"),
    ("eta", "η"),
    ("theta", "θ"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("nu", "ν"),
    ("xi", "ξ"),
    ("pi", "π"),
    ("rho", "ρ"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("upsilon", "υ"),
    ("phi", "φ"),
    ("varphi", "ϕ"),
    ("chi", "χ"),
    ("psi", "ψ"),
    ("omega", "ω"),
    ("Gamma", "Γ"),
    ("Delta", "Δ"),
    ("Theta", "Θ"),
    ("Lambda", "Λ"),
    ("Xi", "Ξ"),
    ("Pi", "Π"),
    ("Sigma", "Σ"),
    ("Upsilon", "Υ"),
    ("Phi", "Φ"),
    ("Psi", "Ψ"),
    ("Omega", "Ω"),
    ("pm", "±"),
    ("mp", "∓"),
    ("times", "×"),
    ("div", "÷"),
    ("cdot", "⋅"),
    ("leq", "≤"),
    ("le", "≤"),
    ("geq", "≥"),
    ("ge", "≥"),
    ("neq", "≠"),
    ("ne", "≠"),
    ("approx", "≈"),
    ("equiv", "≡"),
    ("infty", "∞"),
    ("sqrt", "√"),
    ("sum", "∑"),
    ("prod", "∏"),
    ("int", "∫"),
    ("partial", "∂"),
    ("nabla", "∇"),
    ("rightarrow", "→"),
    ("to", "→"),
    ("leftarrow", "←"),
    ("uparrow", "↑"),
    ("downarrow", "↓"),
    ("leftrightarrow", "↔"),
    ("Rightarrow", "⇒"),
    ("Leftrightarrow", "⇔"),
    ("in", "∈"),
    ("notin", "∉"),
    ("forall", "∀"),
    ("exists", "∃"),
    ("propto", "∝"),
    ("prime", "′"),
    ("degree", "°"),
    ("circ", "°"),
    ("cap", "∩"),
    ("cup", "∪"),
    ("subset", "⊂"),
    ("supset", "⊃"),
    ("emptyset", "∅"),
    ("angle", "∠"),
    ("aleph", "ℵ"),
    ("permil", "‰"),
    ("AA", "Å"),
    ("ldots", "…"),
    ("dots", "…"),
    ("bullet", "•"),
    ("%", "%"),
    ("&", "&"),
    ("_", "_"),
    ("{", "{"),
    ("}", "}"),
    ("^", "^"),
    ("$", "$"),
    ("#", "#"),
];

/// Replaces LaTeX commands by Unicode characters and drops the `$` delimiters of inline
/// math (`$\alpha = 0.05$` → `α = 0.05`). As in LaTeX, a space after a command word is
/// absorbed (`\mu g` → `μg`). Unknown commands are kept as typed.
pub fn latex_to_unicode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let strip_dollars = text.matches('$').count() >= 2;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            let (name, end) = read_command(&chars, i);
            if let Some((_, rep)) = COMMANDS.iter().find(|(n, _)| *n == name) {
                out.push_str(rep);
                i = consume_command_tail(&chars, i + 1, end);
                continue;
            }
        }
        if c == '$' && strip_dollars {
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Reads a `\command` starting at `chars[i] == '\\'`, returning `(name, end_index)`.
fn read_command(chars: &[char], i: usize) -> (String, usize) {
    let start = i + 1;
    let mut end = start;
    if chars[start].is_ascii_alphabetic() {
        while end < chars.len() && chars[end].is_ascii_alphabetic() {
            end += 1;
        }
    } else {
        end = start + 1;
    }
    (chars[start..end].iter().collect(), end)
}

/// Skips `{}` or a single trailing space after an alphabetic LaTeX command word.
fn consume_command_tail(chars: &[char], start: usize, end: usize) -> usize {
    if chars.get(end) == Some(&'{') && chars.get(end + 1) == Some(&'}') {
        end + 2
    } else if chars[start].is_ascii_alphabetic() && chars.get(end) == Some(&' ') {
        end + 1
    } else {
        end
    }
}

/// Vertical position of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    /// Normal text.
    Normal,
    /// Superscript.
    Super,
    /// Subscript.
    Sub,
}

/// Splits a flat rich text into script runs. `^{…}` and `_{…}` make scripts; a single
/// character or number after `^` also does (`cm^2`, `10^-3`).
pub fn runs(text: &str) -> Vec<(Script, String)> {
    let text = latex_to_unicode(text);
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<(Script, String)> = Vec::new();
    let mut push = |script: Script, s: &str| {
        if s.is_empty() {
            return;
        }
        match out.last_mut() {
            Some((sc, run)) if *sc == script => run.push_str(s),
            _ => out.push((script, s.to_string())),
        }
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if (c == '^' || c == '_') && i + 1 < chars.len() {
            let script = if c == '^' { Script::Super } else { Script::Sub };
            if chars[i + 1] == '{' {
                if let Some((inner, next)) = read_balanced(&chars, i + 1, '{', '}') {
                    push(script, &inner);
                    i = next;
                    continue;
                }
            } else if c == '^'
                && (chars[i + 1].is_ascii_alphanumeric()
                    || chars[i + 1] == '-'
                    || chars[i + 1] == '+')
            {
                let (inner, next) = read_caret_token(&chars, i + 1);
                push(script, &inner);
                i = next;
                continue;
            }
        }
        push(Script::Normal, &c.to_string());
        i += 1;
    }
    out
}

/// Reads a balanced `{…}` or `[…]` group starting at `chars[pos] == open`.
fn read_balanced(chars: &[char], pos: usize, open: char, close: char) -> Option<(String, usize)> {
    if chars.get(pos) != Some(&open) {
        return None;
    }
    let mut depth = 0usize;
    let mut i = pos;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                let inner: String = chars[pos + 1..i].iter().collect();
                return Some((inner, i + 1));
            }
        }
        i += 1;
    }
    None
}

/// Reads an unbraced exponent token after `^` (`cm^2`, `10^-3`).
fn read_caret_token(chars: &[char], start: usize) -> (String, usize) {
    let mut end = start;
    if chars[end] == '-' || chars[end] == '+' {
        end += 1;
    }
    while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '.') {
        end += 1;
    }
    if end == start || (end == start + 1 && !chars[start].is_ascii_digit()) {
        end = (start + 1).min(chars.len());
    }
    (chars[start..end].iter().collect(), end)
}

// ------------------------------------------------------------------ mathematical AST

/// One structural node in a mathematical rich-text expression.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    /// Ordinary text run (already resolved from LaTeX symbols).
    Text(String),
    /// Raised superscript group.
    Super(Vec<Node>),
    /// Lowered subscript group.
    Sub(Vec<Node>),
    /// Stacked fraction `num / den`.
    Frac { num: Vec<Node>, den: Vec<Node> },
    /// Radical with an optional root index (`\sqrt{body}` or `\sqrt[index]{body}`).
    Sqrt { index: Option<Vec<Node>>, body: Vec<Node> },
    /// Horizontal overbar (`\bar{body}` or `\overline{body}`).
    Overline(Vec<Node>),
}

/// Appends plain text into `out`, coalescing adjacent [`Node::Text`] runs.
fn push_text(out: &mut Vec<Node>, s: &str) {
    if s.is_empty() {
        return;
    }
    if let Some(Node::Text(prev)) = out.last_mut() {
        prev.push_str(s);
    } else {
        out.push(Node::Text(s.to_string()));
    }
}

/// Parses a rich-text string into a recursive mathematical AST.
fn parse_math(text: &str) -> Vec<Node> {
    let chars: Vec<char> = text.chars().collect();
    let strip_dollars = text.matches('$').count() >= 2;
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '$' && strip_dollars {
            i += 1;
            continue;
        }
        if c == '\\'
            && i + 1 < chars.len()
            && let Some(next) = parse_math_command(&chars, i, &mut out)
        {
            i = next;
            continue;
        }
        if (c == '^' || c == '_') && i + 1 < chars.len() {
            if let Some((inner, next)) = read_balanced(&chars, i + 1, '{', '}') {
                let kids = parse_math(&inner);
                out.push(if c == '^' { Node::Super(kids) } else { Node::Sub(kids) });
                i = next;
                continue;
            }
            if c == '^'
                && (chars[i + 1].is_ascii_alphanumeric()
                    || chars[i + 1] == '-'
                    || chars[i + 1] == '+')
            {
                let (inner, next) = read_caret_token(&chars, i + 1);
                out.push(Node::Super(vec![Node::Text(inner)]));
                i = next;
                continue;
            }
        }
        push_text(&mut out, &c.to_string());
        i += 1;
    }
    out
}

/// Parses a single `\command` into structural or symbol nodes, returning the next cursor index.
fn parse_math_command(chars: &[char], i: usize, out: &mut Vec<Node>) -> Option<usize> {
    let (name, end) = read_command(chars, i);
    let skip_ws = |mut p: usize| {
        while p < chars.len() && chars[p] == ' ' {
            p += 1;
        }
        p
    };
    match name.as_str() {
        "frac" | "dfrac" | "tfrac" => {
            let p1 = skip_ws(end);
            let (num, after_num) = read_balanced(chars, p1, '{', '}')?;
            let p2 = skip_ws(after_num);
            let (den, after_den) = read_balanced(chars, p2, '{', '}')?;
            out.push(Node::Frac { num: parse_math(&num), den: parse_math(&den) });
            return Some(after_den);
        }
        "sqrt" => {
            let p = skip_ws(end);
            if let Some((idx, after_idx)) = read_balanced(chars, p, '[', ']') {
                let p2 = skip_ws(after_idx);
                if let Some((body, after_body)) = read_balanced(chars, p2, '{', '}') {
                    out.push(Node::Sqrt { index: Some(parse_math(&idx)), body: parse_math(&body) });
                    return Some(after_body);
                }
            }
            if let Some((body, after_body)) = read_balanced(chars, p, '{', '}') {
                out.push(Node::Sqrt { index: None, body: parse_math(&body) });
                return Some(after_body);
            }
        }
        "bar" | "overline" => {
            let p = skip_ws(end);
            if let Some((body, after_body)) = read_balanced(chars, p, '{', '}') {
                out.push(Node::Overline(parse_math(&body)));
                return Some(after_body);
            }
        }
        _ => {}
    }
    let (_, rep) = COMMANDS.iter().find(|(n, _)| *n == name)?;
    push_text(out, rep);
    Some(consume_command_tail(chars, i + 1, end))
}

/// Whether `text` uses structural mathematical layout (stacked fractions, radicals, overlines).
fn has_math_structure(text: &str) -> bool {
    text.contains(r"\frac")
        || text.contains(r"\dfrac")
        || text.contains(r"\tfrac")
        || text.contains(r"\sqrt{")
        || text.contains(r"\sqrt[")
        || text.contains(r"\sqrt ")
        || text.contains(r"\bar{")
        || text.contains(r"\overline{")
}

// ------------------------------------------------------------------ measurement & drawing

/// Measured bounding box of a mathematical node list relative to its baseline (`v = 0`).
#[derive(Debug, Clone, Copy)]
pub struct MathBox {
    /// Horizontal advance width in points.
    pub width: f32,
    /// Extent above the baseline (positive, points).
    pub ascent: f32,
    /// Extent below the baseline (positive, points).
    pub descent: f32,
}

impl MathBox {
    /// Total height `ascent + descent` in points.
    pub fn height(self) -> f32 {
        self.ascent + self.descent
    }
}

/// Scales a font while keeping nested formulas legible.
fn scaled_font(font: &Font, factor: f32) -> Font {
    Font { size: (font.size * factor).max(4.0), ..font.clone() }
}

/// Measures a sequence of mathematical nodes at `font`.
fn measure_nodes(nodes: &[Node], font: &Font) -> MathBox {
    let mut width = 0.0f32;
    let mut ascent = font.size * ASCENT;
    let mut descent = font.size * DESCENT;
    for node in nodes {
        let m = measure_node(node, font);
        width += m.width;
        ascent = ascent.max(m.ascent);
        descent = descent.max(m.descent);
    }
    MathBox { width, ascent, descent }
}

/// Measures a single mathematical node at `font`.
fn measure_node(node: &Node, font: &Font) -> MathBox {
    match node {
        Node::Text(s) => MathBox {
            width: text_width(s, font),
            ascent: font.size * ASCENT,
            descent: font.size * DESCENT,
        },
        Node::Super(kids) => {
            let sub = measure_nodes(kids, &scaled_font(font, 0.68));
            let shift = font.size * 0.36;
            MathBox {
                width: sub.width,
                ascent: (sub.ascent + shift).max(font.size * ASCENT),
                descent: (sub.descent - shift).max(font.size * DESCENT),
            }
        }
        Node::Sub(kids) => {
            let sub = measure_nodes(kids, &scaled_font(font, 0.68));
            let shift = font.size * 0.16;
            MathBox {
                width: sub.width,
                ascent: (sub.ascent - shift).max(font.size * ASCENT),
                descent: (sub.descent + shift).max(font.size * DESCENT),
            }
        }
        Node::Frac { num, den } => {
            let child = scaled_font(font, 0.78);
            let (nm, dm) = (measure_nodes(num, &child), measure_nodes(den, &child));
            let t = (font.size * 0.065).max(0.5);
            let gap = font.size * 0.14;
            let pad = font.size * 0.12;
            let margin = font.size * 0.10;
            let axis_v = -font.size * 0.28;
            let v_num = axis_v - t * 0.5 - gap - nm.descent;
            let v_den = axis_v + t * 0.5 + gap + dm.ascent;
            MathBox {
                width: nm.width.max(dm.width) + 2.0 * (pad + margin),
                ascent: (-v_num + nm.ascent).max(font.size * ASCENT),
                descent: (v_den + dm.descent).max(font.size * DESCENT),
            }
        }
        Node::Sqrt { index, body } => {
            let bm = measure_nodes(body, font);
            let t = (font.size * 0.065).max(0.5);
            let gap = font.size * 0.14;
            let tail = font.size * 0.12;
            let hook_w = font.size * 0.52;
            let idx_extra = index.as_ref().map_or(0.0, |ix| {
                let im = measure_nodes(ix, &scaled_font(font, 0.55));
                (im.width - font.size * 0.22).max(0.0)
            });
            let idx_asc = index.as_ref().map_or(0.0, |ix| {
                let im = measure_nodes(ix, &scaled_font(font, 0.55));
                font.size * 0.40 + im.ascent + im.descent
            });
            let bar_asc = bm.ascent + gap + t;
            MathBox {
                width: idx_extra + hook_w + bm.width + tail,
                ascent: bar_asc.max(idx_asc).max(font.size * ASCENT),
                descent: bm.descent.max(font.size * DESCENT),
            }
        }
        Node::Overline(body) => {
            let bm = measure_nodes(body, font);
            let t = (font.size * 0.06).max(0.5);
            let gap = font.size * 0.12;
            MathBox { width: bm.width, ascent: bm.ascent + gap + t, descent: bm.descent }
        }
    }
}

/// Local-to-page drawing frame for rotated mathematical expressions.
struct MathFrame {
    ox: f32,
    oy: f32,
    sin: f32,
    cos: f32,
    angle: f32,
    color: Color,
    tag: Tag,
}

impl MathFrame {
    /// Maps local coordinates `(along, down)` to page `(x, y)`.
    fn pt(&self, u: f32, v: f32) -> (f32, f32) {
        (self.ox + u * self.cos + v * self.sin, self.oy - u * self.sin + v * self.cos)
    }

    /// Draws a sequence of nodes starting at local `(u, v_base)` and returns the new `u`.
    fn draw_nodes(
        &self,
        dl: &mut DisplayList,
        nodes: &[Node],
        mut u: f32,
        v_base: f32,
        font: &Font,
    ) {
        for node in nodes {
            u += self.draw_node(dl, node, u, v_base, font);
        }
    }

    /// Draws a single node at `(u, v_base)` and returns its advance width.
    fn draw_node(
        &self,
        dl: &mut DisplayList,
        node: &Node,
        u: f32,
        v_base: f32,
        font: &Font,
    ) -> f32 {
        match node {
            Node::Text(s) => {
                let (px, py) = self.pt(u, v_base - font.size * ASCENT);
                dl.text(
                    px,
                    py,
                    s.clone(),
                    font.clone(),
                    self.color,
                    HAlign::Left,
                    VAlign::Top,
                    self.angle,
                    self.tag,
                );
                text_width(s, font)
            }
            Node::Super(kids) => {
                let f = scaled_font(font, 0.68);
                let m = measure_nodes(kids, &f);
                self.draw_nodes(dl, kids, u, v_base - font.size * 0.36, &f);
                m.width
            }
            Node::Sub(kids) => {
                let f = scaled_font(font, 0.68);
                let m = measure_nodes(kids, &f);
                self.draw_nodes(dl, kids, u, v_base + font.size * 0.16, &f);
                m.width
            }
            Node::Frac { num, den } => self.draw_frac(dl, num, den, u, v_base, font),
            Node::Sqrt { index, body } => {
                self.draw_sqrt(dl, index.as_deref(), body, u, v_base, font)
            }
            Node::Overline(body) => {
                let bm = measure_nodes(body, font);
                let t = (font.size * 0.06).max(0.5);
                let bar_v = v_base - bm.ascent - font.size * 0.12;
                dl.line(
                    self.pt(u, bar_v),
                    self.pt(u + bm.width, bar_v),
                    Stroke::solid(self.color, t),
                    self.tag,
                );
                self.draw_nodes(dl, body, u, v_base, font);
                bm.width
            }
        }
    }

    /// Draws a stacked fraction `\frac{num}{den}`.
    fn draw_frac(
        &self,
        dl: &mut DisplayList,
        num: &[Node],
        den: &[Node],
        u: f32,
        v_base: f32,
        font: &Font,
    ) -> f32 {
        let child = scaled_font(font, 0.78);
        let (nm, dm) = (measure_nodes(num, &child), measure_nodes(den, &child));
        let t = (font.size * 0.065).max(0.5);
        let gap = font.size * 0.14;
        let pad = font.size * 0.12;
        let margin = font.size * 0.10;
        let bar_w = nm.width.max(dm.width) + 2.0 * pad;
        let bar_v = v_base - font.size * 0.28;
        dl.line(
            self.pt(u + margin, bar_v),
            self.pt(u + margin + bar_w, bar_v),
            Stroke::solid(self.color, t),
            self.tag,
        );
        let num_u = u + margin + (bar_w - nm.width) * 0.5;
        let den_u = u + margin + (bar_w - dm.width) * 0.5;
        let num_v = bar_v - t * 0.5 - gap - nm.descent;
        let den_v = bar_v + t * 0.5 + gap + dm.ascent;
        self.draw_nodes(dl, num, num_u, num_v, &child);
        self.draw_nodes(dl, den, den_u, den_v, &child);
        bar_w + 2.0 * margin
    }

    /// Draws a radical `\sqrt{body}` or `\sqrt[index]{body}`.
    fn draw_sqrt(
        &self,
        dl: &mut DisplayList,
        index: Option<&[Node]>,
        body: &[Node],
        u: f32,
        v_base: f32,
        font: &Font,
    ) -> f32 {
        let bm = measure_nodes(body, font);
        let t = (font.size * 0.065).max(0.5);
        let gap = font.size * 0.14;
        let tail = font.size * 0.12;
        let hook_w = font.size * 0.52;
        let idx_font = scaled_font(font, 0.55);
        let idx_extra = index
            .map_or(0.0, |ix| (measure_nodes(ix, &idx_font).width - font.size * 0.22).max(0.0));
        let rad_u = u + idx_extra;
        let top_v = v_base - bm.ascent - gap - t * 0.5;
        let mid_v = v_base - font.size * 0.30;
        let bot_v = v_base + bm.descent * 0.85;
        let poly = vec![
            self.pt(rad_u, mid_v + font.size * 0.08),
            self.pt(rad_u + font.size * 0.16, mid_v),
            self.pt(rad_u + font.size * 0.32, bot_v),
            self.pt(rad_u + hook_w, top_v),
            self.pt(rad_u + hook_w + bm.width + tail, top_v),
        ];
        dl.polyline(poly, Stroke::solid(self.color, t), self.tag);
        if let Some(ix) = index {
            let im = measure_nodes(ix, &idx_font);
            let ix_u = rad_u + font.size * 0.24 - im.width;
            let ix_v = mid_v - font.size * 0.10 - im.descent;
            self.draw_nodes(dl, ix, ix_u, ix_v, &idx_font);
        }
        self.draw_nodes(dl, body, rad_u + hook_w, v_base, font);
        idx_extra + hook_w + bm.width + tail
    }
}

/// The font of a flat script run: smaller for superscripts and subscripts.
fn script_font(font: &Font, script: Script) -> Font {
    match script {
        Script::Normal => font.clone(),
        _ => scaled_font(font, 0.68),
    }
}

/// Measures a rich-text line, returning its width, ascent, and descent in points.
pub fn measure(text: &str, font: &Font) -> MathBox {
    if !is_rich(text) {
        return MathBox {
            width: text_width(text, font),
            ascent: font.size * ASCENT,
            descent: font.size * DESCENT,
        };
    }
    if has_math_structure(text) {
        return measure_nodes(&parse_math(text), font);
    }
    let width: f32 = runs(text).iter().map(|(sc, s)| text_width(s, &script_font(font, *sc))).sum();
    MathBox { width, ascent: font.size * ASCENT, descent: font.size * DESCENT }
}

/// Width of a rich text in points.
pub fn width(text: &str, font: &Font) -> f32 {
    measure(text, font).width
}

/// Line height of a rich text in points (at least `1.2 * font.size`, expanded for fractions and radicals).
pub fn line_height(text: &str, font: &Font) -> f32 {
    let m = measure(text, font);
    (m.height() * 1.15).max(font.size * 1.2)
}

/// Whether a text needs rich layout (scripts, LaTeX commands, fractions, or radicals).
pub fn is_rich(text: &str) -> bool {
    text.contains('^') || text.contains('_') || text.contains('\\') || text.contains('$')
}

/// Draws a rich text: same anchoring rules as [`DisplayList::text`].
#[expect(
    clippy::too_many_arguments,
    reason = "the arguments of `DisplayList::text`, which it extends to rich text"
)]
pub fn draw(
    dl: &mut DisplayList,
    x: f32,
    y: f32,
    text: &str,
    font: Font,
    color: Color,
    halign: HAlign,
    valign: VAlign,
    angle: f32,
    tag: Tag,
) {
    if !is_rich(text) {
        dl.text(x, y, text, font, color, halign, valign, angle, tag);
        return;
    }
    if has_math_structure(text) {
        let nodes = parse_math(text);
        let m = measure_nodes(&nodes, &font);
        let start_u = match halign {
            HAlign::Left => 0.0,
            HAlign::Center => -m.width / 2.0,
            HAlign::Right => -m.width,
        };
        let base_v = match valign {
            VAlign::Top => m.ascent,
            VAlign::Middle => (m.ascent - m.descent) / 2.0,
            VAlign::Baseline => 0.0,
            VAlign::Bottom => -m.descent,
        };
        let (sin, cos) = angle.to_radians().sin_cos();
        let frame = MathFrame { ox: x, oy: y, sin, cos, angle, color, tag };
        frame.draw_nodes(dl, &nodes, start_u, base_v, &font);
        return;
    }
    let parts = runs(text);
    let total: f32 = parts.iter().map(|(sc, s)| text_width(s, &script_font(&font, *sc))).sum();
    let start = match halign {
        HAlign::Left => 0.0,
        HAlign::Center => -total / 2.0,
        HAlign::Right => -total,
    };
    // Along the baseline (cos, −sin) and towards the bottom of the text (sin, cos).
    let (s, c) = angle.to_radians().sin_cos();
    let mut along = start;
    for (script, run) in parts {
        let f = script_font(&font, script);
        let shift = match script {
            Script::Normal => 0.0,
            Script::Super => -font.size * 0.36,
            Script::Sub => font.size * 0.16,
        };
        let w = text_width(&run, &f);
        dl.text(
            x + along * c + shift * s,
            y - along * s + shift * c,
            run,
            f,
            color,
            HAlign::Left,
            valign,
            angle,
            tag,
        );
        along += w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::Prim;

    #[test]
    fn latex_and_scripts() {
        assert_eq!(latex_to_unicode(r"$\alpha$ = 0.05, \mu g/ml $\pm$ SD"), "α = 0.05, μg/ml ± SD");
        assert_eq!(latex_to_unicode(r"\unknown stays"), r"\unknown stays");
        assert_eq!(
            runs("Area (cm^{2})"),
            vec![
                (Script::Normal, "Area (cm".into()),
                (Script::Super, "2".into()),
                (Script::Normal, ")".into())
            ]
        );
        assert_eq!(
            runs("10^-3 M"),
            vec![
                (Script::Normal, "10".into()),
                (Script::Super, "-3".into()),
                (Script::Normal, " M".into())
            ]
        );
        assert_eq!(runs("CO_{2}"), vec![(Script::Normal, "CO".into()), (Script::Sub, "2".into())]);
        assert_eq!(runs("data_1.csv"), vec![(Script::Normal, "data_1.csv".into())]);
        let f = Font::new("Arial", 10.0);
        assert!(width("x^{2}", &f) < width("x2", &f));
    }

    #[test]
    fn stacked_fractions_and_radicals_layout_and_draw() {
        let f = Font::new("Arial", 12.0);
        let expr = r"$\bar{x} = \frac{\sqrt[3]{a^{2} + b^{2}}}{2\pi}$";
        let m = measure(expr, &f);
        assert!(m.width > 30.0);
        assert!(m.height() > f.size * 1.4, "fraction must expand height: {}", m.height());

        let mut dl = DisplayList::new(200.0, 100.0, None);
        draw(
            &mut dl,
            100.0,
            50.0,
            expr,
            f,
            Color::BLACK,
            HAlign::Center,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
        let lines = dl.items.iter().filter(|it| matches!(it.prim, Prim::Line { .. })).count();
        let texts: String = dl
            .items
            .iter()
            .filter_map(|it| match &it.prim {
                Prim::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        // Overline bar + fraction vinculum + radical polyline = 3 line primitives.
        assert_eq!(lines, 3);
        assert!(texts.contains('x') && texts.contains('3') && texts.contains('π'));

        // Vertical axis title (90 degrees CCW) should rotate cleanly without NaNs.
        let mut vdl = DisplayList::new(100.0, 200.0, None);
        draw(
            &mut vdl,
            40.0,
            100.0,
            r"\frac{\Delta y}{\sqrt{n}}",
            Font::new("Arial", 10.0),
            Color::BLACK,
            HAlign::Center,
            VAlign::Middle,
            90.0,
            Tag::None,
        );
        assert!(vdl.items.len() >= 4);
    }
}

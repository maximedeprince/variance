//! Axis scales (linear, logarithmic, probability, with optional gap), automatic ranges,
//! tick generation and tick label formatting.

use variance_core::graph::{Axis, AxisScale};
use variance_stats::special::{norm_cdf, norm_quantile};

/// A tick mark.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    /// Data value.
    pub value: f64,
    /// Label (empty for minor ticks).
    pub label: String,
    /// Major tick.
    pub major: bool,
}

/// Mapping from data values to pixels along one axis.
#[derive(Debug, Clone)]
pub struct Scale {
    /// Scale type.
    pub kind: AxisScale,
    /// Minimum (data units).
    pub min: f64,
    /// Maximum (data units).
    pub max: f64,
    /// Pixel position of `min`.
    pub p0: f32,
    /// Pixel position of `max`.
    pub p1: f32,
    /// Gaps `(from, to, position of the break along the axis)`, in order.
    pub gaps: Vec<(f64, f64, f32)>,
}

fn fwd(kind: AxisScale, v: f64) -> f64 {
    match kind {
        AxisScale::Linear => v,
        AxisScale::Log10 => v.log10(),
        AxisScale::Log2 => v.log2(),
        AxisScale::Ln => v.ln(),
        AxisScale::Probability => norm_quantile((v / 100.0).clamp(1e-9, 1.0 - 1e-9)),
    }
}

/// Inverse of the transform of an axis scale: the value at the transformed position `t`.
fn inv(kind: AxisScale, t: f64) -> f64 {
    match kind {
        AxisScale::Linear => t,
        AxisScale::Log10 => 10f64.powf(t),
        AxisScale::Log2 => 2f64.powf(t),
        AxisScale::Ln => t.exp(),
        AxisScale::Probability => 100.0 * norm_cdf(t),
    }
}

impl Scale {
    /// Creates a scale; for reversed axes swap `p0` and `p1`.
    pub fn new(kind: AxisScale, min: f64, max: f64, p0: f32, p1: f32) -> Self {
        Self { kind, min, max, p0, p1, gaps: Vec::new() }
    }

    /// Position of `v` between `lo` and `hi`, from 0 to 1, on the transformed scale.
    fn frac(&self, v: f64, lo: f64, hi: f64) -> f64 {
        let (a, b, x) = (fwd(self.kind, lo), fwd(self.kind, hi), fwd(self.kind, v));
        if (b - a).abs() < 1e-300 { 0.5 } else { (x - a) / (b - a) }
    }

    /// Pixel position of a value (`None` when not representable, e.g. log of a negative
    /// number or a value inside the gap).
    pub fn to_px(&self, v: f64) -> Option<f32> {
        if !v.is_finite()
            || (self.kind != AxisScale::Linear && self.kind != AxisScale::Probability && v <= 0.0)
        {
            return None;
        }
        let f = if self.gaps.is_empty() {
            self.frac(v, self.min, self.max)
        } else {
            // The segment holding the value (none inside a gap); each segment keeps its share
            // of the axis, with a small space on both sides of each break.
            const PAD: f64 = 0.03;
            let n = self.gaps.len();
            let k = (0..=n).find(|&k| {
                (k == 0 || v >= self.gaps[k - 1].1) && (k == n || v <= self.gaps[k].0)
            })?;
            let (lo, start) = if k == 0 {
                (self.min, 0.0)
            } else {
                (self.gaps[k - 1].1, f64::from(self.gaps[k - 1].2) + PAD)
            };
            let (hi, end) = if k == n {
                (self.max, 1.0)
            } else {
                (self.gaps[k].0, f64::from(self.gaps[k].2) - PAD)
            };
            start + self.frac(v, lo, hi) * (end - start)
        };
        if !f.is_finite() {
            return None;
        }
        Some(self.p0 + (self.p1 - self.p0) * f as f32)
    }

    /// Pixel position clamped to the axis range (for bars that extend beyond it).
    pub fn to_px_clamped(&self, v: f64) -> f32 {
        let (lo, hi) = (self.min.min(self.max), self.min.max(self.max));
        let mut c = if v.is_finite() { v.clamp(lo, hi) } else { lo };
        // A value inside a break goes to the nearer end of the break.
        if let Some(&(from, to, _)) = self.gaps.iter().find(|&&(from, to, _)| c > from && c < to) {
            c = if c - from <= to - c { from } else { to };
        }
        self.to_px(c).or_else(|| self.to_px(lo)).unwrap_or(self.p0)
    }

    /// Data value at a pixel position (no gap support).
    pub fn from_px(&self, p: f32) -> f64 {
        let f = ((p - self.p0) / (self.p1 - self.p0)) as f64;
        let (a, b) = (fwd(self.kind, self.min), fwd(self.kind, self.max));
        inv(self.kind, a + f * (b - a))
    }

    /// Sets the breaks of the axis, keeping only those that lie inside its range (an automatic
    /// range may leave a break outside the values shown).
    pub fn set_gaps(&mut self, gaps: Vec<(f64, f64, f32)>) {
        let (lo, hi) = (self.min.min(self.max), self.min.max(self.max));
        self.gaps =
            gaps.into_iter().filter(|&(from, to, _)| from > lo && to < hi && from < to).collect();
    }

    /// Pixel positions of the breaks (centers).
    pub fn gaps_px(&self) -> Vec<f32> {
        self.gaps.iter().map(|&(_, _, s)| self.p0 + (self.p1 - self.p0) * s).collect()
    }
}

/// "Nice" step for about `target` intervals over `range`.
pub fn nice_step(range: f64, target: f64) -> f64 {
    if range <= 0.0 || !range.is_finite() {
        return 1.0;
    }
    let raw = range / target.max(1.0);
    let mag = 10f64.powf(raw.log10().floor());
    let f = raw / mag;
    let nf = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nf * mag
}

/// Next finer "nice" step (10 → 5 → 2.5 → 2 → 1 → 0.5 …).
fn finer_nice_step(step: f64) -> f64 {
    let mag = 10f64.powf(step.log10().floor());
    let f = (step / mag * 100.0).round() / 100.0;
    let nf = if f > 5.0 {
        5.0
    } else if f > 2.5 {
        2.5
    } else if f > 2.0 {
        2.0
    } else if f > 1.0 {
        1.0
    } else {
        0.5
    };
    nf * mag
}

/// Major tick step of a linear axis spanning `lo..hi`: the "nice" step for about five
/// intervals, refined when needed so that both ends of the range carry a tick. Automatic
/// ranges are rounded to a multiple of their own step, which can be finer than the step
/// recomputed from the rounded range (e.g. −25…125 gives 50, refined to 25).
pub fn major_step(lo: f64, hi: f64) -> f64 {
    let base = nice_step(hi - lo, 5.0);
    if lo.is_nan() || hi.is_nan() || hi <= lo || !base.is_finite() {
        return base;
    }
    let aligned = |s: f64| [lo, hi].iter().all(|v| (v / s - (v / s).round()).abs() < 1e-6);
    let mut step = base;
    for _ in 0..8 {
        if aligned(step) {
            return step;
        }
        let next = finer_nice_step(step);
        if (hi - lo) / next > 12.0 {
            break;
        }
        step = next;
    }
    base
}

/// Automatic range of an axis from data extremes.
pub fn auto_range(kind: AxisScale, lo: f64, hi: f64, include_zero: bool) -> (f64, f64) {
    match kind {
        AxisScale::Linear => {
            let (mut lo, mut hi) =
                if lo.is_finite() && hi.is_finite() { (lo, hi) } else { (0.0, 1.0) };
            if include_zero {
                lo = lo.min(0.0);
                hi = hi.max(0.0);
            }
            if (hi - lo).abs() < 1e-300 {
                let d = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 };
                lo -= d;
                hi += d;
            }
            let step = nice_step(hi - lo, 5.0);
            let a = (lo / step + 1e-9).floor() * step;
            let b = (hi / step - 1e-9).ceil() * step;
            (if a == -0.0 { 0.0 } else { a }, b)
        }
        AxisScale::Probability => (1.0, 99.0),
        _ => {
            let base: f64 = match kind {
                AxisScale::Log2 => 2.0,
                AxisScale::Ln => std::f64::consts::E,
                _ => 10.0,
            };
            let lo = if lo > 0.0 && lo.is_finite() { lo } else { 1.0 };
            let hi = if hi > 0.0 && hi.is_finite() { hi } else { lo * base };
            let a = base.powf(lo.log(base).floor());
            let mut b = base.powf(hi.log(base).ceil());
            if b <= a {
                b = a * base;
            }
            (a, b)
        }
    }
}

/// Formats a tick value according to the axis options.
pub fn format_tick(v: f64, step: f64, axis: &Axis, true_minus: bool) -> String {
    let decimals = axis.decimals.map_or_else(
        || {
            if step <= 0.0 || !step.is_finite() {
                0
            } else {
                let mut d = 0usize;
                while d < 10
                    && ((step * 10f64.powi(d as i32)).round() - step * 10f64.powi(d as i32)).abs()
                        > 1e-6 * step.abs().max(1e-300) * 10f64.powi(d as i32)
                {
                    d += 1;
                }
                d
            }
        },
        |d| d as usize,
    );
    let v = if v.abs() < step.abs() * 1e-9 { 0.0 } else { v };
    let mut s = format!("{v:.decimals$}");
    if axis.thousands {
        s = group_thousands(&s);
    }
    if true_minus {
        s = s.replacen('-', "−", 1);
    }
    format!("{}{}{}", axis.prefix, s, axis.suffix)
}

/// Ticks of an axis.
pub fn ticks(scale: &Scale, axis: &Axis, true_minus: bool) -> Vec<Tick> {
    let (lo, hi) = (scale.min.min(scale.max), scale.min.max(scale.max));
    let mut out = Vec::new();
    match scale.kind {
        AxisScale::Linear => {
            let step = axis.major.filter(|s| *s > 0.0).unwrap_or_else(|| major_step(lo, hi));
            let mut segments: Vec<(f64, f64)> = Vec::new();
            let mut start = lo;
            for &(from, to, _) in &scale.gaps {
                segments.push((start, from));
                start = to;
            }
            segments.push((start, hi));
            for (a, b) in segments {
                let first = (a / step - 1e-9).ceil() as i64;
                let last = (b / step + 1e-9).floor() as i64;
                if last - first > 1000 {
                    continue;
                }
                for k in first..=last {
                    let v = k as f64 * step;
                    out.push(Tick {
                        value: v,
                        label: format_tick(v, step, axis, true_minus),
                        major: true,
                    });
                    if axis.minor > 0 && k < last {
                        for m in 1..=axis.minor {
                            let mv = v + step * m as f64 / (axis.minor as f64 + 1.0);
                            out.push(Tick { value: mv, label: String::new(), major: false });
                        }
                    }
                }
            }
        }
        AxisScale::Probability => {
            for v in [0.1, 1.0, 5.0, 10.0, 25.0, 50.0, 75.0, 90.0, 95.0, 99.0, 99.9] {
                if v >= lo && v <= hi {
                    out.push(Tick {
                        value: v,
                        label: format!(
                            "{}{}",
                            variance_core::format::format_general(v),
                            axis.suffix
                        ),
                        major: true,
                    });
                }
            }
        }
        kind => {
            let base: f64 = match kind {
                AxisScale::Log2 => 2.0,
                AxisScale::Ln => std::f64::consts::E,
                _ => 10.0,
            };
            let a = lo.log(base).floor() as i32;
            let b = hi.log(base).ceil() as i32;
            let every = ((b - a) / 8).max(1);
            for k in a..=b {
                let v = base.powi(k);
                if v >= lo * (1.0 - 1e-9) && v <= hi * (1.0 + 1e-9) && (k - a) % every == 0 {
                    let label = if axis.power_labels {
                        match kind {
                            AxisScale::Ln => format!("e{}", superscript(k)),
                            AxisScale::Log2 => format!("2{}", superscript(k)),
                            _ => format!("10{}", superscript(k)),
                        }
                    } else {
                        variance_core::format::format_general(v)
                    };
                    out.push(Tick { value: v, label, major: true });
                }
                if kind == AxisScale::Log10 && axis.minor > 0 && k < b {
                    for m in 2..10 {
                        let mv = v * m as f64;
                        if mv >= lo && mv <= hi {
                            out.push(Tick { value: mv, label: String::new(), major: false });
                        }
                    }
                }
            }
        }
    }
    out
}

/// Unicode superscript digits for power labels.
pub fn superscript(k: i32) -> String {
    k.to_string()
        .chars()
        .map(|c| match c {
            '-' => '⁻',
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            other => other,
        })
        .collect()
}

/// A number written with its thousands separated by commas ("-1234.5" → "-1,234.5").
pub fn group_thousands(s: &str) -> String {
    let (int_part, frac) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    let neg = int_part.starts_with('-');
    let digits: Vec<char> = int_part.trim_start_matches('-').chars().collect();
    let mut grouped = String::new();
    for (i, c) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(*c);
    }
    format!(
        "{}{}{}",
        if neg { "-" } else { "" },
        grouped,
        frac.map_or(String::new(), |f| format!(".{f}"))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_ticks() {
        let (a, b) = auto_range(AxisScale::Linear, 0.3, 9.6, true);
        assert_eq!((a, b), (0.0, 10.0));
        let s = Scale::new(AxisScale::Linear, a, b, 0.0, 100.0);
        assert_eq!(s.to_px(5.0), Some(50.0));
        let t = ticks(&s, &Axis::default(), false);
        assert_eq!(t.first().unwrap().label, "0");
        assert_eq!(t.last().unwrap().label, "10");
    }

    #[test]
    fn both_ends_of_an_automatic_range_are_labelled() {
        // Data from −1 to 108 round to −25…125; the coarse step 50 would leave both
        // ends without a label.
        let (a, b) = auto_range(AxisScale::Linear, -1.0, 108.0, false);
        assert_eq!((a, b), (-25.0, 125.0));
        assert_eq!(major_step(a, b), 25.0);
        let t = ticks(&Scale::new(AxisScale::Linear, a, b, 0.0, 100.0), &Axis::default(), false);
        assert_eq!(
            (t.first().unwrap().label.as_str(), t.last().unwrap().label.as_str()),
            ("-25", "125")
        );
        // Already aligned ranges keep the coarse step; unalignable ones fall back to it.
        assert_eq!(major_step(0.0, 10.0), 2.0);
        assert!((major_step(1.5, 1.9) - 0.1).abs() < 1e-12);
        assert_eq!(major_step(0.3, 9.7), 2.0);
        assert_eq!(major_step(5.0, 5.0), nice_step(0.0, 5.0));
    }

    #[test]
    fn log_ticks() {
        let (a, b) = auto_range(AxisScale::Log10, 3.0, 4000.0, false);
        assert_eq!((a, b), (1.0, 10000.0));
        let s = Scale::new(AxisScale::Log10, a, b, 0.0, 400.0);
        assert_eq!(s.to_px(100.0), Some(200.0));
        assert!(s.to_px(-1.0).is_none());
        let t = ticks(&s, &Axis::default(), false);
        assert_eq!(t.len(), 5);
        assert_eq!(t[2].label, "10²");
    }

    #[test]
    fn gap_mapping() {
        let mut s = Scale::new(AxisScale::Linear, 0.0, 100.0, 0.0, 100.0);
        s.gaps = vec![(10.0, 90.0, 0.5)];
        assert!(s.to_px(50.0).is_none());
        assert!(s.to_px(5.0).unwrap() < 50.0 && s.to_px(95.0).unwrap() > 50.0);
        // Three segments: 0–20, 40–60 and 80–100, breaks at a third and two thirds.
        let mut axis = Axis {
            gap: Some(variance_core::graph::AxisGap { from: 20.0, to: 40.0, split: 0.33 }),
            gap2: Some(variance_core::graph::AxisGap { from: 60.0, to: 80.0, split: 0.67 }),
            ..Default::default()
        };
        s.set_gaps(axis.breaks());
        assert_eq!(s.gaps.len(), 2);
        assert!((s.to_px(10.0).unwrap() - 15.0).abs() < 1e-3);
        assert!(s.to_px(30.0).is_none() && s.to_px(70.0).is_none());
        assert!((s.to_px(50.0).unwrap() - 50.0).abs() < 1e-3);
        assert!((s.to_px(90.0).unwrap() - 85.0).abs() < 1e-3);
        assert_eq!(s.gaps_px().len(), 2);
        // No tick inside a gap.
        assert!(ticks(&s, &axis, false).iter().all(|t| !(20.0 < t.value && t.value < 40.0)));
        // A second gap before the first one is ignored.
        axis.gap2 = Some(variance_core::graph::AxisGap { from: 5.0, to: 10.0, split: 0.1 });
        assert_eq!(axis.breaks().len(), 1);
        // A break outside the range of the axis is ignored.
        s.set_gaps(vec![(-20.0, -10.0, 0.2), (40.0, 60.0, 0.5)]);
        assert_eq!(s.gaps, vec![(40.0, 60.0, 0.5)]);
        // Bars and points: a value inside the break goes to the nearer end of the break.
        assert_eq!(s.to_px_clamped(45.0), s.to_px(40.0).unwrap());
        assert_eq!(s.to_px_clamped(58.0), s.to_px(60.0).unwrap());
    }
}

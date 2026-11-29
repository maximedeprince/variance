//! Deterministic generation of test cases.
//!
//! For each analysis, the options that change the computation and the shape of the data are
//! *factors*. The first cases of an analysis form a pairwise covering design: every pair of
//! levels of two factors appears in at least one case (greedy construction); the following
//! cases draw the levels at random. Data of every shape are generated: Gaussian, skewed
//! (lognormal), heavy tails, ties, missing values, n = 2 or 3, unbalanced groups, constant
//! data, extreme magnitudes, zeros and negative values.

mod nist;
mod suite_core;
mod suite_more;

use crate::case::{Case, TableSpec};
use crate::rng::{Rng, derive_seed, round_dec, round_sig};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

/// Shapes of data shared by the analyses of measured values.
pub const SHAPES: &[&str] = &[
    "normal",
    "skewed",
    "heavy",
    "ties",
    "missing",
    "tiny",
    "unbalanced",
    "constant",
    "extreme",
    "signs",
];

/// One factor of a design: a parameter (or the shape) and its levels.
pub struct Factor {
    /// Parameter key, or `shape`.
    pub name: &'static str,
    /// Levels.
    pub levels: Vec<Value>,
}

/// Shorthand: factor with string levels.
pub fn f_str(name: &'static str, levels: &[&str]) -> Factor {
    Factor { name, levels: levels.iter().map(|s| Value::from(*s)).collect() }
}

/// Shorthand: factor with numeric levels.
pub fn f_num(name: &'static str, levels: &[f64]) -> Factor {
    Factor { name, levels: levels.iter().map(|v| Value::from(*v)).collect() }
}

/// Shorthand: Boolean factor.
pub fn f_bool(name: &'static str) -> Factor {
    Factor { name, levels: vec![Value::from(false), Value::from(true)] }
}

/// Greedy pairwise covering design.
pub struct Pairwise {
    counts: Vec<usize>,
    uncovered: HashSet<(usize, usize, usize, usize)>,
}

impl Pairwise {
    /// Design for factors with these numbers of levels.
    pub fn new(counts: &[usize]) -> Self {
        let mut uncovered = HashSet::new();
        for a in 0..counts.len() {
            for b in a + 1..counts.len() {
                for la in 0..counts[a] {
                    for lb in 0..counts[b] {
                        uncovered.insert((a, la, b, lb));
                    }
                }
            }
        }
        Pairwise { counts: counts.to_vec(), uncovered }
    }

    /// Number of pairs not covered yet.
    pub fn remaining(&self) -> usize {
        self.uncovered.len()
    }

    /// Number of currently uncovered factor-level pairs that `row` would cover.
    fn gain(&self, row: &[usize]) -> usize {
        let mut g = 0;
        for a in 0..row.len() {
            for b in a + 1..row.len() {
                if self.uncovered.contains(&(a, row[a], b, row[b])) {
                    g += 1;
                }
            }
        }
        g
    }

    /// Next row: the best of a few random candidates seeded on uncovered pairs; random once
    /// every pair is covered.
    pub fn next(&mut self, rng: &mut Rng) -> Vec<usize> {
        let random = |rng: &mut Rng, counts: &[usize]| -> Vec<usize> {
            counts.iter().map(|&c| rng.range(0, c.saturating_sub(1))).collect()
        };
        if self.uncovered.is_empty() {
            return random(rng, &self.counts);
        }
        let mut seeds: Vec<(usize, usize, usize, usize)> = self.uncovered.iter().copied().collect();
        seeds.sort_unstable();
        let mut best = random(rng, &self.counts);
        let mut best_gain = self.gain(&best);
        for _ in 0..40 {
            let mut row = random(rng, &self.counts);
            let &(a, la, b, lb) = rng.pick(&seeds);
            row[a] = la;
            row[b] = lb;
            let g = self.gain(&row);
            if g > best_gain {
                best_gain = g;
                best = row;
            }
        }
        for a in 0..best.len() {
            for b in a + 1..best.len() {
                self.uncovered.remove(&(a, best[a], b, best[b]));
            }
        }
        best
    }
}

/// Options drawn for one case.
pub struct Draw {
    /// Shape of the data.
    pub shape: String,
    /// Parameters drawn from the factors (shape excluded).
    pub params: BTreeMap<String, Value>,
}

impl Draw {
    /// String parameter.
    pub fn s(&self, key: &str) -> &str {
        self.params.get(key).and_then(Value::as_str).unwrap_or("")
    }

    /// Numeric parameter.
    pub fn f(&self, key: &str) -> f64 {
        self.params.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN)
    }

    /// Boolean parameter.
    pub fn b(&self, key: &str) -> bool {
        self.params.get(key).and_then(Value::as_bool).unwrap_or(false)
    }
}

/// What a generator returns: the data, the final parameters and the variant label.
pub struct Built {
    /// Data.
    pub table: TableSpec,
    /// All parameters of the analysis (explicit, never left to the defaults).
    pub params: BTreeMap<String, Value>,
    /// Variant label for the report.
    pub variant: String,
}

/// Generator of one analysis.
pub struct Generator {
    /// Analysis identifier.
    pub analysis: &'static str,
    /// Relative number of cases in a campaign.
    pub weight: f64,
    /// Factors (one must be named `shape`).
    pub factors: fn() -> Vec<Factor>,
    /// Builds a case from the drawn options.
    pub build: fn(&mut Rng, &Draw) -> Built,
}

/// Generators of a suite: `core` (the analyses validated first), `more` (the others), `all`,
/// or a comma-separated list of these names and of analyses (the names `nist` and `datasets`
/// select fixed cases, see [`generate`]).
pub fn suite(name: &str) -> Vec<Generator> {
    let wanted: Vec<&str> = name.split(',').map(str::trim).collect();
    let everything = wanted.contains(&"all");
    let mut out = Vec::new();
    for (set, gens) in [("core", suite_core::generators()), ("more", suite_more::generators())] {
        let whole = everything || wanted.contains(&set);
        out.extend(gens.into_iter().filter(|g| whole || wanted.contains(&g.analysis)));
    }
    out
}

/// Fixed cases: the NIST StRD datasets with their certified values (`nist`) and classic
/// datasets exported from R (`datasets`, file `validation/datasets/*.jsonl` written by
/// `validation/r/datasets.R`).
pub fn fixed_cases(suite_name: &str) -> Vec<Case> {
    let wanted: Vec<&str> = suite_name.split(',').map(str::trim).collect();
    let want = |s: &str| wanted.contains(&s) || wanted.contains(&"all");
    let root = crate::rbridge::repo_root().join("validation");
    let mut out = Vec::new();
    if want("nist") {
        out.extend(nist::cases(&root.join("nist")));
    }
    if want("datasets") {
        let mut files: Vec<_> = std::fs::read_dir(root.join("datasets"))
            .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default();
        files.retain(|p: &std::path::PathBuf| p.extension().is_some_and(|e| e == "jsonl"));
        files.sort();
        for f in files {
            if let Ok(cases) = crate::case::read_jsonl::<Case>(&f) {
                out.extend(cases);
            }
        }
    }
    out
}

/// Generates `count` cases of a suite from `seed`, followed by the fixed cases it names.
pub fn generate(suite_name: &str, seed: u64, count: usize) -> Vec<Case> {
    let mut cases = generate_random(suite_name, seed, count);
    cases.extend(fixed_cases(suite_name));
    cases
}

/// Draws `count` randomized cases across the selected generators using pairwise covering
/// followed by uniform sampling.
fn generate_random(suite_name: &str, seed: u64, count: usize) -> Vec<Case> {
    let gens = suite(suite_name);
    let total: f64 = gens.iter().map(|g| g.weight).sum();
    let mut cases = Vec::with_capacity(count);
    for g in &gens {
        let n = ((count as f64) * g.weight / total).round().max(1.0) as usize;
        let factors = (g.factors)();
        let counts: Vec<usize> = factors.iter().map(|f| f.levels.len()).collect();
        let mut design = Pairwise::new(&counts);
        let mut drng = Rng::new(derive_seed(seed, g.analysis, u64::MAX));
        for i in 0..n {
            let row = design.next(&mut drng);
            let mut draw = Draw { shape: "normal".into(), params: BTreeMap::new() };
            for (f, &l) in factors.iter().zip(&row) {
                if f.name == "shape" {
                    draw.shape = f.levels[l].as_str().unwrap_or("normal").to_string();
                } else {
                    draw.params.insert(f.name.to_string(), f.levels[l].clone());
                }
            }
            let case_seed = derive_seed(seed, g.analysis, i as u64);
            let mut rng = Rng::new(case_seed);
            let built = (g.build)(&mut rng, &draw);
            cases.push(Case {
                id: format!("{}-{seed}-{i}", g.analysis),
                analysis: g.analysis.to_string(),
                variant: built.variant,
                shape: draw.shape.clone(),
                seed: case_seed,
                source: "generated".into(),
                table: built.table,
                params: built.params,
                certified: BTreeMap::new(),
            });
        }
    }
    cases
}

// ------------------------------------------------------------------ data helpers

/// Group size for a shape.
pub fn group_size(rng: &mut Rng, shape: &str) -> usize {
    match shape {
        "tiny" => rng.range(2, 3),
        "unbalanced" => {
            if rng.chance(0.5) {
                rng.range(2, 6)
            } else {
                rng.range(20, 80)
            }
        }
        _ => rng.range(5, 30),
    }
}

/// Values of one group of a given shape around `loc` with spread `scale`.
pub fn values(rng: &mut Rng, shape: &str, n: usize, loc: f64, scale: f64) -> Vec<f64> {
    let mut v: Vec<f64> = (0..n)
        .map(|_| match shape {
            "skewed" => round_sig((loc.abs().max(1.0).ln() + 0.6 * rng.normal()).exp(), 10),
            "heavy" => round_sig(loc + scale * rng.student_t(1.5), 10),
            "ties" => round_dec(loc + scale * rng.normal() / 2.0, 0),
            "signs" => round_dec(scale * rng.normal() / 2.0, 0),
            "constant" => round_dec(loc, 0),
            // Normal values, also for "extreme" (its magnitudes come from `loc_scale`).
            _ => round_sig(loc + scale * rng.normal(), 10),
        })
        .collect();
    if shape == "constant" && n > 0 && rng.chance(0.3) {
        // Nearly constant: one value differs.
        let i = rng.range(0, n - 1);
        v[i] += 1.0;
    }
    v
}

/// Location and spread of a shape: extreme magnitudes use large offsets or tiny scales.
pub fn loc_scale(rng: &mut Rng, shape: &str) -> (f64, f64) {
    match shape {
        "extreme" => match rng.range(0, 3) {
            0 => (1e9, 1.0),
            1 => (0.0, 1e-8),
            2 => (5e7, 3e6),
            _ => (1e-9, 1e-10),
        },
        "skewed" => (rng.range(2, 50) as f64, 1.0),
        "signs" => (0.0, 4.0),
        "ties" => (rng.range(0, 20) as f64, 3.0),
        _ => (round_dec(rng.normal() * 20.0 + 50.0, 1), round_dec(1.0 + rng.uniform() * 10.0, 2)),
    }
}

/// Inserts missing values (`None`) at random positions with probability `p`.
pub fn with_missing(rng: &mut Rng, v: Vec<f64>, p: f64) -> Vec<Option<f64>> {
    v.into_iter().map(|x| if rng.chance(p) { None } else { Some(x) }).collect()
}

/// Wraps values without missing ones.
pub fn present(v: Vec<f64>) -> Vec<Option<f64>> {
    v.into_iter().map(Some).collect()
}

/// Parameter map from pairs.
pub fn params(items: Vec<(&str, Value)>) -> BTreeMap<String, Value> {
    items.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairwise_covers_every_pair() {
        let counts = [3, 2, 4, 2];
        let mut d = Pairwise::new(&counts);
        let mut rng = Rng::new(7);
        let mut rows = 0;
        while d.remaining() > 0 {
            d.next(&mut rng);
            rows += 1;
            assert!(rows < 100);
        }
        assert!(rows >= 12, "at least 4×3 rows are needed, got {rows}");
    }

    #[test]
    fn generation_is_reproducible() {
        let a = generate("core", 11, 60);
        let b = generate("core", 11, 60);
        assert_eq!(a, b);
        assert!(a.len() >= 9);
    }
}

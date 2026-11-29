//! Ranking with ties (average ranks) and tie bookkeeping.

/// Result of ranking a sample.
#[derive(Debug, Clone)]
pub struct Ranks {
    /// Average rank of every observation (1-based), in input order.
    pub ranks: Vec<f64>,
    /// Sizes of each group of tied values (only groups of size ≥ 2).
    pub ties: Vec<usize>,
}

impl Ranks {
    /// Σ (t³ − t) over tie groups, used by tie corrections.
    pub fn tie_sum_cubed(&self) -> f64 {
        self.ties.iter().map(|&t| (t as f64).powi(3) - t as f64).sum()
    }

    /// Whether any tie exists.
    pub fn has_ties(&self) -> bool {
        !self.ties.is_empty()
    }
}

/// Ranks `values` (average ranks for ties).
pub fn rank(values: &[f64]) -> Ranks {
    let n = values.len();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut ranks = vec![0.0; n];
    let mut ties = Vec::new();
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && values[idx[j + 1]] == values[idx[i]] {
            j += 1;
        }
        let avg = (i + j) as f64 / 2.0 + 1.0;
        for k in i..=j {
            ranks[idx[k]] = avg;
        }
        if j > i {
            ties.push(j - i + 1);
        }
        i = j + 1;
    }
    Ranks { ranks, ties }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_with_ties() {
        let r = rank(&[10.0, 20.0, 10.0, 30.0]);
        assert_eq!(r.ranks, vec![1.5, 3.0, 1.5, 4.0]);
        assert_eq!(r.ties, vec![2]);
        assert_eq!(r.tie_sum_cubed(), 6.0);
    }
}

//! Frozen R results (`validation/golden/*.jsonl`): Variance must still agree with the
//! results R gave for these cases. The comparison uses the same tolerances as the campaigns;
//! R is not needed. To refresh the files after a deliberate change, run a campaign and
//! `variance-validate freeze` (see validation/README.md).

use variance_validate::{golden, rbridge};

#[test]
fn variance_agrees_with_the_frozen_r_results() {
    let dir = rbridge::repo_root().join("validation").join("golden");
    let checks = golden::check_dir(&dir).expect("cannot read validation/golden");
    assert!(!checks.is_empty(), "no frozen case in {}", dir.display());
    let bad: Vec<_> = checks.iter().filter(|c| c.verdict.is_discrepancy()).collect();
    for c in bad.iter().take(25) {
        let detail = c
            .keys
            .iter()
            .filter(|k| !k.ok)
            .take(3)
            .map(|k| format!("{}: Variance {} / R {}", k.key, k.variance, k.reference))
            .collect::<Vec<_>>()
            .join("; ");
        eprintln!("{} [{}] {} - {} {}", c.id, c.variant, c.verdict.label(), detail, c.message);
    }
    assert!(
        bad.is_empty(),
        "{} of {} frozen cases no longer agree with R",
        bad.len(),
        checks.len()
    );
}

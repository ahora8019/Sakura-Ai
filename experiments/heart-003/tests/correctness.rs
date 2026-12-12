use heart003_bench::{burn_step, reference_step};

const TOLERANCE: f64 = 2.0e-5;

#[test]
fn burn_flex_forward_and_backward_match_reference() {
    let reference = reference_step();
    let candidate = burn_step().expect("Burn Flex step should execute");

    assert!(
        (candidate.loss - reference.loss).abs() <= TOLERANCE,
        "loss mismatch: candidate={} reference={}",
        candidate.loss,
        reference.loss
    );
    assert!(
        (candidate.gradient_l2 - reference.gradient_l2).abs() <= TOLERANCE,
        "gradient norm mismatch: candidate={} reference={}",
        candidate.gradient_l2,
        reference.gradient_l2
    );
}

#[test]
fn reference_workload_is_finite_and_nontrivial() {
    let result = reference_step();

    assert!(result.loss.is_finite() && result.loss > 0.0);
    assert!(result.gradient_l2.is_finite() && result.gradient_l2 > 0.0);
}

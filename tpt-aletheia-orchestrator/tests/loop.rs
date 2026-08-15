//! End-to-end integration test of the closed Aletheia Loop.

use tpt_aletheia_orchestrator::run_loop;

#[test]
fn loop_produces_and_fabricates() {
    let report = run_loop(10, 0xCAFE_BEEF).expect("loop run");
    assert!(report.hypotheses_generated > 0);
    assert!(report.proven > 0, "expected at least one proven hypothesis");
    assert!(
        report.experiments > 0,
        "expected at least one physical experiment"
    );
}

#[test]
fn loop_converges_to_empirical_reality() {
    let report = run_loop(16, 0x5EED).expect("loop run");
    // After reconciling with the simulated ground truth, the epistemic error
    // vector collapses toward zero.
    assert!(
        report.final_delta < 0.05,
        "expected convergence, final delta = {}",
        report.final_delta
    );
}

//! End-to-end integration test of the closed Aletheia Loop.

use tpt_aletheia_core::{
    Composition, Element, Hypothesis, LatticeGraph, LatticeKind, PhysicalManifest,
    ProofCertificate, ProofHash, PropertyKey, Uuid, VerificationStatus,
};
use tpt_aletheia_episteme::{in_memory, Episteme, ExperimentalDelta};
use tpt_aletheia_orchestrator::{replay_report, run_loop};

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

#[test]
fn replay_reconstructs_audit_log_from_events() {
    let mut epi: Episteme<_> = in_memory().expect("substrate");

    let mut c = Composition::new();
    c.set(Element::Carbon, 1.0);
    let g = LatticeGraph {
        kind: LatticeKind::Cubic,
        composition: c,
        lattice_constant: 0.5,
        repetitions: (4, 4, 4),
        bond_order: 0.8,
    };
    let mut m = PhysicalManifest::new();
    m.insert(PropertyKey::ThermalConductivity, 411.0);
    m.insert(PropertyKey::Mass, 1e-3);
    let h = Hypothesis {
        id: Uuid::new(),
        topology: g,
        expected_properties: m,
        proof_dependency: ProofHash::ZERO,
    };
    epi.add_hypothesis(h).unwrap();
    epi.record_verification(
        h.id,
        VerificationStatus::Proven(ProofCertificate::new(ProofHash(42), 7, g)),
    )
    .unwrap();

    let mut expected = PhysicalManifest::new();
    expected.insert(PropertyKey::ThermalConductivity, 411.0);
    let mut measured = PhysicalManifest::new();
    measured.insert(PropertyKey::ThermalConductivity, 405.0);
    epi.record_experiment(ExperimentalDelta {
        id: Uuid::new(),
        hypothesis_id: h.id,
        expected,
        measured,
        delta: 0.01,
    })
    .unwrap();

    let report = replay_report(&epi);
    assert_eq!(report.experiments, 1);
    assert_eq!(report.proven, 1);
    assert_eq!(report.experiments_log.len(), 1);
    let row = &report.experiments_log[0];
    assert!((row.thermal_k_theory - 411.0).abs() < 1e-9);
    assert!((row.thermal_k_measured - 405.0).abs() < 1e-9);
    assert_eq!(row.proof_hash, 42);
}

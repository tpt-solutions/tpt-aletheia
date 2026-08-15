//! Orchestration of the Aletheia Loop: episteme → nous → logos → demiurge →
//! aisthesis → episteme, closed and continuous.

use std::vec::Vec;
use tpt_aletheia_aisthesis::{reconcile, Sensor, SimulatedSensor, DEFAULT_EPSILON};
use tpt_aletheia_core::{BoundaryConditions, PropertyKey, RejectionReason, VerificationStatus};
use tpt_aletheia_demiurge::{Compiler, Hal, SimulatedHal};
use tpt_aletheia_episteme::{in_memory, AxiomCategory, Episteme, EventStore, PhysicalAxiom};
use tpt_aletheia_logos::ProvablePhysicalLaw;
use tpt_aletheia_nous::Nous;

/// Number of candidate hypotheses generated per loop iteration.
pub const CANDIDATES_PER_ROUND: usize = 12;

/// One fabricated-and-measured experiment, used for the structured run report
/// and the discovered-materials export.
#[derive(Clone, Debug, Default)]
pub struct ExperimentRow {
    pub iteration: u32,
    pub composition: String,
    pub kind: String,
    pub repetitions: String,
    pub thermal_k_theory: f64,
    pub thermal_k_measured: f64,
    pub mass_theory: f64,
    pub mass_measured: f64,
    pub delta: f64,
}

/// Summary of a loop run.
#[derive(Clone, Debug, Default)]
pub struct RunReport {
    pub iterations: u32,
    pub hypotheses_generated: usize,
    pub proven: usize,
    pub rejected: usize,
    pub experiments: usize,
    pub final_delta: f64,
    pub converged: bool,
    /// Per-experiment detail (one entry per successful fabrication).
    pub experiments_log: Vec<ExperimentRow>,
}

/// Construct the default operational boundary conditions for the proof kernel.
pub fn default_boundary_conditions() -> BoundaryConditions {
    let mut bc = BoundaryConditions::new();
    bc.insert(PropertyKey::EnergyBudget, 1.0e12);
    bc.insert(PropertyKey::MaxApplicableForce, 1.5e8);
    bc.insert(PropertyKey::AmbientTemperature, 300.0);
    bc
}

/// Seed the substrate with foundational axioms and improvement targets.
fn seed_substrate<S: EventStore>(
    epi: &mut Episteme<S>,
) -> Result<(), tpt_aletheia_episteme::StoreError> {
    let axioms = [
        PhysicalAxiom::new(
            tpt_aletheia_core::Uuid::new(),
            "target:thermal_conductivity",
            350.0,
            "W/m/K",
            AxiomCategory::MaterialProperty,
        ),
        PhysicalAxiom::new(
            tpt_aletheia_core::Uuid::new(),
            "target:mass",
            1.0e-3,
            "kg",
            AxiomCategory::MaterialProperty,
        ),
        PhysicalAxiom::new(
            tpt_aletheia_core::Uuid::new(),
            "ambient_pressure",
            101325.0,
            "Pa",
            AxiomCategory::Constant,
        ),
    ];
    for a in axioms {
        epi.add_axiom(a)?;
    }
    Ok(())
}

/// Run the closed Aletheia Loop for `iterations`, returning a report.
pub fn run_loop(
    iterations: u32,
    seed: u64,
) -> Result<RunReport, tpt_aletheia_episteme::StoreError> {
    run_loop_on(in_memory()?, iterations, seed, DEFAULT_EPSILON)
}

/// Run the closed Aletheia Loop on an existing substrate for `iterations`.
///
/// `epsilon` controls the epistemic-error threshold that triggers an axiom
/// rewrite. This is the entry point used when a persistent substrate (so that
/// learning survives across runs) is supplied instead of the in-memory default.
pub fn run_loop_on<S: EventStore>(
    mut epi: Episteme<S>,
    iterations: u32,
    seed: u64,
    epsilon: f64,
) -> Result<RunReport, tpt_aletheia_episteme::StoreError> {
    seed_substrate(&mut epi)?;

    let mut nous = Nous::new(seed);
    let mut hal = SimulatedHal::new();
    let mut sensor = SimulatedSensor::new();
    let bc = default_boundary_conditions();
    let mut last_rejection: Option<RejectionReason> = None;

    let mut report = RunReport {
        iterations,
        ..Default::default()
    };
    let mut delta_history: Vec<f64> = Vec::new();

    for iter in 0..iterations {
        let candidates = nous.generate(&epi, CANDIDATES_PER_ROUND, last_rejection.as_ref());
        report.hypotheses_generated += candidates.len();

        let mut proved_this_round = false;
        for cand in &candidates {
            match cand.verify(&bc) {
                VerificationStatus::Proven(cert) => {
                    report.proven += 1;
                    // Fabricate the *accepted* lattice that `logos` actually proved,
                    // not the original candidate, so the built artifact matches the proof.
                    let mut h = *cand;
                    h.topology = cert.accepted;
                    h.expected_properties = cert.accepted.predict_manifest();
                    h.proof_dependency = cert.hash;
                    epi.add_hypothesis(h)?;
                    epi.record_verification(h.id, VerificationStatus::Proven(cert))?;

                    // demiurge: compile and execute on the (simulated) HAL.
                    let compiler = Compiler::new();
                    let directives = compiler.compile(&h);
                    let _exec = hal.execute(&directives);

                    // aisthesis: poll, reconcile, and possibly rewrite axioms.
                    let measured = sensor.measure(&h);
                    let ev = reconcile(&mut epi, &h, &measured, epsilon);
                    report.experiments += 1;
                    delta_history.push(ev.delta);
                    proved_this_round = true;

                    let composition = h
                        .topology
                        .composition
                        .iter()
                        .map(|(e, f)| format!("{}{:.2}", e.label(), f))
                        .collect::<Vec<_>>()
                        .join("-");
                    let (rx, ry, rz) = h.topology.repetitions;
                    let theory_k = ev
                        .theoretical_manifest
                        .get(PropertyKey::ThermalConductivity)
                        .unwrap_or(0.0);
                    let measured_k = ev
                        .measured_manifest
                        .get(PropertyKey::ThermalConductivity)
                        .unwrap_or(0.0);
                    let theory_mass = ev
                        .theoretical_manifest
                        .get(PropertyKey::Mass)
                        .unwrap_or(0.0);
                    let measured_mass = ev.measured_manifest.get(PropertyKey::Mass).unwrap_or(0.0);
                    println!(
                        "[loop] iter {iter}: PROVEN {composition} ({:?}, {rx}x{ry}x{rz}) — thermal_k: theory={theory_k:.4} measured={measured_k:.4} W/m/K, mass: theory={theory_mass:.4e} measured={measured_mass:.4e} kg (delta={:.4})",
                        h.topology.kind,
                        ev.delta
                    );
                    report.experiments_log.push(ExperimentRow {
                        iteration: iter,
                        composition,
                        kind: format!("{:?}", h.topology.kind),
                        repetitions: format!("{rx}x{ry}x{rz}"),
                        thermal_k_theory: theory_k,
                        thermal_k_measured: measured_k,
                        mass_theory: theory_mass,
                        mass_measured: measured_mass,
                        delta: ev.delta,
                    });
                    break; // one physical synthesis per iteration
                }
                VerificationStatus::Rejected(rej) => {
                    report.rejected += 1;
                    last_rejection = Some(rej);
                }
                VerificationStatus::Unproven => {
                    report.rejected += 1;
                }
            }
        }

        if !proved_this_round {
            println!(
                "[loop] iter {iter}: no candidate proven (last rejection: {:?})",
                last_rejection.map(|r| r.kind)
            );
        }
    }

    let final_delta = delta_history.last().copied().unwrap_or(f64::INFINITY);
    let converged = delta_history.len() >= 3
        && delta_history[delta_history.len() - 3..]
            .iter()
            .all(|d| *d < tpt_aletheia_aisthesis::DEFAULT_EPSILON * 4.0);
    report.final_delta = final_delta;
    report.converged = converged;
    Ok(report)
}

/// Render a `RunReport` as a minimal, dependency-free JSON document. Intended for
/// machine consumption (dashboards, CI gating, replay tooling).
pub fn to_json(report: &RunReport) -> String {
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str(&format!("  \"iterations\": {},\n", report.iterations));
    s.push_str(&format!(
        "  \"hypotheses_generated\": {},\n",
        report.hypotheses_generated
    ));
    s.push_str(&format!("  \"proven\": {},\n", report.proven));
    s.push_str(&format!("  \"rejected\": {},\n", report.rejected));
    s.push_str(&format!("  \"experiments\": {},\n", report.experiments));
    s.push_str(&format!("  \"final_delta\": {:.6},\n", report.final_delta));
    s.push_str(&format!("  \"converged\": {},\n", report.converged));
    s.push_str("  \"experiments_detail\": [\n");
    for (i, r) in report.experiments_log.iter().enumerate() {
        if i > 0 {
            s.push_str(",\n");
        }
        s.push_str("    {\n");
        s.push_str(&format!("      \"iteration\": {},\n", r.iteration));
        s.push_str(&format!("      \"composition\": \"{}\",\n", r.composition));
        s.push_str(&format!("      \"kind\": \"{}\",\n", r.kind));
        s.push_str(&format!("      \"repetitions\": \"{}\",\n", r.repetitions));
        s.push_str(&format!(
            "      \"thermal_k\": {{\"theory\": {:.4}, \"measured\": {:.4}}},\n",
            r.thermal_k_theory, r.thermal_k_measured
        ));
        s.push_str(&format!(
            "      \"mass\": {{\"theory\": {:.4e}, \"measured\": {:.4e}}},\n",
            r.mass_theory, r.mass_measured
        ));
        s.push_str(&format!("      \"delta\": {:.6}\n", r.delta));
        s.push_str("    }");
    }
    if !report.experiments_log.is_empty() {
        s.push('\n');
    }
    s.push_str("  ]\n");
    s.push_str("}\n");
    s
}

/// Render a `RunReport` as CSV: one row per fabricated experiment. Useful as a
/// "discovered materials" export for downstream analysis.
pub fn to_csv(report: &RunReport) -> String {
    let mut s = String::new();
    s.push_str(
        "iteration,composition,kind,repetitions,thermal_k_theory,thermal_k_measured,mass_theory,mass_measured,delta\n",
    );
    for r in &report.experiments_log {
        s.push_str(&format!(
            "{},{},{},{},{:.4},{:.4},{:.4e},{:.4e},{:.6}\n",
            r.iteration,
            r.composition,
            r.kind,
            r.repetitions,
            r.thermal_k_theory,
            r.thermal_k_measured,
            r.mass_theory,
            r.mass_measured,
            r.delta
        ));
    }
    s
}

/// Write the JSON and/or CSV report to disk. Either path may be `None`.
pub fn write_reports(
    report: &RunReport,
    json_path: Option<&str>,
    csv_path: Option<&str>,
) -> std::io::Result<()> {
    if let Some(p) = json_path {
        std::fs::write(p, to_json(report))?;
    }
    if let Some(p) = csv_path {
        std::fs::write(p, to_csv(report))?;
    }
    Ok(())
}

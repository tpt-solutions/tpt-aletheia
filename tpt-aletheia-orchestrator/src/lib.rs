//! Orchestration of the Aletheia Loop: episteme → nous → logos → demiurge →
//! aisthesis → episteme, closed and continuous.

#![forbid(unsafe_code)]

use std::vec::Vec;
use tpt_aletheia_aisthesis::{reconcile, Calibration, Sensor, SimulatedSensor, DEFAULT_EPSILON};
use tpt_aletheia_core::{BoundaryConditions, PropertyKey, RejectionReason, VerificationStatus};
use tpt_aletheia_demiurge::{Compiler, Hal, SimulatedHal};
use tpt_aletheia_episteme::{in_memory, AxiomCategory, Episteme, EventStore, PhysicalAxiom};
use tpt_aletheia_logos::ProvablePhysicalLaw;
use tpt_aletheia_nous::Nous;

/// Number of candidate hypotheses generated per loop iteration.
pub const CANDIDATES_PER_ROUND: usize = 12;

/// Unicode block characters used to render a compact terminal sparkline of the
/// convergence history (the live dashboard).
const SPARK: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Render the most recent epistemic deltas as a fixed-width terminal sparkline.
/// Values are normalized against the running max so the trend (not absolute
/// scale) is visible at a glance.
pub fn sparkline(deltas: &[f64]) -> String {
    const WIDTH: usize = 24;
    let window = if deltas.len() > WIDTH {
        &deltas[deltas.len() - WIDTH..]
    } else {
        deltas
    };
    let max = window.iter().cloned().fold(0.0f64, f64::max).max(1e-9);
    let mut out = String::with_capacity(WIDTH + 2);
    out.push('[');
    for &d in window {
        let idx = ((d / max) * (SPARK.len() as f64 - 1.0)).round() as usize;
        out.push(SPARK[idx.min(SPARK.len() - 1)]);
    }
    out.push(']');
    out
}

/// One fabricated-and-measured experiment, used for the structured run report
/// and the discovered-materials export. Includes the proof identity so the run is
/// fully auditable: every accepted structure links back to its verification.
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
    /// Content-addressed proof hash of the accepted structure.
    pub proof_hash: u64,
    /// Rule ids applied during the bounded proof search (audit trail).
    pub trace: Vec<u16>,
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
    run_loop_on(
        in_memory()?,
        iterations,
        seed,
        DEFAULT_EPSILON,
        false,
        None,
        false,
    )
}

/// Run the closed Aletheia Loop on an existing substrate for `iterations`.
///
/// `epsilon` controls the epistemic-error threshold that triggers an axiom
/// rewrite. `dry_run` verifies candidates without fabricating or measuring them
/// (no physical action, no learning) — useful for safe CI and "what-if" sweeps.
/// `calibration`, when `Some`, drives the sensors from a real instrument
/// calibration (sim-to-real transfer) instead of the development ground truth.
/// This is the entry point used when a persistent substrate (so that learning
/// survives across runs) is supplied instead of the in-memory default.
pub fn run_loop_on<S: EventStore>(
    mut epi: Episteme<S>,
    iterations: u32,
    seed: u64,
    epsilon: f64,
    dry_run: bool,
    calibration: Option<Calibration>,
    live_dashboard: bool,
) -> Result<RunReport, tpt_aletheia_episteme::StoreError> {
    seed_substrate(&mut epi)?;

    let mut nous = Nous::new(seed);
    let mut hal = SimulatedHal::new();
    let mut sensor = match calibration {
        Some(c) => SimulatedSensor::with_calibration(c),
        None => SimulatedSensor::new(),
    };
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

                    if !dry_run {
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
                        let measured_mass =
                            ev.measured_manifest.get(PropertyKey::Mass).unwrap_or(0.0);
                        if live_dashboard {
                            print!(
                                "\r{} | Δ={:.4} | ✓{} ✗{} ",
                                sparkline(&delta_history),
                                ev.delta,
                                report.proven,
                                report.rejected
                            );
                            use std::io::Write;
                            let _ = std::io::stdout().flush();
                        } else {
                            println!(
                                "[loop] iter {iter}: PROVEN {composition} ({:?}, {rx}x{ry}x{rz}) — thermal_k: theory={theory_k:.4} measured={measured_k:.4} W/m/K, mass: theory={theory_mass:.4e} measured={measured_mass:.4e} kg (delta={:.4})",
                                h.topology.kind,
                                ev.delta
                            );
                        }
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
                            proof_hash: cert.hash.0,
                            trace: cert.trace().to_vec(),
                        });
                    } else {
                        println!(
                            "[loop] iter {iter}: PROVEN (dry-run, no fabrication) {:?}",
                            h.topology.kind
                        );
                    }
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
        s.push_str(&format!("      \"delta\": {:.6},\n", r.delta));
        s.push_str(&format!("      \"proof_hash\": {},\n", r.proof_hash));
        s.push_str(&format!("      \"trace\": {:?}\n", r.trace));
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

/// Export the proof trace for every proven structure as a minimal JSON array.
///
/// Each entry links a fabricated experiment back to its verification proof hash
/// and the ordered rule ids applied during bounded proof search. Combined with
/// the seed and the persisted event log, this is the audit trail that makes a
/// run fully reproducible — a "replay" recovers the exact same trace. See §9 /
/// the auditability harness.
pub fn export_proof_trace<S: EventStore>(epi: &Episteme<S>) -> String {
    let g = epi.graph();
    let mut s = String::new();
    s.push_str("[\n");
    let mut first = true;
    for d in &g.experiments {
        let found = g
            .verifications
            .iter()
            .find(|(id, st)| *id == d.hypothesis_id && matches!(st, VerificationStatus::Proven(_)));
        if let Some((_, VerificationStatus::Proven(cert))) = found {
            if !first {
                s.push_str(",\n");
            }
            first = false;
            s.push_str("  {\n");
            s.push_str(&format!(
                "    \"hypothesis_id\": \"{:?}\",\n",
                d.hypothesis_id
            ));
            s.push_str(&format!("    \"proof_hash\": {},\n", cert.hash.0));
            s.push_str(&format!("    \"trace\": {:?}\n", cert.trace().to_vec()));
            s.push_str("  }");
        }
    }
    if !first {
        s.push('\n');
    }
    s.push_str("]\n");
    s
}
///
/// Because `episteme` is event-sourced, replaying its events recovers the complete
/// audit trail: every proven structure (with its proof hash and rule trace) and
/// every measured experiment. This is the basis for the "fully auditable, no LLM"
/// guarantee — a run can be reproduced and inspected from its recorded events.
pub fn replay_report<S: EventStore>(epi: &Episteme<S>) -> RunReport {
    let g = epi.graph();
    let mut report = RunReport::default();

    for (_, status) in &g.verifications {
        match status {
            VerificationStatus::Proven(_) => report.proven += 1,
            VerificationStatus::Rejected(_) | VerificationStatus::Unproven => report.rejected += 1,
        }
    }

    for (idx, d) in g.experiments.iter().enumerate() {
        let (composition, kind, repetitions) = match g.hypothesis(d.hypothesis_id) {
            Some(h) => {
                let comp = h
                    .topology
                    .composition
                    .iter()
                    .map(|(e, f)| format!("{}{:.2}", e.label(), f))
                    .collect::<Vec<_>>()
                    .join("-");
                let r = h.topology.repetitions;
                (
                    comp,
                    format!("{:?}", h.topology.kind),
                    format!("{:?}x{:?}x{:?}", r.0, r.1, r.2),
                )
            }
            None => (String::new(), String::new(), String::new()),
        };

        let (proof_hash, trace) = g
            .verifications
            .iter()
            .find(|(id, s)| *id == d.hypothesis_id && matches!(s, VerificationStatus::Proven(_)))
            .and_then(|(_, s)| match s {
                VerificationStatus::Proven(c) => Some((c.hash.0, c.trace().to_vec())),
                _ => None,
            })
            .unwrap_or((0, Vec::new()));

        let theory_k = d
            .expected
            .get(PropertyKey::ThermalConductivity)
            .unwrap_or(0.0);
        let measured_k = d
            .measured
            .get(PropertyKey::ThermalConductivity)
            .unwrap_or(0.0);
        let theory_mass = d.expected.get(PropertyKey::Mass).unwrap_or(0.0);
        let measured_mass = d.measured.get(PropertyKey::Mass).unwrap_or(0.0);

        report.experiments_log.push(ExperimentRow {
            iteration: idx as u32,
            composition,
            kind,
            repetitions,
            thermal_k_theory: theory_k,
            thermal_k_measured: measured_k,
            mass_theory: theory_mass,
            mass_measured: measured_mass,
            delta: d.delta,
            proof_hash,
            trace,
        });
    }

    report.experiments = g.experiments.len();
    report.final_delta = g
        .experiments
        .last()
        .map(|d| d.delta)
        .unwrap_or(f64::INFINITY);
    report.converged = g.experiments.len() >= 3
        && g.experiments[g.experiments.len() - 3..]
            .iter()
            .all(|d| d.delta < tpt_aletheia_aisthesis::DEFAULT_EPSILON * 4.0);
    report
}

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

/// Summary of a loop run.
#[derive(Clone, Copy, Debug, Default)]
pub struct RunReport {
    pub iterations: u32,
    pub hypotheses_generated: usize,
    pub proven: usize,
    pub rejected: usize,
    pub experiments: usize,
    pub final_delta: f64,
    pub converged: bool,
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
            1.0e-4,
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
    let mut epi = in_memory()?;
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
                    // Stamp the proof dependency and persist the verified node.
                    let mut h = *cand;
                    h.proof_dependency = cert.hash;
                    epi.add_hypothesis(h)?;
                    epi.record_verification(h.id, VerificationStatus::Proven(cert))?;

                    // demiurge: compile and execute on the (simulated) HAL.
                    let compiler = Compiler::new();
                    let directives = compiler.compile(&h);
                    let _exec = hal.execute(&directives);

                    // aisthesis: poll, reconcile, and possibly rewrite axioms.
                    let measured = sensor.measure(&h);
                    let ev = reconcile(&mut epi, &h, &measured, DEFAULT_EPSILON);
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
                    let theory_k = ev.theoretical_manifest.get(PropertyKey::ThermalConductivity).unwrap_or(0.0);
                    let measured_k = ev.measured_manifest.get(PropertyKey::ThermalConductivity).unwrap_or(0.0);
                    let theory_mass = ev.theoretical_manifest.get(PropertyKey::Mass).unwrap_or(0.0);
                    let measured_mass = ev.measured_manifest.get(PropertyKey::Mass).unwrap_or(0.0);
                    println!(
                        "[loop] iter {iter}: PROVEN {composition} ({:?}, {rx}x{ry}x{rz}) — thermal_k: theory={theory_k:.4} measured={measured_k:.4} W/m/K, mass: theory={theory_mass:.4e} measured={measured_mass:.4e} kg (delta={:.4})",
                        h.topology.kind,
                        ev.delta
                    );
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

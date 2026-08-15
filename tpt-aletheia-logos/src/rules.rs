//! Verification rules of the proof kernel.
//!
//! Each rule is a self-contained invariant check over a candidate lattice and
//! its predicted manifest under given boundary conditions. A rule returns
//! `Ok(())` on success or a [`RejectionReason`] explaining the failure, which
//! `nous` later consumes to steer search.

use tpt_aletheia_core::{
    BoundaryConditions, LatticeGraph, PhysicalManifest, PropertyKey, RejectionKind, RejectionReason,
};

/// Rule id: sanity/well-formedness of the predicted manifest.
pub const R_SANITY: u16 = 1;
/// Rule id: energy conservation (synthesis energy within budget).
pub const R_ENERGY: u16 = 2;
/// Rule id: runaway-exothermic bound.
pub const R_EXOTHERMIC: u16 = 3;
/// Rule id: finite-element-style structural stress bound.
pub const R_STRUCTURAL: u16 = 4;
/// Rule id: melting point above ambient operating temperature.
pub const R_MELTING: u16 = 5;

/// Hard ceiling on acceptable runaway-exothermic power (W). With a macroscopic
/// part volume, dense/high-bond-order structures can exceed this and are rejected.
pub const RUNAWAY_THRESHOLD: f64 = 5.0e4;

/// Coefficient mapping (bond_order × part_mass) to peak exothermic power (W/kg).
const EXOTHERMIC_COEFF: f64 = 1.0e7;

fn fetch(m: &PhysicalManifest, k: PropertyKey) -> f64 {
    m.get(k).unwrap_or(0.0)
}

/// R1 — well-formedness: densities, masses, and conductivities must be positive
/// and finite.
pub fn check_sanity(m: &PhysicalManifest) -> Result<(), RejectionReason> {
    for (_, v) in m.iter() {
        if !v.is_finite() || v < 0.0 {
            return Err(RejectionReason::new(
                RejectionKind::Other,
                "non-finite/negative property",
            ));
        }
    }
    if fetch(m, PropertyKey::Density) <= 0.0 {
        return Err(RejectionReason::new(
            RejectionKind::Other,
            "non-positive density",
        ));
    }
    Ok(())
}

/// R2 — energy conservation: energy required to synthesize must not exceed the
/// available boundary energy budget.
pub fn check_thermo_energy(
    m: &PhysicalManifest,
    bc: &BoundaryConditions,
) -> Result<(), RejectionReason> {
    let mass = fetch(m, PropertyKey::Mass).max(0.0);
    let cp = fetch(m, PropertyKey::SpecificHeat).max(0.0);
    let melt = fetch(m, PropertyKey::MeltingPoint).max(0.0);
    let ambient = bc.get(PropertyKey::AmbientTemperature).unwrap_or(300.0);
    let latent = 1.0e6; // representative latent heat term (J/kg)
    let required = mass * (cp * (melt - ambient).max(0.0) + latent);
    let budget = bc.get(PropertyKey::EnergyBudget).unwrap_or(f64::INFINITY);
    if required > budget {
        return Err(RejectionReason::new(
            RejectionKind::Thermodynamic,
            "synthesis energy exceeds budget",
        ));
    }
    Ok(())
}

/// R3 — runaway exothermic bound: peak exothermic power must stay below the
/// safety threshold.
pub fn check_thermo_exothermic(
    g: &LatticeGraph,
    m: &PhysicalManifest,
    _bc: &BoundaryConditions,
) -> Result<(), RejectionReason> {
    let mass = fetch(m, PropertyKey::Mass).max(0.0);
    let rate = g.bond_order * mass * EXOTHERMIC_COEFF;
    if rate > RUNAWAY_THRESHOLD {
        return Err(RejectionReason::new(
            RejectionKind::Thermodynamic,
            "runaway exothermic rate",
        ));
    }
    Ok(())
}

/// R4 — structural (FEM-lite): the applied contact pressure (`MaxApplicableForce`
/// reinterpreted as Pa) must remain below the material's tensile strength with a
/// 1.5× safety margin. Size-independent, so it selects on material strength.
pub fn check_structural(
    _g: &LatticeGraph,
    m: &PhysicalManifest,
    bc: &BoundaryConditions,
) -> Result<(), RejectionReason> {
    let applied_pressure = bc.get(PropertyKey::MaxApplicableForce).unwrap_or(0.0);
    let strength = fetch(m, PropertyKey::TensileStrength);
    let margin = 1.5;
    if applied_pressure * margin > strength {
        return Err(RejectionReason::new(
            RejectionKind::Structural,
            "applied pressure exceeds tensile strength",
        ));
    }
    Ok(())
}

/// R5 — melting point must exceed ambient operating temperature by a margin.
pub fn check_melting(m: &PhysicalManifest, bc: &BoundaryConditions) -> Result<(), RejectionReason> {
    let melt = fetch(m, PropertyKey::MeltingPoint);
    let ambient = bc.get(PropertyKey::AmbientTemperature).unwrap_or(300.0);
    if melt < ambient * 1.1 {
        return Err(RejectionReason::new(
            RejectionKind::Thermodynamic,
            "melting point below ambient",
        ));
    }
    Ok(())
}

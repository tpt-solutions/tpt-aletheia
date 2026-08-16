//! Fabrication compiler: translates verified hypotheses into deterministic,
//! strictly-typed [`FabricationDirective`] streams (kinematic + chemical).

use tpt_aletheia_core::{Axis, Element, FabricationDirective, Hypothesis, MaterialId, PropertyKey};

use alloc::vec::Vec;

/// Map an element to a HAL feedstock material id.
pub fn element_material(e: Element) -> MaterialId {
    MaterialId::new(e.as_u8() as u16)
}

/// The compiler. Stateless; `compile` is pure given a hypothesis.
#[derive(Clone, Copy, Debug, Default)]
pub struct Compiler;

impl Compiler {
    pub fn new() -> Self {
        Compiler
    }

    /// Compile a verified hypothesis into a fabrication directive stream.
    pub fn compile(&self, h: &Hypothesis) -> Vec<FabricationDirective> {
        let mut dirs = Vec::new();
        // 1) Home the kinematic axes.
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            dirs.push(FabricationDirective::MoveKinematicAxis {
                axis,
                position_mm: 0.0,
                velocity: 10.0,
            });
        }
        // 2) Kinematic extrusion path over the lattice supercell. This deposits the
        //    *primary* (majority) material's share of the bulk mass as the scaffold.
        let layers = (h.topology.node_count().min(4000) as usize).max(8);
        let mass = h
            .expected_properties
            .get(PropertyKey::Mass)
            .unwrap_or(1e-3)
            .max(1e-6);
        // Total mass is conserved across the two fabrication phases: the kinematic
        // scaffold deposits the primary fraction and the chemical phase deposits the
        // remainder, so the combined extruded volume is exactly `mass * 1e6` µL.
        let (primary, primary_frac) = primary_element(&h.topology.composition);
        let extrude_per_layer = (mass * 1e6 * primary_frac / layers as f64).max(0.1); // µL
        for i in 0..layers {
            let x = (i % 20) as f64 * 5.0;
            let y = ((i / 20) % 20) as f64 * 5.0;
            dirs.push(FabricationDirective::MoveKinematicAxis {
                axis: Axis::X,
                position_mm: x,
                velocity: 20.0,
            });
            dirs.push(FabricationDirective::MoveKinematicAxis {
                axis: Axis::Y,
                position_mm: y,
                velocity: 20.0,
            });
            dirs.push(FabricationDirective::ExtrudeMaterial {
                material_id: element_material(primary),
                volume_ul: extrude_per_layer,
            });
        }
        // 3) Chemical synthesis mapping (fluidic pumping + thermal cycling). The
        //    primary element was already deposited by the kinematic scaffold, so the
        //    chemical phase only pumps the *remaining* constituents (see
        //    `compile_chemical`).
        dirs.extend(self.compile_chemical(h, primary));
        // 4) Terminate.
        dirs.push(FabricationDirective::Halt(halt_reason(
            "fabrication complete",
        )));
        dirs
    }

    /// Chemical synthesis: pump each *non-primary* elemental constituent (volume
    /// proportional to its fraction) and apply a thermal-curing cycle derived from
    /// the predicted melting point. The majority/primary element is deposited by the
    /// kinematic scaffold in `compile`, so it is excluded here to avoid double
    /// counting the bulk mass.
    pub fn compile_chemical(
        &self,
        h: &Hypothesis,
        primary: Element,
    ) -> Vec<FabricationDirective> {
        let mut dirs = Vec::new();
        let mass = h
            .expected_properties
            .get(PropertyKey::Mass)
            .unwrap_or(1e-3)
            .max(1e-6);
        for (e, frac) in h.topology.composition.iter() {
            if e == primary {
                continue; // already deposited by the kinematic scaffold
            }
            let vol = mass * 1e6 * frac; // µL
            dirs.push(FabricationDirective::ExtrudeMaterial {
                material_id: element_material(e),
                volume_ul: vol,
            });
        }
        let melt = h
            .expected_properties
            .get(PropertyKey::MeltingPoint)
            .unwrap_or(1000.0);
        // Curing cycle: ramp toward, but below, the melting point.
        dirs.push(FabricationDirective::ApplyThermalCycle {
            target_celsius: (melt - 50.0).max(20.0),
            duration_ms: 5000,
        });
        dirs
    }
}

/// Return the majority (highest-fraction) element of a composition and its
/// fractional mass share.
fn primary_element(comp: &tpt_aletheia_core::Composition) -> (Element, f64) {
    let mut best = (Element::Carbon, 0.0f64);
    for (e, f) in comp.iter() {
        if f > best.1 {
            best = (e, f);
        }
    }
    best
}

/// Build a bounded `Halt` reason payload.
pub(crate) fn halt_reason(s: &str) -> tpt_aletheia_core::String16 {
    tpt_aletheia_core::String16::from_str(s)
}

/// Convenience: compile and measure the directive stream length.
pub fn compile_len(h: &Hypothesis) -> usize {
    Compiler::new().compile(h).len()
}

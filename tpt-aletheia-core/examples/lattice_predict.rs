//! Example: predict the physical manifest of a candidate lattice.
//!
//! The rule-of-mixtures predictor in `tpt-aletheia-core` is the *theoretical*
//! baseline that `logos` verifies and `aisthesis` later reconciles against
//! measurement. Run with: `cargo run -p tpt-aletheia-core --example lattice_predict`

use tpt_aletheia_core::{Composition, Element, LatticeGraph, LatticeKind, PropertyKey};

fn main() {
    let mut c = Composition::new();
    c.set(Element::Carbon, 0.7);
    c.set(Element::Silicon, 0.3);

    let g = LatticeGraph {
        kind: LatticeKind::Hexagonal,
        composition: c,
        lattice_constant: 0.5,
        repetitions: (4, 4, 4),
        bond_order: 0.8,
    };

    let m = g.predict_manifest();
    println!("Predicted manifest for {g:?}:");
    for (k, v) in m.iter() {
        let unit = match k {
            PropertyKey::ThermalConductivity => "W/m/K",
            PropertyKey::Mass => "kg",
            PropertyKey::TensileStrength => "Pa",
            PropertyKey::MeltingPoint => "K",
            PropertyKey::ElectricalConductivity => "S/m",
            PropertyKey::Density => "kg/m^3",
            _ => "-",
        };
        println!("  {:<22} {:>12.4e} {}", k.label(), v, unit);
    }
}

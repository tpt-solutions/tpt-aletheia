//! Example: open a persistent substrate and replay learned corrections.
//!
//! The `SledStore` backend lets the knowledge substrate — including the learned
//! `aisthesis` correction axioms — survive across process restarts, so the loop
//! resumes with a more accurate model of reality instead of from scratch. Run with:
//! `cargo run -p tpt-aletheia-episteme --example persist -- <path>`
//!
//! Requires the `persistent` feature (enabled by default for `episteme`).

#![cfg(feature = "persistent")]

use tpt_aletheia_core::{Element, PropertyKey};
use tpt_aletheia_episteme::open_persistent;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "aletheia_store".to_string());

    let mut epi = open_persistent(&path).expect("open persistent substrate");
    println!("events before: {}", epi.len());

    epi.set_correction(Element::Carbon, PropertyKey::ThermalConductivity, 0.96)
        .expect("record correction");

    println!("events after:  {}", epi.len());
    println!(
        "correction(C, thermal_conductivity) = {}",
        epi.graph()
            .corrections
            .get(Element::Carbon, PropertyKey::ThermalConductivity)
    );
}

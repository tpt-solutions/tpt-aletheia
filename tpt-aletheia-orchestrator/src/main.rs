//! `tpt-aletheia` — the tpt-aletheia loop entry point.

use tpt_aletheia_orchestrator::run_loop;

fn main() {
    println!("=== tpt-aletheia :: bootstrapping the Aletheia Loop ===");
    match run_loop(12, 0xA1E7_1011) {
        Ok(report) => {
            println!("=== loop complete ===");
            println!("iterations:            {}", report.iterations);
            println!("hypotheses generated:  {}", report.hypotheses_generated);
            println!("proofs accepted:       {}", report.proven);
            println!("proofs rejected:       {}", report.rejected);
            println!("experiments run:       {}", report.experiments);
            println!("final epistemic delta: {:.6}", report.final_delta);
            println!(
                "converged:             {}",
                if report.converged { "yes" } else { "no" }
            );
        }
        Err(e) => {
            eprintln!("fatal: loop failed: {e}");
            std::process::exit(1);
        }
    }
}

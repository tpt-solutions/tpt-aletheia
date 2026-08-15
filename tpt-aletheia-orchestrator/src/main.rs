//! `tpt-aletheia` — the Aletheia Loop entry point.
//!
//! Exposes a small `clap` CLI so the loop is tunable without recompiling:
//! iterations, PRNG seed, the epistemic-error `epsilon`, and an optional
//! persistent substrate path (so learned corrections survive across runs).

use clap::Parser;
use tpt_aletheia_episteme::{in_memory, open_persistent, StoreError};
use tpt_aletheia_orchestrator::{run_loop_on, write_reports, RunReport};

#[derive(Parser, Debug)]
#[command(
    name = "tpt-aletheia",
    version,
    about = "Autonomous closed-loop epistemic engine for material synthesis and discovery"
)]
struct Cli {
    /// Number of closed-loop iterations to run.
    #[arg(short = 'n', long = "iterations", default_value_t = 12)]
    iterations: u32,

    /// PRNG seed for the hypothesis engine (reproducibility). Accepts decimal or
    /// `0x`-prefixed hex (e.g. `0xCAFE`).
    #[arg(short = 's', long = "seed", default_value = "0xA1E71011", value_parser = parse_seed)]
    seed: u64,

    /// Epistemic error threshold that triggers an axiom rewrite.
    #[arg(short = 'e', long = "epsilon", default_value_t = 0.01)]
    epsilon: f64,

    /// Persist the knowledge substrate (and learned corrections) to this sled path.
    #[arg(short = 'p', long = "persistent")]
    persistent: Option<String>,

    /// Write a machine-readable JSON run report to this path.
    #[arg(long = "report")]
    report: Option<String>,

    /// Write a CSV of fabricated experiments (discovered materials) to this path.
    #[arg(long = "csv")]
    csv: Option<String>,
}

/// Parse a `--seed` value, accepting either decimal or `0x`-prefixed hex.
fn parse_seed(s: &str) -> Result<u64, String> {
    let hex = s.trim_start_matches("0x").trim_start_matches("0X");
    u64::from_str_radix(hex, 16).map_err(|e| format!("invalid seed `{s}`: {e}"))
}

fn main() {
    let cli = Cli::parse();
    let report_path = cli.report.clone();
    let csv_path = cli.csv.clone();
    println!("=== tpt-aletheia :: bootstrapping the Aletheia Loop ===");
    match run_cli(cli) {
        Ok(report) => {
            print_report(&report);
            if let Err(e) = write_reports(&report, report_path.as_deref(), csv_path.as_deref()) {
                eprintln!("warning: failed to write report: {e}");
            }
        }
        Err(e) => {
            eprintln!("fatal: loop failed: {e}");
            std::process::exit(1);
        }
    }
}

fn run_cli(cli: Cli) -> Result<RunReport, StoreError> {
    match cli.persistent {
        Some(path) => {
            #[cfg(feature = "persistent")]
            {
                let epi = open_persistent(&path)?;
                run_loop_on(epi, cli.iterations, cli.seed, cli.epsilon)
            }
            #[cfg(not(feature = "persistent"))]
            {
                let _ = path;
                eprintln!("persistent backend not compiled in; falling back to in-memory");
                run_loop_on(in_memory()?, cli.iterations, cli.seed, cli.epsilon)
            }
        }
        None => run_loop_on(in_memory()?, cli.iterations, cli.seed, cli.epsilon),
    }
}

fn print_report(report: &RunReport) {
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

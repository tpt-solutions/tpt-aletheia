//! `tpt-aletheia` — the Aletheia Loop entry point.
//!
//! Exposes a small `clap` CLI so the loop is tunable without recompiling:
//! iterations, PRNG seed, the epistemic-error `epsilon`, and an optional
//! persistent substrate path (so learned corrections survive across runs).

#![forbid(unsafe_code)]

use clap::Parser;
use tpt_aletheia_aisthesis::Calibration;
use tpt_aletheia_episteme::{in_memory, open_persistent, StoreError};
use tpt_aletheia_orchestrator::{
    export_proof_trace, replay_report, run_loop_on, write_reports, RunReport,
};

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

    /// Verify candidates without fabricating or measuring (no physical action).
    #[arg(long = "dry-run")]
    dry_run: bool,

    /// Replay mode: reconstruct the audit log from a persisted substrate instead of
    /// running the loop (requires `--persistent` to have been used previously).
    #[arg(long = "replay")]
    replay: Option<String>,

    /// Export the proof trace (proof hashes + rule ids) for every proven
    /// structure to this path (JSON). Used with `--replay` or after a
    /// `--persistent` run for the auditability harness.
    #[arg(long = "trace-out")]
    trace_out: Option<String>,

    /// Load a real sensor calibration file (sim-to-real transfer) instead of the
    /// hardcoded development ground truth (see `Calibration::load`).
    #[arg(long = "calibration")]
    calibration: Option<String>,

    /// Render a live ASCII convergence dashboard (epistemic delta sparkline +
    /// accept/reject tallies) during the run instead of verbose per-iteration
    /// lines.
    #[arg(long = "dashboard")]
    dashboard: bool,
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
    let trace_path = cli.trace_out.clone();
    let calibration = load_calibration(cli.calibration.as_deref());
    println!("=== tpt-aletheia :: bootstrapping the Aletheia Loop ===");

    // Replay mode: rebuild the audit log from a persisted substrate's event stream.
    if let Some(path) = &cli.replay {
        match replay_store(path) {
            Ok(report) => {
                println!("=== replay complete ===");
                print_report(&report);
                if let Err(e) = write_reports(&report, report_path.as_deref(), csv_path.as_deref())
                {
                    eprintln!("warning: failed to write report: {e}");
                }
                write_trace(path, trace_path.as_deref());
            }
            Err(e) => {
                eprintln!("fatal: replay failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    match run_cli(cli, calibration) {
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

/// Load a real sensor calibration file, if `--calibration` was supplied.
fn load_calibration(path: Option<&str>) -> Option<Calibration> {
    match path {
        None => None,
        Some(p) => match Calibration::load(p) {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("fatal: calibration load failed: {e}");
                std::process::exit(1);
            }
        },
    }
}

/// Write the proof-trace export (auditability harness) for a persisted substrate.
fn write_trace(path: &str, trace_path: Option<&str>) {
    if let Some(out) = trace_path {
        #[cfg(feature = "persistent")]
        {
            match open_persistent(path) {
                Ok(epi) => {
                    if let Err(e) = std::fs::write(out, export_proof_trace(&epi)) {
                        eprintln!("warning: failed to write proof trace: {e}");
                    }
                }
                Err(e) => eprintln!("warning: could not reopen substrate for trace: {e}"),
            }
        }
        #[cfg(not(feature = "persistent"))]
        {
            let _ = (out, path);
            eprintln!("warning: persistent backend not compiled in; cannot export trace");
        }
    }
}

fn run_cli(cli: Cli, calibration: Option<Calibration>) -> Result<RunReport, StoreError> {
    match cli.persistent {
        Some(path) => {
            #[cfg(feature = "persistent")]
            {
                let epi = open_persistent(&path)?;
                let report = run_loop_on(
                    epi,
                    cli.iterations,
                    cli.seed,
                    cli.epsilon,
                    cli.dry_run,
                    calibration,
                    cli.dashboard,
                )?;
                write_trace(&path, cli.trace_out.as_deref());
                Ok(report)
            }
            #[cfg(not(feature = "persistent"))]
            {
                let _ = path;
                eprintln!("persistent backend not compiled in; falling back to in-memory");
                run_loop_on(
                    in_memory()?,
                    cli.iterations,
                    cli.seed,
                    cli.epsilon,
                    cli.dry_run,
                    calibration,
                    cli.dashboard,
                )
            }
        }
        None => run_loop_on(
            in_memory()?,
            cli.iterations,
            cli.seed,
            cli.epsilon,
            cli.dry_run,
            calibration,
            cli.dashboard,
        ),
    }
}

/// Reconstruct a run report from a persisted substrate's event log (audit/replay).
fn replay_store(path: &str) -> Result<RunReport, StoreError> {
    #[cfg(feature = "persistent")]
    {
        let epi = open_persistent(path)?;
        Ok(replay_report(&epi))
    }
    #[cfg(not(feature = "persistent"))]
    {
        let _ = path;
        Err(StoreError::Backend("persistent backend not compiled in"))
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

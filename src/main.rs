//! rust-stats-generator — Rust static analysis CLI tool.
//!
//! A complete port of go-stats-generator adapted for Rust source code.
//! Generates comprehensive statistical reports on code structure, complexity,
//! and patterns.

use clap::{Parser, Subcommand};

mod cli;
mod analyzer;
mod metrics;
mod scanner;
mod reporter;
mod config;
mod storage;

use cli::{
    analyze::{AnalyzeArgs, run_analyze},
    baseline::{BaselineArgs, run_baseline},
    diff::{DiffArgs, run_diff},
    trend::{TrendArgs, run_trend},
};

/// Rust static analysis tool — generates comprehensive code metrics reports.
#[derive(Parser)]
#[command(
    name = "rust-stats-generator",
    version = env!("CARGO_PKG_VERSION"),
    about = "Rust static analysis CLI: code metrics, complexity, patterns, and trends",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// Top-level CLI commands.
#[derive(Subcommand)]
enum Commands {
    /// Analyze a Rust codebase and generate a report.
    Analyze(AnalyzeArgs),
    /// Manage analysis baselines.
    Baseline(BaselineArgs),
    /// Compare two report snapshots.
    Diff(DiffArgs),
    /// Analyze historical trends.
    Trend(TrendArgs),
}

fn main() {
    let cli = Cli::parse();

    let result = match &cli.command {
        Commands::Analyze(args) => run_analyze(args).map(|_| ()),
        Commands::Baseline(args) => run_baseline(args),
        Commands::Diff(args) => run_diff(args),
        Commands::Trend(args) => run_trend(args),
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

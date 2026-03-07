use clap::Args;
use std::path::PathBuf;
use crate::metrics::{Report, DiffResult};
use colored::Colorize;

/// Arguments for the `diff` subcommand.
#[derive(Args, Debug)]
pub struct DiffArgs {
    /// Path to the baseline JSON file.
    pub baseline: PathBuf,
    /// Path to the current JSON file.
    pub current: PathBuf,
    /// Output format: console or json.
    #[arg(long, default_value = "console")]
    pub format: String,
}

/// Run the diff command.
pub fn run_diff(args: &DiffArgs) -> Result<(), Box<dyn std::error::Error>> {
    let baseline_json = std::fs::read_to_string(&args.baseline)?;
    let current_json = std::fs::read_to_string(&args.current)?;

    let baseline: Report = serde_json::from_str(&baseline_json)?;
    let current: Report = serde_json::from_str(&current_json)?;

    let baseline_id = args.baseline.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("baseline")
        .to_string();
    let current_id = args.current.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("current")
        .to_string();

    let diff = DiffResult::compare(&baseline, &current, &baseline_id, &current_id);

    match args.format.as_str() {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&diff)?);
        }
        _ => print_diff_console(&diff),
    }

    Ok(())
}

/// Print a diff result to the console.
fn print_diff_console(diff: &DiffResult) {
    println!();
    println!("{}", "═══════════════════════════════════════".cyan());
    println!("{}", "  Diff Analysis".cyan().bold());
    println!("{}", "═══════════════════════════════════════".cyan());
    println!("  Baseline:  {}", diff.baseline_id.yellow());
    println!("  Current:   {}", diff.current_id.yellow());
    println!();

    if !diff.regressions.is_empty() {
        println!("{}", format!("▼ Regressions ({})", diff.regressions.len()).red().bold());
        for change in &diff.regressions {
            println!("  {} [{}]: {:.3} → {:.3} ({:+.1}%)",
                change.metric.red(),
                change.category.dimmed(),
                change.baseline_value,
                change.current_value,
                change.pct_change
            );
        }
        println!();
    }

    if !diff.improvements.is_empty() {
        println!("{}", format!("▲ Improvements ({})", diff.improvements.len()).green().bold());
        for change in &diff.improvements {
            println!("  {} [{}]: {:.3} → {:.3} ({:+.1}%)",
                change.metric.green(),
                change.category.dimmed(),
                change.baseline_value,
                change.current_value,
                change.pct_change
            );
        }
        println!();
    }

    let health_color = if diff.health_delta > 0.0 {
        format!("{:+.0}", diff.health_delta).green()
    } else if diff.health_delta < 0.0 {
        format!("{:+.0}", diff.health_delta).red()
    } else {
        "0".normal()
    };
    println!("  Health delta: {}", health_color);
    println!();
}

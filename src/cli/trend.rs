use clap::{Args, Subcommand};
use std::path::PathBuf;
use crate::storage::{Storage, default_db_path};
use crate::analyzer::statistics::{compute_trend, forecast, detect_regressions};
use crate::metrics::trend_stats::TrendStatistics;
use colored::Colorize;
use chrono::Utc;

/// Arguments for the `trend` subcommand.
#[derive(Args, Debug)]
pub struct TrendArgs {
    #[command(subcommand)]
    pub command: TrendCommand,
}

/// Trend sub-subcommands.
#[derive(Subcommand, Debug)]
pub enum TrendCommand {
    /// Analyze metric trends.
    Analyze(TrendAnalyzeArgs),
    /// Forecast future metric values.
    Forecast(TrendForecastArgs),
    /// Detect metric regressions.
    Regressions(TrendRegressionsArgs),
}

/// Arguments for `trend analyze`.
#[derive(Args, Debug)]
pub struct TrendAnalyzeArgs {
    /// Number of most recent days to analyze.
    #[arg(long, default_value = "30")]
    pub days: u32,
    /// Database file path.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// Arguments for `trend forecast`.
#[derive(Args, Debug)]
pub struct TrendForecastArgs {
    /// Days ahead to forecast.
    #[arg(long, default_value = "30")]
    pub days: u32,
    /// Database file path.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// Arguments for `trend regressions`.
#[derive(Args, Debug)]
pub struct TrendRegressionsArgs {
    /// Slope threshold for regression detection.
    #[arg(long, default_value = "0.1")]
    pub threshold: f64,
    /// Database file path.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// Run the trend command.
pub fn run_trend(args: &TrendArgs) -> Result<(), Box<dyn std::error::Error>> {
    match &args.command {
        TrendCommand::Analyze(a) => run_trend_analyze(a),
        TrendCommand::Forecast(a) => run_trend_forecast(a),
        TrendCommand::Regressions(a) => run_trend_regressions(a),
    }
}

/// Analyze trends over the stored snapshots.
fn run_trend_analyze(args: &TrendAnalyzeArgs) -> Result<(), Box<dyn std::error::Error>> {
    let stats = load_trend_stats(args.db.clone(), Some(args.days))?;

    if stats.is_empty() {
        println!("Not enough data for trend analysis (need >= 2 snapshots).");
        return Ok(());
    }

    println!("{}", "═══════════════════════════════════════".cyan());
    println!("{}", "  Trend Analysis".cyan().bold());
    println!("{}", "═══════════════════════════════════════".cyan());

    for s in &stats {
        let dir_colored = match s.direction.as_str() {
            "increasing" => s.direction.red(),
            "decreasing" => s.direction.green(),
            _ => s.direction.normal(),
        };
        println!(
            "  {:30} mean={:.3}  slope={:+.4}  r²={:.3}  p={:.3}  {}",
            s.metric, s.mean, s.slope, s.r_squared, s.p_value, dir_colored
        );
    }
    println!("  (analyzed {} snapshots)", stats[0].n);
    Ok(())
}

/// Forecast future metric values.
fn run_trend_forecast(args: &TrendForecastArgs) -> Result<(), Box<dyn std::error::Error>> {
    let stats = load_trend_stats(args.db.clone(), None)?;

    if stats.is_empty() {
        println!("Not enough data for forecasting.");
        return Ok(());
    }

    println!("{}", "═══════════════════════════════════════".cyan());
    println!("{}", format!("  Forecast (+{} days)", args.days).cyan().bold());
    println!("{}", "═══════════════════════════════════════".cyan());

    for s in &stats {
        let f = forecast(s, args.days, None);
        println!(
            "  {:30} forecast={:.3}  95% CI [{:.3}, {:.3}]",
            s.metric, f.forecast_value, f.ci_lower, f.ci_upper
        );
    }
    Ok(())
}

/// Detect metric regressions.
fn run_trend_regressions(args: &TrendRegressionsArgs) -> Result<(), Box<dyn std::error::Error>> {
    let stats = load_trend_stats(args.db.clone(), None)?;

    let regressions = detect_regressions(&stats, args.threshold);
    if regressions.is_empty() {
        println!("{}", "No significant regressions detected.".green());
        return Ok(());
    }

    println!("{}", format!("⚠ {} regression(s) detected:", regressions.len()).red().bold());
    for r in &regressions {
        println!("  {}", r.description.yellow());
    }
    Ok(())
}

/// Load trend statistics from the database, optionally filtering to the last `days` days.
fn load_trend_stats(
    db: Option<PathBuf>,
    days_window: Option<u32>,
) -> Result<Vec<TrendStatistics>, Box<dyn std::error::Error>> {
    let db_path = db.unwrap_or_else(default_db_path);
    if !db_path.exists() {
        return Ok(Vec::new());
    }
    let storage = Storage::open(&db_path)?;
    let mut data = storage.load_trend_data()?;

    // Filter by time window if requested
    if let Some(days) = days_window {
        let cutoff = chrono::Utc::now().timestamp() as f64 / 86400.0 - days as f64;
        data.retain(|(ts, _)| *ts >= cutoff);
    }

    if data.len() < 2 {
        return Ok(Vec::new());
    }

    type Extractor = Box<dyn Fn(&crate::metrics::Report) -> f64>;
    let metrics: Vec<(&str, Extractor)> = vec![
        ("avg_complexity", Box::new(|r| r.function_summary.avg_complexity)),
        ("doc_coverage", Box::new(|r| r.documentation.coverage_ratio)),
        ("duplication_ratio", Box::new(|r| r.duplication.duplication_ratio)),
        ("naming_violation_rate", Box::new(|r| r.naming.violation_rate)),
    ];

    // Use real timestamps (epoch days) as x-values, oldest→newest
    let stats: Vec<TrendStatistics> = metrics.iter()
        .map(|(name, extractor)| {
            let points: Vec<(f64, f64)> = data.iter()
                .map(|(ts, r)| (*ts, extractor(r)))
                .collect();
            compute_trend(name, &points)
        })
        .collect();

    Ok(stats)
}

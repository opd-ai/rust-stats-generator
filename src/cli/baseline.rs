use clap::{Args, Subcommand};
use std::path::PathBuf;
use crate::storage::{Storage, default_db_path};
use crate::cli::analyze::{AnalyzeArgs, run_analyze};

/// Arguments for the `baseline` subcommand.
#[derive(Args, Debug)]
pub struct BaselineArgs {
    #[command(subcommand)]
    pub command: BaselineCommand,
}

/// Baseline sub-subcommands.
#[derive(Subcommand, Debug)]
pub enum BaselineCommand {
    /// Create a new baseline snapshot.
    Create(BaselineCreateArgs),
    /// List all stored baselines.
    List,
    /// Show details of a specific baseline.
    Show(BaselineShowArgs),
}

/// Arguments for `baseline create`.
#[derive(Args, Debug)]
pub struct BaselineCreateArgs {
    /// Root path to analyze.
    pub path: PathBuf,
    /// Unique identifier for this baseline.
    #[arg(long)]
    pub id: String,
    /// Human-readable label.
    #[arg(long, default_value = "")]
    pub label: String,
    /// Database file path.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// Arguments for `baseline show`.
#[derive(Args, Debug)]
pub struct BaselineShowArgs {
    /// Baseline ID to show.
    pub id: String,
    /// Database file path.
    #[arg(long)]
    pub db: Option<PathBuf>,
}

/// Run the baseline command.
pub fn run_baseline(args: &BaselineArgs) -> Result<(), Box<dyn std::error::Error>> {
    match &args.command {
        BaselineCommand::Create(a) => run_baseline_create(a),
        BaselineCommand::List => run_baseline_list(None),
        BaselineCommand::Show(a) => run_baseline_show(a),
    }
}

/// Create a new baseline snapshot.
fn run_baseline_create(args: &BaselineCreateArgs) -> Result<(), Box<dyn std::error::Error>> {
    let analyze_args = AnalyzeArgs {
        path: args.path.clone(),
        format: "console".to_string(),
        output: None,
        skip_tests: false,
        max_complexity: 10,
        max_function_length: 30,
        min_doc_coverage: 0.6,
        enforce_thresholds: false,
        config: None,
    };

    println!("Analyzing {} ...", args.path.display());
    let report = run_analyze(&analyze_args)?;

    let db_path = args.db.clone().unwrap_or_else(default_db_path);
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let storage = Storage::open(&db_path)?;

    let label = if args.label.is_empty() { &args.id } else { &args.label };
    storage.save_snapshot(&args.id, label, &report)?;

    println!("Baseline '{}' saved to {}", args.id, db_path.display());
    Ok(())
}

/// List all baselines.
fn run_baseline_list(db: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = db.unwrap_or_else(default_db_path);
    if !db_path.exists() {
        println!("No baselines found (database does not exist).");
        return Ok(());
    }
    let storage = Storage::open(&db_path)?;
    let snapshots = storage.list_snapshots()?;

    if snapshots.is_empty() {
        println!("No baselines stored.");
        return Ok(());
    }

    println!("{:<20} {:<30} {}", "ID", "Label", "Created At");
    println!("{}", "-".repeat(70));
    for snap in &snapshots {
        println!("{:<20} {:<30} {}", snap.id, snap.label, snap.created_at);
    }
    Ok(())
}

/// Show a specific baseline.
fn run_baseline_show(args: &BaselineShowArgs) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = args.db.clone().unwrap_or_else(default_db_path);
    let storage = Storage::open(&db_path)?;
    match storage.load_snapshot(&args.id)? {
        Some(snap) => {
            println!("ID:         {}", snap.id);
            println!("Label:      {}", snap.label);
            println!("Created At: {}", snap.created_at);
            println!("Report JSON (first 500 chars):");
            let preview = &snap.report_json[..snap.report_json.len().min(500)];
            println!("{}", preview);
        }
        None => {
            eprintln!("Baseline '{}' not found.", args.id);
            std::process::exit(1);
        }
    }
    Ok(())
}

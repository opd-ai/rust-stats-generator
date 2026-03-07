use clap::Args;
use std::path::{Path, PathBuf};
use rayon::prelude::*;
use syn::visit::Visit;

use crate::config::Config;
use crate::metrics::*;
use crate::scanner::{DiscoverOptions, discover_rust_files, read_source};
use crate::analyzer::function::*;
use crate::analyzer::structs::*;
use crate::analyzer::traits::TraitVisitor;
use crate::analyzer::package::*;
use crate::analyzer::pattern::*;
use crate::analyzer::naming::*;
use crate::analyzer::duplication::detect_duplication;
use crate::analyzer::documentation::*;
use crate::analyzer::organization::analyze_organization;
use crate::analyzer::burden::analyze_burden;
use crate::analyzer::complexity::compute_complexity_summary;
use crate::analyzer::concurrency::*;
use crate::reporter;

/// Arguments for the `analyze` subcommand.
#[derive(Args, Debug)]
pub struct AnalyzeArgs {
    /// Root path to analyze.
    pub path: PathBuf,
    /// Output format: console, json, html.
    #[arg(long, default_value = "console")]
    pub format: String,
    /// Output file (default: stdout).
    #[arg(long)]
    pub output: Option<PathBuf>,
    /// Skip test files and modules.
    #[arg(long)]
    pub skip_tests: bool,
    /// Maximum cyclomatic complexity threshold.
    #[arg(long, default_value = "10")]
    pub max_complexity: u32,
    /// Maximum function length in lines.
    #[arg(long, default_value = "30")]
    pub max_function_length: usize,
    /// Minimum documentation coverage (0.0–1.0).
    #[arg(long, default_value = "0.6")]
    pub min_doc_coverage: f64,
    /// Exit with code 1 if any threshold is violated.
    #[arg(long)]
    pub enforce_thresholds: bool,
    /// Config file path.
    #[arg(long)]
    pub config: Option<PathBuf>,
}

/// Run the analyze command and return a report.
pub fn run_analyze(args: &AnalyzeArgs) -> Result<Report, Box<dyn std::error::Error>> {
    let config = load_config(args);
    let discover_opts = DiscoverOptions {
        skip_tests: config.skip_tests,
        ..Default::default()
    };

    let files = discover_rust_files(&args.path, &discover_opts);
    if files.is_empty() {
        eprintln!("No Rust source files found in {}", args.path.display());
        return Ok(Report::new(args.path.to_string_lossy().to_string()));
    }

    let root = args.path.to_string_lossy().to_string();
    let sources = collect_sources(&files, &args.path);

    let report = build_report(root, &sources, &config)?;
    output_report(&report, args)?;

    if config.enforce_thresholds {
        check_thresholds(&report, &config)?;
    }

    Ok(report)
}

/// Load config from file or build from args.
fn load_config(args: &AnalyzeArgs) -> Config {
    let mut config = if let Some(cfg_path) = &args.config {
        Config::load(cfg_path)
    } else {
        Config::load(Path::new("rust-stats-generator.toml"))
    };

    config.skip_tests = args.skip_tests;
    config.max_complexity = args.max_complexity;
    config.max_function_length = args.max_function_length;
    config.min_doc_coverage = args.min_doc_coverage;
    config.enforce_thresholds = args.enforce_thresholds;
    config.output_format = args.format.clone();
    config
}

/// Collect (relative_path, source) pairs from file list.
fn collect_sources(files: &[PathBuf], root: &Path) -> Vec<(String, String)> {
    files.iter()
        .filter_map(|f| {
            let src = read_source(f);
            if src.is_empty() { return None; }
            let rel = f.strip_prefix(root)
                .unwrap_or(f)
                .to_string_lossy()
                .to_string();
            Some((rel, src))
        })
        .collect()
}

/// Build the full report from sources.
fn build_report(
    root: String,
    sources: &[(String, String)],
    config: &Config,
) -> Result<Report, Box<dyn std::error::Error>> {
    let mut report = Report::new(root);
    report.file_count = sources.len();
    report.total_lines = sources.iter().map(|(_, s)| s.lines().count()).sum();

    // Parse all files and collect per-file data in parallel
    let file_data: Vec<FileAnalysis> = sources.par_iter()
        .filter_map(|(path, src)| parse_file(path, src))
        .collect();

    // Aggregate all functions
    let all_functions: Vec<FunctionMetrics> = file_data.iter()
        .flat_map(|fd| fd.functions.iter().cloned())
        .collect();

    let all_structs: Vec<StructMetrics> = file_data.iter()
        .flat_map(|fd| fd.structs.iter().cloned())
        .collect();

    let all_traits: Vec<TraitMetrics> = file_data.iter()
        .flat_map(|fd| fd.traits.iter().cloned())
        .collect();

    report.function_summary = compute_complexity_summary(
        &all_functions, config.max_complexity, config.max_function_length
    );
    report.functions = all_functions;
    report.structs = all_structs;
    report.traits = all_traits;

    // Module dependencies
    let pkg_visitors: Vec<PackageVisitor> = file_data.iter()
        .map(|fd| fd.package.clone())
        .collect();
    report.module_deps = aggregate_module_deps(&pkg_visitors);

    // Documentation
    let doc_visitors: Vec<DocumentationVisitor> = file_data.iter()
        .map(|fd| fd.documentation.clone())
        .collect();
    report.documentation = aggregate_documentation(&doc_visitors, sources);

    // Naming
    let naming_visitors: Vec<NamingVisitor> = file_data.iter()
        .map(|fd| fd.naming.clone())
        .collect();
    report.naming = aggregate_naming(&naming_visitors);

    // Concurrency
    let conc_visitors: Vec<ConcurrencyVisitor> = file_data.iter()
        .map(|fd| fd.concurrency.clone())
        .collect();
    report.concurrency = aggregate_concurrency(&conc_visitors);

    // Patterns
    let pattern_visitors: Vec<PatternVisitor> = file_data.iter()
        .map(|fd| fd.patterns.clone())
        .collect();
    report.patterns = aggregate_patterns(&pattern_visitors);

    // Burden (text-level)
    report.burden = analyze_burden(sources);

    // Build file metrics
    let file_metrics: Vec<FileMetrics> = file_data.iter()
        .map(|fd| fd.file_metrics.clone())
        .collect();

    // Organization
    report.organization = analyze_organization(&file_metrics, config.max_file_lines);
    report.files = file_metrics;

    // Duplication (can be slow - run on filtered source)
    let dup_sources: Vec<(String, String)> = sources.iter()
        .map(|(p, s)| (p.clone(), s.clone()))
        .collect();
    report.duplication = detect_duplication(&dup_sources);

    Ok(report)
}

/// Per-file analysis result.
struct FileAnalysis {
    functions: Vec<FunctionMetrics>,
    structs: Vec<StructMetrics>,
    traits: Vec<TraitMetrics>,
    package: PackageVisitor,
    documentation: DocumentationVisitor,
    naming: NamingVisitor,
    concurrency: ConcurrencyVisitor,
    patterns: PatternVisitor,
    file_metrics: FileMetrics,
}

/// Parse a single file and produce a FileAnalysis.
fn parse_file(path: &str, source: &str) -> Option<FileAnalysis> {
    let syntax = match syn::parse_file(source) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to parse Rust source file '{}': {}", path, e);
            return None;
        }
    };

    let mut fn_visitor = FunctionVisitor::new(path.to_string());
    fn_visitor.visit_file(&syntax);

    let mut struct_visitor = StructVisitor::new(path.to_string());
    struct_visitor.visit_file(&syntax);
    merge_impl_data(
        &mut struct_visitor.structs,
        &struct_visitor.impl_methods.clone(),
        &struct_visitor.impl_counts.clone(),
    );

    let mut trait_visitor = TraitVisitor::new(path.to_string());
    trait_visitor.visit_file(&syntax);

    let mut pkg_visitor = PackageVisitor::new(path.to_string());
    pkg_visitor.visit_file(&syntax);

    let mut doc_visitor = DocumentationVisitor::default();
    doc_visitor.visit_file(&syntax);

    let mut naming_visitor = NamingVisitor::default();
    naming_visitor.visit_file(&syntax);

    let mut conc_visitor = ConcurrencyVisitor::default();
    conc_visitor.visit_file(&syntax);

    let mut pattern_visitor = PatternVisitor::new(path.to_string());
    pattern_visitor.visit_file(&syntax);

    let (total_lines, code_lines, comment_lines, blank_lines) = count_file_lines(source);
    let has_module_doc = source.lines().take(10)
        .any(|l| l.trim().starts_with("//!") || l.trim().starts_with("/*!"));

    let fn_count = fn_visitor.functions.len();
    let avg_complexity = if fn_count > 0 {
        fn_visitor.functions.iter()
            .map(|f| f.cyclomatic_complexity as f64)
            .sum::<f64>() / fn_count as f64
    } else {
        0.0
    };

    let file_metrics = FileMetrics {
        path: path.to_string(),
        total_lines,
        code_lines,
        comment_lines,
        blank_lines,
        function_count: fn_count,
        type_count: struct_visitor.structs.len(),
        trait_count: trait_visitor.traits.len(),
        use_count: pkg_visitor.imports.len(),
        has_module_doc,
        avg_complexity,
    };

    Some(FileAnalysis {
        functions: fn_visitor.functions,
        structs: struct_visitor.structs,
        traits: trait_visitor.traits,
        package: pkg_visitor,
        documentation: doc_visitor,
        naming: naming_visitor,
        concurrency: conc_visitor,
        patterns: pattern_visitor,
        file_metrics,
    })
}

/// Output the report in the requested format.
fn output_report(
    report: &Report,
    args: &AnalyzeArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    match args.format.as_str() {
        "json" => {
            let json = reporter::report_to_json(report)?;
            if let Some(out) = &args.output {
                std::fs::write(out, &json)?;
                eprintln!("Report written to {}", out.display());
            } else {
                println!("{}", json);
            }
        }
        "html" => {
            let mut buf = Vec::new();
            reporter::write_html_report(report, &mut buf)?;
            if let Some(out) = &args.output {
                std::fs::write(out, &buf)?;
                eprintln!("Report written to {}", out.display());
            } else {
                println!("{}", String::from_utf8_lossy(&buf));
            }
        }
        _ => {
            reporter::print_report(report);
        }
    }
    Ok(())
}

/// Check thresholds and return error if violated.
fn check_thresholds(
    report: &Report,
    config: &Config,
) -> Result<(), Box<dyn std::error::Error>> {
    let violations = config.check_violations(report);
    if !violations.is_empty() {
        for v in &violations {
            eprintln!("THRESHOLD VIOLATION: {}", v);
        }
        std::process::exit(1);
    }
    Ok(())
}

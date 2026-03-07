use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use super::types::*;

/// Top-level analysis report containing all metrics for a codebase.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Report {
    /// Timestamp when the report was generated.
    pub generated_at: Option<DateTime<Utc>>,
    /// Root path that was analyzed.
    pub root_path: String,
    /// Total number of Rust source files analyzed.
    pub file_count: usize,
    /// Total lines of code across all files.
    pub total_lines: usize,
    /// Summary statistics for functions.
    pub function_summary: FunctionSummary,
    /// Per-function metrics.
    pub functions: Vec<FunctionMetrics>,
    /// Per-struct metrics.
    pub structs: Vec<StructMetrics>,
    /// Per-trait metrics.
    pub traits: Vec<TraitMetrics>,
    /// Module dependency metrics.
    pub module_deps: ModuleDepsMetrics,
    /// Documentation coverage metrics.
    pub documentation: DocumentationMetrics,
    /// Naming convention metrics.
    pub naming: NamingMetrics,
    /// Concurrency pattern metrics.
    pub concurrency: ConcurrencyMetrics,
    /// Design pattern metrics.
    pub patterns: PatternMetrics,
    /// Code duplication metrics.
    pub duplication: DuplicationMetrics,
    /// Code organization metrics.
    pub organization: OrganizationMetrics,
    /// Maintenance burden metrics.
    pub burden: BurdenMetrics,
    /// Per-file metrics.
    pub files: Vec<FileMetrics>,
}

impl Report {
    /// Create a new report for the given root path.
    pub fn new(root_path: String) -> Self {
        Self {
            generated_at: Some(Utc::now()),
            root_path,
            ..Default::default()
        }
    }
}

/// Summary statistics aggregated across all functions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunctionSummary {
    /// Total number of functions/methods.
    pub total_functions: usize,
    /// Average cyclomatic complexity.
    pub avg_complexity: f64,
    /// Maximum cyclomatic complexity found.
    pub max_complexity: u32,
    /// Name of the most complex function.
    pub most_complex_function: String,
    /// Average function line count.
    pub avg_lines: f64,
    /// Average parameter count.
    pub avg_params: f64,
    /// Number of async functions.
    pub async_count: usize,
    /// Number of generic functions.
    pub generic_count: usize,
    /// Number of public functions.
    pub public_count: usize,
    /// Number of functions exceeding complexity threshold.
    pub high_complexity_count: usize,
    /// Number of functions exceeding line length threshold.
    pub long_function_count: usize,
}

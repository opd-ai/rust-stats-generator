use serde::{Deserialize, Serialize};
use std::path::Path;

/// Configuration for the analyzer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Whether to skip test files and modules.
    pub skip_tests: bool,
    /// Maximum cyclomatic complexity threshold.
    pub max_complexity: u32,
    /// Maximum function length threshold in lines.
    pub max_function_length: usize,
    /// Minimum documentation coverage ratio (0.0 to 1.0).
    pub min_doc_coverage: f64,
    /// Maximum file line count.
    pub max_file_lines: usize,
    /// Maximum parameters per function.
    pub max_params: usize,
    /// Maximum nesting depth.
    pub max_nesting_depth: usize,
    /// Whether to enforce thresholds (exit code 1 on violations).
    pub enforce_thresholds: bool,
    /// Output format: "console", "json", or "html".
    pub output_format: String,
    /// Output file path (empty = stdout).
    pub output_file: String,
    /// Paths to exclude (glob patterns).
    pub exclude_patterns: Vec<String>,
    /// Minimum duplication similarity (0.0 to 1.0) for Type 3 clones.
    pub min_similarity: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            skip_tests: false,
            max_complexity: 10,
            max_function_length: 30,
            min_doc_coverage: 0.6,
            max_file_lines: 500,
            max_params: 5,
            max_nesting_depth: 4,
            enforce_thresholds: false,
            output_format: "console".to_string(),
            output_file: String::new(),
            exclude_patterns: vec!["target/**".to_string()],
            min_similarity: 0.8,
        }
    }
}

impl Config {
    /// Load config from a TOML file, or return defaults.
    pub fn load(path: &Path) -> Self {
        if !path.exists() {
            return Self::default();
        }
        let content = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => return Self::default(),
        };
        toml::from_str(&content).unwrap_or_default()
    }

    /// Check whether any thresholds are violated and return violation messages.
    pub fn check_violations(&self, report: &crate::metrics::Report) -> Vec<String> {
        let mut violations = Vec::new();

        if report.function_summary.max_complexity > self.max_complexity {
            violations.push(format!(
                "Max complexity {} exceeds threshold {}",
                report.function_summary.max_complexity, self.max_complexity
            ));
        }

        if report.documentation.coverage_ratio < self.min_doc_coverage {
            violations.push(format!(
                "Doc coverage {:.1}% below minimum {:.1}%",
                report.documentation.coverage_ratio * 100.0,
                self.min_doc_coverage * 100.0
            ));
        }

        if report.organization.files_over_limit > 0 {
            violations.push(format!(
                "{} files exceed {} lines",
                report.organization.files_over_limit, self.max_file_lines
            ));
        }

        violations
    }
}

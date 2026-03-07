use serde::{Deserialize, Serialize};
use super::report::Report;

/// The result of comparing two snapshots.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiffResult {
    /// Name/ID of the baseline snapshot.
    pub baseline_id: String,
    /// Name/ID of the current snapshot.
    pub current_id: String,
    /// Regressions found (metrics that worsened).
    pub regressions: Vec<MetricChange>,
    /// Improvements found (metrics that improved).
    pub improvements: Vec<MetricChange>,
    /// Neutral changes (minor differences within threshold).
    pub neutral: Vec<MetricChange>,
    /// Summary counts.
    pub regression_count: usize,
    /// Improvement count.
    pub improvement_count: usize,
    /// Overall health score change.
    pub health_delta: f64,
}

/// A single metric change between two snapshots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricChange {
    /// Metric name.
    pub metric: String,
    /// Category (complexity, documentation, etc.).
    pub category: String,
    /// Baseline value.
    pub baseline_value: f64,
    /// Current value.
    pub current_value: f64,
    /// Absolute change.
    pub delta: f64,
    /// Percentage change.
    pub pct_change: f64,
    /// Whether this is a regression (true) or improvement (false).
    pub is_regression: bool,
}

impl DiffResult {
    /// Compare two reports and produce a diff.
    pub fn compare(baseline: &Report, current: &Report, baseline_id: &str, current_id: &str) -> Self {
        let mut result = Self {
            baseline_id: baseline_id.to_string(),
            current_id: current_id.to_string(),
            ..Default::default()
        };

        compare_metric(&mut result, "avg_complexity",
            "complexity",
            baseline.function_summary.avg_complexity,
            current.function_summary.avg_complexity, true);

        compare_metric(&mut result, "doc_coverage",
            "documentation",
            baseline.documentation.coverage_ratio,
            current.documentation.coverage_ratio, false);

        compare_metric(&mut result, "duplication_ratio",
            "duplication",
            baseline.duplication.duplication_ratio,
            current.duplication.duplication_ratio, true);

        compare_metric(&mut result, "naming_violation_rate",
            "naming",
            baseline.naming.violation_rate,
            current.naming.violation_rate, true);

        compare_metric(&mut result, "magic_numbers",
            "burden",
            baseline.burden.magic_numbers as f64,
            current.burden.magic_numbers as f64, true);

        compare_metric(&mut result, "unwrap_count",
            "burden",
            baseline.burden.unwrap_count as f64,
            current.burden.unwrap_count as f64, true);

        result.regression_count = result.regressions.len();
        result.improvement_count = result.improvements.len();

        let health = result.improvements.len() as f64 - result.regressions.len() as f64;
        result.health_delta = health;

        result
    }
}

/// Compare a single metric and add it to the diff result.
fn compare_metric(
    result: &mut DiffResult,
    name: &str,
    category: &str,
    baseline_val: f64,
    current_val: f64,
    higher_is_worse: bool,
) {
    let delta = current_val - baseline_val;
    let pct = if baseline_val.abs() > f64::EPSILON {
        (delta / baseline_val) * 100.0
    } else {
        0.0
    };

    let is_regression = if higher_is_worse { delta > 0.0 } else { delta < 0.0 };

    let change = MetricChange {
        metric: name.to_string(),
        category: category.to_string(),
        baseline_value: baseline_val,
        current_value: current_val,
        delta,
        pct_change: pct,
        is_regression,
    };

    let threshold = 0.001;
    if delta.abs() < threshold {
        result.neutral.push(change);
    } else if is_regression {
        result.regressions.push(change);
    } else {
        result.improvements.push(change);
    }
}

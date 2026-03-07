use crate::metrics::trend_stats::{TrendStatistics, ForecastResult, TrendRegression};

/// Compute trend statistics for a named metric over time series data.
pub fn compute_trend(metric: &str, points: &[(f64, f64)]) -> TrendStatistics {
    TrendStatistics::compute(metric, points)
}

/// Forecast a metric value `days_ahead` days into the future.
pub fn forecast(stats: &TrendStatistics, days_ahead: u32, threshold: Option<f64>) -> ForecastResult {
    let x = stats.n as f64 + days_ahead as f64;
    let forecast_value = stats.slope * x + stats.intercept;

    // 95% confidence interval using standard error approximation
    let ci_margin = 1.96 * stats.std_dev * (1.0 + 1.0 / stats.n as f64).sqrt();

    let exceeds = threshold.map_or(false, |t| forecast_value > t);

    ForecastResult {
        metric: stats.metric.clone(),
        days_ahead,
        forecast_value,
        ci_lower: forecast_value - ci_margin,
        ci_upper: forecast_value + ci_margin,
        exceeds_threshold: exceeds,
    }
}

/// Detect regressions where slope exceeds a threshold.
pub fn detect_regressions(
    stats: &[TrendStatistics],
    slope_threshold: f64,
) -> Vec<TrendRegression> {
    stats.iter()
        .filter(|s| s.is_significant && s.slope > slope_threshold)
        .map(|s| TrendRegression {
            metric: s.metric.clone(),
            threshold: slope_threshold,
            slope: s.slope,
            description: format!(
                "{} is increasing at {:.4} per time unit (threshold: {:.4})",
                s.metric, s.slope, slope_threshold
            ),
        })
        .collect()
}

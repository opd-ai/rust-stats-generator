use serde::{Deserialize, Serialize};

/// Statistics computed over a trend (time series) of metric values.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrendStatistics {
    /// Metric name.
    pub metric: String,
    /// Number of data points.
    pub n: usize,
    /// Mean value.
    pub mean: f64,
    /// Standard deviation.
    pub std_dev: f64,
    /// Minimum value.
    pub min: f64,
    /// Maximum value.
    pub max: f64,
    /// Linear regression slope (change per time unit).
    pub slope: f64,
    /// Linear regression intercept.
    pub intercept: f64,
    /// R-squared (coefficient of determination).
    pub r_squared: f64,
    /// Two-tailed p-value for the slope.
    pub p_value: f64,
    /// Whether the trend is statistically significant (p < 0.05).
    pub is_significant: bool,
    /// Direction: "increasing", "decreasing", or "stable".
    pub direction: String,
}

/// A forecast result for a future point.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastResult {
    /// Metric name.
    pub metric: String,
    /// Days in the future to forecast.
    pub days_ahead: u32,
    /// Forecasted value.
    pub forecast_value: f64,
    /// Lower bound of 95% confidence interval.
    pub ci_lower: f64,
    /// Upper bound of 95% confidence interval.
    pub ci_upper: f64,
    /// Whether the forecasted value exceeds a threshold.
    pub exceeds_threshold: bool,
}

/// A detected regression in a trend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendRegression {
    /// Metric name.
    pub metric: String,
    /// The threshold that was set.
    pub threshold: f64,
    /// The measured slope.
    pub slope: f64,
    /// Description of the regression.
    pub description: String,
}

impl TrendStatistics {
    /// Compute trend statistics from a slice of (x, y) pairs.
    pub fn compute(metric: &str, points: &[(f64, f64)]) -> Self {
        let n = points.len();
        if n < 2 {
            return Self {
                metric: metric.to_string(),
                n,
                direction: "stable".to_string(),
                ..Default::default()
            };
        }

        let ys: Vec<f64> = points.iter().map(|p| p.1).collect();
        let mean = ys.iter().sum::<f64>() / n as f64;
        let variance = ys.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / n as f64;
        let std_dev = variance.sqrt();
        let min = ys.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        let (slope, intercept, r_squared) = linear_regression(points);
        let p_value = compute_p_value(points, slope, intercept);
        let is_significant = p_value < 0.05;

        let direction = if !is_significant || slope.abs() < 1e-10 {
            "stable"
        } else if slope > 0.0 {
            "increasing"
        } else {
            "decreasing"
        };

        Self {
            metric: metric.to_string(),
            n,
            mean,
            std_dev,
            min,
            max,
            slope,
            intercept,
            r_squared,
            p_value,
            is_significant,
            direction: direction.to_string(),
        }
    }
}

/// Perform ordinary least-squares linear regression.
/// Returns (slope, intercept, r_squared).
fn linear_regression(points: &[(f64, f64)]) -> (f64, f64, f64) {
    let n = points.len() as f64;
    let sum_x: f64 = points.iter().map(|p| p.0).sum();
    let sum_y: f64 = points.iter().map(|p| p.1).sum();
    let sum_xx: f64 = points.iter().map(|p| p.0 * p.0).sum();
    let sum_xy: f64 = points.iter().map(|p| p.0 * p.1).sum();

    let denom = n * sum_xx - sum_x * sum_x;
    if denom.abs() < f64::EPSILON {
        return (0.0, sum_y / n, 0.0);
    }

    let slope = (n * sum_xy - sum_x * sum_y) / denom;
    let intercept = (sum_y - slope * sum_x) / n;

    let mean_y = sum_y / n;
    let ss_tot: f64 = points.iter().map(|p| (p.1 - mean_y).powi(2)).sum();
    let ss_res: f64 = points.iter().map(|p| (p.1 - (slope * p.0 + intercept)).powi(2)).sum();
    let r_squared = if ss_tot < f64::EPSILON { 1.0 } else { 1.0 - ss_res / ss_tot };

    (slope, intercept, r_squared)
}

/// Compute an approximate p-value for the regression slope using a t-test.
fn compute_p_value(points: &[(f64, f64)], slope: f64, intercept: f64) -> f64 {
    let n = points.len();
    if n < 3 {
        return 1.0;
    }

    let ss_res: f64 = points.iter()
        .map(|p| (p.1 - (slope * p.0 + intercept)).powi(2))
        .sum();

    let mse = ss_res / (n as f64 - 2.0);
    let mean_x = points.iter().map(|p| p.0).sum::<f64>() / n as f64;
    let ss_xx: f64 = points.iter().map(|p| (p.0 - mean_x).powi(2)).sum();

    if ss_xx < f64::EPSILON || mse < f64::EPSILON {
        return 0.0;
    }

    let se = (mse / ss_xx).sqrt();
    let t = slope / se;

    // Approximate p-value from t statistic using normal approximation for large n
    let z = t.abs();
    let p = 2.0 * (1.0 - normal_cdf(z));
    p.clamp(0.0, 1.0)
}

/// Approximate CDF of the standard normal distribution.
fn normal_cdf(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

/// Approximate error function (Abramowitz & Stegun).
fn erf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.3275911 * x.abs());
    let poly = t * (0.254829592
        + t * (-0.284496736
        + t * (1.421413741
        + t * (-1.453152027
        + t * 1.061405429))));
    let result = 1.0 - poly * (-x * x).exp();
    if x >= 0.0 { result } else { -result }
}

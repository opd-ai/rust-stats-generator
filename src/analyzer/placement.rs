use crate::metrics::FileMetrics;

/// Analyze placement and cohesion of declarations in a file.
/// Returns a cohesion score (0.0 to 1.0) and a list of issues.
pub fn analyze_placement(file_metrics: &FileMetrics) -> (f64, Vec<String>) {
    let mut issues = Vec::new();
    let mut score = 1.0f64;

    // Penalty for too many different item types in one file
    let type_variety = (file_metrics.function_count > 0) as usize
        + (file_metrics.type_count > 0) as usize
        + (file_metrics.trait_count > 0) as usize;

    if type_variety > 2 && file_metrics.total_lines > 200 {
        score -= 0.2;
        issues.push(format!(
            "{}: mixed item types (functions, types, traits) in large file",
            file_metrics.path
        ));
    }

    if file_metrics.function_count > 20 {
        score -= 0.1;
        issues.push(format!(
            "{}: too many functions ({}) in one file",
            file_metrics.path, file_metrics.function_count
        ));
    }

    (score.max(0.0), issues)
}

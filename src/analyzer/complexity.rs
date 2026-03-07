use crate::metrics::FunctionMetrics;

/// Compute a function complexity summary from a list of functions.
pub fn compute_complexity_summary(
    functions: &[FunctionMetrics],
    max_complexity: u32,
    max_function_length: usize,
) -> crate::metrics::FunctionSummary {
    let total = functions.len();
    if total == 0 {
        return crate::metrics::FunctionSummary::default();
    }

    let avg_complexity = functions.iter()
        .map(|f| f.cyclomatic_complexity as f64)
        .sum::<f64>() / total as f64;

    let max_fn = functions.iter()
        .max_by_key(|f| f.cyclomatic_complexity)
        .unwrap();

    let avg_lines = functions.iter()
        .map(|f| f.total_lines as f64)
        .sum::<f64>() / total as f64;

    let avg_params = functions.iter()
        .map(|f| f.param_count as f64)
        .sum::<f64>() / total as f64;

    let async_count = functions.iter().filter(|f| f.is_async).count();
    let generic_count = functions.iter().filter(|f| f.is_generic).count();
    let public_count = functions.iter().filter(|f| f.is_public).count();

    let high_complexity_count = functions.iter()
        .filter(|f| f.cyclomatic_complexity > max_complexity)
        .count();

    let long_function_count = functions.iter()
        .filter(|f| f.total_lines > max_function_length)
        .count();

    crate::metrics::FunctionSummary {
        total_functions: total,
        avg_complexity,
        max_complexity: max_fn.cyclomatic_complexity,
        most_complex_function: max_fn.name.clone(),
        avg_lines,
        avg_params,
        async_count,
        generic_count,
        public_count,
        high_complexity_count,
        long_function_count,
    }
}

use crate::metrics::{FileMetrics, OrganizationMetrics};

/// Analyze organization metrics from a collection of file metrics.
pub fn analyze_organization(files: &[FileMetrics], max_file_lines: usize) -> OrganizationMetrics {
    let total = files.len();
    if total == 0 {
        return OrganizationMetrics::default();
    }

    let files_over_limit = files.iter()
        .filter(|f| f.total_lines > max_file_lines)
        .count();

    let files_with_many_functions = files.iter()
        .filter(|f| f.function_count > 20)
        .count();

    let files_with_many_types = files.iter()
        .filter(|f| f.type_count > 10)
        .count();

    let total_lines: usize = files.iter().map(|f| f.total_lines).sum();
    let total_functions: usize = files.iter().map(|f| f.function_count).sum();

    let avg_file_lines = total_lines as f64 / total as f64;
    let avg_functions_per_file = total_functions as f64 / total as f64;

    let max_module_depth = files.iter()
        .map(|f| f.path.matches('/').count() + f.path.matches('\\').count())
        .max()
        .unwrap_or(0);

    OrganizationMetrics {
        files_over_limit,
        files_with_many_functions,
        files_with_many_types,
        max_module_depth,
        avg_file_lines,
        avg_functions_per_file,
    }
}

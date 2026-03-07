use crate::metrics::BurdenMetrics;

/// Analyze maintenance burden from source text (text-level analysis).
pub fn analyze_burden(sources: &[(String, String)]) -> BurdenMetrics {
    let mut metrics = BurdenMetrics::default();

    for (_, src) in sources {
        for line in src.lines() {
            let trimmed = line.trim();
            count_burden_in_line(trimmed, &mut metrics);
        }
        metrics.unsafe_count += count_occurrences(src, "unsafe ");
        metrics.unsafe_count += count_occurrences(src, "unsafe{");
    }

    metrics
}

/// Count burden indicators in a single line.
fn count_burden_in_line(line: &str, metrics: &mut BurdenMetrics) {
    if line.contains("#[allow(dead_code)]") {
        metrics.dead_code_allows += 1;
    }
    if line.contains("#[allow(unused") {
        metrics.unused_allows += 1;
    }
    if line.contains("// TODO") || line.contains("//TODO")
        || line.contains("// FIXME") || line.contains("//FIXME")
        || line.contains("// HACK") || line.contains("//HACK")
    {
        metrics.todo_count += 1;
    }
    if line.contains(".unwrap()") {
        metrics.unwrap_count += 1;
    }
    if line.contains(".expect(") {
        metrics.expect_count += 1;
    }
    if line.contains("panic!(") || line.contains("unreachable!(") || line.contains("unimplemented!(") {
        metrics.panic_count += 1;
    }
    if line.contains(".clone()") {
        metrics.clone_count += 1;
    }
    if is_magic_number_line(line) {
        metrics.magic_numbers += 1;
    }
}

/// Detect lines that likely contain magic numbers.
fn is_magic_number_line(line: &str) -> bool {
    // Skip const/static declarations (those are named constants)
    if line.starts_with("const ") || line.starts_with("static ") {
        return false;
    }
    // Check for bare numeric literals that are not 0, 1, or 2
    let tokens: Vec<&str> = line.split_whitespace().collect();
    for token in tokens {
        let stripped = token.trim_end_matches(|c: char| !c.is_ascii_digit());
        if let Ok(n) = stripped.parse::<i64>() {
            if n.abs() > 2 && n != 100 && n != 1000 {
                return true;
            }
        }
    }
    false
}

/// Count non-overlapping occurrences of a pattern in a string.
fn count_occurrences(src: &str, pattern: &str) -> usize {
    let mut count = 0;
    let mut start = 0;
    while let Some(pos) = src[start..].find(pattern) {
        count += 1;
        start += pos + pattern.len();
    }
    count
}

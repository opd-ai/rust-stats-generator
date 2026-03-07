use colored::Colorize;
use comfy_table::{Table, Cell, Color, Attribute};
use crate::metrics::Report;

/// Print the report to stdout using colored console output.
pub fn print_report(report: &Report) {
    print_header(report);
    print_function_summary(report);
    print_documentation_summary(report);
    print_naming_summary(report);
    print_concurrency_summary(report);
    print_patterns_summary(report);
    print_burden_summary(report);
    print_organization_summary(report);
    print_duplication_summary(report);
    print_file_table(report);
}

/// Print the report header.
fn print_header(report: &Report) {
    println!();
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "  rust-stats-generator  –  Rust Code Analysis Report".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("  Root:      {}", report.root_path.yellow());
    println!("  Files:     {}", report.file_count.to_string().green());
    println!("  Lines:     {}", report.total_lines.to_string().green());
    if let Some(ts) = &report.generated_at {
        println!("  Generated: {}", ts.format("%Y-%m-%d %H:%M:%S UTC").to_string().dimmed());
    }
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());
    println!();
}

/// Print function complexity summary table.
fn print_function_summary(report: &Report) {
    let s = &report.function_summary;
    println!("{}", "▶ Function Metrics".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Metric").add_attribute(Attribute::Bold),
        Cell::new("Value").add_attribute(Attribute::Bold),
    ]);

    table.add_row(vec!["Total Functions", &s.total_functions.to_string()]);
    table.add_row(vec!["Avg Complexity", &format!("{:.2}", s.avg_complexity)]);
    table.add_row(vec!["Max Complexity", &format!("{} ({})", s.max_complexity, s.most_complex_function)]);
    table.add_row(vec!["Avg Lines/Function", &format!("{:.1}", s.avg_lines)]);
    table.add_row(vec!["Avg Params", &format!("{:.1}", s.avg_params)]);
    table.add_row(vec!["Async Functions", &s.async_count.to_string()]);
    table.add_row(vec!["Generic Functions", &s.generic_count.to_string()]);
    table.add_row(vec!["Public Functions", &s.public_count.to_string()]);
    table.add_row(vec!["High Complexity (>10)", &format_count_warning(s.high_complexity_count)]);
    table.add_row(vec!["Long Functions (>30 lines)", &format_count_warning(s.long_function_count)]);

    println!("{table}");
    println!();
}

/// Print documentation summary.
fn print_documentation_summary(report: &Report) {
    let d = &report.documentation;
    println!("{}", "▶ Documentation Coverage".bold());

    let coverage_str = format!("{:.1}%", d.coverage_ratio * 100.0);
    let coverage_colored = if d.coverage_ratio >= 0.8 {
        coverage_str.green()
    } else if d.coverage_ratio >= 0.5 {
        coverage_str.yellow()
    } else {
        coverage_str.red()
    };

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Metric").add_attribute(Attribute::Bold),
        Cell::new("Value").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["Public Items", &d.total_public_items.to_string()]);
    table.add_row(vec!["Documented Items", &d.documented_items.to_string()]);
    table.add_row(vec!["Coverage", &coverage_colored.to_string()]);
    table.add_row(vec!["Files with Module Docs", &format!("{}/{}", d.files_with_module_docs, d.total_files)]);
    table.add_row(vec!["Quality Docs (≥20 chars)", &d.quality_doc_count.to_string()]);
    table.add_row(vec!["Avg Doc Length", &format!("{:.0} chars", d.avg_doc_length)]);

    println!("{table}");
    println!();
}

/// Print naming convention summary.
fn print_naming_summary(report: &Report) {
    let n = &report.naming;
    println!("{}", "▶ Naming Conventions".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Metric").add_attribute(Attribute::Bold),
        Cell::new("Value").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["Total Checked", &n.total_checked.to_string()]);
    table.add_row(vec!["snake_case Violations", &format_count_warning(n.snake_case_violations)]);
    table.add_row(vec!["CamelCase Violations", &format_count_warning(n.camel_case_violations)]);
    table.add_row(vec!["SCREAMING_SNAKE Violations", &format_count_warning(n.screaming_snake_violations)]);
    table.add_row(vec!["Too Short Names", &format_count_warning(n.too_short_names)]);
    table.add_row(vec!["Too Long Names", &format_count_warning(n.too_long_names)]);
    table.add_row(vec!["Violation Rate", &format!("{:.1}%", n.violation_rate * 100.0)]);

    println!("{table}");
    println!();
}

/// Print concurrency metrics summary.
fn print_concurrency_summary(report: &Report) {
    let c = &report.concurrency;
    println!("{}", "▶ Concurrency Patterns".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Pattern").add_attribute(Attribute::Bold),
        Cell::new("Count").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["async fn", &c.async_fn_count.to_string()]);
    table.add_row(vec![".await expressions", &c.await_count.to_string()]);
    table.add_row(vec!["Arc<T>", &c.arc_count.to_string()]);
    table.add_row(vec!["Mutex<T>", &c.mutex_count.to_string()]);
    table.add_row(vec!["RwLock<T>", &c.rwlock_count.to_string()]);
    table.add_row(vec!["Send bounds", &c.send_count.to_string()]);
    table.add_row(vec!["Sync bounds", &c.sync_count.to_string()]);
    table.add_row(vec!["Channel usage", &c.channel_count.to_string()]);
    table.add_row(vec!["Spawn calls", &c.spawn_count.to_string()]);
    table.add_row(vec!["Files with concurrency", &c.files_with_concurrency.to_string()]);

    println!("{table}");
    println!();
}

/// Print design patterns summary.
fn print_patterns_summary(report: &Report) {
    let p = &report.patterns;
    println!("{}", "▶ Design Patterns".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Pattern").add_attribute(Attribute::Bold),
        Cell::new("Count").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["Builder", &p.builder_count.to_string()]);
    table.add_row(vec!["Factory (new/create)", &p.factory_count.to_string()]);
    table.add_row(vec!["Newtype", &p.newtype_count.to_string()]);
    table.add_row(vec!["Deref/DerefMut", &p.deref_count.to_string()]);
    table.add_row(vec!["From/Into", &p.from_into_count.to_string()]);
    table.add_row(vec!["Iterator", &p.iterator_count.to_string()]);
    table.add_row(vec!["Display/Debug", &p.display_debug_count.to_string()]);
    table.add_row(vec!["Error impl", &p.error_impl_count.to_string()]);

    println!("{table}");
    println!();
}

/// Print maintenance burden summary.
fn print_burden_summary(report: &Report) {
    let b = &report.burden;
    println!("{}", "▶ Maintenance Burden".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Indicator").add_attribute(Attribute::Bold),
        Cell::new("Count").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["Magic Numbers", &format_count_warning(b.magic_numbers)]);
    table.add_row(vec!["#[allow(dead_code)]", &format_count_warning(b.dead_code_allows)]);
    table.add_row(vec!["#[allow(unused_*)]", &format_count_warning(b.unused_allows)]);
    table.add_row(vec!["TODO/FIXME/HACK", &format_count_warning(b.todo_count)]);
    table.add_row(vec![".unwrap()", &format_count_warning(b.unwrap_count)]);
    table.add_row(vec![".expect()", &b.expect_count.to_string()]);
    table.add_row(vec!["panic!/unreachable!/unimplemented!", &format_count_warning(b.panic_count)]);
    table.add_row(vec!["unsafe blocks", &format_count_warning(b.unsafe_count)]);
    table.add_row(vec![".clone()", &b.clone_count.to_string()]);

    println!("{table}");
    println!();
}

/// Print organization metrics summary.
fn print_organization_summary(report: &Report) {
    let o = &report.organization;
    println!("{}", "▶ Organization".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Metric").add_attribute(Attribute::Bold),
        Cell::new("Value").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["Files Over 500 Lines", &format_count_warning(o.files_over_limit)]);
    table.add_row(vec!["Files With Many Functions (>20)", &format_count_warning(o.files_with_many_functions)]);
    table.add_row(vec!["Files With Many Types (>10)", &format_count_warning(o.files_with_many_types)]);
    table.add_row(vec!["Max Module Depth", &o.max_module_depth.to_string()]);
    table.add_row(vec!["Avg File Lines", &format!("{:.0}", o.avg_file_lines)]);
    table.add_row(vec!["Avg Functions/File", &format!("{:.1}", o.avg_functions_per_file)]);

    println!("{table}");
    println!();
}

/// Print duplication summary.
fn print_duplication_summary(report: &Report) {
    let d = &report.duplication;
    println!("{}", "▶ Code Duplication".bold());

    let dup_str = format!("{:.1}%", d.duplication_ratio * 100.0);
    let dup_colored = if d.duplication_ratio < 0.05 {
        dup_str.green()
    } else if d.duplication_ratio < 0.15 {
        dup_str.yellow()
    } else {
        dup_str.red()
    };

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("Metric").add_attribute(Attribute::Bold),
        Cell::new("Value").add_attribute(Attribute::Bold),
    ]);
    table.add_row(vec!["Type 1 (Exact) Clones", &d.type1_clones.to_string()]);
    table.add_row(vec!["Type 2 (Renamed) Clones", &d.type2_clones.to_string()]);
    table.add_row(vec!["Type 3 (Near-miss) Clones", &d.type3_clones.to_string()]);
    table.add_row(vec!["Duplicated Lines", &d.duplicated_lines.to_string()]);
    table.add_row(vec!["Duplication Ratio", &dup_colored.to_string()]);

    println!("{table}");
    println!();
}

/// Print per-file metrics table.
fn print_file_table(report: &Report) {
    if report.files.is_empty() {
        return;
    }
    println!("{}", "▶ Per-File Metrics".bold());

    let mut table = Table::new();
    table.set_header(vec![
        Cell::new("File").add_attribute(Attribute::Bold),
        Cell::new("Lines").add_attribute(Attribute::Bold),
        Cell::new("Code").add_attribute(Attribute::Bold),
        Cell::new("Fns").add_attribute(Attribute::Bold),
        Cell::new("Types").add_attribute(Attribute::Bold),
        Cell::new("Avg Cmplx").add_attribute(Attribute::Bold),
        Cell::new("ModDoc").add_attribute(Attribute::Bold),
    ]);

    for f in &report.files {
        let short_path = shorten_path(&f.path, 40);
        table.add_row(vec![
            short_path,
            f.total_lines.to_string(),
            f.code_lines.to_string(),
            f.function_count.to_string(),
            f.type_count.to_string(),
            format!("{:.1}", f.avg_complexity),
            if f.has_module_doc { "✓".to_string() } else { "✗".to_string() },
        ]);
    }

    println!("{table}");
    println!();
}

/// Format a count as a warning-colored string if non-zero.
fn format_count_warning(count: usize) -> String {
    if count == 0 {
        count.to_string().green().to_string()
    } else {
        count.to_string().yellow().to_string()
    }
}

/// Shorten a file path to at most `max_len` chars.
fn shorten_path(path: &str, max_len: usize) -> String {
    if path.len() <= max_len {
        return path.to_string();
    }
    let trimmed = &path[path.len() - max_len + 3..];
    format!("...{}", trimmed)
}

use std::io::Write;
use crate::metrics::Report;

/// Write the report as an HTML document to `writer`.
pub fn write_html_report<W: Write>(report: &Report, writer: &mut W) -> std::io::Result<()> {
    let html = build_html(report);
    writer.write_all(html.as_bytes())?;
    Ok(())
}

/// Build the full HTML string for the report.
fn build_html(report: &Report) -> String {
    let mut html = String::new();
    html.push_str(HTML_HEAD);
    html.push_str(&format!(
        "<body><div class=\"container\"><h1>rust-stats-generator Report</h1>"
    ));
    html.push_str(&format!(
        "<p class=\"meta\">Root: <strong>{}</strong> | Files: <strong>{}</strong> | Lines: <strong>{}</strong></p>",
        escape_html(&report.root_path), report.file_count, report.total_lines
    ));

    html.push_str(&build_function_section(report));
    html.push_str(&build_documentation_section(report));
    html.push_str(&build_naming_section(report));
    html.push_str(&build_burden_section(report));
    html.push_str(&build_organization_section(report));
    html.push_str(&build_file_table(report));

    html.push_str("</div></body></html>");
    html
}

/// Build the function metrics HTML section.
fn build_function_section(report: &Report) -> String {
    let s = &report.function_summary;
    format!(
        "<h2>Function Metrics</h2><table><tr><th>Metric</th><th>Value</th></tr>\
        <tr><td>Total Functions</td><td>{}</td></tr>\
        <tr><td>Avg Complexity</td><td>{:.2}</td></tr>\
        <tr><td>Max Complexity</td><td>{} ({})</td></tr>\
        <tr><td>Avg Lines</td><td>{:.1}</td></tr>\
        <tr><td>High Complexity Count</td><td>{}</td></tr>\
        <tr><td>Long Functions</td><td>{}</td></tr>\
        </table>",
        s.total_functions, s.avg_complexity,
        s.max_complexity, escape_html(&s.most_complex_function),
        s.avg_lines, s.high_complexity_count, s.long_function_count
    )
}

/// Build the documentation HTML section.
fn build_documentation_section(report: &Report) -> String {
    let d = &report.documentation;
    let pct = d.coverage_ratio * 100.0;
    let color = if pct >= 80.0 { "green" } else if pct >= 50.0 { "orange" } else { "red" };
    format!(
        "<h2>Documentation Coverage</h2><table><tr><th>Metric</th><th>Value</th></tr>\
        <tr><td>Public Items</td><td>{}</td></tr>\
        <tr><td>Documented</td><td>{}</td></tr>\
        <tr><td>Coverage</td><td style=\"color:{}\"><strong>{:.1}%</strong></td></tr>\
        <tr><td>Files with Module Docs</td><td>{}/{}</td></tr>\
        </table>",
        d.total_public_items, d.documented_items, color, pct,
        d.files_with_module_docs, d.total_files
    )
}

/// Build the naming conventions HTML section.
fn build_naming_section(report: &Report) -> String {
    let n = &report.naming;
    format!(
        "<h2>Naming Conventions</h2><table><tr><th>Metric</th><th>Count</th></tr>\
        <tr><td>snake_case violations</td><td>{}</td></tr>\
        <tr><td>CamelCase violations</td><td>{}</td></tr>\
        <tr><td>SCREAMING_SNAKE violations</td><td>{}</td></tr>\
        <tr><td>Too short names</td><td>{}</td></tr>\
        <tr><td>Violation rate</td><td>{:.1}%</td></tr>\
        </table>",
        n.snake_case_violations, n.camel_case_violations,
        n.screaming_snake_violations, n.too_short_names,
        n.violation_rate * 100.0
    )
}

/// Build the maintenance burden HTML section.
fn build_burden_section(report: &Report) -> String {
    let b = &report.burden;
    format!(
        "<h2>Maintenance Burden</h2><table><tr><th>Indicator</th><th>Count</th></tr>\
        <tr><td>Magic numbers</td><td>{}</td></tr>\
        <tr><td>#[allow(dead_code)]</td><td>{}</td></tr>\
        <tr><td>TODO/FIXME/HACK</td><td>{}</td></tr>\
        <tr><td>.unwrap()</td><td>{}</td></tr>\
        <tr><td>unsafe blocks</td><td>{}</td></tr>\
        </table>",
        b.magic_numbers, b.dead_code_allows, b.todo_count,
        b.unwrap_count, b.unsafe_count
    )
}

/// Build the organization HTML section.
fn build_organization_section(report: &Report) -> String {
    let o = &report.organization;
    format!(
        "<h2>Organization</h2><table><tr><th>Metric</th><th>Value</th></tr>\
        <tr><td>Files over 500 lines</td><td>{}</td></tr>\
        <tr><td>Avg file lines</td><td>{:.0}</td></tr>\
        <tr><td>Avg functions/file</td><td>{:.1}</td></tr>\
        </table>",
        o.files_over_limit, o.avg_file_lines, o.avg_functions_per_file
    )
}

/// Build the per-file table HTML.
fn build_file_table(report: &Report) -> String {
    if report.files.is_empty() {
        return String::new();
    }
    let mut s = String::from(
        "<h2>Per-File Metrics</h2><table>\
        <tr><th>File</th><th>Lines</th><th>Code</th><th>Fns</th><th>Types</th><th>Avg Complexity</th></tr>"
    );
    for f in &report.files {
        s.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{:.1}</td></tr>",
            escape_html(&f.path), f.total_lines, f.code_lines,
            f.function_count, f.type_count, f.avg_complexity
        ));
    }
    s.push_str("</table>");
    s
}

/// Escape HTML special characters.
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// HTML document head with embedded CSS.
const HTML_HEAD: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>rust-stats-generator Report</title>
<style>
body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; margin: 0; background: #0d1117; color: #c9d1d9; }
.container { max-width: 1200px; margin: 0 auto; padding: 2rem; }
h1 { color: #58a6ff; border-bottom: 1px solid #30363d; padding-bottom: 0.5rem; }
h2 { color: #79c0ff; margin-top: 2rem; }
.meta { color: #8b949e; }
table { width: 100%; border-collapse: collapse; margin: 1rem 0; }
th { background: #161b22; color: #58a6ff; padding: 0.5rem 1rem; text-align: left; border: 1px solid #30363d; }
td { padding: 0.4rem 1rem; border: 1px solid #21262d; }
tr:nth-child(even) { background: #161b22; }
</style>
</head>
"#;

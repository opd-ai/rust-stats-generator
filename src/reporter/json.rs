use std::io::Write;
use crate::metrics::Report;

/// Serialize the report to JSON and write to `writer`.
pub fn write_json_report<W: Write>(report: &Report, writer: &mut W) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(report)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    writer.write_all(json.as_bytes())?;
    writer.write_all(b"\n")?;
    Ok(())
}

/// Serialize the report to a JSON string.
pub fn report_to_json(report: &Report) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(report)
}

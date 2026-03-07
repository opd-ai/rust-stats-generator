use crate::metrics::{DuplicationMetrics, ClonePair};

/// Detect code duplication by comparing normalized line sequences.
pub fn detect_duplication(sources: &[(String, String)]) -> DuplicationMetrics {
    let min_lines = 6usize;
    let mut type1_clones = 0usize;
    let mut type2_clones = 0usize;
    let mut clone_pairs = Vec::new();
    let mut total_duplicated = 0usize;

    // Build list of (file, line_idx, normalized_line) for sliding window
    let file_blocks: Vec<(String, Vec<String>, Vec<String>)> = sources.iter()
        .map(|(path, src)| {
            let raw: Vec<String> = src.lines().map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && !l.starts_with("//"))
                .collect();
            let normalized = raw.iter().map(|l| normalize_line(l)).collect();
            (path.clone(), raw, normalized)
        })
        .collect();

    // Compare all file pairs
    for i in 0..file_blocks.len() {
        for j in (i + 1)..file_blocks.len() {
            let (file1, raw1, norm1) = &file_blocks[i];
            let (file2, raw2, norm2) = &file_blocks[j];

            let pairs = find_clones(raw1, norm1, raw2, norm2, file1, file2, min_lines);
            for pair in pairs {
                total_duplicated += pair.similar_lines;
                if pair.clone_type == 1 {
                    type1_clones += 1;
                } else {
                    type2_clones += 1;
                }
                clone_pairs.push(pair);
            }
        }
    }

    let total_lines: usize = sources.iter()
        .map(|(_, src)| src.lines().count())
        .sum();

    let duplication_ratio = if total_lines > 0 {
        total_duplicated as f64 / total_lines as f64
    } else {
        0.0
    };

    DuplicationMetrics {
        type1_clones,
        type2_clones,
        type3_clones: 0,
        duplicated_lines: total_duplicated,
        duplication_ratio,
        clone_pairs,
    }
}

/// Find clone pairs between two files using a sliding window approach.
fn find_clones(
    raw1: &[String],
    norm1: &[String],
    raw2: &[String],
    norm2: &[String],
    file1: &str,
    file2: &str,
    min_lines: usize,
) -> Vec<ClonePair> {
    let mut pairs = Vec::new();
    if norm1.len() < min_lines || norm2.len() < min_lines {
        return pairs;
    }

    let mut visited1 = vec![false; norm1.len()];
    let mut visited2 = vec![false; norm2.len()];

    for i in 0..norm1.len().saturating_sub(min_lines - 1) {
        if visited1[i] {
            continue;
        }
        for j in 0..norm2.len().saturating_sub(min_lines - 1) {
            if visited2[j] {
                continue;
            }
            let mut len = 0usize;
            while i + len < norm1.len() && j + len < norm2.len() {
                if norm1[i + len] == norm2[j + len] {
                    len += 1;
                } else {
                    break;
                }
            }
            if len >= min_lines {
                // Check if it's exact (type 1) or normalized-only match (type 2)
                let exact = (0..len).all(|k| raw1[i + k] == raw2[j + k]);
                let clone_type = if exact { 1 } else { 2 };

                pairs.push(ClonePair {
                    file1: file1.to_string(),
                    line1: i + 1,
                    file2: file2.to_string(),
                    line2: j + 1,
                    similar_lines: len,
                    clone_type,
                });

                for k in 0..len {
                    if i + k < visited1.len() { visited1[i + k] = true; }
                    if j + k < visited2.len() { visited2[j + k] = true; }
                }
            }
        }
    }
    pairs
}

/// Normalize a line for Type 2 comparison (replace identifiers with placeholders).
fn normalize_line(line: &str) -> String {
    // Replace string literals, numbers and identifiers for normalization
    let mut result = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_alphabetic() || c == '_' {
            // Consume identifier
            let mut ident = String::new();
            ident.push(c);
            while let Some(&nc) = chars.peek() {
                if nc.is_alphanumeric() || nc == '_' {
                    ident.push(nc);
                    chars.next();
                } else {
                    break;
                }
            }
            result.push_str("ID");
        } else if c.is_ascii_digit() {
            while chars.peek().map_or(false, |nc| nc.is_ascii_digit() || *nc == '.') {
                chars.next();
            }
            result.push_str("NUM");
        } else if c == '"' {
            while let Some(nc) = chars.next() {
                if nc == '"' { break; }
            }
            result.push_str("STR");
        } else {
            result.push(c);
        }
    }
    result
}

use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Options for file discovery.
#[derive(Debug, Clone)]
pub struct DiscoverOptions {
    /// Whether to skip test files (`tests/` dirs and `#[cfg(test)]` detection).
    pub skip_tests: bool,
    /// Whether to skip generated files (`*.generated.rs`).
    pub skip_generated: bool,
    /// Additional directory names to skip.
    pub skip_dirs: Vec<String>,
}

impl Default for DiscoverOptions {
    fn default() -> Self {
        Self {
            skip_tests: false,
            skip_generated: true,
            skip_dirs: vec![
                "target".to_string(),
                ".git".to_string(),
                "node_modules".to_string(),
            ],
        }
    }
}

/// Discover all Rust source files under `root`.
pub fn discover_rust_files(root: &Path, opts: &DiscoverOptions) -> Vec<PathBuf> {
    let mut files = Vec::new();

    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !should_skip_entry(e, opts))
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        if should_skip_file(path, opts) {
            continue;
        }
        files.push(path.to_path_buf());
    }

    files.sort();
    files
}

/// Check whether a directory entry should be skipped.
fn should_skip_entry(entry: &walkdir::DirEntry, opts: &DiscoverOptions) -> bool {
    if !entry.file_type().is_dir() {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    if opts.skip_dirs.iter().any(|d| name == d.as_str()) {
        return true;
    }
    if opts.skip_tests && name == "tests" {
        return true;
    }
    false
}

/// Check whether a file should be skipped.
fn should_skip_file(path: &Path, opts: &DiscoverOptions) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    if opts.skip_generated && (name.ends_with(".generated.rs") || name.starts_with("build_")) {
        return true;
    }

    // Check if any parent directory component matches a skip dir
    for component in path.components() {
        let c = component.as_os_str().to_string_lossy();
        if opts.skip_dirs.iter().any(|d| c == d.as_str()) {
            return true;
        }
    }

    false
}

/// Read the source of a file, returning empty string on error.
pub fn read_source(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

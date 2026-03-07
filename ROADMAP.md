# Roadmap

This roadmap tracks planned features for `rust-stats-generator`, organized by priority. Items marked with 🛡️ are directly related to slop detection and remediation in LLM-assisted workflows.

## In Progress

- 🛡️ **Anti-slop mission alignment documentation** — Design document defining the slop-prevention architecture, LLM integration patterns, and remediation workflows ([docs/LLM_SLOP_PREVENTION.md](docs/LLM_SLOP_PREVENTION.md))

## Planned — Slop Detection & Remediation

### Violation-Level JSON Output 🛡️

Emit per-item violation entries in the JSON report with `file`, `line`, `item_name`, `metric`, `actual_value`, `threshold`, `severity`, and `suggestion` fields. This is the primary interface for LLM-consumable remediation orders. See the [JSON Violation Schema](docs/LLM_SLOP_PREVENTION.md#json-violation-schema) specification.

### `.clone()` Density Analysis 🛡️

Track `.clone()` call density per function and per file. LLMs over-clone to satisfy the borrow checker instead of restructuring ownership. Flag functions exceeding a configurable clone density threshold.

### `unwrap()`/`expect()` Context Awareness 🛡️

Distinguish `unwrap()`/`expect()` calls in test code from production code. Current counting is global; this feature adds test-aware filtering so that `--skip-tests` properly excludes test-only unwraps from burden metrics.

### `Box<dyn Trait>` Density Analysis 🛡️

Detect unnecessary dynamic dispatch. LLMs default to `Box<dyn Trait>` when generics or enum dispatch would be more efficient. Track `Box<dyn _>` usage density and flag functions or modules with high dynamic dispatch ratios.

### Derive Audit 🛡️

Flag structs with excessive derive counts (5+ derives). LLMs add `#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]` reflexively. Report which derives are actually used by downstream code where feasible.

### `String` vs `&str` Signature Analysis 🛡️

Analyze function signatures for `String` parameters that could be `&str`, `AsRef<str>`, or `Cow<str>`. Track the `String`-to-reference ratio in public API signatures as a slop indicator.

### Lifetime Elision Audit 🛡️

Detect explicit lifetime annotations where Rust's elision rules already apply. LLMs frequently add unnecessary `'a` annotations, cluttering function signatures.

### Missing `Display` for Error Types 🛡️

Flag types implementing `std::error::Error` without a corresponding `Display` implementation. LLMs frequently create error types that violate the standard error contract.

### Maintenance Burden Index (MBI) 🛡️

Compute a single composite score (0–100) aggregating all burden metrics: magic numbers, unwrap density, dead code allows, complex signatures, deep nesting, TODO count, unsafe blocks, clone density. This gives a single number for CI/CD gates via `--max-burden-score`.

### Diff Threshold Enforcement 🛡️

Add `--enforce-thresholds` to the `diff` command so that baseline comparisons can directly gate CI/CD pipelines. Currently threshold enforcement is only on the `analyze` command.

### Remediation Hints in Reports 🛡️

Attach actionable `suggestion` strings to every threshold violation in all output formats (console, JSON, HTML). Each suggestion should be specific enough for an LLM to act on without additional context.

### Slop Score 🛡️

Compute a single "slop score" per file and per codebase, combining all slop indicators into one number that trends over time. Higher scores indicate more slop. Integrate with trend analysis for tracking slop accumulation.

## Planned — Analysis Enhancements

### Cognitive Complexity Improvements

Refine cognitive complexity scoring to better weight Rust-specific constructs: `match` with many arms, `if let` chains, nested closures, and `?` operator chains.

### Cross-File Duplication Detection

Improve Type 3 (near-miss) clone detection across file boundaries. Current detection works within files; cross-file detection will catch duplicated logic split across modules.

### Unsafe Block Auditing

Beyond counting `unsafe` blocks, analyze what operations are performed inside them. Flag `unsafe` blocks that could be replaced with safe abstractions from the standard library or well-known crates.

### Trait Implementation Completeness

Detect types that implement some standard traits but miss natural companions (e.g., `Debug` without `Display`, `PartialEq` without `Eq`, `Clone` without `Copy` when all fields are `Copy`).

### Error Handling Pattern Analysis

Analyze error handling beyond `unwrap()` counting: detect bare `?` without `.map_err()` or `.context()`, flag error types without `From` implementations for common conversions, identify functions that swallow errors with `let _ =`.

### Dependency Complexity Scoring

Score external crate dependencies by their transitive dependency count and maintenance status. Flag heavy dependencies used for trivial functionality.

### Generic Complexity Analysis

Detect overly complex generic bounds (`where` clauses spanning multiple lines) and deeply nested generic types that harm readability.

## Planned — Output & Integration

### CSV Output Format

Add `--format csv` for spreadsheet-compatible output.

### Markdown Output Format

Add `--format markdown` for embedding reports in pull request comments and documentation.

### SARIF Output Format

Emit [SARIF](https://sarifweb.azurewebsites.net/) output for integration with GitHub Code Scanning and other static analysis platforms.

### GitHub Actions Integration

Publish a reusable GitHub Action (`opd-ai/rust-stats-generator-action`) that wraps the CLI tool with PR comment annotations and artifact upload.

### Pre-Commit Hook

Distribute a ready-to-use pre-commit hook configuration for the [pre-commit](https://pre-commit.com/) framework.

### Watch Mode

Add a `watch` command that re-analyzes on file changes during development, providing continuous feedback.

## Planned — Storage & History

### JSON Storage Backend

Add a file-based JSON storage backend as an alternative to SQLite, for environments where SQLite is not available or desirable.

### Baseline Export/Import

Add `baseline export` and `baseline import` commands for sharing baselines across machines and CI environments without sharing the SQLite database.

### Retention Policies

Add configurable retention policies for stored baselines (e.g., keep last N snapshots, keep snapshots from the last M days).

## Planned — Performance

### Incremental Analysis

Only re-analyze files that changed since the last run, using file modification timestamps or git status. Store per-file results for incremental updates.

### Parallel File Parsing

Improve parallelism in the parsing phase using rayon's parallel iterators more aggressively. Current implementation parallelizes at the file level; finer-grained parallelism may benefit large files.

## Future Considerations

- **LSP integration** — Expose metrics as diagnostics in editors via the Language Server Protocol
- **Custom rule definitions** — Allow users to define project-specific metrics and thresholds
- **Plugin system** — Support custom analyzer modules loaded at runtime
- **Workspace analysis** — Support Cargo workspaces with per-crate and aggregate reporting
- **ARIMA/exponential smoothing** — Advanced time-series forecasting for trend analysis (matching go-stats-generator planned features)

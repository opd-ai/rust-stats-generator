# rust-stats-generator

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A Rust static analysis CLI tool that generates comprehensive statistical reports on code structure, complexity, and patterns. Purpose-built for **LLM-assisted development workflows** to prevent, detect, and remediate low-quality machine-generated code ("slop").

A complete port of [opd-ai/go-stats-generator](https://github.com/opd-ai/go-stats-generator) adapted for Rust source code.

## Features

- **Function & Method Analysis** — Cyclomatic complexity, cognitive complexity, line counts, parameter analysis, nesting depth, async/generic detection
- **Struct & Enum Analysis** — Field counts, derive tracking, impl block counting, method density
- **Trait Analysis** — Required vs. default methods, supertraits, associated types and constants
- **Documentation Coverage** — Public item doc coverage ratio, module-level doc detection, doc quality scoring
- **Code Duplication Detection** — Line-based Type 1 (exact) and Type 2 (renamed) clone detection with configurable block size thresholds
- **Naming Convention Analysis** — snake_case, CamelCase, SCREAMING_SNAKE_CASE validation, short/long name detection
- **Maintenance Burden Metrics** — Magic numbers, `unwrap()`/`expect()` counts, `unsafe` blocks, `#[allow(dead_code)]` tracking, `.clone()` density, TODO/FIXME counts
- **Concurrency Analysis** — `async`/`await` usage, `Arc`/`Mutex`/`RwLock` density, channel usage, `spawn()` calls
- **Design Pattern Detection** — Builder, factory, newtype, `From`/`Into`, iterator, `Display`/`Debug`, error impl patterns
- **Organization Metrics** — Files over line limits, function/type density per file, module depth
- **Module Dependency Analysis** — Import tracking, external crate detection, circular dependency detection, coupling scores
- **Baseline Management** — Create and manage reference snapshots stored in SQLite
- **Snapshot Comparison** — Diff two reports to detect regressions and improvements
- **Trend Analysis** — Linear regression, statistical forecasting, regression detection with p-values
- **Threshold Enforcement** — `--enforce-thresholds` exits with code 1 for CI/CD quality gates
- **Multiple Output Formats** — Console (colored tables), JSON, HTML

## Installation

### From Source

```bash
git clone https://github.com/opd-ai/rust-stats-generator.git
cd rust-stats-generator
cargo build --release
```

The binary will be at `target/release/rust-stats-generator`.

### Using Cargo Install

```bash
cargo install --path .
```

## Quick Start

```bash
# Analyze the current directory
rust-stats-generator analyze .

# Output as JSON
rust-stats-generator analyze . --format json --output report.json

# Output as HTML
rust-stats-generator analyze . --format html --output report.html

# Skip test files
rust-stats-generator analyze . --skip-tests

# Custom thresholds
rust-stats-generator analyze . --max-complexity 15 --max-function-length 50 --min-doc-coverage 0.8

# Enforce thresholds (exit code 1 on violation)
rust-stats-generator analyze . --enforce-thresholds

# Use a TOML config file
rust-stats-generator analyze . --config rust-stats-generator.toml

# Create a baseline snapshot
rust-stats-generator baseline create . --id "v1.0" --label "Release 1.0"

# List baselines
rust-stats-generator baseline list

# Show a specific baseline
rust-stats-generator baseline show v1.0

# Compare two JSON reports
rust-stats-generator diff baseline.json current.json

# Diff as JSON
rust-stats-generator diff baseline.json current.json --format json

# Trend analysis over last 30 days
rust-stats-generator trend analyze --days 30

# Forecast metrics 30 days ahead
rust-stats-generator trend forecast --days 30

# Detect regressions
rust-stats-generator trend regressions --threshold 0.1
```

## Commands

### `analyze`

Analyze a Rust codebase and generate a report.

```bash
rust-stats-generator analyze <path> [flags]
```

| Flag | Default | Description |
|------|---------|-------------|
| `--format` | `console` | Output format: `console`, `json`, `html` |
| `--output` | stdout | Output file path |
| `--skip-tests` | `false` | Skip test files and modules |
| `--max-complexity` | `10` | Maximum cyclomatic complexity per function |
| `--max-function-length` | `30` | Maximum function length in lines |
| `--min-doc-coverage` | `0.6` | Minimum documentation coverage ratio (0.0–1.0) |
| `--enforce-thresholds` | `false` | Exit with code 1 if any threshold is violated |
| `--config` | — | Path to TOML configuration file |

### `baseline`

Manage analysis baselines stored in SQLite.

```bash
rust-stats-generator baseline create <path> --id <id> [--label <label>] [--db <path>]
rust-stats-generator baseline list
rust-stats-generator baseline show <id> [--db <path>]
```

### `diff`

Compare two JSON report snapshots to detect regressions and improvements.

```bash
rust-stats-generator diff <baseline.json> <current.json> [--format console|json]
```

Metrics compared: `avg_complexity`, `doc_coverage`, `duplication_ratio`, `naming_violation_rate`, `magic_numbers`, `unwrap_count`.

### `trend`

Analyze historical metric trends using stored baselines.

```bash
rust-stats-generator trend analyze [--days 30] [--db <path>]
rust-stats-generator trend forecast [--days 30] [--db <path>]
rust-stats-generator trend regressions [--threshold 0.1] [--db <path>]
```

## Configuration

Create a `rust-stats-generator.toml` file in your project root:

```toml
skip_tests = true
max_complexity = 10
max_function_length = 30
min_doc_coverage = 0.6
max_file_lines = 500
max_params = 5
max_nesting_depth = 4
enforce_thresholds = true
output_format = "json"
output_file = "report.json"
exclude_patterns = ["target/**"]
min_similarity = 0.8
```

Configuration is loaded in this order (later overrides earlier):

1. Built-in defaults
2. `rust-stats-generator.toml` in the current directory
3. File specified by `--config`
4. Command-line flags

## CI/CD Integration

Use `--enforce-thresholds` to fail builds when quality standards are not met:

```bash
rust-stats-generator analyze . \
  --enforce-thresholds \
  --max-complexity 10 \
  --min-doc-coverage 0.6 \
  --skip-tests
```

> **Note:** Currently enforced thresholds: `max_complexity`, `min_doc_coverage`, and `max_file_lines` (via `organization.files_over_limit`). Other thresholds are computed and included in reports but not yet enforced by `--enforce-thresholds`.

### GitHub Actions Example

```yaml
name: Code Quality Gate
on:
  pull_request:
    paths: ['**/*.rs']

jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install rust-stats-generator
        run: cargo install rust-stats-generator

      - name: Run quality analysis
        run: |
          rust-stats-generator analyze . \
            --format json \
            --output report.json \
            --enforce-thresholds \
            --skip-tests

      - name: Upload report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: quality-report
          path: report.json
```

## Anti-Slop Mission

This tool is purpose-built for LLM-assisted development workflows. LLMs generate code that compiles and passes tests but silently degrades codebase health through patterns like excessive cloning, missing documentation, over-complexity, and poor naming. `rust-stats-generator` makes these quality dimensions **quantifiable and enforceable**.

The three-phase workflow:

1. **Baseline** — Capture codebase health before LLM changes
2. **Gate** — Enforce thresholds after LLM generates code
3. **Remediate** — Feed JSON reports back to the LLM for targeted fixes

See [docs/LLM_SLOP_PREVENTION.md](docs/LLM_SLOP_PREVENTION.md) for the full slop-prevention architecture and LLM integration patterns.

## Project Structure

```
src/
├── main.rs              # CLI entry point (clap)
├── analyzer/            # 14 analysis engines
│   ├── burden.rs        #   Maintenance burden metrics
│   ├── complexity.rs    #   Cyclomatic & cognitive complexity
│   ├── concurrency.rs   #   Async/concurrency pattern analysis
│   ├── documentation.rs #   Doc coverage & quality
│   ├── duplication.rs   #   AST-based clone detection
│   ├── function.rs      #   Function/method metrics
│   ├── naming.rs        #   Naming convention analysis
│   ├── organization.rs  #   Code organization metrics
│   ├── package.rs       #   Module dependency analysis
│   ├── pattern.rs       #   Design pattern detection
│   ├── placement.rs     #   File placement analysis
│   ├── statistics.rs    #   Statistical computations
│   ├── structs.rs       #   Struct/enum/union metrics
│   └── traits.rs        #   Trait analysis
├── cli/                 # CLI subcommands
│   ├── analyze.rs       #   analyze command
│   ├── baseline.rs      #   baseline command
│   ├── diff.rs          #   diff command
│   └── trend.rs         #   trend command
├── config/              # Configuration management
├── metrics/             # Data types & calculations
│   ├── types.rs         #   Metric data structures
│   ├── report.rs        #   Report aggregation
│   ├── diff.rs          #   Snapshot comparison
│   └── trend_stats.rs   #   Trend statistics
├── reporter/            # Output formatters
│   ├── console.rs       #   Terminal output (colored tables)
│   ├── json.rs          #   JSON output
│   └── html.rs          #   HTML report
├── scanner/             # File discovery
└── storage/             # SQLite persistence
```

## License

MIT License — see [LICENSE](LICENSE) for details.
Donate Monero(The only good cryptocurrency) to support development
==================================================================

 - `monero:43H3Uqnc9rfEsJjUXZYmam45MbtWmREFSANAWY5hijY4aht8cqYaT2BCNhfBhua5XwNdx9Tb6BEdt4tjUHJDwNW5H7mTiwe`


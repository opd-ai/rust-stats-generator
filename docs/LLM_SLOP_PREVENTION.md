# LLM Slop Prevention Architecture

> **Mission:** Make LLM-generated Rust code **measurably accountable** to the same standards as expert-written code.

`rust-stats-generator` is not a generic linter. It exists to **prevent, detect, and remediate** low-quality machine-generated code ("slop") in Rust codebases. Its metrics, thresholds, and JSON output are purpose-built for LLM-assisted development workflows where code is generated at scale and must be held to quantitative quality gates.

This document defines the slop-prevention architecture, LLM integration patterns, and remediation workflows. It serves as both human-readable documentation and a system-level context document that LLMs can ingest to understand the tool's purpose.

---

## Table of Contents

- [What Is Slop?](#what-is-slop)
- [Concrete Slop Indicators](#concrete-slop-indicators)
- [Rust-Specific Slop Patterns](#rust-specific-slop-patterns)
- [Three-Phase Workflow](#three-phase-workflow)
  - [Phase 1: Pre-Generation Baseline](#phase-1-pre-generation-baseline)
  - [Phase 2: Post-Generation Gate](#phase-2-post-generation-gate)
  - [Phase 3: Post-Facto Remediation](#phase-3-post-facto-remediation)
- [LLM Integration Architecture](#llm-integration-architecture)
  - [Feedback Loop Design](#feedback-loop-design)
  - [JSON Violation Schema](#json-violation-schema)
- [CI/CD as Slop Firewall](#cicd-as-slop-firewall)
- [Metric-to-Slop Mapping](#metric-to-slop-mapping)
- [Alignment with go-stats-generator](#alignment-with-go-stats-generator)
- [Configuration Reference](#configuration-reference)

---

## What Is Slop?

In the context of LLM-generated code, **slop** is code that:

- Compiles and nominally works, but is **structurally lazy, bloated, or non-idiomatic**
- Exhibits patterns an experienced developer would immediately flag in review
- Accumulates technical debt silently because it passes `cargo check` and basic tests

Slop is invisible to compilers and basic lints. `rustc` and `clippy` verify correctness and common pitfalls — they do not measure whether code is **well-structured, well-documented, maintainable, and idiomatic**. That is what `rust-stats-generator` measures.

### Why LLMs Produce Slop

LLMs optimize for **immediate correctness** (compiles, passes tests) rather than **long-term maintainability**. This leads to predictable failure modes:

1. **Satisficing over optimizing** — The first working solution is emitted, not the best one
2. **Context window limits** — LLMs cannot hold an entire codebase in context, leading to local decisions that degrade global structure
3. **Training data averaging** — LLMs blend patterns from codebases of varying quality, producing "average" code rather than expert code
4. **Borrow checker appeasement** — In Rust specifically, LLMs over-clone, over-box, and over-unwrap to resolve compiler errors rather than restructuring ownership

---

## Concrete Slop Indicators

Every metric produced by `rust-stats-generator` maps to a concrete slop pattern. If a metric is measured, there is a defined remediation action.

| Category | Slop Signal | What `rust-stats-generator` Detects | Remediation |
|---|---|---|---|
| **Complexity bloat** | Single functions doing too much | Cyclomatic complexity > threshold (`max_complexity`), cognitive complexity spikes, function line count > `max_function_length` | Extract helper functions, use early returns, simplify control flow |
| **Copy-paste duplication** | Repeated logic with minor variations | Line-based Type 1/2 clone detection (`duplication_ratio`, `clone_pairs`; Type 3 clones currently not reported) | Extract shared logic into functions, use generics or traits |
| **Missing documentation** | Pub API with zero doc comments | Doc coverage < `min_doc_coverage` on `pub` items, missing `//!` module docs | Add `///` doc comments to public items, add `//!` to modules |
| **Naming laziness** | `data`, `result`, `tmp`, `handle_stuff` | Short/generic identifier detection, naming convention violations (`naming.violation_rate`) | Use descriptive domain-specific names |
| **Over-nesting** | Deeply nested `if`/`match`/`loop` blocks | Nesting depth > `max_nesting_depth`, cognitive complexity penalties | Use early returns, extract match arms, flatten with combinators |
| **Magic values** | Hardcoded numbers/strings with no explanation | Magic number/string literal count (`burden.magic_numbers`) | Extract to named constants with doc comments |
| **Dead code accumulation** | `#[allow(dead_code)]` scattered everywhere | `allow(dead_code)` count (`burden.dead_code_allows`) | Remove dead code or justify with comments |
| **God structs/files** | One file or type doing everything | `organization.files_over_limit`, `files_with_many_functions`, `files_with_many_types`, file line count | Split into focused modules, apply single responsibility |
| **Missing error context** | Bare `?` or `.unwrap()` chains | `burden.unwrap_count`, `burden.expect_count` | Use `.map_err()`, `anyhow::Context`, or custom error types |
| **Concurrency naivety** | `Arc<Mutex<Vec<_>>>` everywhere | `concurrency.arc_count`, `concurrency.mutex_count`, lock granularity patterns | Use message passing, `RwLock`, or lock-free data structures |
| **Parameter bloat** | Functions with 6+ parameters | `burden.complex_signatures`, `function.param_count` | Use builder pattern, config structs, or decompose function |
| **Unsafe sprawl** | `unsafe` blocks without justification | `burden.unsafe_count` | Minimize unsafe scope, add safety comments, use safe abstractions |

---

## Rust-Specific Slop Patterns

These are slop patterns **unique to Rust** that LLMs produce frequently and that `rust-stats-generator` specifically detects:

### 1. `.clone()` Proliferation

LLMs over-clone to satisfy the borrow checker instead of restructuring ownership.

- **Detection:** `burden.clone_count` — `.clone()` call density across the codebase
- **Threshold:** Flag when clone density exceeds project norms
- **Remediation:** Restructure ownership, use references, apply `Cow<T>` for conditional ownership

### 2. `unwrap()` / `expect()` Abuse

LLMs use `.unwrap()` instead of proper error handling, especially in non-test code.

- **Detection:** `burden.unwrap_count`, `burden.expect_count`
- **Threshold:** Any `unwrap()` outside test code is a warning; high density is a violation
- **Remediation:** Replace with `?` operator, `.map_err()`, or `anyhow::Context`

### 3. Unnecessary `Box<dyn Trait>`

LLMs default to dynamic dispatch when generics or enums would suffice.

- **Detection (future work):** Planned explicit metric and analyzer for `Box<dyn Trait>` occurrences; current versions do not automatically track this pattern
- **Remediation:** Use generics with trait bounds, or enum dispatch for closed sets

### 4. Derive Spam

LLMs slap `#[derive(Debug, Clone, Serialize, Deserialize)]` on everything without considering which derives are actually needed.

- **Detection:** `structs[].derives` — derive count per struct
- **Threshold:** Flag structs with 5+ derives for review
- **Remediation:** Remove unused derives, add only what the code actually requires

### 5. `String` Everywhere

LLMs use `String` instead of `&str`, `Cow<str>`, or zero-copy patterns, causing unnecessary allocations.

- **Detection:** Function signature analysis via `functions[].param_count` and return type inspection
- **Remediation:** Use `&str` for borrowed data, `Cow<'_, str>` for conditional ownership

### 6. Flat Module Structure

LLMs dump everything into one file instead of organizing into focused modules.

- **Detection:** `organization.files_over_limit`, `organization.files_with_many_functions`, `organization.files_with_many_types`, `files[].function_count`
- **Threshold:** `max_file_lines` (default: 500), functions per file > 20, types per file > 10
- **Remediation:** Split into focused modules following single responsibility principle

### 7. Missing `impl Display` for Error Types

LLMs create error types without `Display`/`Error` impls, breaking the standard error contract.

- **Detection:** Heuristic comparison of aggregate counts `patterns.error_impl_count` vs `patterns.display_debug_count` to identify codebases likely containing `Error` impls without corresponding `Display` impls (does not currently report per-type violations)
- **Remediation:** Implement `Display` for every error type, consider `thiserror` crate

### 8. Missing Design Patterns

LLMs often skip idiomatic Rust patterns that experienced developers use automatically.

- **Detection:** `patterns.from_into_count`, `patterns.builder_count`, `patterns.newtype_count`
- **Threshold:** Flag public types without `From`/`Into` implementations when conversions are common
- **Remediation:** Implement `From<T>` for natural conversions, use builder pattern for complex construction

---

## Three-Phase Workflow

The core slop-prevention workflow mirrors [opd-ai/go-stats-generator](https://github.com/opd-ai/go-stats-generator): **Baseline → Gate → Remediate**.

### Phase 1: Pre-Generation Baseline

Before asking an LLM to generate or modify code, capture the codebase's current health as a quantified snapshot:

```bash
# Create a baseline snapshot before LLM changes
rust-stats-generator baseline create . --id "pre-llm-change" --label "Before LLM refactor"
```

This records the current state: complexity distributions, duplication levels, doc coverage, naming quality, organization metrics. The baseline is the contract: **the LLM's output must not degrade these numbers**.

For JSON-file-based workflows (no database):

```bash
# Export baseline as JSON
rust-stats-generator analyze . --format json --output baseline.json
```

### Phase 2: Post-Generation Gate

After the LLM produces code and it's written to disk, run regression detection:

```bash
# Generate current metrics
rust-stats-generator analyze . --format json --output current.json

# Compare against baseline
rust-stats-generator diff baseline.json current.json
```

This checks not just "does it compile" but:

- Did average cyclomatic complexity increase?
- Did duplication percentage rise?
- Did doc coverage drop?
- Did any new function exceed the complexity ceiling?
- Did naming quality scores degrade?
- Did maintenance burden indicators increase?

To **enforce** thresholds and block commits on regression:

```bash
# Enforce thresholds — exit code 1 on any violation
rust-stats-generator analyze . --enforce-thresholds \
  --max-complexity 10 \
  --min-doc-coverage 0.6
```

> **Note:** The CLI currently enforces three thresholds: `max_complexity` (flags when any function's cyclomatic complexity exceeds the value), `min_doc_coverage` (flags when overall doc coverage falls below the ratio), and `max_file_lines` (flags when files exceed the configured line limit via `organization.files_over_limit`). Other thresholds (`max_function_length`, `max_params`, `max_nesting_depth`) are computed and reported in the JSON output but are **not yet enforced** by `--enforce-thresholds`. See the [ROADMAP](../ROADMAP.md) for planned enforcement expansion.

### Phase 3: Post-Facto Remediation

For codebases that already contain LLM-generated slop, generate a structured remediation report:

```bash
# Generate full analysis as JSON
rust-stats-generator analyze . --format json --output slop-report.json
```

The JSON report becomes a **remediation work order** that an LLM can consume directly:

```
"Here is the analysis of my Rust codebase (attached: slop-report.json). For each 
function with cyclomatic_complexity > 10, refactor to reduce complexity. For each 
file in organization.files_over_limit, split into focused modules. Prioritize by 
maintenance burden score descending."
```

The LLM receives structured, actionable data — not vague instructions — and can systematically address each violation.

---

## LLM Integration Architecture

### Feedback Loop Design

```
┌─────────────────┐     ┌──────────────────────┐     ┌──────────────┐
│  LLM generates   │────▶│  rust-stats-generator  │────▶│  Violations?  │
│  Rust code       │     │  analyze + diff        │     │              │
└─────────────────┘     └──────────────────────┘     └──────┬───────┘
       ▲                                                     │
       │              ┌──────────────────────┐     yes       │  no
       └──────────────│  LLM remediates with  │◀─────────────┘   │
                      │  structured feedback   │                  ▼
                      └──────────────────────┘             ✅ Accept
```

The tool is designed so its **JSON output is the LLM's input** in a remediation loop. This is not incidental — it is the primary design goal.

### JSON Violation Schema (Proposed)

> **Status:** This is a **target design** for structured violation output. The current `analyze --format json` command outputs a `Report` object containing raw metrics; it does not include a `violations[]` array. The `--enforce-thresholds` flag currently prints violation messages to stderr and exits with code 1. The structured violation schema below is the planned format for a future `--violations` output mode. Wrapper tooling can derive this structure from the raw JSON report today. See the [ROADMAP](../ROADMAP.md) for the implementation timeline.

The planned violation format includes fields optimized for LLM consumption:

| Field | Type | Purpose |
|---|---|---|
| `file` | `string` | Exact file path so the LLM knows what to edit |
| `line` | `number` | Line number for precise location |
| `item_name` | `string` | Function/struct/trait name for context |
| `metric` | `string` | Which metric is violated (e.g., `cyclomatic_complexity`) |
| `actual_value` | `number` | Current measured value |
| `threshold` | `number` | The maximum allowed value |
| `severity` | `string` | `warning` or `violation` for prioritization |
| `suggestion` | `string` | Human/LLM-readable remediation hint |

#### Example Violation Entry

```json
{
  "file": "src/analyzer/complexity.rs",
  "line": 47,
  "item_name": "calculate_cognitive_complexity",
  "metric": "cyclomatic_complexity",
  "actual_value": 18,
  "threshold": 10,
  "severity": "violation",
  "suggestion": "Extract match arms into helper functions or use a dispatch table"
}
```

An LLM receiving this knows **exactly** what to fix, **where**, and **how much** improvement is needed.

#### Violation Categories

The CLI today enforces a small set of thresholds and reports them as **plain-text messages** (for example, flagging functions whose complexity exceeds `max_complexity`). The JSON examples in this document show the **intended** structured violation format that wrapper tooling can derive from the raw metrics.

To avoid confusion, this section distinguishes between **currently enforced** CLI thresholds and **planned / design** metrics that are not yet emitted as structured per-item violations.

**Currently enforced thresholds (CLI-level)**

These metrics are enforced by the CLI via threshold checks and plain-text output:

| Report Section | Violation Metric | Threshold Source | Status |
|---|---|---|---|
| `function_summary` | `max_complexity` | `max_complexity` (default: 10) | implemented |
| `documentation` | `coverage_ratio` | `min_doc_coverage` (default: 0.6) | implemented |
| `organization` | `files_over_limit` | `max_file_lines` (default: 500) | implemented |

**Planned / design-time violation mappings**

The following metrics are part of the architectural design for structured violation reporting, but are not yet enforced directly by the CLI. They are suitable for downstream tooling that post-processes the raw JSON report into per-item violations:

| Report Section | Violation Metric | Threshold Source | Status |
|---|---|---|---|
| `functions[]` | `cyclomatic_complexity` (per-function) | `max_complexity` (default: 10) | planned |
| `functions[]` | `cognitive_complexity` | Derived from `max_complexity` | planned |
| `functions[]` | `total_lines` | `max_function_length` (default: 30) | planned |
| `functions[]` | `param_count` | `max_params` (default: 5) | planned |
| `functions[]` | `max_nesting_depth` | `max_nesting_depth` (default: 4) | planned |
| `files[]` | `total_lines` | `max_file_lines` (default: 500) | planned |
| `naming` | `violation_rate` | Implicit (any naming violation is flagged) | planned |
| `duplication` | `duplication_ratio` | `min_similarity` (default: 0.8) | planned |
| `burden` | `unwrap_count`, `magic_numbers`, etc. | Trend-based regression detection (no fixed threshold) | planned / roadmap |

#### Full Report JSON Structure

The complete analysis output follows this schema (all fields are `Serialize`/`Deserialize`):

```json
{
  "generated_at": "2026-03-07T10:30:45Z",
  "root_path": "/path/to/project",
  "file_count": 42,
  "total_lines": 15000,

  "function_summary": {
    "total_functions": 320,
    "avg_complexity": 5.3,
    "max_complexity": 18,
    "most_complex_function": "process_data",
    "avg_lines": 12.4,
    "avg_params": 2.1,
    "async_count": 25,
    "generic_count": 15,
    "public_count": 180,
    "high_complexity_count": 8,
    "long_function_count": 12
  },

  "functions": [ "..." ],
  "structs": [ "..." ],
  "traits": [ "..." ],
  "files": [ "..." ],
  "documentation": { "..." },
  "naming": { "..." },
  "concurrency": { "..." },
  "patterns": { "..." },
  "duplication": { "..." },
  "organization": { "..." },
  "burden": { "..." },
  "module_deps": { "..." }
}
```

See the source types in `src/metrics/types.rs` and `src/metrics/report.rs` for the complete field-level schema.

#### Diff Result JSON Structure

The `diff` command produces a comparison result optimized for regression detection:

```json
{
  "baseline_id": "baseline.json",
  "current_id": "current.json",
  "regressions": [
    {
      "metric": "avg_complexity",
      "category": "complexity",
      "baseline_value": 5.2,
      "current_value": 6.8,
      "delta": 1.6,
      "pct_change": 30.77,
      "is_regression": true
    }
  ],
  "improvements": [ "..." ],
  "neutral": [ "..." ],
  "regression_count": 2,
  "improvement_count": 4,
  "health_delta": 2.0
}
```

Metrics compared in the diff:

| Metric | Category | Regression When |
|---|---|---|
| `avg_complexity` | complexity | Increases |
| `doc_coverage` | documentation | Decreases |
| `duplication_ratio` | duplication | Increases |
| `naming_violation_rate` | naming | Increases |
| `magic_numbers` | burden | Increases |
| `unwrap_count` | burden | Increases |

---

## CI/CD as Slop Firewall

The primary CI/CD integration point is `--enforce-thresholds`, which returns exit code 1 on any violation.

### GitHub Actions Example

```yaml
# .github/workflows/slop-gate.yml
name: Slop Prevention Gate

on:
  pull_request:
    paths: ['**/*.rs']

jobs:
  slop-gate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install rust-stats-generator
        run: cargo install rust-stats-generator

      - name: Run slop analysis
        run: |
          rust-stats-generator analyze . \
            --format json \
            --output current.json \
            --enforce-thresholds \
            --max-complexity 10 \
            --max-function-length 30 \
            --min-doc-coverage 0.6 \
            --skip-tests

      - name: Upload analysis report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: slop-report
          path: current.json
```

### Baseline Comparison in CI

```yaml
# .github/workflows/slop-regression.yml
name: Slop Regression Check

on:
  pull_request:
    paths: ['**/*.rs']

jobs:
  slop-regression:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install rust-stats-generator
        run: cargo install rust-stats-generator

      - name: Analyze current state
        run: |
          rust-stats-generator analyze . \
            --format json \
            --output current.json \
            --skip-tests

      - name: Check for regressions against baseline
        run: |
          rust-stats-generator diff .baseline.json current.json --format json > diff.json

      - name: Upload diff report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: slop-diff
          path: diff.json
```

### Pre-Commit Hook

```bash
#!/bin/sh
# .git/hooks/pre-commit
rust-stats-generator analyze . --enforce-thresholds --skip-tests 2>/dev/null
if [ $? -ne 0 ]; then
  echo "❌ Slop gate failed. Run 'rust-stats-generator analyze .' for details."
  exit 1
fi
```

### Configuration File for CI

```toml
# rust-stats-generator.toml — commit this to your repository
skip_tests = true
max_complexity = 10
max_function_length = 30
min_doc_coverage = 0.6
max_file_lines = 500
max_params = 5
max_nesting_depth = 4
enforce_thresholds = true
output_format = "json"
exclude_patterns = ["target/**"]
min_similarity = 0.8
```

> **Important:** CLI arguments always take precedence over config file values. The `--enforce-thresholds` flag defaults to `false` and `--format` defaults to `"console"`, so when using a config file you must also pass these flags explicitly on the command line, or they will be overridden by CLI defaults:

```bash
# Config file alone is not sufficient for enforce/format — pass flags explicitly:
rust-stats-generator analyze . --config rust-stats-generator.toml \
  --enforce-thresholds --format json
```

> Fields like `exclude_patterns` and `min_similarity` are defined in the config schema but are not yet wired into file discovery or duplication analysis. See the [ROADMAP](../ROADMAP.md) for planned config integration.

---

## Metric-to-Slop Mapping

Every metric produced by `rust-stats-generator` maps to a concrete slop pattern with a defined remediation action. No metric exists for vanity — if it's measured, there is a clear remediation path.

### Function-Level Metrics

| Metric | Slop Pattern | Remediation |
|---|---|---|
| `cyclomatic_complexity` | Overly complex logic | Extract helper functions, use early returns |
| `cognitive_complexity` | Hard-to-read code | Simplify nesting, use guard clauses |
| `total_lines` | God functions | Decompose into focused functions |
| `param_count` | Parameter bloat | Use builder pattern or config structs |
| `max_nesting_depth` | Deep nesting | Flatten with early returns, extract blocks |
| `has_doc_comment` = false | Undocumented public API | Add `///` doc comments |

### Struct-Level Metrics

| Metric | Slop Pattern | Remediation |
|---|---|---|
| `field_count` (high) | God structs | Split into focused types |
| `derives` (5+) | Derive spam | Remove unused derives |
| `method_count` (high) | God types | Extract trait interfaces, split impls |
| `has_doc_comment` = false | Undocumented types | Add `///` doc comments |

### Codebase-Level Metrics

| Metric | Slop Pattern | Remediation |
|---|---|---|
| `documentation.coverage_ratio` | Missing docs | Systematic doc comment pass |
| `naming.violation_rate` | Naming laziness | Rename to descriptive identifiers |
| `duplication.duplication_ratio` | Copy-paste code | Extract shared abstractions |
| `burden.unwrap_count` | Error handling neglect | Replace with proper error handling |
| `burden.magic_numbers` | Magic values | Extract to named constants |
| `burden.clone_count` | Clone proliferation | Restructure ownership |
| `burden.unsafe_count` | Unsafe sprawl | Minimize and document unsafe |
| `organization.files_over_limit` | God files | Split into modules |
| `concurrency.arc_count` + `mutex_count` | Over-locking | Use message passing or `RwLock` |

### Trend Metrics

| Metric | Slop Pattern | Remediation |
|---|---|---|
| `slope` > 0 for complexity | Creeping complexity | Targeted refactoring sprint |
| `slope` < 0 for doc_coverage | Documentation decay | Doc coverage improvement pass |
| `slope` > 0 for duplication | Growing duplication | Deduplication refactoring |

---

## Alignment with go-stats-generator

`rust-stats-generator` maintains **mission parity** with [opd-ai/go-stats-generator](https://github.com/opd-ai/go-stats-generator):

### Shared Philosophy

Both tools exist to make LLM-generated code **measurably accountable** to the same standards as expert-written code. They are not generic linters — they are purpose-built for the LLM-assisted development feedback loop.

### Workflow Compatibility

| Workflow Step | `go-stats-generator` | `rust-stats-generator` |
|---|---|---|
| Create baseline | `go-stats-generator baseline create . --id X` | `rust-stats-generator baseline create . --id X` |
| Analyze codebase | `go-stats-generator analyze . --format json` | `rust-stats-generator analyze . --format json` |
| Compare snapshots | `go-stats-generator diff base.json curr.json` | `rust-stats-generator diff base.json curr.json` |
| Enforce thresholds | `--enforce-thresholds` | `--enforce-thresholds` |
| Trend analysis | `go-stats-generator trend analyze` | `rust-stats-generator trend analyze` |

### JSON Schema Compatibility

Where metrics overlap, field names and structure match so tooling built for `go-stats-generator` works with minimal adaptation:

- `function_summary.avg_complexity` — Same field name, same semantics
- `documentation.coverage_ratio` — Same field name, same 0.0–1.0 scale
- `duplication.duplication_ratio` — Same field name, same 0.0–1.0 scale
- `naming.violation_rate` — Same field name, same 0.0–1.0 scale
- `burden.*` — Same category, compatible field names

### Rust-Extended Detection

In addition to parity, `rust-stats-generator` detects Rust-specific slop patterns that have no Go equivalent:

| Rust-Specific | Go Equivalent | Notes |
|---|---|---|
| `.clone()` density | N/A | Rust ownership model has no Go parallel |
| `unwrap()`/`expect()` abuse | `panic()` without `recover()` | Similar concept, different mechanics |
| `Box<dyn Trait>` overuse | `interface{}` overuse | Both are dynamic dispatch concerns |
| Derive spam | N/A | Rust-specific language feature |
| Lifetime annotation analysis | N/A | Rust-specific language feature |
| `unsafe` block density | N/A | Rust-specific safety model |
| Borrow checker appeasement | N/A | Rust-specific ownership model |
| Trait implementation analysis | Interface analysis | Analogous but Rust-specific metrics |

---

## Configuration Reference

### CLI Flags

| Flag | Default | Description |
|---|---|---|
| `--max-complexity` | `10` | Maximum cyclomatic complexity per function |
| `--max-function-length` | `30` | Maximum function length in lines |
| `--min-doc-coverage` | `0.6` | Minimum documentation coverage ratio (0.0–1.0) |
| `--enforce-thresholds` | `false` | Exit code 1 on any threshold violation |
| `--skip-tests` | `false` | Skip test files and modules |
| `--format` | `console` | Output format: `console`, `json`, `html` |
| `--output` | stdout | Output file path |
| `--config` | None | Path to TOML configuration file |

### Config File Fields

| Field | Default | Description |
|---|---|---|
| `max_complexity` | `10` | Maximum cyclomatic complexity |
| `max_function_length` | `30` | Maximum function length in lines |
| `min_doc_coverage` | `0.6` | Minimum doc coverage ratio |
| `max_file_lines` | `500` | Maximum lines per file |
| `max_params` | `5` | Maximum parameters per function |
| `max_nesting_depth` | `4` | Maximum nesting depth |
| `enforce_thresholds` | `false` | Enforce thresholds with exit code |
| `skip_tests` | `false` | Skip test files |
| `exclude_patterns` | `["target/**"]` | Glob patterns to exclude |
| `min_similarity` | `0.8` | Minimum similarity for Type 3 clone detection |

### Recommended Thresholds by Project Maturity

| Threshold | New Project | Established | Strict |
|---|---|---|---|
| `max_complexity` | 15 | 10 | 8 |
| `max_function_length` | 50 | 30 | 20 |
| `min_doc_coverage` | 0.4 | 0.6 | 0.8 |
| `max_file_lines` | 800 | 500 | 300 |
| `max_params` | 6 | 5 | 4 |
| `max_nesting_depth` | 5 | 4 | 3 |

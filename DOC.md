# TASK: Audit documentation accuracy across all markdown files and fix discrepancies between documented behavior and actual code.

## Execution Mode
**Autonomous action** — apply safe fixes directly, flag ambiguous issues for review.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Project
1. Read the project README to understand what the project does, who uses it, and what it promises.
2. Examine `Cargo.toml` for crate name, version, and dependencies.
3. Identify all markdown documentation files in the repository.
4. Discover whether the project uses auto-generated docs (look for generator signatures, `build.rs` directives, or `rustdoc` headers).

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --skip-tests --format json --output baseline.json --sections documentation,naming
```

### Phase 2: Audit and Fix
1. Extract documentation metrics from baseline JSON:
   - Overall doc coverage percentage
   - Per-module doc coverage
   - Undocumented `pub` symbols list
2. For each markdown file in the repository:
   - Verify code examples still compile and produce described output.
   - Check that referenced functions, types, and CLI flags exist in the codebase.
   - Confirm version numbers and feature claims match current implementation.
3. Classify each issue:
   - **SAFE_AUTO_FIX**: Typos, outdated function names, wrong flag names — fix directly.
   - **NEEDS_REVIEW**: Behavioral claims that may be intentionally aspirational — flag with `<!-- REVIEW: ... -->`.
   - **INFO_MISSING**: Documented feature exists but has no usage example — add example.
4. Apply SAFE_AUTO_FIX corrections directly. Mark NEEDS_REVIEW items with comments.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --skip-tests --format json --output post.json --sections documentation,naming
rust-stats-generator diff baseline.json post.json
```
Confirm: doc coverage did not decrease.

## Default Thresholds (calibrate to project)
- Minimum doc coverage: 80%
- All `pub` symbols should have `///` rustdoc comments
- All markdown code examples should reference existing symbols

## Issue Classification
| Category | Action | Example |
|----------|--------|---------|
| SAFE_AUTO_FIX | Fix directly | Wrong function name in example |
| NEEDS_REVIEW | Flag with comment | Performance claim without benchmark |
| INFO_MISSING | Add documentation | `pub` function without rustdoc |

## Markdown Fix Rules
- Do not modify auto-generated files.
- Preserve existing accurate content — only fix what is wrong or missing.
- When adding rustdoc, follow Rust convention: first sentence starts with the symbol name.
- For CLI flag documentation, verify against `--help` output.

## Output Format
```
[SAFE_AUTO_FIX] [file:line] — [what was wrong] -> [what was fixed]
[NEEDS_REVIEW] [file:line] — [claim] — [reason for uncertainty]
[INFO_MISSING] [symbol] — added rustdoc comment
Doc coverage: [before]% -> [after]%
```

## Tiebreaker
Fix the file with the lowest doc coverage first.

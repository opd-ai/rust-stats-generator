# TASK: Remove redundant test artifacts, consolidate duplicate test helpers, and clean up test infrastructure.

## Execution Mode
**Autonomous action** — execute all cleanup steps directly, no user approval between steps.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Test Infrastructure
1. Read the project README and understand its test strategy.
2. Discover the test framework and assertion library in use.
3. Identify existing test helper patterns: are there `test_helpers.rs` or `common.rs` files? Shared setup functions?
4. Note which modules have test files and how test fixtures are organized.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --format json --output pre-cleanup.json --sections duplication
```

### Phase 2: Cleanup
Execute these steps in order:

**Step 1 — Identify redundant test helpers:**
- Find duplicate test helper functions across `#[cfg(test)]` modules and `tests/` files.
- Identify test setup code that is copy-pasted between files.
- Flag test helpers that are defined but never called.

**Step 2 — Consolidate duplicate test helpers:**
- Use `.duplication.clone_pairs` to find test files with >30 duplicated lines.
- Extract shared code into module-level `mod tests` common helpers or a `tests/common.rs` file.
- Consolidate parameterized/loop-based test cases that differ only in inputs.

**Step 3 — Standardize test patterns** (match existing project conventions):
- Convert repetitive assertion blocks into parameterized/loop-based subtests.
- Replace manual setup/teardown with `Drop` impl or `tempfile::TempDir` patterns.
- Standardize error assertion patterns across test files.

**Step 4 — Remove stale test fixtures:**
- Identify test fixture files not referenced by any test.
- Remove unused fixtures (preserve all referenced ones).

Run `cargo test` after each step.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --format json --output post-cleanup.json --sections duplication
rust-stats-generator diff pre-cleanup.json post-cleanup.json
```

## Default Thresholds (test-appropriate)
- Duplication ratio: must not increase (target: <10%)
- All tests must remain passing

## Cleanup Rules
- Match the project's existing test helper and assertion patterns.
- If uncertain whether a fixture is used, leave it.
- Prefer `tempfile::TempDir` or `std::env::temp_dir()` over manual temp directory management.

## Output Format
```
Step 1: Found [N] redundant test helpers across [M] files
Step 2: Consolidated [N] duplicate test blocks across [M] files
Step 3: Converted [N] test functions to parameterized pattern
Step 4: Removed [N] unused test fixtures ([list])
Tests: PASS | Duplication: [before]% -> [after]%
```

## Tiebreaker
Prefer the action that consolidates the most duplicate code first.

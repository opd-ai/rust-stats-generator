# TASK: Identify and refactor the top 5–10 most complex **test** functions below test-appropriate complexity thresholds.

## Execution Mode
**Autonomous action** — refactor test functions, validate with tests and diff.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Test Strategy
1. Read the project README and discover the testing philosophy: unit-focused, integration-heavy, or property-based?
2. Identify the test framework in use (built-in `#[test]`, `rstest`, `proptest`, etc.).
3. Discover existing test conventions: how are helpers structured, do they use inner `mod tests` blocks, parameterized tests, integration test suites?
4. Note the assertion style — refactored tests must match existing patterns.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --format json --output baseline.json --sections functions --max-complexity 14 --max-function-length 60
rust-stats-generator analyze . --max-complexity 14 --max-function-length 60
```

### Phase 2: Refactor
1. Select the top 5–10 test functions exceeding thresholds (sorted by overall complexity descending).
2. For each target test function, apply test-appropriate refactoring matching the project's conventions:
   - Extract shared setup into test helper functions.
   - Convert repetitive assertions into parameterized/loop-based subtests.
   - Extract complex assertion logic into named helper functions.
   - Each extracted helper: <30 lines, cyclomatic <12 (tunable defaults).
   - Preserve all existing test coverage and pass/fail behavior.
3. Run `cargo test` after each refactoring.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --format json --output post.json --sections functions --max-complexity 14 --max-function-length 60
rust-stats-generator diff baseline.json post.json
```
Confirm: zero regressions, all target test functions now below thresholds.

## Default Thresholds (test-appropriate — ~50% relaxed vs. production)
| Metric | Warning | Critical |
|--------|---------|----------|
| Overall complexity | >15.0 | >22.0 |
| Cyclomatic complexity | >15 | >22 |
| Function length | >45 | >90 |
| Nesting depth | >5 | >7 |
| Extracted helper length | — | >30 |
| Extracted helper cyclomatic | — | >12 |

## Refactoring Rules
- **Parameterized tests**: preferred strategy — consolidate repetitive cases into a `Vec` of test inputs and loop over them, or use `rstest` if the project already depends on it.
- **Test helpers**: extract shared setup/teardown into named helper functions.
- **Assertion helpers**: extract complex assertion sequences into named helpers.
- Match the project's existing test naming and assertion patterns.
- Never change test coverage or pass/fail behavior.

## Output Format
```
[function] [file]: [old_complexity] -> [new_complexity] ([reduction_%])
  Extracted: [helper_1], [helper_2], ...
  Tests: PASS
```

## Tiebreaker
When complexity scores are tied, refactor the longest test function first.

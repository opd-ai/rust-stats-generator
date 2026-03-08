# TASK: Generate unit tests targeting the highest-complexity untested functions to achieve >=80% coverage.

## Execution Mode
**Autonomous action** — generate tests, validate coverage improvement.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Test Strategy
1. Read the project README to understand what the project does and its expected behavior.
2. Discover the test framework in use: built-in `#[test]`, `rstest`, `proptest`, etc.
3. Identify the project's existing test conventions: naming, assertion style, parameterized patterns, setup/teardown.
4. Note whether the project uses `#[should_panic]`, test modules, or integration test directories (`tests/`).
5. Check for existing test fixtures in any `testdata/` or `fixtures/` directories.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --skip-tests --format json --output baseline.json --sections functions
cargo test 2>&1 | tee coverage-baseline.txt
```

### Phase 2: Generate Tests
1. From baseline JSON, extract all functions sorted by cyclomatic complexity descending.
2. Cross-reference with `cargo test` output to identify untested or low-coverage modules.
3. Prioritize test generation (tunable defaults):
   - CRITICAL: cyclomatic >15, no test coverage → test first
   - HIGH: cyclomatic 9–15, partial coverage → add edge case tests
   - MEDIUM: cyclomatic 5–8, low coverage → add basic tests
4. For each target function, generate tests matching the project's conventions:
   - **Parameterized/loop-based tests** for functions with multiple input/output combinations.
   - **Error path tests** for functions that return `Result`.
   - **Boundary tests** for functions with numeric parameters.
   - **`None` input tests** for functions accepting `Option` or references.
5. Test conventions (match project's existing patterns):
   - Use the same assertion macros the project already uses (`assert_eq!`, `assert_matches!`, etc.).
   - Name tests `test_function_name_scenario` (Rust `snake_case`).
   - Use `#[should_panic]` or `assert!(result.is_err())` for error path tests.
   - Use nested `mod tests { ... }` blocks for unit tests within the same file.
   - Use `tests/` directory for integration tests.
6. Run `cargo test` after each test file.

### Phase 3: Validate
```bash
cargo test 2>&1 | tee coverage-post.txt
rust-stats-generator analyze . --skip-tests --format json --output post.json --sections functions
```
Confirm: coverage increased, all tests pass, no flaky tests.

## Default Coverage Targets (calibrate to project)
| Module Type | Target |
|-------------|--------|
| Core logic | >=80% |
| CLI commands | >=70% |
| Utility modules | >=80% |
| Reporter/output | >=60% |

## Test Generation Rules
- Only use testing framework(s) the project already depends on.
- Each test must be deterministic (no random data without fixed seeds, no time-dependent assertions).
- Each test must clean up after itself (temp files, resources).
- Test the `pub` API surface first, then critical non-`pub` functions.
- Do not test auto-generated code or trivial getters/setters.

## Test Quality Standards
- Each test has a clear, descriptive name.
- Error path tests verify both the error value and that no partial state leaked.
- Parameterized tests have at least 3 cases: happy path, edge case, error case.

## Output Format
```
[module]: coverage [before]% -> [after]%
  Added: [N] tests for [M] functions
  New tests: [test_name_1], [test_name_2], ...
Overall: [before]% -> [after]%
```

## Tiebreaker
Test the highest cyclomatic complexity function first. If tied, longest function.

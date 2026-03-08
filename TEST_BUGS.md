# TASK: Identify and fix bug-prone **test** functions using complexity metrics as risk indicators.

## Execution Mode
**Autonomous action** — analyze, fix test bugs, validate with tests and diff.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Test Strategy
1. Read the project README and understand the testing philosophy.
2. Discover the test framework in use and the project's assertion patterns.
3. Identify how the project handles test setup/teardown, resource cleanup, and parallel tests.
4. Note whether the project uses `Drop` for cleanup, temp directories (`tempfile::TempDir`), or manual cleanup patterns.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --format json --output baseline.json --sections functions,patterns
```

### Phase 2: Identify and Fix
1. Extract high-risk test functions (sorted by cyclomatic complexity descending). Tunable defaults:
   - CRITICAL: cyclomatic >30 OR nesting >7
   - HIGH: cyclomatic >22 OR nesting >6
   - MEDIUM: cyclomatic 15–22 OR nesting 5–6
2. For each high-risk test function, perform targeted review:
   - Error handling: are setup errors silently ignored? Missing `assert!` / `panic!` on setup failure?
   - Resource leaks: missing cleanup for temp files, threads, or test servers? Use `Drop` or `tempfile::TempDir`.
   - Race conditions: shared test state accessed without synchronization?
   - Flaky patterns: time-dependent assertions, hardcoded ports, file system assumptions?
   - Thread leaks: test threads or async tasks that outlive the test function?
3. For each confirmed bug, apply the minimal fix matching the project's test conventions:
   - Preserve existing test coverage and pass/fail semantics.
   - Use `Drop` impls or `tempfile::TempDir` for resource management.
4. Run `cargo test` after each fix.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --format json --output post.json --sections functions,patterns
rust-stats-generator diff baseline.json post.json
```

## Bug Risk Classification (test-appropriate — ~50% relaxed)
| Risk Level | Criteria | Action |
|------------|----------|--------|
| CRITICAL | cyclomatic >30, nesting >7, race condition | Fix immediately |
| HIGH | cyclomatic >22, nesting >6, resource leak | Fix in this pass |
| MEDIUM | cyclomatic 15–22, nesting 5–6 | Fix if clear solution exists |
| LOW | cyclomatic <15 | Skip unless obvious bug found |

## Common Test Bug Patterns
1. **Ignored setup errors**: `let f = File::create(path).unwrap()` where the error should fail the test with a message
2. **Missing cleanup**: temp files/servers not cleaned up via `Drop` or `tempfile::TempDir`
3. **Race in parallel tests**: shared `Vec`/`HashMap` modified in concurrently-running tests
4. **Flaky time assertions**: `thread::sleep` for synchronization instead of channels or `Arc<Mutex<T>>`
5. **Thread leak**: test thread blocks on channel after test function returns
6. **Panic in helper**: helper functions that `panic!` directly instead of returning `Result` or asserting with a message

## Output Format
```
[SEVERITY] [function] [file:line] — [bug description] -> [fix applied]
Tests: PASS
```

## Tiebreaker
Fix the test function with the highest cyclomatic complexity first. If tied, prefer deeper nesting.

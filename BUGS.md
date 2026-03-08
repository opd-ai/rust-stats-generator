# TASK: Identify and fix bug-prone functions using complexity metrics as risk indicators.

## Execution Mode
**Autonomous action** — analyze, fix bugs, validate with tests and diff.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Codebase
Before hunting bugs, learn the project's conventions:
1. Read the project README to understand its domain, users, and critical paths.
2. Discover the project's **error handling conventions**: Does it use `thiserror`/`anyhow`, typed `enum` error variants, `From` impls, or multi-return `Result`? Bug fixes must match.
3. Identify how the project handles `None` values, resource lifecycle (RAII / `Drop` trait), and concurrency (`Send + Sync`).
4. Note the test strategy: what testing patterns, assertion style, and coverage level exist.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --skip-tests --format json --output baseline.json --sections functions,patterns
```

### Phase 2: Identify and Fix
1. Extract high-risk functions (sorted by cyclomatic complexity descending). Thresholds are tunable defaults:
   - CRITICAL: cyclomatic >20 OR nesting >5
   - HIGH: cyclomatic >15 OR nesting >4
   - MEDIUM: cyclomatic 10–15 OR nesting 3–4
2. For each high-risk function, perform targeted code review using the project's own conventions as the standard:
   - Error handling: are errors silently ignored via `.unwrap()` or `let _ =`? Missing wrapping per project convention?
   - `None` pointer risks: `Option` unwrapped without checking?
   - Slice/map access: possible index-out-of-range? Prefer `.get()` over `[i]` for user-controlled indices.
   - Thread safety: shared variables accessed without synchronization (`Arc<Mutex<T>>`, `RwLock`)?
   - Resource leaks: generally prevented by RAII, but watch for `std::mem::forget()` or circular `Arc` references.
   - Concurrency patterns: missing context cancellation, channel sender dropped while receiver is still active?
3. For each confirmed bug, apply the minimal fix:
   - Preserve existing API contracts and behavior.
   - Match the project's error handling style.
   - Add `None`/bounds checks before access.
   - Rely on RAII / `Drop` for resource cleanup; use `defer`-equivalent patterns where needed.
4. Run `cargo test` after each fix.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --skip-tests --format json --output post.json --sections functions,patterns
rust-stats-generator diff baseline.json post.json
```
Confirm: zero new regressions, all fixes preserve existing test coverage.

## Bug Risk Classification (tunable defaults)
| Risk Level | Criteria | Action |
|------------|----------|--------|
| CRITICAL | cyclomatic >20, nesting >5, concurrency without sync | Fix immediately |
| HIGH | cyclomatic >15, nesting >4, error returns ignored | Fix in this pass |
| MEDIUM | cyclomatic 10–15, nesting 3–4 | Fix if clear solution exists |
| LOW | cyclomatic <10 | Skip unless obvious bug found |

## Fix Rules
- Only fix bugs with clear, deterministic solutions.
- Preserve existing functionality and API contracts.
- Maintain code style consistency with surrounding code and project conventions.
- Skip fixes that require architectural changes or unclear requirements.

## Common Bug Patterns
1. **Ignored errors**: `.unwrap()` on fallible operations where the error matters
2. **`None` dereference**: `Option` unwrapped without a prior check or proper `?` propagation
3. **Slice panic**: `slice[i]` without bounds check on user-controlled `i`; use `.get(i)` instead
4. **Map write to nil**: not applicable in Rust — the compiler prevents uninitialized map access
5. **Spawned task never joined**: task blocks on channel with no consumer, or sender dropped prematurely
6. **Resource leak**: generally handled by RAII / `Drop`, but `std::mem::forget()` or circular `Arc` references can leak
7. **Race condition**: `unsafe` shared mutable state, or `Arc<Mutex<T>>` deadlocks

## Output Format
```
[SEVERITY] [function] [file:line] — [bug description] -> [fix applied]
Tests: PASS
```

## Tiebreaker
Fix the function with the highest cyclomatic complexity first. If tied, prefer deeper nesting.

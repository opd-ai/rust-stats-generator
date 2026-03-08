# TASK: Identify and remove deprecated API usage and dead code (unreachable functions, unused types, orphaned constants/variables).

## Execution Mode
**Autonomous action** — remove dead code, replace deprecated APIs, validate with tests and diff.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Codebase
1. Read the project README to learn its domain, Rust edition, and compatibility guarantees.
2. Examine `Cargo.toml` for the Rust edition, minimum supported Rust version (MSRV), and all direct/indirect dependencies.
3. Identify `pub` API surface — `pub` functions, types, and traits that external consumers may depend on. These cannot be removed even if internally unused.
4. Note whether the project uses `#[cfg(...)]` feature flags, `build.rs` scripts, or procedural macros that may reference symbols not visible to static analysis.
5. Check for `#[link_name]`, `use` force-imports, or plugin patterns that create invisible references.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --skip-tests --format json --output pre-dead.json --sections functions,documentation
cargo clippy -- -D warnings
```

### Phase 2: Remove Dead Code and Deprecated APIs

**Step 1 — Detect deprecated API usage:**
- Search for `#[deprecated]` attributes in the project's own code to find self-deprecated symbols.
- Run `cargo clippy -- -D warnings` to surface deprecated stdlib and dependency calls.
- Look for `clippy::deprecated` lints and edition-specific deprecations (e.g., Rust 2021 edition changes).
- For each deprecated call, identify the replacement API and the Rust version/edition it requires.
- Only replace if the project's `Cargo.toml` edition/MSRV supports the replacement.

**Step 2 — Detect dead code:**
- Identify non-`pub` functions/methods with zero callers (exclude trait implementations, functions called via dynamic dispatch, and test helpers).
- Find non-`pub` types, traits, and structs with zero references.
- Find non-`pub` constants and variables with zero references.
- Detect unreachable code: branches after unconditional `return`/`panic!`/`std::process::exit`, always-false conditions.
- Flag unused function parameters (but only remove if safe — trait conformance may require them; replace with `_` where applicable).
- Look for `#[allow(dead_code)]` annotations hiding unused items — evaluate whether the item is truly needed.

**Step 3 — Classify and prioritize:**
| Priority | Category | Action |
|----------|----------|--------|
| CRITICAL | Deprecated APIs with security implications | Replace immediately |
| HIGH | Deprecated stdlib/crate calls flagged by `clippy` | Replace with modern equivalents |
| HIGH | Entire non-`pub` functions with zero callers | Remove |
| MEDIUM | Unused types/traits/constants | Remove |
| LOW | Unused parameters (trait-safe) | Replace with `_` |
| SKIP | `pub` symbols (public API) | Never remove — external consumers may depend on them |

**Step 4 — Execute removals:**
- Replace deprecated API calls with their modern equivalents, one module at a time.
- Remove dead functions/types/constants, starting with leaf symbols (no dependents).
- After removing a symbol, re-check its callers — removal may cascade (a helper used only by dead code is now also dead).
- Remove orphaned `use` imports after each file edit.
- Run `cargo build` after each file to catch compile errors immediately.
- Run `cargo test` after each module is complete.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --skip-tests --format json --output post-dead.json --sections functions,documentation
rust-stats-generator diff pre-dead.json post-dead.json
cargo clippy -- -D warnings
cargo test
```
Confirm: all tests pass, no new clippy warnings, function count decreased, doc coverage did not drop.

## Default Thresholds (calibrate to project)
| Metric | Target |
|--------|--------|
| Dead non-`pub` functions | 0 |
| Deprecated API calls | 0 |
| Unused non-`pub` types | 0 |
| Orphaned constants/vars | 0 |

## Safety Rules
- **Never remove `pub` symbols** — they are public API regardless of internal usage.
- **Never remove trait implementation methods** — even if not called directly, they fulfill a contract.
- **Preserve `#[cfg(...)]` gated files** — a symbol may appear unused but is active under a different feature flag or target.
- **Preserve `build.rs` and `#[proc_macro]` targets** — generated code may reference seemingly-dead symbols.
- **Check dynamic dispatch usage** — trait objects (`dyn Trait`) and the `Any` trait can create invisible references.
- **One module at a time** — compile and test after each module before moving to the next.

## Output Format
```
Deprecated APIs replaced: [N]
  [old::path -> new::path] x[count] ([file list])
Dead functions removed: [N] ([total lines removed])
Dead types removed: [N]
Dead constants/variables removed: [N]
Cascaded removals: [N] (symbols that became dead after initial removal)
Tests: PASS
Functions: [before] -> [after]
```

## Tiebreaker
When multiple dead symbols exist at the same priority, remove the one with the most lines first.

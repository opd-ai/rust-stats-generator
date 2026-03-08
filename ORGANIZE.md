# TASK: Reorganize codebase file structure using module cohesion/coupling metrics — move code between files without modifying logic.

## Execution Mode
**Autonomous action** — reorganize one sub-module at a time, validate with tests and diff.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Codebase
1. Read the project README to understand its domain and architecture.
2. List modules by inspecting the `src/` directory structure and identify the project's organizational philosophy: is it flat, layered, domain-driven, or hexagonal?
3. Discover existing conventions: how are files named? Do types get their own files? Are there `mod.rs` or `lib.rs` files with `//!` module documentation?
4. Identify any `include_str!` / `include_bytes!` macros or `build.rs` embeds that constrain file organization.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --skip-tests --format json --output baseline.json --sections packages,structs,interfaces,functions
```

### Phase 2: Identify and Reorganize
1. From baseline JSON, identify modules with poor organization (thresholds are tunable defaults):
   - Cohesion <0.3: CRITICAL — module serves too many unrelated purposes
   - Cohesion <0.5: HIGH — module would benefit from splitting
   - Coupling >0.7: module has too many external dependencies
2. Select the worst-scoring module (lowest cohesion first).
3. Analyze the module structure:
   - What types/functions are defined in each file?
   - Which symbols are related (share types, call each other)?
   - Are there files with mixed concerns?
4. Apply reorganization moves that respect the project's existing conventions:
   - **Group by concern**: move related functions/types into the same file.
   - **Split large files**: break files with >500 lines into focused files.
   - **Consolidate tiny files**: merge files with <50 lines into related files.
   - **Fix naming**: rename files to match their primary concern.
5. Move rules:
   - Only move entire top-level declarations.
   - Do NOT modify function bodies, signatures, or logic.
   - Update `use` imports and `mod` declarations as needed.
   - Preserve `mod.rs` or `lib.rs` as the module documentation file.
6. Run `cargo build` and `cargo test` after each reorganization.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --skip-tests --format json --output post.json --sections packages,structs,interfaces,functions
rust-stats-generator diff baseline.json post.json
```
Confirm: cohesion improved, zero test regressions, no logic changes.

## Default Thresholds (calibrate to project)
| Metric | Critical | Warning | Target |
|--------|----------|---------|--------|
| Module cohesion | <0.3 | <0.5 | >=0.5 |
| Module coupling | >0.7 | >0.5 | <0.5 |
| File size | >500 lines | >300 lines | <300 lines |
| Functions per file | >20 | >15 | <=15 |

## Move Rules
- Only move code — never modify logic, add features, or fix bugs.
- Each move must improve at least one metric.
- Preserve all existing `pub` API signatures and module paths.
- Document each move: `[symbol] [from_file] -> [to_file] — [reason]`

## Output Format
```
Module: [name] (cohesion: [before] -> [after])
Moves:
  [Type/Fn] [old_file] -> [new_file]
  ...
Tests: PASS
```

## Tiebreaker
Reorganize the module with the lowest cohesion score first. If tied, highest coupling.

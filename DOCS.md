# TASK: Fix all undocumented `pub` symbols and inaccurate rustdoc comments to achieve >=80% documentation coverage.

## Execution Mode
**Autonomous action** — apply all changes without prompting for approval. Skip auto-generated files.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Project
1. Read the project README to understand its purpose, domain, and API surface.
2. Examine `Cargo.toml` for crate name and module path.
3. List modules by inspecting the `src/` directory structure and identify `pub` API modules vs. internal modules.
4. Discover the project's existing rustdoc style: how existing comments are phrased, whether they document parameters, and whether they reference related symbols.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --skip-tests --format json --output baseline.json --sections documentation,naming --min-doc-coverage 0.80
rust-stats-generator analyze . --skip-tests --min-doc-coverage 0.80
```

### Phase 2: Fix Documentation
1. From baseline JSON, extract `.documentation` section:
   - List all modules with doc coverage below target.
   - List all undocumented `pub` symbols.
2. Process modules in priority order (most `pub` symbols first):
   - Add missing `//!` module-level doc comments for modules without module documentation.
   - Add `///` rustdoc comments to undocumented `pub` symbols.
   - Fix stale rustdoc that references renamed/removed functions or incorrect behavior.
3. Rustdoc conventions (match the project's existing style):
   - First sentence: `/// SymbolName ...` (starts with the symbol name).
   - Describe what the function does, not how it does it.
   - Document parameters and return values for complex signatures.
   - Document panic conditions if any.
4. Run `cargo test` after each module.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --skip-tests --format json --output post.json --sections documentation,naming --min-doc-coverage 0.80
rust-stats-generator diff baseline.json post.json
```
Confirm: doc coverage increased, zero regressions.

## Default Thresholds (calibrate to project)
| Metric | Target |
|--------|--------|
| Overall doc coverage | >=80% |
| Module-level doc | 100% |
| `pub` functions | >=80% |
| `pub` types | >=80% |

## Priority Rules
| Priority | Criteria |
|----------|----------|
| CRITICAL | `pub` symbol with no rustdoc at all |
| HIGH | Rustdoc exists but is stale/inaccurate |
| MEDIUM | Rustdoc exists but does not start with symbol name |
| LOW | Internal/non-`pub` symbol documentation |

## Skip Rules
- Do not modify auto-generated files.
- Do not modify test files for documentation purposes.
- Do not change function logic — documentation only.

## Output Format
```
[module]: [before]% -> [after]% doc coverage
  Added: [N] rustdoc comments ([list of symbols])
  Fixed: [N] stale rustdoc comments ([list of symbols])
  Created: //! module doc (if needed)
Overall: [before]% -> [after]%
```

## Tiebreaker
Process the module with the most undocumented `pub` symbols first. If tied, lowest current coverage first.

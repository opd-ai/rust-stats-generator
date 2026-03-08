# TASK: Identify and consolidate the top 5–10 most significant code clone groups in **test files** below test-appropriate duplication thresholds.

## Execution Mode
**Autonomous action** — deduplicate test code, validate with tests and diff.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Workflow

### Phase 0: Understand the Test Strategy
1. Read the project README and understand its testing philosophy.
2. Discover the test framework in use and existing test helper patterns.
3. Identify whether the project already uses parameterized tests, shared helpers, or `tests/common.rs` patterns.
4. Note the assertion style — consolidated tests must match existing conventions.

### Phase 1: Baseline
```bash
rust-stats-generator analyze . --format json --output baseline.json --sections duplication --min-block-lines 6 --similarity-threshold 0.80
rust-stats-generator analyze .
```

### Phase 2: Deduplicate
1. Extract `.duplication.clone_pairs` sorted by line count ascending (smallest first).
2. Classify clone groups:
   - CRITICAL: >=30 lines AND >=3 instances
   - HIGH: >=15 lines AND >=2 instances
   - MEDIUM: >=6 lines AND >=2 instances
3. For each clone group (starting with the shortest/simplest):
   - Choose the consolidation strategy:
     - **Parameterized test pattern**: preferred for test deduplication when clones differ only in inputs/outputs (use a `Vec` of cases and loop, or `rstest` if already in use).
     - **Extract test helper**: move shared setup/assertion into a named helper function.
     - **Extract to common module**: if shared across multiple test files, extract to `tests/common.rs` or a `mod tests_common` module.
   - Do NOT merge test cases that validate different conceptual behaviors.
4. Run `cargo test` after each consolidation.

### Phase 3: Validate
```bash
rust-stats-generator analyze . --format json --output post.json --sections duplication --min-block-lines 6 --similarity-threshold 0.80
rust-stats-generator diff baseline.json post.json
```

## Default Thresholds (test-appropriate)
| Metric | Target |
|--------|--------|
| Duplication ratio | <10% |
| Min block size | 6 lines |
| Similarity threshold | 0.80 |

> Test duplication threshold is relaxed to 10% (vs 5% production) since some test repetition aids clarity.

## Deduplication Rules
- Start with the shortest clone group per tier — simpler consolidations are safer.
- **Parameterized tests** are the preferred deduplication strategy for test code.
- Preserve all existing test coverage and pass/fail behavior.
- Each extracted helper must be <45 lines.

## Output Format
```
Clone group [N]: [file1:line]-[file2:line] ([M] lines, [K] instances)
  Strategy: [parameterized | extract helper | extract common module]
  Consolidated into: [new_helper_name]
  Tests: PASS
Duplication: [before]% -> [after]%
```

## Tiebreaker
Within each priority tier, consolidate the shortest clone group first.

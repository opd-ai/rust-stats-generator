# TASK: Execute autonomous iterative refactoring cycles on **test functions** until no test functions exceed complexity thresholds, then halt.

## Execution Mode
**Autonomous iterative loop** — self-terminating on success, regression, or max iterations.

## Prerequisite
```bash
which rust-stats-generator || cargo install --path . # or: cargo install rust-stats-generator
```

## Phase 0: Understand the Test Strategy
Before the first iteration:
1. Read the project README and discover the testing philosophy (unit-focused, integration-heavy, property-based?).
2. Identify the test framework, assertion style, and existing helper patterns.
3. Note conventions to respect: parallelism (Rust tests run parallel by default), `#[should_panic]`, parameterized patterns, cleanup style.

## Initialization
```bash
rust-stats-generator analyze . --format json --output iteration-0.json --sections functions --max-complexity 15 --max-function-length 45
```

## Per-Iteration Cycle (max 5 iterations)
For each iteration N:

1. **Identify target**: Select the single highest-complexity test function exceeding thresholds.
2. **Refactor**: Apply test-appropriate decomposition matching project conventions:
   - Convert to parameterized/loop-based subtests where applicable (preferred).
   - Extract setup/assertion helpers (<30 lines, cyclomatic <12).
   - Preserve all test coverage and pass/fail behavior.
   - Use descriptive test names.
3. **Test**: Run `cargo test` — halt loop if tests fail.
4. **Measure**:
   ```bash
   rust-stats-generator analyze . --format json --output iteration-N.json --sections functions --max-complexity 15 --max-function-length 45
   rust-stats-generator diff iteration-$((N-1)).json iteration-N.json
   ```
5. **Check termination conditions**:
   - **Success**: No remaining test functions exceed thresholds → halt.
   - **Regression**: Diff shows any metric worsening → halt with rollback warning.
   - **Max iterations**: N >= 5 → halt with remaining violations count.

## Default Thresholds (test-appropriate — ~50% relaxed)
| Metric | Maximum |
|--------|---------|
| Overall complexity | 15.0 |
| Cyclomatic complexity | 15 |
| Function length | 45 lines |
| Nesting depth | 5 |
| Extracted helper length | 30 lines |
| Extracted helper cyclomatic | 12 |

## Termination Conditions
| Condition | Action |
|-----------|--------|
| No violations remain | Halt — SUCCESS |
| Tests fail after refactoring | Halt — revert last change |
| Diff shows regression | Halt — revert last change |
| 5 iterations reached | Halt — report remaining violations |
| No improvement in iteration | Halt — report remaining violations |

## Output Format (per iteration)
```
ITERATION [N]:
  Target: [function] in [file] (complexity: [score])
  Strategy: [parameterized | extract helper | decompose]
  Refactored: [old] -> [new] ([reduction]%)
  Extracted: [helper_1], [helper_2]
  Tests: PASS
  Remaining violations: [count]
```

## Recovery
If tests fail: revert (`git checkout -- <modified files>`), log the failure, halt immediately.

## Tiebreaker
Refactor the highest-complexity test function. If tied, choose the longest.

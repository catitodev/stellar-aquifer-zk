# Task: KARST — Anomaly Detection Agent

## Objective
Implement agent that monitors reading patterns and flags outliers and fraud.

## Files
- `crates/aquifer-agent/src/karst/main.rs`

## Requirements
- Maintain rolling history per producer (configurable window)
- Compute z-score for each new reading
- Flag outliers: z-score > KARST_ZSCORE_THRESHOLD (default: 3.0)
- Detect sensor tampering: identical readings repeated >= 5x
- Detect impossible jumps: delta > 5 standard deviations in one step
- Detect flat line: no variation for > 24h
- Escalate via webhook within 1 minute of detection
- False positive rate < 5%

## Acceptance Criteria
- [ ] Correctly flags z-score outliers
- [ ] Detects all three fraud patterns
- [ ] Escalation webhook sent within 60s
- [ ] Tests with known-anomaly datasets
- [ ] False positive rate validated on test dataset

## Dependencies
- Shared module

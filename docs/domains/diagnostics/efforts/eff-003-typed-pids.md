---
id: OBD-EFF-003
type: effort
domain: diagnostics
status: closed
owner: Jared
base: d22152f1860ee9f932abb074a5071c64dd5b9578
review: yes
members: [OBD-PLAN-003]
---
# Typed standard PID support

## Outcome
The live GUI recognizes typed Mode 01 readings and preserves their meaning across vehicle discovery and rescan.

## Done When
1. The seven advertised R53 parameters are checked on the connected car, valid replies appear with meaningful labels and units, and MAF remains excluded where unsupported.

## Members
- OBD-PLAN-003 — Core decoding, typed telemetry, GUI display and live rescan — coded (42da8cc)

## Closure
- Review: gpt-6.3-astra, 2026-12-18. Ready with fixes.
- Local evidence: docs/evidence/typed-pids.md (untracked)
- Remediation: dash 152fbaf retained cached readings with per-PID status, delayed retries and checked for cancellation at the rescan commit boundary.
- Remaining findings: None open. The native GUI needed a quiet interval on warm restart. Transient sensor failure and cancellation precisely during the final request were not forced on the car.
- Closed: accepted by Jared, 2026-12-18: "ship"

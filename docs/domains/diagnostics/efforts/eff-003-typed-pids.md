---
id: OBD-EFF-003
type: effort
domain: diagnostics
status: closing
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
None.

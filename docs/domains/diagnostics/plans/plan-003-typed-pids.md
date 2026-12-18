---
id: OBD-PLAN-003
type: plan
domain: diagnostics
status: proposed
owner: Jared
effort: OBD-EFF-003
release_scope: [unresolved]
applies_to: [diagnostics]
depends_on: [OBD-REQ-002]
external_dependencies: []
supersedes: []
superseded_by: []
---
# Verify and display typed PIDs

## Outcome and Scope
Execute with superpowers-core:executing-plans. Verify 0101, 0103, 0113, 0114, 0115, 011C and 0120 in the native GUI. Retain the current recording format, scalar gauges and manual diagnostic scan boundary.

## Governing Records
- OBD-EFF-003 — docs/domains/diagnostics/efforts/eff-003-typed-pids.md
- OBD-REQ-002 FR-2 and AC-2, the shared decoding boundary and the scan modes design §§9–10.
- Jared, 2026-12-18, “GO” on oxygen sensor decoding, typed verification and display, labels and units and a live R53 rescan.

### Global Constraints
Hybrid verification per both AGENTS.md files. Keep serial requests session-owned and VINs local. No new tests.

## Steps
- [x] Decode the Mode 01 oxygen sensor presence mask and two voltage PIDs in core protocol/pid.rs. Verify widths, signal names, states and units through the real consumer.
- [x] Pin core in dash Cargo.toml and Cargo.lock. In mode_runner lifecycle and snapshot retain structured readings through verification, telemetry and rescan. Check the persisted PID set after rescan.
- [x] In apps/obd2-gui use existing numeric channels plus optional display text for structured readings. Exercise the native GUI and browser scenarios.

## Dependencies and Risks
A fresh remote build requires the pinned core revision. A failed or cancelled rescan must preserve prior capabilities.

### Review Focus
Typed values and malformed replies, disconnected data, unit conversion, unsupported MAF, cache and rescan consistency, numeric recording compatibility.

## Verification
Locked workspace builds, tests, formatting, Clippy, core VIN scan, GUI build and browser suite, native R53 rescan.

## Completion Evidence
Core 42da8cc and dash 5253303 passed locked builds, formatting, Clippy, the core VIN scan and 839 Rust tests with one ignored. The frontend build and nine browser scenarios passed. The R53 returned all seven readings in the native GUI. A fresh Rescan kept 18 supported PIDs, one unsupported MAF and zero unverified. The GUI showed MIL off, closed loop, B1S1 and B1S2 voltages, OBD compliance and support page 21. No full fault scan was requested.

## Open Questions
None.

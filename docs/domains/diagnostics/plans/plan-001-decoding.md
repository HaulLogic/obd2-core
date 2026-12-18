---
id: OBD-PLAN-001
type: plan
domain: diagnostics
status: proposed
owner: Jared
effort: OBD-EFF-001
release_scope: [unresolved]
applies_to: [diagnostics]
depends_on: [OBD-REQ-001, OBD-SPEC-001]
external_dependencies: []
supersedes: []
superseded_by: []
---
# Integrate shared decoders

> Use superpowers-core:executing-plans to implement this plan task by task.

## Outcome and Scope
- Outcome: Both clients receive the same validated vehicle data.
- Architecture: Session owns diagnostics. Dash owns scheduling and presentation.
- Tech stack: Rust, Cargo, Tauri and TypeScript.
- Included: OBD-SPEC-001 scope across the core and dash checkouts.
- Excluded: Experimental probes, publication and live vehicle changes.

## Governing Records
- OBD-EFF-001 — `docs/domains/diagnostics/efforts/eff-001-decoding.md` — the effort this plan is a member of.
- OBD-REQ-001 — `docs/domains/diagnostics/requirements/req-001-decoding.md` — user outcome.
- OBD-SPEC-001 — `docs/domains/diagnostics/specs/spec-001-decoding.md` — data and errors.

### Global Constraints
Preserve the Session boundary, git revision pin, existing tests and probe gates. Each task implements only the cited behavior.

## Steps

### Task 1: Core protocol and session
**Files:**
- Modify: `obd2-core/crates/obd2-core/src/adapter/elm_codec.rs`, `adapter/elm327.rs`, `protocol/dtc.rs`, `protocol/mod.rs`, `session/mod.rs`, `session/enhanced.rs`, `session/modes.rs`.
- Create: `obd2-core/crates/obd2-core/src/protocol/gm.rs`.

**Interfaces:**
- Consumes: Existing routed requests and vehicle specifications.
- Produces: Typed DTC reads by status and target, shared Class 2 and Mode 22 decoders.

**Governing:** OBD-SPEC-001 Interfaces, OBD-REQ-001 AC-1.
**Verification:** Existing commands in AGENTS.md and consumer UAT.

- [x] Check multiple replies, empty acknowledgement, selector-bearing and short payloads against current decoder paths.
- [x] Move shared transformations into core and validate before converting.
- [x] Build the locked workspace, run existing tests and scan for VINs.
- [x] Commit core locally and use that revision in dash.

### Task 2: Dashboard consumers
**Files:**
- Modify: `Cargo.toml`, `Cargo.lock`, `crates/obd2-dash/src/session_runner.rs`, `gm_class2.rs`, `gm_enhanced.rs`, `profiles/gm/lly.rs`, `mode_runner/diagnostic.rs`, `mode_runner/lifecycle.rs`, `mode_runner/snapshot.rs`, `apps/obd2-gui/src-tauri/src/snapshot_dto.rs` and `apps/obd2-gui/src/App.tsx`.

**Interfaces:**
- Consumes: Task 1 Session and GM operations.
- Produces: Diagnostic results and view state for both clients.

**Governing:** OBD-SPEC-001 Error Behavior, OBD-REQ-001 AC-1 and AC-2.
**Verification:** Existing commands in AGENTS.md and consumer UAT.

- [x] Follow successful, unavailable and failed fault reads to each view.
- [x] Delegate decoding, preserve partial results and associate frames only with the reported fault.
- [x] Check the locked build, existing suites and mock TUI. Record any pending hardware verification.
- [x] Commit dashboard changes locally.

## Dependencies and Risks
- Dependency: Task 2 needs the local core commit before the git pin can advance.
- Risk: A remote build requires that commit to be available upstream.

### Review Focus
- CAN counts and repeated legacy messages remain distinct.
- An empty acknowledgement confirms a clear.
- Short payloads fail before scaling.
- A selector byte may also be valid data.
- A failed request cannot clear the last known faults.

## Verification
Preserve project checks and exercise the mock TUI under AGENTS.md. Jared accepts UAT.

## Completion Evidence
Task 1 at obd2-core 4dddf90 passed the locked build, 452 workspace tests and VIN scan. Task 2 at obd2-dash ba4fae6 passed the locked build, GUI build and nine browser checks. The mock TUI displayed a waiting state followed by three empty fault responses and a confirmed empty result. On macOS the emulator option used a fixed baud rate and the pseudo-terminal rejected that operation. The ordinary serial option with `--baud 0` opened the same emulator. The TUI identified the Malibu, retained P0171 and P0420 from Mode 03, and displayed an incomplete scan when Modes 07 and 0A returned NO DATA. Native HaulLogic Core and Desktop checks used a local Cargo override. Physical vehicle and GUI interruption acceptance remain pending.

After remediation at core 65330c2 and dash d1ab2d1, the same checks passed, including 387 dashboard workspace tests with one ignored, 311 HaulLogic Core tests with one ignored, and 72 Desktop tests. Mixed responder and partial rescan observations are in the local verification evidence.

## Open Questions
None.

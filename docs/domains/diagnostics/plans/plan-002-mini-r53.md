---
id: OBD-PLAN-002
type: plan
domain: diagnostics
status: proposed
owner: Jared
effort: OBD-EFF-002
release_scope: [unresolved]
applies_to: [diagnostics]
depends_on: [OBD-REQ-002]
external_dependencies: []
supersedes: []
superseded_by: []
---
# Integrate the R53 vehicle definition

> Use superpowers-core:executing-plans for the shared core and dashboard work.

## Outcome and Scope
Recognize the documented 2006 R53 in both clients using the existing Rust Session, YAML definitions and dashboard metadata. No new manufacturer requests or control operations.

## Governing Records
- OBD-EFF-002 — `docs/domains/diagnostics/efforts/eff-002-mini-r53.md` — the effort this plan is a member of.
- OBD-REQ-002 — `docs/domains/diagnostics/requirements/req-002-mini-r53.md` — R53 outcome.
- Program matrix CAP-OBD-ID and COMP-DASH-PROF. Existing vehicle data in the dashboard manual and W11B16 database seed.

### Global Constraints
Preserve existing VIN matches, protocol detection, generic fallback and hardware gates. Use the hybrid verification mode in AGENTS.md.

## Steps

### Task 1: Core vehicle definition
**Files:** `obd2-core/crates/obd2-core/src/specs/embedded/`, `vehicle/mod.rs` and `session/mod.rs`.
**Interfaces:** VIN and existing vehicle catalogue to a matched Session profile.
**Governing:** OBD-REQ-002 AC-1.
**Verification:** Locked workspace checks, VIN scan and observation through dash.
- [x] Match the hatchback descriptor and year, carry the W11B16 metadata and verify the selected year.
- [x] Build and commit core for the dashboard dependency pin.

### Task 2: Dashboard integration
**Files:** Dash Cargo manifest and lockfile, dashboard mock, database seed, session runner, mode runner, GUI snapshot conversion and manual.
**Interfaces:** Session profile to the existing dashboard vehicle and signal displays.
**Governing:** OBD-REQ-002 AC-2.
**Verification:** Workspace checks, GUI build and existing browser scenarios, mock console and serial emulator where available.
- [x] Surface the R53 identity and use standard vehicle readings and engine thresholds.
- [x] Verify with the real dashboard and record hardware gaps.

### Task 3: Live R53 connection and polling
**Files:** Core `adapter/elm327.rs`, dash `session_runner.rs` and `main.rs`, Cargo pin and lockfile, `MANUAL.md`.
**Governing:** OBD-REQ-002 FR-2 and AC-2. Jared directed the three fixes on 2026-12-18 after the ignition-on, engine-off check.
**Verification:** Hybrid checks from both AGENTS.md files. Exercise the same USB adapter and car across the twentieth polling cycle. Compare ISO initialization, the ECU support bitmap, request counts and RPM intervals. Keep VINs out of tracked evidence.
- [x] Preserve the ISO 9141 session established by the successful PID discovery request and keep adapter wakeups.
- [x] Use the matched R53's advertised standard PIDs and keep the 72-request Mode 05 sweep out of its periodic polling. Preserve explicit diagnostics and other vehicles' policies.
- [x] Reconnect and measure live traffic, including fault and readiness scans.

## Dependencies and Risks
Dash pins the local core revision. The remote needs that revision before a fresh checkout can build.

### Review Focus
- Distinguish the hatchback from the convertible, base model and GP.
- Resolve the model year without changing the ambiguous raw VIN decoder.
- Keep automatic bus discovery and avoid assuming transmission or manufacturer services.
- Preserve existing dashboard threshold precedence.

## Verification
Use the project hybrid policy, unchanged automated suites and consumer UAT.

## Completion Evidence
The core definition at 502df00 passed 452 workspace tests and the VIN scan. The dashboard passed 387 workspace tests with one ignored, the GUI build and nine browser scenarios. Both locked builds and Clippy completed. An isolated mock and serial emulator showed the 2006 R53 name, W11B16 and diagnostic results. An unseeded US hatchback retained an unknown gearbox. The convertible and 2005 hatchback did not select this profile. Physical vehicle and native GUI UAT were pending at that point.

On 2026-12-18 the real R53 with ignition on and engine off identified correctly with core 843c8eb. Dash 43310fb removed all six unadvertised polls and the automatic Mode 05 sweep. Over 47 RPM readings the maximum gap fell to 2.45 s from 14.18 s in the temporary connection-only build. Readiness and fault scans still ran. Dash b2db435 recovered automatically on the second attempt after a warm restart. The first serial adapter initialization failure now gets a 14 s quiet retry interval before the vehicle is identified. Port open errors retain the shorter delay. The existing suites passed with 452 core and 387 dashboard tests and one ignored. See `docs/evidence/mini-live.md` locally.

## Open Questions
None.

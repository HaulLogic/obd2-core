---
id: OBD-REQ-001
type: requirement
domain: diagnostics
status: proposed
owner: Jared
release_scope: [unresolved]
applies_to: [diagnostics]
depends_on: []
external_dependencies: []
supersedes: []
superseded_by: []
---
# Consistent vehicle interpretation

## Scope
- Included: Shared standard and proven GM decoding for the terminal and GUI.
- Excluded: Experimental probes, actuator enablement and publishing.

## Business Requirements
1. BR-1 — A diagnostic response has one interpretation across clients.

## Functional Requirements
1. FR-1 — Core validates responses and interprets faults, signals and associated frames. Dash chooses work and presents results including incomplete scans.

## Acceptance Criteria
1. AC-1 — Given the same vehicle reply, both clients use core for codes and values. Verify through the existing Rust suites and mock client.
2. AC-2 — When a fault request fails, the user can distinguish failure from a successful empty scan. Verify through the diagnostic views.

## Dependencies
The Session API and design matrix P-04 and COMP-DASH-PROF.

## Evidence
Jared, 2026-12-17: "It seems that decoding should happen in core" followed by "GO" on the cross-repository review recommendation.

## Open Questions
None.

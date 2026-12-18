---
id: OBD-REQ-002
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
# 2006 MINI Cooper S identification

## Scope
The 2006 Cooper S R53 hatchback and existing OBD-II diagnostics.

## Business Requirements
1. BR-1 — Identify the requested supercharged MINI independently of the generic vehicle fallback.

## Functional Requirements
1. FR-1 — Use the shared core vehicle catalogue and existing W11B16 reference data.
2. FR-2 — Keep diagnostics within the capabilities supported by the connected vehicle.

## Acceptance Criteria
1. AC-1 — A matching 2006 R53 VIN resolves to the Cooper S and W11B16. Different MINI body styles and years cannot select that definition.
2. AC-2 — The dashboard presents R53 identity and standard readings through the existing session and mock paths.

## Dependencies
Existing Session, embedded vehicle catalogue, dashboard database and standard PID discovery.

## Evidence
Jared, 2026-12-17, “Add support for Mini Cooper 2006 S (R53)”.

## Open Questions
None.

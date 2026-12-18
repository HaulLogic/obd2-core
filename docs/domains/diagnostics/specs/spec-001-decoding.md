---
id: OBD-SPEC-001
type: specification
domain: diagnostics
status: proposed
owner: Jared
release_scope: [unresolved]
applies_to: [diagnostics]
depends_on: [OBD-REQ-001]
external_dependencies: []
supersedes: []
superseded_by: []
---
# Vehicle response decoding boundary

## Scope
- Approved goal: Use core as the vehicle decoder across clients.
- Included: Standard DTCs, Mode 02 and 04 handling, identification, readiness, GM Class 2 status and LLY signal conversion.
- Excluded: New vehicle families, active tests and recording format changes.
- Builder's discretion: Rust helper names, buffer reuse and internal organization.

### Implementation boundary
- Allowed changes: Core protocol, adapter and session code, dash profile adapters, session runner, mode runner, GUI diagnostic presentation and dependency pin.
- Forbidden changes: Live control commands, new dependencies and test changes.

**No-invention declaration:** Implement only the cited behavior inside this boundary. A missing execution path, architecture, API, persistence flow, provider behavior or product solution needs the owner's requirement or decision record. Record open choices and continue independent work.

## Governing Records
- OBD-REQ-001 — `docs/domains/diagnostics/requirements/req-001-decoding.md` — FR-1 and AC-1 through AC-2.
- `../HAULLOGIC-MASTER-DESIGN-MATRIX.md` — P-04, P-11 and COMP-DASH-PROF.

## Inputs and Outputs
| Name | Direction | Type or shape | Constraints |
| --- | --- | --- | --- |
| Response | input | Service, target and bytes | Honor bus framing and declared length |
| Reading | output | Typed fault or signal and raw data | Preserve available source, status and units |

## States and Transitions
| From | Trigger | Guard | To | Observable effect |
| --- | --- | --- | --- | --- |
| Scanning | Responses collected | Confirmed results | Complete | Display codes or confirmed empty |
| Scanning | Read failure | Insufficient coverage | Incomplete | Show gaps and retain observed codes |

## Interfaces
| Interface | Participants | Contract |
| --- | --- | --- |
| Session | Core to dash | Typed fault reads, validated payloads and existing target routing |
| Profile | Core to dash | Shared GM decoding preserves selected bytes and class status |

### Dependency map
| Node ID | Node type | Authority refs | Provides | Consumes | Hard prerequisites |
| --- | --- | --- | --- | --- | --- |
| FND-1 | Foundation | OBD-REQ-001 | Core decoding | Response bytes | Foundation root |
| FEAT-1 | Feature | OBD-REQ-001 | Diagnostic views | Decoded results | FND-1 |

## Error Behavior
| Condition | Observable response | Recovery or retry |
| --- | --- | --- |
| Invalid or missing response | Decode error or no data | Preserve failures for the current scan and allow another scan |

## Verification Obligations
1. V-1 — Verify OBD-REQ-001 AC-1 and AC-2 with existing checks and the real dashboard. Hardware-dependent observations remain pending until exercised.

No scaffold seam is complete until its cited evidence is observed.

## Evidence
Jared, 2026-12-17: "It seems that decoding should happen in core" followed by "GO" on the cross-repository review recommendation.

## Open Questions
None.

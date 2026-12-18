# diagnostics

Prefix `OBD`. Vehicle responses and diagnostic results.

## Requirements

| ID | Title | Status | Summary |
| --- | --- | --- | --- |
| [OBD-REQ-001](requirements/req-001-decoding.md) | Consistent vehicle interpretation | proposed | One interpretation across dashboard clients. |
| [OBD-REQ-002](requirements/req-002-mini-r53.md) | 2006 MINI Cooper S identification | proposed | Identify the supercharged hatchback. |

## Decisions

None yet.

## Specifications

| ID | Title | Status | Summary |
| --- | --- | --- | --- |
| [OBD-SPEC-001](specs/spec-001-decoding.md) | Vehicle response decoding boundary | proposed | Validated core responses and incomplete scans. |

## Plans

| ID | Title | Status | Summary |
| --- | --- | --- | --- |
| [OBD-PLAN-001](plans/plan-001-decoding.md) | Integrate shared decoders | proposed | Update core and the two clients. |
| [OBD-PLAN-002](plans/plan-002-mini-r53.md) | Integrate the R53 vehicle definition | proposed | Integrate core and the dashboard. |
| [OBD-PLAN-003](plans/plan-003-typed-pids.md) | Verify and display typed PIDs | proposed | Decode oxygen sensors and carry typed readings through rescan. |

## Efforts

| ID | Title | Status | Summary |
| --- | --- | --- | --- |
| [OBD-EFF-001](efforts/eff-001-decoding.md) | Shared vehicle decoding | closing | Deliver shared decoding across both repositories. |
| [OBD-EFF-002](efforts/eff-002-mini-r53.md) | 2006 MINI Cooper S R53 support | closing | Recognize the R53 in core and dash. |
| [OBD-EFF-003](efforts/eff-003-typed-pids.md) | Typed standard PID support | building | Verify and display the seven R53 parameters. |

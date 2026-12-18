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

## Efforts

| ID | Title | Status | Summary |
| --- | --- | --- | --- |
| [OBD-EFF-001](efforts/eff-001-decoding.md) | Shared vehicle decoding | closing | Deliver shared decoding across both repositories. |
| [OBD-EFF-002](efforts/eff-002-mini-r53.md) | 2006 MINI Cooper S R53 support | building | Recognize the R53 in core and dash. |

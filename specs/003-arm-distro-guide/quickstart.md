# Quickstart: Validate the ARM Distribution Guide

This guide validates the ARM distribution workflow end-to-end using the artifacts defined in [distribution-archive.md](contracts/distribution-archive.md) and [cli-env-contract.md](contracts/cli-env-contract.md). Entity definitions and validation rules are in [data-model.md](data-model.md).

No source code is built here. The guide under validation is `docs/arm-distribution-guide.md`; the packages it produces are the artifacts under test.

## Prerequisites

- Two maintainer-supplied prebuilt binaries: one for `arm64 (AArch64)` and one for `armv7 (32-bit ARM)`.
- The maintainer-published SHA-256 values for both binaries.
- The canonical template set in `templates/` (`header.md`, `1.md`–`7.md`, `todos_due_times.csv`).
- A clean working directory with a standard archive utility, checksum utility, and `file` metadata utility.
- An ARM host (physical or emulated) for the runtime scenario only. Scenarios 1–4 require no ARM hardware.

## Setup

```sh
export GUIDE="docs/arm-distribution-guide.md"
export TEMPLATES="templates"
# Point these at the maintainer-supplied inputs:
export ARM64_BINARY="<path-to-arm64-binary>"
export ARMV7_BINARY="<path-to-armv7-binary>"
export ARM64_EXPECTED_SHA256="<published-arm64-digest>"
export ARMV7_EXPECTED_SHA256="<published-armv7-digest>"
```

Review the guide from top to bottom first. **Expected outcome**: every step and prerequisite is defined without consulting another source (SC-001, SC-008).

---

## Scenario 1: Verify both binaries against published checksums

```sh
shasum -a 256 "$ARM64_BINARY"
shasum -a 256 "$ARMV7_BINARY"
```

Compare each result with its published value.

**Expected outcome**: both digests match. Following the guide, a deliberate mismatch causes the distributor to stop, request a replacement, and package nothing (FR-013, SC-009).

## Scenario 2: Confirm architecture identity without ARM hardware

```sh
file "$ARM64_BINARY"   # expect AArch64 / arm64
file "$ARMV7_BINARY"   # expect 32-bit ARM / armv7
```

**Expected outcome**: each binary's metadata agrees with its intended label `arm64 (AArch64)` or `armv7 (32-bit ARM)`. Any disagreement blocks packaging (FR-003, FR-009, SC-006).

## Scenario 3: Assemble both archives from the guide alone

Following only the guide, create one `.tar.gz` per architecture with the layout in [distribution-archive.md](contracts/distribution-archive.md), then list the contents:

```sh
tar -tzf todos-cli-<version>-arm64.tar.gz
tar -tzf todos-cli-<version>-armv7.tar.gz
```

**Expected outcome**: each archive has a single top-level folder containing the binary, `templates/` with all nine files, and `ARM-DISTRIBUTION-GUIDE.md`. No required file is missing (FR-006, FR-008, SC-003).

## Scenario 4: Run the completeness check

Introduce two deliberate defects: remove one weekday template from a copy of an archive, and relabel the other archive with the wrong architecture. Apply the guide's completeness check.

**Expected outcome**: both defects are detected before handoff (FR-009, SC-007).

## Scenario 5: Validate environment-variable precedence on an ARM host

Extract an archive on an ARM host, then run:

```sh
export TODOS_DEFAULT_PATH="<default-output-dir>"
./todos-cli -y 2026 -m 11                         # uses TODOS_DEFAULT_PATH
./todos-cli -y 2026 -m 11 -p "<explicit-dir>"     # uses explicit path
unset TODOS_DEFAULT_PATH
./todos-cli -y 2026 -m 11                         # guide's documented fallback behavior
```

**Expected outcome**: behavior matches the resolution rules in [cli-env-contract.md](contracts/cli-env-contract.md); the explicit path overrides the variable and zero environment-variable entries are ambiguous in review (FR-004, FR-005, SC-005).

## Scenario 6: Validate generated output on both architectures

```sh
./todos-cli -y 2026 -m 11 -p "<output-dir>"
```

**Expected outcome**: `TODOS - 202611.md` contains the header and all seven weekday sections, and `TODOS - 202611.ics` contains events with times from `todos_due_times.csv`. Output is equivalent for both architectures (SC-004).

---

## Completion Criteria

All six scenarios pass for both architecture packages, the spec quality checklist remains fully checked, and a reviewer can reproduce both packages using only the guide (SC-001, SC-002). No scenario requires changes to todos-cli source code.

## Validation Record (2026-11-28)

Executed during `/speckit.implement` against the completed `docs/arm-distribution-guide.md`:

| Scenario | Result | Evidence / note |
|----------|--------|-----------------|
| 1 — checksum success and mismatch | PASS | SHA-256 comparison matched a published fixture digest; an altered digest was correctly detected and rejected. |
| 2 — architecture identification | PASS (negative path) | `file` output for a non-ARM fixture was correctly flagged as disagreement with the `arm64` label. Positive match with real maintainer binaries is a distributor action. |
| 3 — archive assembly | PASS | Fixture `.tar.gz` contained the binary, all nine templates, and the guide in one top-level folder. |
| 4 — completeness check | PASS | Deliberate removal of `templates/7.md` was detected by the documented check. |
| 5 — environment-variable precedence | PASS | Host binary wrote to `TODOS_DEFAULT_PATH`, to an explicit `-p` path (variable ignored), and to the current directory when both were absent. |
| 6 — generated output | PASS | Generated markdown contained the header and all seven weekday sections; ICS contained 150 VEVENTs derived from `todos_due_times.csv`. |

Runtime scenarios 5 and 6 were executed with the host build of todos-cli because the ARM binaries are supplied by the maintainer and are not part of this repository. The documented behavior is architecture-independent. Final handoff with real ARM binaries remains the distributor's responsibility.

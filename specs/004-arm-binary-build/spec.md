# Feature Specification: ARM Binary Generation Guide

**Feature Branch**: `005-arm-binary-build`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "Add to the distribution guide the way to generate the arm 64 and 32 bits binaries"

## Clarifications

### Session 2026-11-28

- Q: How should the guide tell distributors to generate the ARM binaries? → A: Cross-build locally from source using the project's standard build tooling.
- Q: Where should the guide assume a distributor obtains the source tree they will cross-build from? → A: A fresh checkout of the project repository pinned to a stated release version.
- Q: How should the guide require a distributor to publish a generated binary's checksum so the packaging step can verify it? → A: Produce a checksum file beside the binary in the local staging folder and use it for the packaging check.

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - Generate a 64-bit ARM Binary from the Guide (Priority: P1)

As a software distributor, I need the distribution guide to tell me how to generate a todos-cli binary for `arm64 (AArch64)` myself, so that I am not dependent on receiving a prebuilt copy from the maintainer. The guide must cover prerequisites, settings, and how to confirm the result really targets 64-bit ARM.

**Why this priority**: This is one of the two explicit generation capabilities requested; without it a distributor cannot produce the 64-bit artifact independently.

**Independent Test**: A distributor with a clean environment follows only the guide's `arm64` generation section and produces a binary that is labeled `arm64 (AArch64)` and whose own metadata confirms a 64-bit ARM target. The path is usable without generating the 32-bit binary first.

**Acceptance Scenarios**:

1. **Given** a distributor with the documented prerequisites, **When** they follow the `arm64` generation section, **Then** a runnable `arm64 (AArch64)` binary is produced.
2. **Given** the generated binary, **When** its metadata is checked as described in the guide, **Then** it is confirmed to target 64-bit ARM.
3. **Given** the generation section, **When** the distributor reads its settings, **Then** every environment variable required for this path is listed with its purpose and expected value.
4. **Given** a failed `arm64` generation attempt, **When** the distributor follows the guide's failure guidance, **Then** they know exactly what to correct or where to report the failure.

---

### User Story 2 - Generate a 32-bit ARM Binary from the Guide (Priority: P1)

As a software distributor, I need the distribution guide to tell me how to generate a todos-cli binary for `armv7 (32-bit ARM)` myself, with the same level of detail as the 64-bit path.

**Why this priority**: The request explicitly names both 32-bit and 64-bit ARM; omitting either path would leave the distribution incomplete.

**Independent Test**: A distributor with a clean environment follows only the guide's `armv7` generation section and produces a binary labeled `armv7 (32-bit ARM)` whose metadata confirms a 32-bit ARM target, without needing the `arm64` path.

**Acceptance Scenarios**:

1. **Given** a distributor with the documented prerequisites, **When** they follow the `armv7` generation section, **Then** a runnable `armv7 (32-bit ARM)` binary is produced.
2. **Given** the generated binary, **When** its metadata is checked as described in the guide, **Then** it is confirmed to target 32-bit ARM.
3. **Given** the generation section, **When** the distributor compares the `armv7` and `arm64` paths, **Then** the differences in settings are explicit and the labels are unambiguous.
4. **Given** a failed `armv7` generation attempt, **When** the distributor follows the guide's failure guidance, **Then** they know exactly what to correct or where to report the failure.

---

### User Story 3 - Integrate Generated Binaries into the Distribution Workflow (Priority: P2)

As a software distributor, I need the generation instructions to sit inside the existing distribution guide and feed directly into its checksum, packaging, and completeness-check steps, so that a binary I generate can be handed off with the same confidence as a maintainer-supplied one.

**Why this priority**: Generation is only useful if the resulting binary flows cleanly into the already-documented distribution process; otherwise the guide produces two disconnected workflows.

**Independent Test**: A reviewer follows the guide from generation through packaging using only the guide and produces an archive that passes the existing completeness check, with a checksum file beside the generated binary matching the packaged binary.

**Acceptance Scenarios**:

1. **Given** a generated binary for either architecture, **When** the distributor continues with the guide's packaging steps, **Then** the binary is placed in the documented archive layout with the canonical templates and the guide.
2. **Given** a generated binary, **When** the distributor records its checksum as instructed, **Then** the recorded value matches the binary that is actually packaged.
3. **Given** the updated guide, **When** a reviewer reads it end to end, **Then** the generation steps do not contradict the existing prebuilt-binary, verification, or completeness-check steps.
4. **Given** a distributor who already has maintainer-supplied binaries, **When** they read the guide, **Then** they can still follow the original path unchanged.

---

### Edge Cases

- What happens when a required build prerequisite is missing? The guide must state how to recognize the missing prerequisite and what to do before retrying.
- What happens when generation succeeds for one architecture but fails for the other? The two paths must remain independent so one failure does not block or invalidate the other.
- What happens when a required build-time environment variable is unset? The guide must describe the resulting behavior and the correct value to set.
- What happens when a generated binary's metadata does not match the intended architecture label? The guide must instruct the distributor not to package it.
- What happens when a distributor has no ARM hardware to test the generated binary? The guide must provide a verification method that does not require the hardware.
- What happens when the same source produces a binary with a new checksum? The guide must instruct the distributor to update the checksum file in the staging folder and use the new value before handoff.

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: The guide MUST provide end-to-end instructions for locally cross-building a `arm64 (AArch64)` todos-cli binary from the project source using the project's standard build tooling.
- **FR-002**: The guide MUST provide end-to-end instructions for locally cross-building a `armv7 (32-bit ARM)` todos-cli binary from the project source using the project's standard build tooling.
- **FR-003**: The guide MUST enumerate every environment variable required by the generation paths, stating for each its name, purpose, expected value, and whether it is build-time or run-time scope.
- **FR-004**: The guide MUST list all prerequisites for local cross-building — including a fresh checkout of the project repository pinned to a stated release version, the project's standard build tooling, and any target-support components — and state how to verify each one is present.
- **FR-005**: The guide MUST use the canonical labels `arm64 (AArch64)` and `armv7 (32-bit ARM)` consistently and map each generation path to exactly one label.
- **FR-006**: The guide MUST include a verification step that confirms a generated binary targets the intended architecture without requiring ARM hardware.
- **FR-007**: The guide MUST require a checksum file to be produced beside each generated binary in the local staging folder and used by the downstream packaging check to verify the binary before handoff.
- **FR-008**: The guide MUST connect the generation steps to the existing packaging, template-bundling, and completeness-check steps so the result is a valid distribution archive.
- **FR-009**: The guide MUST explicitly bound support to the two named Linux ARM targets and state that other ARM variants and operating systems are not covered.
- **FR-010**: The generation instructions MUST be added to the existing distribution guide document, not delivered as a separate standalone document.
- **FR-011**: The guide MUST preserve the existing maintainer-supplied prebuilt binary path as an alternative to generating binaries.
- **FR-012**: The guide MUST state the required action when generation fails or when a generated binary does not match its intended architecture label.

### Key Entities *(include if feature involves data)*

- **Generation Prerequisite**: A tool or input that must be present before generation. Attributes: name, purpose, verification method.
- **Build-Time Environment Variable Entry**: A documented setting for generation. Attributes: name, purpose, expected value, scope (build time), effect per architecture.
- **Generated ARM Binary**: The output of a generation path. Attributes: canonical architecture label, source version, checksum, verification status.
- **Distribution Guide**: The existing guide document being extended. Attributes: generation section, prebuilt-binary path, verification steps, packaging steps.
- **Distribution Package**: The existing handoff artifact. Attributes: target label, binary (generated or supplied), canonical template set, guide, completeness status.

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: 100% of distributors following the updated guide from a clean environment generate both a working `arm64 (AArch64)` and a working `armv7 (32-bit ARM)` binary on their first attempt without external assistance.
- **SC-002**: A distributor can generate both binaries in under 30 minutes using only the guide.
- **SC-003**: 100% of generated binaries are confirmed to target the intended architecture by the guide's verification step.
- **SC-004**: In a review of the guide, 0 of the documented generation environment-variable entries are ambiguous about their purpose, value, or scope.
- **SC-005**: 100% of generated binaries packaged for distribution have a recorded checksum that matches the packaged binary before handoff.
- **SC-006**: 95% of testers can correctly distinguish the `arm64` and `armv7` generation paths and their outputs without asking for clarification.
- **SC-007**: 90% of testers report that the updated guide is sufficient on its own to generate and package both binaries.
- **SC-008**: 100% of archives built from generated binaries pass the guide's existing completeness check.

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- The generation instructions are added to the existing distribution guide (`docs/arm-distribution-guide.md`) rather than published as a new document.
- The target operating system remains Linux on ARM, and the canonical labels `arm64 (AArch64)` and `armv7 (32-bit ARM)` established by the existing guide are reused unchanged.
- Generation is optional: distributors who already receive maintainer-supplied binaries continue to use that path unchanged.
- A distributor starts from a fresh checkout of the project repository pinned to a stated release version and can install the documented local cross-build prerequisites in a clean environment.
- No todos-cli source code or CLI behavior changes are part of this feature; only the distribution guide is updated.
- Checksums of generated binaries are recorded by the distributor who generates them in a checksum file beside the binary in the staging folder, which the packaging check reads.
- The existing template set and archive layout remain unchanged; generation only replaces the source of the binary inside them.

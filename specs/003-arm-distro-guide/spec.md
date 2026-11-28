# Feature Specification: ARM Distribution Guide

**Feature Branch**: `004-arm-distro-guide`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "As a software distributor I want to distribute ARM 64 bits and ARM 32 bits copies of todos-cli. I neeed a guide about how to generate both distributions, with the env variables to set, and what templates to include in the distribution"

## Clarifications

### Session 2026-11-28

- Q: What package layout should the guide require for each ARM distribution? → A: One compressed archive per architecture; binary, templates, and guide in a single top-level folder.
- Q: Where should the guide assume a distributor gets the todos-cli copy they will package for ARM? → A: Prebuilt binaries supplied by the project maintainer for each architecture.
- Q: How should the guide require a distributor to verify a maintainer-supplied binary before packaging it? → A: Compare each binary against a checksum published by the maintainer.
- Q: Which names should the guide use to label the two ARM artifacts so distributors can tell them apart unambiguously? → A: arm64 (AArch64) and armv7 (32-bit ARM).
- Q: What should the guide instruct a distributor to do when a supplied binary's checksum does not match the maintainer's published value? → A: Stop and request a replacement from the maintainer; do not package the binary.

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

### User Story 1 - Produce Both ARM Distributions from One Guide (Priority: P1)

As a software distributor, I need a single guide that walks me end-to-end through producing a distributable copy of todos-cli for both 64-bit ARM and 32-bit ARM. The guide clearly labels the two target architectures so I can identify, name, and hand off each artifact correctly without guessing which is which.

**Why this priority**: This is the core value of the request — without a complete, unambiguous path to both artifacts, the distributor cannot fulfill the distribution request at all.

**Independent Test**: A distributor with no prior project-specific knowledge follows only the guide and produces two distinct, correctly labeled distributions (one for 64-bit ARM, one for 32-bit ARM). This can be tested by having an independent reviewer reproduce both outputs from the guide alone.

**Acceptance Scenarios**:

1. **Given** a distributor with a clean environment and the guide, **When** the distributor follows the 64-bit ARM path, **Then** a complete, runnable 64-bit ARM distribution is produced.
2. **Given** a distributor with a clean environment and the guide, **When** the distributor follows the 32-bit ARM path, **Then** a complete, runnable 32-bit ARM distribution is produced.
3. **Given** both distributions have been produced, **When** the distributor reviews the artifacts, **Then** each artifact is unambiguously identified by its target architecture (64-bit vs 32-bit ARM).
4. **Given** a distributor following only the guide, **When** they reach any step, **Then** no step requires knowledge not supplied earlier in the guide.

---

### User Story 2 - Configure the Required Environment Variables (Priority: P2)

As a software distributor, I need the guide to enumerate every environment variable I must set when producing and preparing each distribution, including what each variable controls, the value to use for each architecture, and whether it applies during preparation or when the distributed copy is run.

**Why this priority**: Missing or misconfigured environment variables are the most likely cause of a distribution that is assembled but does not behave correctly for recipients, so this is essential to a usable deliverable.

**Independent Test**: A reviewer can read the guide's environment-variable section and configure a clean environment for both target architectures without consulting any other source; the runtime default-output-path variable is correctly set and its precedence relative to an explicitly supplied output path is understood.

**Acceptance Scenarios**:

1. **Given** the guide, **When** the distributor inspects the environment-variable section, **Then** every variable required to prepare or run each distribution is listed with its purpose and expected value.
2. **Given** a variable is listed, **When** the distributor reads its entry, **Then** the guide states whether it is needed during preparation, at run time, or both.
3. **Given** no explicit output path is supplied when running the distributed copy, **When** the documented default-output-path variable is set, **Then** the generated file is written to that location.
4. **Given** an explicit output path is supplied when running the distributed copy, **When** the documented default-output-path variable is also set, **Then** the explicit path takes precedence, as stated in the guide.

---

### User Story 3 - Bundle the Correct Templates in Each Distribution (Priority: P3)

As a software distributor, I need the guide to state exactly which template files must be included in each ARM distribution and where they must be placed, so that a recipient can generate a correctly structured monthly TODOS file out of the box on either architecture.

**Why this priority**: A runnable copy without its template set cannot produce the intended output, making the distribution functionally incomplete for recipients.

**Independent Test**: A reviewer assembles a package using only the guide's template inventory and placement instructions, then runs the distributed copy for a given month and confirms the generated file contains the header and all seven weekday sections with the expected due-time data.

**Acceptance Scenarios**:

1. **Given** the guide, **When** the distributor reads the template inventory, **Then** the complete set of required template files is named and each file's role is described.
2. **Given** a package assembled for either architecture, **When** its contents are checked against the guide, **Then** every required template file is present in the documented location.
3. **Given** a distributed copy with the required templates present, **When** it is run for any month, **Then** the generated TODOS file contains the header and all seven weekday sections.
4. **Given** a required template is absent from a package, **When** the distributor performs the guide's completeness check, **Then** the omission is detected before the package is handed off.

---

### Edge Cases

- What happens when a distributor has no physical ARM hardware available to test a produced distribution? The guide must describe a way to confirm that each artifact targets the intended architecture and is complete without relying on owning the hardware.
- How does the guide handle a distributor who needs only one of the two architectures? Each architecture path must be usable independently, without requiring the other to be produced first.
- What happens when the default-output-path environment variable is unset at run time? The guide must state the resulting behavior and how to avoid it by supplying an explicit output path.
- How does the guide handle future or alternative ARM variants (for example a different 32-bit ARM revision)? The guide must state the supported 32-bit target explicitly and note that other variants are outside the supported set.
- What happens if a distributor changes the content of a bundled template? The guide must state that the distributed template set is the canonical set and that modifications change generated output.
- What happens when a maintainer-supplied binary's checksum does not match the published value? The guide must instruct the distributor to stop, request a replacement, and not package or hand off that binary.

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: The guide MUST provide end-to-end instructions for producing a distributable copy of todos-cli for 64-bit ARM starting from the maintainer-supplied 64-bit ARM binary.
- **FR-002**: The guide MUST provide end-to-end instructions for producing a distributable copy of todos-cli for 32-bit ARM starting from the maintainer-supplied 32-bit ARM binary.
- **FR-003**: The guide MUST identify each target architecture explicitly using the canonical labels `arm64 (AArch64)` for 64-bit ARM and `armv7 (32-bit ARM)` for 32-bit ARM, consistently across artifact names and guide text.
- **FR-004**: The guide MUST enumerate every environment variable required to prepare or run each distribution, stating for each its name, purpose, expected value, and whether it applies during preparation, at run time, or both.
- **FR-005**: The guide MUST document the runtime default-output-path environment variable (`TODOS_DEFAULT_PATH`) and its precedence relative to an explicitly supplied output path.
- **FR-006**: The guide MUST list the complete canonical template set that must be included in every distribution: `header.md`, `1.md`, `2.md`, `3.md`, `4.md`, `5.md`, `6.md`, `7.md`, and `todos_due_times.csv`.
- **FR-007**: The guide MUST describe the role of each required template file, including the weekday-to-file mapping (`1.md` Monday through `7.md` Sunday), the header template, and the due-times data file.
- **FR-008**: The guide MUST require one compressed archive per architecture containing the runnable copy, the template set, and the guide in a single top-level folder, with the template files placed beside the runnable copy so that the copy can locate them at run time.
- **FR-009**: The guide MUST include a completeness check that lets a distributor verify, before handoff, that each compressed archive contains every required template in the documented location and targets the intended architecture.
- **FR-010**: The guide MUST be self-contained for a distributor with no prior project-specific build knowledge, defining any prerequisite it assumes.
- **FR-011**: The guide MUST state the supported 32-bit ARM target and explicitly bound the supported architecture set so that a distributor does not assume unsupported variants are covered.
- **FR-012**: The guide MUST be written as a standalone document that can be included with each distribution.
- **FR-013**: The guide MUST explain how a distributor obtains the maintainer-supplied prebuilt binary for each architecture, compares it against the checksum published by the maintainer, and confirms it corresponds to the intended target before packaging. If the checksum does not match, the guide MUST instruct the distributor to stop, request a replacement from the maintainer, and not package the binary.

### Key Entities *(include if feature involves data)*

- **Distribution Guide**: The standalone document being delivered. Attributes: target audience (software distributor), covered architectures (64-bit ARM, 32-bit ARM), environment-variable inventory, template inventory, verification steps.
- **Distribution Package**: One per supported architecture. Attributes: target architecture label (`arm64 (AArch64)` or `armv7 (32-bit ARM)`), runnable copy of todos-cli, bundled template set, included guide, completeness status.
- **Template Set**: The files bundled into every package. Attributes: `header.md` (month header), `1.md`–`7.md` (weekday sections, Monday through Sunday), `todos_due_times.csv` (weekday due-time data).
- **Environment Variable Entry**: A documented variable. Attributes: name, purpose, expected value, scope (preparation / run time / both), precedence rules where applicable.

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: 100% of distributors following the guide from a clean environment produce both a working 64-bit ARM and a working 32-bit ARM distribution on their first attempt without external assistance.
- **SC-002**: A distributor can complete both distributions in under 30 minutes using only the guide.
- **SC-003**: 100% of produced distributions contain every required template file in the documented location.
- **SC-004**: When run for any month, both distributions generate a TODOS file containing the header and all seven weekday sections, with no missing content, in 100% of test cases.
- **SC-005**: In a review of the guide, 0 of the documented environment-variable entries are ambiguous about their purpose, value, or scope.
- **SC-006**: 95% of testers can correctly identify which artifact is 64-bit ARM and which is 32-bit ARM without asking for clarification.
- **SC-007**: The guide's completeness check detects 100% of deliberately introduced omissions (missing template or mislabeled architecture) before handoff.
- **SC-008**: 90% of testers report that the guide is sufficient on its own, with no need for outside documentation.
- **SC-009**: 100% of distributed packages contain only binaries whose checksum matched the maintainer-published value before handoff.

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- The deliverable requested is the distribution guide itself; distributors receive prebuilt ARM binaries from the project maintainer and the guide covers verifying and packaging them, not compiling them.
- The target environment is Linux on ARM. Other operating systems on ARM are out of scope for the first version of the guide.
- The canonical label `armv7 (32-bit ARM)` refers to a single 32-bit ARM Linux target (armv7-class). The guide names that target explicitly and notes that other 32-bit ARM revisions are not covered.
- A distribution is one compressed archive per architecture containing the runnable copy of todos-cli, the template set, and the guide in a single top-level folder; installer-based or package-manager-based delivery is out of scope.
- The canonical template set to bundle is the set already used by todos-cli: `header.md`, `1.md` through `7.md`, and `todos_due_times.csv`.
- `TODOS_DEFAULT_PATH` is the documented runtime environment variable used as the default output location when no explicit output path is provided.
- No change to todos-cli's runtime behavior or CLI contract is in scope; this feature is documentation and distribution guidance only.
- Distributors may produce either architecture independently; the guide does not require both to be produced in a single session.

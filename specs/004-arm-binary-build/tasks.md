---

description: "Task list for ARM Binary Generation Guide feature"
---

# Tasks: ARM Binary Generation Guide

**Input**: Design documents from `/specs/004-arm-binary-build/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: No automated test tasks are included — the feature specification does not request tests and no source code is written. Verification tasks execute the runnable scenarios in `quickstart.md`.

**Organization**: Tasks are grouped by user story to enable independent implementation and verification of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- Deliverable edited: `docs/arm-distribution-guide.md`
- Design documents: `specs/004-arm-binary-build/`
- No source, manifest, test, or cargo config files are modified

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the existing guide structure and the contracted build interface.

- [X] T001 Confirm current headings and cross-references in `docs/arm-distribution-guide.md` against the placement rules in `specs/004-arm-binary-build/contracts/guide-update-contract.md`
- [X] T002 [P] Confirm target names, environment variable names, and commands in `specs/004-arm-binary-build/contracts/arm-build-contract.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Create the insertion point and shared prerequisite content every story depends on. No story work begins until complete.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Insert the "Generate the binaries yourself (optional)" section between Prerequisites and Archive layout in `docs/arm-distribution-guide.md`, renumbering later sections and fixing internal cross-references per `specs/004-arm-binary-build/contracts/guide-update-contract.md`
- [X] T004 Add the prerequisite list with read-only verification checks and the pinned source checkout instruction to the new section in `docs/arm-distribution-guide.md` (FR-004)
- [X] T005 Add a pointer from the Prerequisites section to the new optional generation section in `docs/arm-distribution-guide.md`
- [X] T006 Add the statement that generation is optional and the maintainer-supplied prebuilt path remains unchanged to the new section in `docs/arm-distribution-guide.md` (FR-011)

**Checkpoint**: Guide structure and shared prerequisites are in place — user story work can begin.

---

## Phase 3: User Story 1 - Generate a 64-bit ARM Binary (Priority: P1) 🎯 MVP

**Goal**: The guide tells a distributor how to locally cross-build and verify an `arm64 (AArch64)` binary.

**Independent Test**: A reviewer follows only the `arm64` path in `docs/arm-distribution-guide.md` and obtains a binary whose metadata confirms a 64-bit ARM target, without using the `armv7` path (FR-001, FR-006, SC-003).

### Implementation for User Story 1

- [X] T007 [US1] Add the `arm64 (AArch64)` canonical label and `aarch64-unknown-linux-gnu` target mapping to the new section in `docs/arm-distribution-guide.md` (FR-005)
- [X] T008 [US1] Add the `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER` setting and target-specific release build command to `docs/arm-distribution-guide.md` (FR-001, FR-003)
- [X] T009 [US1] Add `arm64` metadata verification and failure guidance to `docs/arm-distribution-guide.md` (FR-006, FR-012)

### Verification for User Story 1

- [X] T010 [P] [US1] Verify `arm64` content against Scenarios 2, 3 and 4 in `specs/004-arm-binary-build/quickstart.md`

**Checkpoint**: User Story 1 is complete and independently verifiable (MVP).

---

## Phase 4: User Story 2 - Generate a 32-bit ARM Binary (Priority: P1)

**Goal**: The guide tells a distributor how to locally cross-build and verify an `armv7 (32-bit ARM)` binary with equal detail.

**Independent Test**: A reviewer follows only the `armv7` path in `docs/arm-distribution-guide.md` and obtains a binary whose metadata confirms a 32-bit ARM target, without using the `arm64` path (FR-002, FR-006, SC-006).

### Implementation for User Story 2

- [X] T011 [US2] Add the `armv7 (32-bit ARM)` canonical label and `armv7-unknown-linux-gnueabihf` target mapping to the new section in `docs/arm-distribution-guide.md` (FR-005)
- [X] T012 [US2] Add the `CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER` setting and target-specific release build command to `docs/arm-distribution-guide.md` (FR-002, FR-003)
- [X] T013 [US2] Add `armv7` metadata verification, failure guidance, and an explicit comparison with the `arm64` settings in `docs/arm-distribution-guide.md` (FR-006, FR-012)

### Verification for User Story 2

- [X] T014 [P] [US2] Verify `armv7` content against Scenarios 2, 3 and 4 in `specs/004-arm-binary-build/quickstart.md`

**Checkpoint**: Both user stories are independently usable.

---

## Phase 5: User Story 3 - Integrate Generated Binaries into the Distribution Workflow (Priority: P2)

**Goal**: Generated binaries flow into the existing checksum, packaging, and completeness steps without changing them.

**Independent Test**: A reviewer follows generation through packaging using only the guide and produces an archive that passes the existing completeness check with a matching staged checksum file (FR-007, FR-008, SC-005, SC-008).

### Implementation for User Story 3

- [X] T015 [US3] Add `SHA256SUMS` creation beside each generated binary in the staging folder to `docs/arm-distribution-guide.md` (FR-007)
- [X] T016 [US3] Add onward pointers from the generation section to the renumbered checksum, packaging, and completeness-check sections in `docs/arm-distribution-guide.md` (FR-008)
- [X] T017 [US3] Add the error contract table for missing prerequisites, build failure, metadata mismatch, and stale checksum to `docs/arm-distribution-guide.md` (FR-012)

### Verification for User Story 3

- [X] T018 [P] [US3] Verify checksum handoff and prebuilt-path preservation against Scenarios 5 and 6 in `specs/004-arm-binary-build/quickstart.md`

**Checkpoint**: All three user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Structural consistency and final validation.

- [X] T019 Verify final section numbering and every internal cross-reference in `docs/arm-distribution-guide.md` against `specs/004-arm-binary-build/contracts/guide-update-contract.md`
- [X] T020 [P] Cross-check canonical labels and environment variable names between `docs/arm-distribution-guide.md` and `specs/004-arm-binary-build/spec.md`
- [X] T021 Re-run all six scenarios and append a validation record to `specs/004-arm-binary-build/quickstart.md`
- [X] T022 [P] Re-validate `specs/004-arm-binary-build/checklists/requirements.md` against the finished guide

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on Setup — BLOCKS all user stories
- **User Stories (Phase 3–5)**: Depend on Foundational; then proceed by priority or in parallel if staffed
- **Polish (Phase 6)**: Depends on all user stories

### User Story Dependencies

- **User Story 1 (P1)**: Starts after Foundational; no dependencies on other stories
- **User Story 2 (P1)**: Starts after Foundational; independently testable, may be integrated with US1 later
- **User Story 3 (P2)**: Starts after Foundational; independently testable, builds on artifacts from US1/US2 but does not require them for documentation validation

### Within Each User Story

- Write the guide content before running that story's verification scenario
- Verification tasks marked [P] have no dependencies on each other once content exists
- Each story reaches a checkpoint before the next priority begins

### Parallel Opportunities

- T001 and T002 can run in parallel
- Verification tasks T010, T014, T018, T020, T022 can run in parallel with each other after their content tasks
- After Foundational, US1, US2 and US3 can be worked on in parallel by different people (coordinate edits to the same guide file)
- T021 and T022 can run in parallel (different files)

---

## Parallel Example: User Story 1

```text
After T007–T009 are complete:
T010 Verify arm64 content against quickstart.md Scenarios 2, 3 and 4
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL — blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: run quickstart Scenarios 2–4 for `arm64`
5. Deliver the guide with a working 64-bit generation path

### Incremental Delivery

1. Setup + Foundational → guide structure ready
2. Add US1 → verify → MVP
3. Add US2 → verify → both architectures covered
4. Add US3 → verify → generated binaries flow into packaging
5. Polish → consistent, validated guide

### Parallel Team Strategy

1. Team completes Setup + Foundational together
2. After Foundational:
   - Person A: User Story 1 (`arm64` section)
   - Person B: User Story 2 (`armv7` section)
   - Person C: User Story 3 (checksum and packaging integration)
3. Merge sections into `docs/arm-distribution-guide.md`, then run Phase 6

---

## Notes

- [P] tasks = different files or read-only verification, no dependencies
- [Story] label maps a task to its user story for traceability
- No automated tests are added: the feature writes no code and the spec does not request tests
- The only modified deliverable is `docs/arm-distribution-guide.md`; no source, manifest, test, or cargo config file changes
- Commit after each task or logical group
- Stop at any checkpoint to validate a story independently

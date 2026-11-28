---

description: "Task list for ARM Distribution Guide feature"
---

# Tasks: ARM Distribution Guide

**Input**: Design documents from `/specs/003-arm-distro-guide/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/, quickstart.md

**Tests**: No automated test tasks are included — the feature specification does not request tests and no source code is written. Verification tasks execute the runnable scenarios in `quickstart.md`.

**Organization**: Tasks are grouped by user story to enable independent implementation and verification of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- Deliverable: `docs/arm-distribution-guide.md` (repository root)
- Bundled template set: `templates/` (unchanged by this feature)
- Design documents: `specs/003-arm-distro-guide/`
- No source code or test directories are modified

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the documentation deliverable and confirm its inputs.

- [X] T001 Create `docs/arm-distribution-guide.md` with title, target audience, scope, and out-of-scope statement per `specs/003-arm-distro-guide/plan.md`
- [X] T002 [P] Confirm required distributor tooling and the canonical template inventory in `templates/` against the prerequisites in `specs/003-arm-distro-guide/quickstart.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared definitions every user story depends on. No story work begins until complete.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Add canonical architecture labels (`arm64 (AArch64)`, `armv7 (32-bit ARM)`) and the supported-target boundary to `docs/arm-distribution-guide.md` (FR-003, FR-011)
- [X] T004 Add the one-archive-per-architecture layout and naming convention to `docs/arm-distribution-guide.md` per `specs/003-arm-distro-guide/contracts/distribution-archive.md` (FR-008)
- [X] T005 Add checksum verification and the mismatch stop-and-replace failure path to `docs/arm-distribution-guide.md` per `specs/003-arm-distro-guide/contracts/distribution-archive.md` (FR-013)
- [X] T006 Add the pre-handoff completeness check to `docs/arm-distribution-guide.md` per `specs/003-arm-distro-guide/contracts/distribution-archive.md` (FR-009)

**Checkpoint**: Shared vocabulary, package contract, integrity and completeness rules are in place — user story work can begin.

---

## Phase 3: User Story 1 - Produce Both ARM Distributions from One Guide (Priority: P1) 🎯 MVP

**Goal**: A distributor can produce two correctly labeled, verified distribution archives by following one guide.

**Independent Test**: A reviewer follows only `docs/arm-distribution-guide.md` from a clean environment and produces an `arm64` and an `armv7` archive whose labels match binary metadata and whose binaries passed checksum comparison (FR-001, FR-002, SC-001, SC-006).

### Implementation for User Story 1

- [X] T007 [US1] Write the end-to-end `arm64 (AArch64)` preparation and packaging procedure in `docs/arm-distribution-guide.md` (FR-001)
- [X] T008 [US1] Write the end-to-end `armv7 (32-bit ARM)` preparation and packaging procedure in `docs/arm-distribution-guide.md` (FR-002)
- [X] T009 [US1] Write hardware-free architecture identification steps in `docs/arm-distribution-guide.md` per `specs/003-arm-distro-guide/quickstart.md` Scenario 2 (edge case)

### Verification for User Story 1

- [X] T010 [P] [US1] Execute and record checksum success and mismatch verification per `specs/003-arm-distro-guide/quickstart.md` Scenario 1 (FR-013, SC-009)
- [X] T011 [P] [US1] Execute and record architecture-identification verification per `specs/003-arm-distro-guide/quickstart.md` Scenario 2 (FR-003, SC-006)
- [X] T012 [P] [US1] Execute and record archive assembly verification per `specs/003-arm-distro-guide/quickstart.md` Scenario 3 (FR-008, SC-003)
- [X] T013 [P] [US1] Execute and record completeness-check verification with deliberate defects per `specs/003-arm-distro-guide/quickstart.md` Scenario 4 (FR-009, SC-007)

**Checkpoint**: User Story 1 is complete, independently verifiable, and deliverable as the MVP.

---

## Phase 4: User Story 2 - Configure the Required Environment Variables (Priority: P2)

**Goal**: A distributor and recipient can configure the runtime output path correctly with no ambiguity.

**Independent Test**: A reviewer reads only the environment-variable section of `docs/arm-distribution-guide.md` and configures a clean environment for both architectures; default-path and explicit-path behavior match `specs/003-arm-distro-guide/contracts/cli-env-contract.md` (FR-004, FR-005, SC-005).

### Implementation for User Story 2

- [X] T014 [US2] Write the `TODOS_DEFAULT_PATH` entry (name, purpose, expected value, run-time scope) in `docs/arm-distribution-guide.md` (FR-004)
- [X] T015 [US2] Write explicit `--path`/`-p` precedence and unset-variable behavior in `docs/arm-distribution-guide.md` per `specs/003-arm-distro-guide/contracts/cli-env-contract.md` (FR-005)

### Verification for User Story 2

- [X] T016 [P] [US2] Execute and record environment-variable precedence verification per `specs/003-arm-distro-guide/quickstart.md` Scenario 5 (SC-005)

**Checkpoint**: User Stories 1 and 2 are both independently usable.

---

## Phase 5: User Story 3 - Bundle the Correct Templates in Each Distribution (Priority: P3)

**Goal**: Every archive contains the canonical template set in the documented location so recipients get correct output out of the box.

**Independent Test**: A reviewer assembles a package using only the template inventory and placement instructions in `docs/arm-distribution-guide.md`, runs the bundled copy for a month, and confirms the header and all seven weekday sections appear (FR-006, FR-007, FR-008, SC-004).

### Implementation for User Story 3

- [X] T017 [US3] Write the canonical template inventory with each file's role and the weekday-to-file mapping (`1.md` Monday through `7.md` Sunday) in `docs/arm-distribution-guide.md` (FR-006, FR-007)
- [X] T018 [US3] Write template placement instructions (`templates/` beside the binary) in `docs/arm-distribution-guide.md` (FR-008)
- [X] T019 [US3] Write missing-template detection and the canonical-content warning in `docs/arm-distribution-guide.md` (FR-009, edge case)

### Verification for User Story 3

- [X] T020 [P] [US3] Execute and record generated-output verification on both architectures per `specs/003-arm-distro-guide/quickstart.md` Scenario 6 (SC-004)

**Checkpoint**: All three user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Consistency and final validation across the whole guide.

- [X] T021 Add self-containment guidance and explicit unsupported-variant exclusions to `docs/arm-distribution-guide.md` (FR-010, FR-011, FR-012)
- [X] T022 Cross-check terminology (`arm64 (AArch64)`, `armv7 (32-bit ARM)`, "compressed archive") between `docs/arm-distribution-guide.md` and `specs/003-arm-distro-guide/spec.md`
- [X] T023 Re-run all six validation scenarios and update the completion criteria in `specs/003-arm-distro-guide/quickstart.md`
- [X] T024 [P] Re-validate `specs/003-arm-distro-guide/checklists/requirements.md` against the final guide content

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion — BLOCKS all user stories
- **User Stories (Phase 3–5)**: All depend on Foundational completion; then proceed in priority order or in parallel if staffed
- **Polish (Phase 6)**: Depends on all user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Starts after Foundational; no dependencies on other stories
- **User Story 2 (P2)**: Starts after Foundational; independently testable, may be integrated with US1 later
- **User Story 3 (P3)**: Starts after Foundational; independently testable, may be integrated with US1/US2 later

### Within Each User Story

- Write the guide section in `docs/arm-distribution-guide.md` before executing its verification scenario in `specs/003-arm-distro-guide/quickstart.md`
- Verification tasks marked [P] have no dependencies on each other once the relevant guide section exists
- Each story reaches a checkpoint before the next priority begins

### Parallel Opportunities

- T001 and T002 can run in parallel (different files)
- Within each story, verification tasks T010–T013, T016, and T020 can run in parallel after their implementation tasks
- After Foundational, US1, US2, and US3 can be worked on in parallel by different people (each writes to the same guide file, so coordinate edits or assign distinct sections)
- T023 and T024 can run in parallel (different files)

---

## Parallel Example: User Story 1

```text
After T007–T009 are complete, launch together:
T010 Verify checksum success and mismatch per quickstart.md Scenario 1
T011 Verify architecture identification per quickstart.md Scenario 2
T012 Verify archive assembly per quickstart.md Scenario 3
T013 Verify completeness check per quickstart.md Scenario 4
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL — blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: execute quickstart Scenarios 1–4 independently
5. Deliver the MVP guide covering both architecture paths

### Incremental Delivery

1. Complete Setup + Foundational → shared definitions ready
2. Add User Story 1 → verify → deliver MVP
3. Add User Story 2 → verify → deliver
4. Add User Story 3 → verify → deliver
5. Each story adds value without invalidating previous stories

### Parallel Team Strategy

1. Team completes Setup + Foundational together
2. After Foundational:
   - Person A: User Story 1 (architecture paths)
   - Person B: User Story 2 (environment variables)
   - Person C: User Story 3 (templates)
3. Merge sections into `docs/arm-distribution-guide.md`, then run Phase 6

---

## Notes

- [P] tasks = different files or read-only verification, no dependencies
- [Story] label maps a task to its user story for traceability
- No automated tests are added: the feature writes no source code and the spec does not request tests
- The guide is the only new deliverable; `templates/`, `src/`, and `tests/` are not modified
- Commit after each task or logical group
- Stop at any checkpoint to validate a story independently

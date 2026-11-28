---

description: "Task list for Optional ICS Generation Flag feature"
---

# Tasks: Optional ICS Generation Flag

**Input**: Design documents from `/specs/005-optional-ics-flag/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included because the project constitution requires TDD (non-negotiable) and 80% line coverage. Tests are written first and must fail before implementation.

**Organization**: Tasks are grouped by user story to enable independent implementation and verification of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- Source: `src/main.rs`, `src/lib.rs` (`src/calendar.rs` and `src/parser.rs` unchanged)
- Tests: `src/main.rs` unit tests, `src/lib.rs` unit tests, `tests/e2e_generation_test.rs`
- Docs: `README.md`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the CLI contracts and existing test patterns before changing behavior.

- [X] T001 Confirm current CLI behavior and flag contract in `specs/005-optional-ics-flag/contracts/cli-flag-contract.md` against `src/main.rs`
- [X] T002 [P] Confirm existing integration-test helpers and ICS assertions in `tests/e2e_generation_test.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add the flag definition and a testable ICS writer. No story work begins until complete.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Write failing unit tests for `--generate-ics` parsing (absent, present, repeated) in `src/main.rs` (red)
- [X] T004 Write a failing unit test for a fallible ICS file-writing function in `src/lib.rs` (red)
- [X] T005 Add the `--generate-ics` boolean flag and opt-in help description to `Args` in `src/main.rs` (green for T003)
- [X] T006 Add `create_ics_file` returning `Result` in `src/lib.rs`, reusing existing calendar generation, without calling it yet (green for T004)

**Checkpoint**: Flag parsing and ICS writer exist with passing unit tests — story work can begin.

---

## Phase 3: User Story 1 - Generate No Calendar by Default (Priority: P1) 🎯 MVP

**Goal**: A run without the flag creates the markdown file only and leaves any existing ICS file untouched.

**Independent Test**: Run the CLI without `--generate-ics` in an empty directory and confirm markdown exists, ICS does not, and the exit status is zero (SC-001).

### Tests for User Story 1

- [X] T007 [US1] Write a failing integration test asserting no ICS file is created without the flag in `tests/e2e_generation_test.rs` (red)

### Implementation for User Story 1

- [X] T008 [US1] Gate all ICS generation on flag presence in `src/main.rs` (green for T007)
- [X] T009 [US1] Skip reading `templates/todos_due_times.csv` entirely when the flag is absent in `src/main.rs`
- [X] T010 [US1] Update existing tests that assume a calendar is always generated in `tests/e2e_generation_test.rs`

### Verification for User Story 1

- [X] T011 [P] [US1] Run the no-flag integration test in `tests/e2e_generation_test.rs` and confirm no ICS file is produced

**Checkpoint**: User Story 1 is complete and independently verifiable (MVP).

---

## Phase 4: User Story 2 - Generate a Calendar on Request (Priority: P1)

**Goal**: Passing `--generate-ics` produces both the markdown and an equivalent ICS calendar in the resolved output directory.

**Independent Test**: Run the CLI with `--generate-ics` and confirm both files exist with the expected events and times (SC-002).

### Tests for User Story 2

- [X] T012 [US2] Write a failing integration test asserting both files are created with the flag in `tests/e2e_generation_test.rs` (red)

### Implementation for User Story 2

- [X] T013 [US2] Call `create_ics_file` from `src/main.rs` only when the flag is present, using the same resolved output directory (green for T012)
- [X] T014 [US2] Add content-equivalence assertions for events and times to `tests/e2e_generation_test.rs`

### Verification for User Story 2

- [X] T015 [P] [US2] Run the flag-present integration test in `tests/e2e_generation_test.rs` and confirm calendar content is equivalent

**Checkpoint**: Both user stories are independently usable.

---

## Phase 5: User Story 3 - Understand and Recover from Calendar Behavior (Priority: P2)

**Goal**: Users can discover the flag and get a clear, actionable failure with no partial calendar when generation fails.

**Independent Test**: Remove the scheduling data, request a calendar, and confirm a non-zero exit, a clear stderr message, retained markdown, and no ICS file (FR-008, SC-005).

### Tests for User Story 3

- [X] T016 [US3] Write failing tests for missing scheduling data and ICS write failure in `tests/e2e_generation_test.rs` and `src/lib.rs` (red)

### Implementation for User Story 3

- [X] T017 [US3] Propagate scheduling-data read/parse errors from `src/lib.rs` and `src/main.rs` instead of warning and falling back (green for T016)
- [X] T018 [US3] Report calendar failures to stderr with a non-zero exit status and no partial ICS file in `src/main.rs`
- [X] T019 [US3] Document the default behavior, opt-in flag, and behavior change in `README.md`

### Verification for User Story 3

- [X] T020 [P] [US3] Run failure-path tests in `tests/e2e_generation_test.rs` and confirm exit status, diagnostics, and file outcomes

**Checkpoint**: All three user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Quality gates and final validation.

- [X] T021 [P] Run `cargo fmt` and `cargo clippy` and fix any warnings in `src/` and `tests/`
- [X] T022 Run the full test suite in `tests/` and confirm line coverage is at least 80%
- [X] T023 Re-run all seven scenarios and append a validation record to `specs/005-optional-ics-flag/quickstart.md`
- [X] T024 [P] Re-validate `specs/005-optional-ics-flag/checklists/requirements.md` against the final implementation

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on Setup — BLOCKS all user stories
- **User Stories (Phase 3–5)**: Depend on Foundational; progress by priority or in parallel if staffed
- **Polish (Phase 6)**: Depends on all user stories

### User Story Dependencies

- **User Story 1 (P1)**: Starts after Foundational; no dependencies on other stories
- **User Story 2 (P1)**: Starts after Foundational; independently testable, integrates with the flag added in Foundational
- **User Story 3 (P2)**: Starts after Foundational; failure-path behavior builds on `create_ics_file` but is independently testable

### Within Each User Story

- Write failing tests before implementation (Red → Green → Refactor)
- Update shared source files (`src/main.rs`, `src/lib.rs`) sequentially to avoid edit conflicts
- Run the story's verification task before moving to the next priority

### Parallel Opportunities

- T001 and T002 can run in parallel
- Verification tasks T011, T015, T020, T021, T024 can run in parallel once their implementation tasks are complete
- Different user stories can be worked on in parallel by different people, coordinating edits to `src/main.rs` and `src/lib.rs`
- T023 and T024 can run in parallel (different files)

---

## Parallel Example: User Story 1

```text
After T007–T010 are complete:
T011 Run the no-flag integration test and confirm no ICS file is produced
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL — blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: quickstart Scenario 1 passes — no calendar without the flag
5. Deliver the behavior change with the flag parsed but calendar generation still available

### Incremental Delivery

1. Setup + Foundational → flag and testable writer ready
2. Add US1 → verify default behavior → MVP
3. Add US2 → verify opt-in calendar
4. Add US3 → verify failure handling and documentation
5. Polish → quality gates and validation record

### Parallel Team Strategy

1. Team completes Setup + Foundational together
2. After Foundational:
   - Person A: User Story 1 (default behavior)
   - Person B: User Story 2 (opt-in calendar)
   - Person C: User Story 3 (failures and docs)
3. Integrate, then run Phase 6

---

## Notes

- [P] tasks = different files or independent verification, no dependencies
- [Story] label maps a task to its user story for traceability
- Tests are mandatory under the project constitution; each test task must be observed failing before implementation
- `src/calendar.rs` and `src/parser.rs` are unchanged; calendar content generation already exists
- Commit after each task or logical group
- Stop at any checkpoint to validate a story independently

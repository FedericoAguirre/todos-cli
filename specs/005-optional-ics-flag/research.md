# Research: Optional ICS Generation Flag

## Research Tasks

1. How the flag is represented in the CLI and described in help output.
2. Where ICS file generation lives so it can be gated and tested.
3. How missing or malformed scheduling data is handled with and without the flag.
4. How a failed ICS write is reported, including exit status and partial-file behavior.
5. How output path resolution is shared between markdown and calendar.
6. How to guarantee markdown and calendar content are unchanged.
7. How to test both flag states under the project's TDD and coverage rules (resolve Technical Context: Testing).
8. Whether any new dependency is needed (resolve Technical Context: Primary Dependencies).

---

### 1. Flag representation and help text

**Decision**: Add a single boolean flag `--generate-ics`, with no short alias and no value. Help text states that ICS generation is opt-in and that calendars are not produced by default.

**Rationale**: The user named the exact flag. A boolean flag is the simplest interface, and documenting the default in help satisfies FR-006 and SC-004 without adding configuration surface.

**Alternatives considered**: Short alias `-g` — rejected as unnecessary and not requested. Environment variable toggle — rejected because the user explicitly asked for a CLI flag. Config file setting — rejected as out of scope.

### 2. Location of ICS generation

**Decision**: Extract the ICS file-writing logic from `src/main.rs` into a fallible library function in `src/lib.rs` that mirrors the existing markdown writer, and call it from `main.rs` only when the flag is present.

**Rationale**: The current code writes ICS inline in `main.rs`, which cannot be unit-tested directly and only prints a warning on failure. A library function returning `Result` supports the constitution's TDD and coverage requirements and makes the failure contract explicit.

**Alternatives considered**: Keeping the inline block guarded by the flag — rejected because failures remain hard to test and the error contract is weak. Moving calendar content generation itself — rejected because `src/calendar.rs` already produces correct content and needs no change.

### 3. Missing or malformed scheduling data

**Decision**: When the flag is absent, the scheduling CSV is not read at all. When the flag is present and the CSV is missing or malformed, generation fails with a clear error; the markdown remains and no partial ICS file is created.

**Rationale**: This implements the clarified failure behavior and the spec edge case. Reading the CSV only on request also means default runs no longer warn about a file they do not need.

**Alternatives considered**: Keep warning and fall back to default times — rejected because the spec requires an actionable error rather than an empty or degraded calendar. Read the CSV always — rejected because it reintroduces unnecessary work and warnings in default runs.

### 4. ICS write failure reporting

**Decision**: Any failure while generating or writing the requested calendar produces a message on the diagnostics stream mentioning the calendar, a non-zero exit status, and no partial ICS file.

**Rationale**: This matches the two clarifications exactly and is what scripting users depend on. Markdown already written remains valid output.

**Alternatives considered**: Warning with zero exit status — rejected because scripts would treat a failed request as success. Rolling back the markdown — rejected by clarification. Writing a placeholder calendar — rejected by clarification.

### 5. Shared output path resolution

**Decision**: Resolve the output directory once, before generating files, using the existing explicit-path-over-environment-variable precedence, and pass that directory to both the markdown and calendar writers.

**Rationale**: FR-005 requires identical path behavior for both files and no change to existing precedence; resolving once avoids divergence.

**Alternatives considered**: Resolving separately per file — rejected as it could produce inconsistent destinations. Changing precedence — rejected as a CLI-contract regression.

### 6. Content equivalence

**Decision**: Reuse the existing parser and calendar generation routines without modification; only the trigger and file-writing wrapper change.

**Rationale**: FR-011 and SC-002 require calendar content to stay equivalent, and the existing routines are already covered by `tests/calendar_test.rs`.

**Alternatives considered**: Regenerating content differently for the flag — rejected as scope creep and a regression risk.

### 7. Testing strategy

**Decision**: Follow Red-Green-Refactor: first add failing tests for flag parsing (absent/present), file presence for both states, error message and exit status on induced failure, and markdown byte-equivalence; then implement. Tests live in `src/main.rs` unit tests, `src/lib.rs` unit tests, and `tests/e2e_generation_test.rs`.

**Rationale**: The constitution requires TDD, 80% line coverage, and both unit and integration tests. These tests directly encode SC-001–SC-005 and SC-007.

**Alternatives considered**: Integration tests only — rejected because the library error paths would be under-covered. Skipping tests for the default path — rejected because it is the behavior change users care about.

### 8. Dependency posture

**Decision**: No new crates. Use the existing argument parser for the flag and standard library I/O and error types.

**Rationale**: Satisfies Principle I and the Toolchain section of the constitution; the change is entirely within existing facilities.

**Alternatives considered**: Adding an error-handling crate — rejected as unnecessary for a single fallible function. Adding a test-only helper crate — rejected because existing test patterns suffice.

# Implementation Plan: Optional ICS Generation Flag

**Branch**: `006-optional-ics-flag` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/005-optional-ics-flag/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command; its definition describes the execution workflow.

## Summary

Change todos-cli so the monthly ICS calendar is produced only when the user passes `--generate-ics`. The existing markdown generation, arguments, output-path precedence, and calendar content remain unchanged. ICS generation moves behind the flag, failures are reported to stderr with a non-zero exit status, and help plus README document the new opt-in behavior.

## Technical Context

**Language/Version**: Rust 1.97.1 (edition 2024), existing project toolchain.

**Primary Dependencies**: NEEDS CLARIFICATION — whether a new crate is needed for flag parsing or error handling. Resolved in `research.md`: none; the existing argument parser and standard library constructs are sufficient.

**Storage**: Files on disk. Markdown is always written; ICS is written only when requested.

**Testing**: NEEDS CLARIFICATION — how to cover the new flag and failure paths under the project's TDD and coverage rules. Resolved in `research.md`: red-green-refactor with flag-parsing unit tests, a library-level ICS writer test, and CLI integration tests that assert file presence/absence and exit status.

**Target Platform**: Same as the existing CLI (host platform); no new platform scope.

**Project Type**: Command-line tool with a library crate and integration tests.

**Performance Goals**: No new latency target; generation of a requested calendar should remain equivalent to current behavior.

**Constraints**: No new production dependency; existing `release` profile unchanged; CLI-first contract (machine-readable stdout, diagnostics on stderr, `--path` falling back to `TODOS_DEFAULT_PATH`); no change to markdown output or calendar content; no deletion of pre-existing calendar files.

**Scale/Scope**: One new boolean CLI flag, one new library function for ICS file writing, one documentation update, plus tests for both flag states and failure paths.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle / Gate | Status | Justification |
|------------------|--------|---------------|
| I. Minimum Dependencies | PASS | No new crates; existing argument parser and standard library are used. |
| II. Rust Best Practices | PASS | Fallible I/O uses `Result`; invalid combinations are avoided via CLI parsing; `cargo clippy` and `cargo fmt` remain required. |
| III. Test-Driven Development | PASS | Tests for the flag and failure paths are written first in `src/main.rs`, `src/lib.rs`, and `tests/`; implementation follows Red-Green-Refactor. |
| IV. Test Coverage (≥80%) | PASS | New branches (flag present/absent, CSV failure, write failure) are covered by unit and integration tests. |
| V. CLI-First Contract | PASS | `--generate-ics` is a clap boolean flag; diagnostics go to stderr; `--path` still falls back to `TODOS_DEFAULT_PATH`. |
| Toolchain & Technology Stack | PASS | No additions to the permitted dependency tree. |
| Release Profile | PASS | No release profile changes. |
| Development Workflow & Quality Gates | PASS | Build, test, clippy, format and coverage gates all remain applicable and are satisfied by the planned tests. |

No violations identified. Complexity tracking is not required.

## Project Structure

### Documentation (this feature)

```text
specs/005-optional-ics-flag/
├── plan.md              # This file (/speckit.plan output)
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   ├── cli-flag-contract.md
│   └── ics-generation-contract.md
└── tasks.md             # Phase 2 output (/speckit.tasks - NOT created here)
```

### Source Code (repository root)

```text
src/
├── main.rs      # Add --generate-ics flag; gate ICS generation; exit non-zero on ICS failure
├── lib.rs       # Add ICS file-writing function returning Result; keep markdown writer unchanged
├── calendar.rs  # Unchanged (ICS content generation)
└── parser.rs    # Unchanged (markdown and CSV parsing)

tests/
├── e2e_generation_test.rs  # Extend with flag-present/absent and failure-path scenarios
├── calendar_test.rs        # Unchanged
└── parser_test.rs          # Unchanged

README.md        # Document default behavior, opt-in flag, and behavior change
```

**Structure Decision**: Keep the change localized: arguments and control flow in `src/main.rs`, a testable `create_ics_file` function in `src/lib.rs` mirroring `create_todos_file`, and integration coverage in `tests/e2e_generation_test.rs`. No calendar-format or parser changes are needed.

## Complexity Tracking

None — no constitution violations were identified.

## Post-Design Constitution Check

*Re-evaluated after Phase 1 design.*

All gates still pass. The design adds one CLI flag, one fallible library function, and tests covering both flag states and failure paths with no new dependency, no CLI-contract regression, and no change to the release profile.

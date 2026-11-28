# Implementation Plan: ARM Distribution Guide

**Branch**: `004-arm-distro-guide` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/003-arm-distro-guide/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command; its definition describes the execution workflow.

## Summary

Deliver a single self-contained guide that lets a software distributor turn maintainer-supplied prebuilt todos-cli binaries for `arm64 (AArch64)` and `armv7 (32-bit ARM)` into two complete, verifiable distribution archives. The guide covers checksum verification, a fixed archive layout containing the binary plus the canonical template set and the guide, the `TODOS_DEFAULT_PATH` runtime variable and explicit-path precedence, and a pre-handoff completeness check. No todos-cli source code, CLI behavior, or production dependency changes are in scope.

## Technical Context

**Language/Version**: Documentation only — Markdown. No source language change; the existing project is Rust (edition 2024).

**Primary Dependencies**: NEEDS CLARIFICATION — whether any helper tooling must be added to produce or verify distributions. Resolved in `research.md`: no new dependencies; distributors use platform-standard archive and checksum utilities.

**Storage**: N/A for application data. Distribution artifacts are files on disk (compressed archives and their extracted folders).

**Testing**: NEEDS CLARIFICATION — how a documentation-only feature is validated. Resolved in `research.md`: reproducibility scenarios in `quickstart.md` plus the spec quality checklist; no new automated test suite is added because no code is written.

**Target Platform**: Linux on `arm64 (AArch64)` and `armv7 (32-bit ARM)`; other ARM variants and operating systems are out of scope.

**Project Type**: Documentation / distribution guide for an existing command-line tool.

**Performance Goals**: A distributor completes both architecture distributions in under 30 minutes using only the guide (SC-002).

**Constraints**: No source or CLI contract changes; no new production dependencies; only the canonical template set may be bundled; one compressed archive per architecture with binary, templates, and guide in a single top-level folder; unsupported ARM variants must be explicitly excluded.

**Scale/Scope**: One guide document, two target architectures, two archive packages, nine template files (`header.md`, `1.md`–`7.md`, `todos_due_times.csv`).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle / Gate | Status | Justification |
|------------------|--------|---------------|
| I. Minimum Dependencies | PASS | No new crates or packages; verification and packaging use tools distributors already have. |
| II. Rust Best Practices | N/A (PASS) | No Rust source is added or modified; nothing to lint or format. |
| III. Test-Driven Development | N/A (PASS) | No production code is written, so there is no Red-Green-Refactor cycle. Acceptance is validated by the reproducibility scenarios in `quickstart.md`. |
| IV. Test Coverage (≥80%) | N/A (PASS) | Coverage applies to code; this feature changes no code. |
| V. CLI-First Contract | PASS | The guide documents the existing `--path` argument and `TODOS_DEFAULT_PATH` fallback/override; the CLI itself is unchanged. |
| Toolchain & Technology Stack | PASS | No additions to the permitted production dependency tree. |
| Release Profile | PASS | No build or release profile changes. |
| Development Workflow & Quality Gates | PASS | No code changes; existing build/test/lint/format gates remain applicable and unaffected. |

No violations identified. Complexity tracking is not required.

## Project Structure

### Documentation (this feature)

```text
specs/003-arm-distro-guide/
├── plan.md              # This file (/speckit.plan output)
├── research.md          # Phase 0 output (/speckit.plan)
├── data-model.md        # Phase 1 output (/speckit.plan)
├── quickstart.md        # Phase 1 output (/speckit.plan)
├── contracts/           # Phase 1 output (/speckit.plan)
│   ├── distribution-archive.md
│   └── cli-env-contract.md
└── tasks.md             # Phase 2 output (/speckit.tasks - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
docs/
└── arm-distribution-guide.md   # New standalone guide delivered with each archive

templates/                      # Existing canonical set, bundled unchanged
├── header.md
├── 1.md … 7.md
└── todos_due_times.csv

src/                            # Unchanged (no source code in this feature)
tests/                          # Unchanged
```

**Structure Decision**: Documentation-only feature. The single new deliverable is `docs/arm-distribution-guide.md`; no source modules, tests, or dependencies are added. Planning artifacts live under `specs/003-arm-distro-guide/`. The `templates/` directory is referenced and bundled, never modified.

## Complexity Tracking

None — no constitution violations were identified, so no deviations require justification.

## Post-Design Constitution Check

*Re-evaluated after Phase 1 design.*

All gates still pass. The Phase 1 design adds only documentation (`docs/arm-distribution-guide.md`), contracts, and validation scenarios. No source code, dependencies, CLI behavior, release profile, or quality gate is affected, so the pre-design assessment remains valid.

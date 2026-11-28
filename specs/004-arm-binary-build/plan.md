# Implementation Plan: ARM Binary Generation Guide

**Branch**: `005-arm-binary-build` | **Date**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/004-arm-binary-build/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command; its definition describes the execution workflow.

## Summary

Extend `docs/arm-distribution-guide.md` with an optional, self-contained section that lets a distributor locally cross-build the two supported todos-cli binaries instead of waiting for maintainer-supplied prebuilt copies. The section documents the release target names, prerequisites, build settings, verification, checksum-file creation, and handoff into the archive/completeness steps that are already in the guide. No source code, CLI behavior, or project dependencies change.

## Technical Context

**Language/Version**: Rust 1.97.1 (edition 2024) — existing project toolchain. This feature changes documentation only.

**Primary Dependencies**: NEEDS CLARIFICATION — whether adding cross-build tooling counts as a new project dependency. Resolved in `research.md`: no new crates or manifest changes; `rustup` targets and cross linkers are build-time tools documented in the guide.

**Storage**: N/A for application data. Generated binaries and checksum files are files on disk.

**Testing**: NEEDS CLARIFICATION — how to validate cross-build instructions without ARM hardware or installed cross linkers. Resolved in `research.md`: validate guide structure, commands, and a host release build pattern; live ARM builds remain a distributor action.

**Target Platform**: Cross-build from a host development machine to Linux `aarch64-unknown-linux-gnu` (`arm64 (AArch64)`) and `armv7-unknown-linux-gnueabihf` (`armv7 (32-bit ARM)`); binaries run on Linux ARM devices.

**Project Type**: Documentation update to an existing CLI distribution guide.

**Performance Goals**: A distributor generates both binaries in under 30 minutes (SC-002), using the existing optimized `release` profile.

**Constraints**: No changes to `Cargo.toml`, `src/`, `tests/`, or the CLI contract; no `.cargo/config.toml` is added — settings are supplied as environment variables as clarified; the existing maintainer-supplied prebuilt path and archive layout remain valid; canonical architecture labels are reused.

**Scale/Scope**: One guide document updated, two build targets, two build-time environment variables, two generated binaries, one checksum file per binary.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle / Gate | Status | Justification |
|------------------|--------|---------------|
| I. Minimum Dependencies | PASS | No crates added. Cross linkers and Rust targets are build-time tools, not production dependencies. |
| II. Rust Best Practices | N/A (PASS) | No Rust source is written or modified. |
| III. Test-Driven Development | N/A (PASS) | No production code is written; validation is documentation-based. |
| IV. Test Coverage (≥80%) | N/A (PASS) | Coverage applies to code; this feature changes no code. |
| V. CLI-First Contract | PASS | CLI arguments and `TODOS_DEFAULT_PATH` behavior are unchanged and still documented. |
| Toolchain & Technology Stack | PASS | Permitted dependency tree is unchanged. |
| Release Profile | PASS | Guide mandates `cargo build --release`, using the existing optimized profile. |
| Development Workflow & Quality Gates | PASS | No code changes; existing build, test, lint, format and coverage gates remain applicable. |

No violations identified. Complexity tracking is not required.

## Project Structure

### Documentation (this feature)

```text
specs/004-arm-binary-build/
├── plan.md              # This file (/speckit.plan output)
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   ├── arm-build-contract.md
│   └── guide-update-contract.md
└── tasks.md             # Phase 2 output (/speckit.tasks - NOT created here)
```

### Repository files touched

```text
docs/arm-distribution-guide.md   # Extended with the optional generation section

Cargo.toml / src/ / tests/       # Unchanged
templates/                       # Unchanged
specs/003-arm-distro-guide/      # Unchanged; its archive contract is referenced
```

**Structure Decision**: Documentation-only feature. The single modified deliverable is `docs/arm-distribution-guide.md`. No source modules, tests, manifest entries, or cargo config files are added. The new generation section is inserted before the existing packaging sections and all subsequent section numbers and cross-references are updated.

## Complexity Tracking

None — no constitution violations were identified.

## Post-Design Constitution Check

*Re-evaluated after Phase 1 design.*

All gates still pass. Phase 1 adds only documentation artifacts and contracts. The guide requires the existing optimized release profile and introduces no dependencies, source changes, or CLI changes, so the pre-design assessment remains valid.

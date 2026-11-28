# Research: ARM Binary Generation Guide

## Research Tasks

1. Which build targets and build command the guide should document for each canonical label.
2. How to supply cross-linker settings without adding a project config file (resolve Technical Context: Primary Dependencies).
3. How a distributor verifies prerequisites in a clean environment.
4. How to confirm a generated binary targets the intended architecture without ARM hardware.
5. How the checksum file is created and handed to the packaging step.
6. Where the generation section belongs in the existing guide and how the prebuilt path is preserved.
7. How to validate the documentation without real ARM binaries (resolve Technical Context: Testing).

---

### 1. Build targets and build command

**Decision**: Document `aarch64-unknown-linux-gnu` for `arm64 (AArch64)` and `armv7-unknown-linux-gnueabihf` for `armv7 (32-bit ARM)`, each built with the optimized release profile via a target-specific release build command.

**Rationale**: These are the standard Linux GNU targets matching the canonical labels established by the existing guide. Using a release build honors the constitution's release-profile requirement and produces the same kind of binary the distributor would otherwise receive from the maintainer.

**Alternatives considered**: `arm-unknown-linux-gnueabihf` — rejected because it targets ARMv6, not the supported armv7 label. Musl targets — rejected because the existing distribution contract is glibc-oriented and changing libc would change runtime behavior. Debug builds — rejected by the release-profile rule.

### 2. Build-time settings without a config file

**Decision**: The guide sets cross-linker selection through per-target environment variables named for each target, supplied per build command, and does not add `.cargo/config.toml`.

**Rationale**: The clarification chose local cross-building, and the spec forbids a separate config artifact in the assumptions. Per-target environment variables keep settings explicit, architecture-specific, and reviewable in the guide, while adding nothing to the repository.

**Alternatives considered**: Adding `.cargo/config.toml` — rejected because it would change repository build behavior for all contributors and exceed the documentation-only boundary. Publishing a wrapper script — rejected as scope creep. Relying on default linkers — rejected because a clean host typically lacks them, which would make the guide non-reproducible.

### 3. Prerequisite verification

**Decision**: The guide lists the required toolchain components and cross linkers, then gives read-only checks for each (toolchain version, installed targets, linker availability) before any build is attempted.

**Rationale**: FR-004 requires a stated verification method per prerequisite, and the edge case for a missing prerequisite requires early detection rather than a failed build with a cryptic error.

**Alternatives considered**: Letting the build command fail and interpreting the error — rejected because it wastes time and conflicts with the 30-minute goal. Assuming a preconfigured machine — rejected because the guide must work in a clean environment.

### 4. Architecture verification without hardware

**Decision**: Reuse the existing guide's metadata-inspection step for generated binaries, requiring that the reported architecture agrees with the canonical label before packaging.

**Rationale**: FR-006 and the existing guide both require a hardware-free verification path; reusing the documented step avoids duplicating instructions and keeps terminology consistent.

**Alternatives considered**: Running the binary on the host — rejected because it cannot prove the target architecture. Requiring an ARM device — explicitly out of scope in the existing guide.

### 5. Checksum file and packaging handoff

**Decision**: After each build, the distributor writes a `SHA256SUMS` file beside the generated binary in the staging folder, then follows the existing guide's checksum and archive steps unchanged, with the checksum check reading that file.

**Rationale**: This implements the clarification (checksum file in the staging folder) and FR-007/FR-008 without introducing a new publishing channel or changing the existing distribution archive contract.

**Alternatives considered**: Publishing to a remote release page — rejected as unnecessary infrastructure for a local workflow. Recording the checksum only in prose handoff notes — rejected because the packaging check would have no machine-readable source.

### 6. Guide placement and prebuilt path

**Decision**: Insert a new numbered section titled "Generate the binaries yourself (optional)" between the prerequisites and archive-layout sections of `docs/arm-distribution-guide.md`; renumber the following sections and fix internal cross-references. Keep all existing prebuilt-binary steps intact and add a short pointer from prerequisites to the new section.

**Rationale**: FR-010 requires the content to live in the existing guide, FR-011 requires the prebuilt path to remain valid, and placing generation before packaging gives readers one linear flow with a clearly optional branch.

**Alternatives considered**: A separate guide document — rejected by FR-010. Appending at the end — rejected because it would break the read order (generation after packaging). Replacing the prebuilt path — rejected by FR-011.

### 7. Validation approach

**Decision**: Validate with `quickstart.md` scenarios that check the guide's structure, the exact commands and environment-variable names, a host release-build pattern, checksum-file creation, and the unchanged packaging path. Live ARM cross-builds are recorded as distributor actions requiring installed linkers and targets.

**Rationale**: No ARM linkers or `aarch64` target are installed in this environment, and the feature writes no code, so full cross-builds cannot be executed here. The documented procedure can still be validated for correctness and completeness, and measurable outcomes SC-001–SC-008 remain verifiable by a distributor in a equipped environment.

**Alternatives considered**: Installing cross toolchains as part of this feature — rejected because it changes the environment rather than the guide and is not a deliverable. Skipping validation — rejected because the spec defines measurable outcomes.

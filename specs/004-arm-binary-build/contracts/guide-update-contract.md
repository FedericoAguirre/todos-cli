# Contract: Distribution Guide Update

This contract defines how the generation content is integrated into `docs/arm-distribution-guide.md` without breaking the existing distribution workflow.

## Placement

- A new numbered section titled **"Generate the binaries yourself (optional)"** is inserted between the existing Prerequisites section and Archive layout and naming section.
- Existing sections after the insertion point are renumbered sequentially, and every internal cross-reference is updated to the new numbers.
- The Prerequisites section gains a short pointer to the new optional section.

## Required Content in the New Section

1. Statement that generation is optional and the maintainer-supplied prebuilt path remains valid.
2. Prerequisite list with read-only verification checks.
3. Source acquisition instruction: fresh checkout pinned to a stated release version.
4. Exactly two target build paths, each with canonical label, build target, linker environment variable, and build command.
5. Release-profile requirement.
6. Architecture verification step reusing the existing metadata check.
7. Checksum-file creation beside the binary in the staging folder.
8. Explicit pointer onward to the existing checksum, packaging, and completeness-check sections.
9. Failure guidance for missing prerequisites, build failure, and metadata mismatch.

## Preservation Rules

- The prebuilt-binary instructions remain unchanged and usable without reading the new section.
- The archive layout, canonical template set, environment-variable section for recipients, and completeness check are not modified except for cross-reference renumbering.
- No new document is created for generation content (FR-010).
- No source code, manifest, test, or cargo config file is added.

## Acceptance Contract

| Check | Pass condition |
|-------|----------------|
| Integration | Generation section exists in `docs/arm-distribution-guide.md` at the contracted position |
| Independence | A reader can follow the prebuilt path without using the new section |
| Completeness | All nine required content items above are present |
| Consistency | Section numbers and cross-references match the final heading order |
| Terminology | Canonical labels `arm64 (AArch64)` and `armv7 (32-bit ARM)` are used throughout |

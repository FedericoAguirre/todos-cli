# Research: ARM Distribution Guide

## Research Tasks

1. Where the standalone guide lives and what format it uses.
2. What archive format and layout each distribution uses.
3. How a distributor verifies a maintainer-supplied binary, including the mismatch path.
4. How a distributor confirms a binary targets the intended architecture without owning ARM hardware.
5. Which environment variables the guide documents and what it says about them.
6. Which template files are bundled and where they are placed.
7. Whether any helper tooling is needed (resolves Technical Context: Primary Dependencies).
8. How a documentation-only feature is validated (resolves Technical Context: Testing).

---

### 1. Guide format and location

**Decision**: Add one self-contained Markdown file at `docs/arm-distribution-guide.md`, copied verbatim into every distribution archive as `ARM-DISTRIBUTION-GUIDE.md`.

**Rationale**: The repository already uses Markdown for user documentation (`README.md`, `context.md`), so the guide needs no new toolchain to author or read. A single file keeps the guide portable and satisfies FR-012 (standalone document included with each distribution) without duplicating content per architecture.

**Alternatives considered**: A wiki page — rejected because it cannot be bundled with the archive and would break offline use. Two architecture-specific guides — rejected because the clarified requirement is one guide covering both paths (User Story 1).

### 2. Archive format and layout

**Decision**: One `.tar.gz` archive per architecture, extracting to a single top-level folder:

```text
todos-cli-<version>-<arch>/
├── todos-cli
├── templates/
│   ├── header.md
│   ├── 1.md … 7.md
│   └── todos_due_times.csv
└── ARM-DISTRIBUTION-GUIDE.md
```

`<arch>` is `arm64` or `armv7`; `<version>` is the released todos-cli version.

**Rationale**: `tar.gz` is native to the Linux ARM target platforms, preserves the folder structure needed by the tool, and is a single file that is easy to hand off. A single top-level folder directly implements the clarified package layout (one archive, binary + templates + guide together) and makes the FR-009 completeness check straightforward.

**Alternatives considered**: Uncompressed folder — rejected by the distributor's clarification (Option B not chosen). `.zip` — rejected as less conventional on Linux and not guaranteed to preserve permissions. Installer package — explicitly out of scope in the spec assumptions.

### 3. Binary integrity verification

**Decision**: The maintainer publishes a `SHA256SUMS` file next to each prebuilt binary. The guide instructs the distributor to compute the SHA-256 digest of the binary and compare it with the published value. On mismatch, the distributor stops, requests a replacement from the maintainer, and does not package or hand off the binary.

**Rationale**: SHA-256 comparison is a platform-standard operation requiring no added dependency (Constitution Principle I), directly satisfies FR-013 and SC-009, and the clarified failure path makes a mismatched binary impossible to ship.

**Alternatives considered**: Cryptographic signature verification — rejected as disproportionate for this scope and requiring key distribution infrastructure. Architecture-label-only check — rejected because it cannot detect corruption or substitution.

### 4. Architecture identification without ARM hardware

**Decision**: The guide instructs the distributor to confirm the target from two independent signals: the archive/folder label (`arm64` or `armv7`) and the binary's own metadata as reported by the platform-standard `file` utility. These must agree before packaging.

**Rationale**: This resolves the spec edge case for distributors without physical ARM hardware and supports SC-006 (correct artifact identification) and the FR-009 completeness check, with no new tooling.

**Alternatives considered**: Requiring physical ARM hardware — rejected because the spec explicitly requires a hardware-free path. Running the binary — rejected because a distributor may not have an ARM host and it does not prove the architecture label.

### 5. Environment variables documented in the guide

**Decision**: The guide documents exactly one runtime variable, `TODOS_DEFAULT_PATH`, stating: it supplies the default output directory when `--path`/`-p` is omitted, it is optional, and an explicitly supplied path takes precedence. No build-time variables are documented because binaries are supplied prebuilt.

**Rationale**: Matches FR-004/FR-005 and the clarified binary-source decision (prebuilt from maintainer). Keeping the inventory to one variable makes SC-005 (zero ambiguous entries) testable and avoids documenting steps the distributor never performs.

**Alternatives considered**: Documenting cross-build target variables — rejected because the distributor does not compile the binaries in this workflow. Adding new variables — rejected because no CLI behavior change is in scope.

### 6. Template inventory and placement

**Decision**: Bundle `header.md`, `1.md` through `7.md` (Monday through Sunday), and `todos_due_times.csv` in a `templates/` directory beside the binary, unchanged.

**Rationale**: This is the canonical set already used by todos-cli and named in FR-006/FR-007; placing it beside the binary implements FR-008 and lets the tool locate it at run time.

**Alternatives considered**: Omitting `todos_due_times.csv` — rejected because the ICS due-time mapping depends on it (README). Editing templates per architecture — rejected because generated output must be identical across architectures (SC-004).

### 7. Helper tooling (Technical Context resolution)

**Decision**: No helper tooling or new dependency is required. The guide uses only standard shell operations, a standard archive utility, a standard checksum utility, and `file` for metadata inspection.

**Rationale**: Satisfies Constitution Principle I (minimum dependencies) and keeps the guide usable in a clean distributor environment (SC-001, SC-002).

**Alternatives considered**: Shipping a purpose-built packaging script — rejected as scope creep for a documentation-only feature and a new maintenance burden. Adding a crate — rejected because no code is written.

### 8. Validation approach (Technical Context resolution)

**Decision**: Validate the feature with the reproducibility scenarios in `quickstart.md` (archive layout, checksum success and mismatch paths, architecture labeling, environment-variable precedence, generated output with templates) plus review against `checklists/requirements.md`. No new automated test suite is added.

**Rationale**: Constitution Principle III's Red-Green-Refactor cycle applies to code, and this feature writes no code. Measurable outcomes SC-001, SC-003, SC-007, SC-008 and SC-009 are validated by independent reviewers following the guide, which is the same audience the feature targets.

**Alternatives considered**: Adding integration tests to `tests/` — rejected because there is no new production behavior to test and it would violate the "no source/test changes" boundary. Skipping validation — rejected because the spec defines measurable outcomes that must be verifiable.

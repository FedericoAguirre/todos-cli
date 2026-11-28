# Data Model: ARM Binary Generation Guide

## Entities

### Generation Prerequisite

A tool or input that must be present before cross-building starts.

| Field | Type | Description |
|-------|------|-------------|
| Name | string | Toolchain component or source input |
| Purpose | string | Why it is needed for generation |
| Verification method | string | Read-only check that confirms it is available |

**Validation rules**: Every prerequisite listed in the guide has a verification method (FR-004); missing prerequisites are detected before a build is attempted (edge case).

**Examples**: Rust toolchain, both Linux GNU targets, cross linkers, pinned source checkout.

### Build-Time Environment Variable Entry

A documented setting used during cross-building.

| Field | Type | Description |
|-------|------|-------------|
| Name | string | Per-target linker setting name |
| Purpose | string | Selects the cross linker for one target |
| Expected value | string | Linker executable name for that target |
| Scope | enum | `build time` |
| Target | enum | `aarch64-unknown-linux-gnu` or `armv7-unknown-linux-gnueabihf` |

**Validation rules**: Each entry states name, purpose, value, and scope (FR-003); no ambiguous entries in review (SC-004); settings are supplied as environment variables rather than a config file (clarification).

### Generated ARM Binary

The output of a cross-build path.

| Field | Type | Description |
|-------|------|-------------|
| Architecture label | enum | `arm64 (AArch64)` or `armv7 (32-bit ARM)` (FR-005) |
| Build target | string | Target triple used for the build |
| Source version | string | Release version from the pinned checkout |
| Build profile | string | Optimized release profile |
| Checksum file | file | `SHA256SUMS` produced beside the binary in the staging folder |
| Verification status | enum | `unchecked`, `verified`, `rejected` |

**Relationships**: Produced from one Generation Prerequisite set plus one Build-Time Environment Variable Entry. Consumed by one Distribution Package.

**Validation rules**: Metadata must agree with the architecture label before packaging (FR-006, FR-012); checksum file must match the packaged binary (FR-007, SC-005); a failed or mismatched binary is not packaged.

**State transitions**:

```text
unchecked --metadata agrees + checksum recorded--> verified --packaged--> handed off
unchecked --metadata disagrees or build failed--> rejected --correct and rebuild--> unchecked
```

### Distribution Guide

The existing guide document being extended.

| Field | Type | Description |
|-------|------|-------------|
| Location | string | `docs/arm-distribution-guide.md` |
| Generation section | string | Optional local cross-build instructions, inserted before archive layout |
| Prebuilt path | string | Existing maintainer-supplied binary path, unchanged |
| Verification steps | list | Metadata check, checksum check, completeness check |

**Validation rules**: Generation content is inside this document, not a separate one (FR-010); existing prebuilt steps remain valid (FR-011); section numbering and cross-references stay consistent after insertion.

### Distribution Package

The existing handoff artifact.

| Field | Type | Description |
|-------|------|-------------|
| Target label | enum | `arm64 (AArch64)` or `armv7 (32-bit ARM)` |
| Binary | Generated ARM Binary or maintainer-supplied prebuilt binary | Source of the runnable copy |
| Template set | file set | Canonical nine files, unchanged |
| Guide | Distribution Guide | Included unchanged |
| Completeness status | enum | `checked`, `not checked` |

**Validation rules**: Generated binaries feed the same packaging and completeness steps as prebuilt ones (FR-008, SC-008); template set and archive layout are unchanged (assumption).

# Data Model: ARM Distribution Guide

## Entities

### Distribution Guide

The single standalone document delivered with every distribution.

| Field | Type | Description |
|-------|------|-------------|
| Location | string | `docs/arm-distribution-guide.md` in the repository; bundled as `ARM-DISTRIBUTION-GUIDE.md` |
| Audience | string | Software distributor with no project-specific build knowledge |
| Covered architectures | list | `arm64 (AArch64)`, `armv7 (32-bit ARM)` |
| Environment variable inventory | list of Environment Variable Entry | Documented runtime variables |
| Template inventory | Template Set | Canonical files bundled with each package |
| Verification steps | list of string | Checksum comparison, architecture check, completeness check |

**Validation rules**: Must be self-contained (FR-010, SC-008); must be included unchanged in every archive (FR-012); must not describe unsupported architectures as supported (FR-011).

### Distribution Package

One package per supported architecture; the handoff artifact.

| Field | Type | Description |
|-------|------|-------------|
| Architecture label | enum | `arm64 (AArch64)` or `armv7 (32-bit ARM)` (FR-003) |
| Version | string | Released todos-cli version used in the archive folder name |
| Binary | file | Maintainer-supplied prebuilt binary for that architecture |
| Templates | Template Set | Bundled canonical template files |
| Guide | Distribution Guide | Bundled guide document |
| Integrity status | enum | `unverified`, `verified`, `rejected` |

**Relationships**: Contains exactly one Binary, one Template Set, and one Distribution Guide. Produced from one maintainer-supplied binary. Validated by a Checksum Record.

**Validation rules**: Exactly one archive per architecture; binary, templates, and guide in a single top-level folder (FR-008); every required template present in the documented location (FR-009, SC-003); architecture label must agree with the binary's own metadata (FR-009, SC-006); no package may be handed off while integrity status is `unverified` or `rejected` (FR-013, SC-009).

**State transitions**:

```text
unverified --checksum matches + label agrees--> verified --packaged + completeness check passed--> handed off
unverified --checksum mismatch or label disagrees--> rejected --replacement requested--> unverified
```

### Checksum Record

The published integrity value used to verify a maintainer-supplied binary.

| Field | Type | Description |
|-------|------|-------------|
| Algorithm | enum | `SHA-256` |
| Published value | string | Digest published by the maintainer alongside the binary |
| Binary | file | The prebuilt binary the digest corresponds to |

**Validation rules**: One published digest per architecture binary; a mismatch rejects the binary and blocks packaging (FR-013); agreement is required for integrity status `verified` (SC-009).

### Template Set

The canonical set of files bundled into every package.

| Field | Type | Description |
|-------|------|-------------|
| `header.md` | file | Month header for generated TODOS file |
| `1.md` … `7.md` | file | Weekday sections (Monday through Sunday) |
| `todos_due_times.csv` | file | Weekday/priority due-time data used for ICS scheduling |

**Validation rules**: All nine files must be present (FR-006, SC-003); files are bundled unchanged (research decision); placed in `templates/` beside the binary (FR-008).

### Environment Variable Entry

A documented runtime variable.

| Field | Type | Description |
|-------|------|-------------|
| Name | string | `TODOS_DEFAULT_PATH` |
| Purpose | string | Default output directory when no explicit path is supplied |
| Scope | enum | `run time` |
| Precedence | string | Explicit `--path`/`-p` overrides this variable (FR-005) |

**Validation rules**: Each documented entry must state name, purpose, expected value, and scope (FR-004); zero ambiguous entries in review (SC-005); no build-time variables are documented because binaries are prebuilt (research decision).

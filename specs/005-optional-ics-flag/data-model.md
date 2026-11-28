# Data Model: Optional ICS Generation Flag

## Entities

### Calendar Generation Flag

An optional boolean CLI flag that controls calendar output.

| Field | Type | Description |
|-------|------|-------------|
| Name | string | `--generate-ics` |
| Type | enum | boolean flag (no value) |
| Default | enum | `absent` — no calendar generated |
| Help description | string | States that ICS generation is opt-in |

**Validation rules**: Absent by default (FR-002); present requests a calendar (FR-003); repeated occurrences count as a single request; no short alias in this version.

### Monthly Markdown Output

The always-generated TODOS file.

| Field | Type | Description |
|-------|------|-------------|
| Year | integer | Requested year |
| Month | integer | Requested month |
| Output directory | path | Resolved destination |
| Filename | string | `TODOS - YYYYMM.md` |
| Content | string | Rendered from templates |

**Validation rules**: Produced regardless of the flag (FR-004); byte-for-byte identical with and without the flag (SC-003); existing output directory creation behavior retained.

### Monthly Calendar Output

The conditionally generated ICS file.

| Field | Type | Description |
|-------|------|-------------|
| Year | integer | Requested year |
| Month | integer | Requested month |
| Output directory | path | Resolved destination |
| Filename | string | `TODOS - YYYYMM.ics` |
| Events | list | Calendar events with times and reminders |
| Generation status | enum | `not_requested`, `written`, `failed` |

**Relationships**: Generated only when the Calendar Generation Flag is present. Shares the Output Location Setting with the markdown output.

**Validation rules**: Content equivalent to current calendar output (FR-011); no partial file on failure (FR-008); pre-existing files are not deleted or modified when the flag is absent (FR-009).

**State transitions**:

```text
not_requested --flag present + inputs valid--> written
not_requested --flag present + inputs invalid--> failed
failed --inputs corrected and rerun--> written
```

### Output Location Setting

The resolved destination directory for generated files.

| Field | Type | Description |
|-------|------|-------------|
| Explicit path | string or absent | Value of the path argument |
| Default path | string or absent | Value of the default-path environment variable |
| Resolved directory | path | Explicit path, else default path, else current directory |

**Validation rules**: Explicit path takes precedence; the same resolved directory is used for both output files (FR-005); the flag does not affect resolution.

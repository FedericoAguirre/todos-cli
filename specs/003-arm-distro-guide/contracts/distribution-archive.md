# Contract: Distribution Archive

This contract defines the handoff artifact produced by following the ARM distribution guide. It is the external interface between the distributor and the recipient. It does not change the todos-cli CLI.

## Archive Identity

| Property | Value |
|----------|-------|
| Format | `.tar.gz` |
| Filename | `todos-cli-<version>-<arch>.tar.gz` |
| `<arch>` values | `arm64` or `armv7` |
| Top-level folder | `todos-cli-<version>-<arch>/` |

## Required Contents

```text
todos-cli-<version>-<arch>/
├── todos-cli
├── templates/
│   ├── header.md
│   ├── 1.md
│   ├── 2.md
│   ├── 3.md
│   ├── 4.md
│   ├── 5.md
│   ├── 6.md
│   ├── 7.md
│   └── todos_due_times.csv
└── ARM-DISTRIBUTION-GUIDE.md
```

No other files are required. Installer scripts, package-manager metadata, and additional templates are outside this contract.

## Preconditions

1. The binary was supplied prebuilt by the maintainer for the target architecture (not compiled by the distributor).
2. The SHA-256 digest of the binary matches the maintainer-published value.
3. The binary's own metadata agrees with the archive's architecture label.

If any precondition fails, the archive MUST NOT be produced or handed off.

## Postconditions (Recipient-Observable)

- Running the bundled binary with a year/month and no explicit path, with `TODOS_DEFAULT_PATH` set, writes `TODOS - YYYYMM.md` and `TODOS - YYYYMM.ics` into that directory.
- Running it with an explicit `--path` writes to the explicit path regardless of `TODOS_DEFAULT_PATH`.
- Generated markdown contains the header and all seven weekday sections; ICS events use the bundled `todos_due_times.csv` mapping.

## Verification Contract

A completeness check passes only when all of the following hold:

1. Exactly one archive exists per architecture label.
2. Every file listed in Required Contents is present in the documented location.
3. Both architecture labels are canonical (`arm64 (AArch64)`, `armv7 (32-bit ARM)`) and match the binary metadata.
4. Both binaries passed SHA-256 comparison before packaging.

## Error Contract

| Condition | Required guide behavior |
|-----------|-------------------------|
| Checksum mismatch | Stop, request a replacement from the maintainer, do not package or hand off |
| Architecture label disagrees with binary metadata | Stop and do not hand off until corrected |
| Required template missing | Detect during completeness check; do not hand off |
| `TODOS_DEFAULT_PATH` unset and no explicit path | Guide states the resulting behavior and directs the user to supply an explicit path |

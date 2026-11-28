# Contract: CLI Environment Behavior (Documented, Unchanged)

This contract describes the runtime interface that the distribution guide documents for recipients. The CLI itself is not modified by this feature.

## Arguments

| Argument | Alias | Required | Description |
|----------|-------|----------|-------------|
| `--year` | `-y` | Yes | Year used for the generated `TODOS - YYYYMM` files |
| `--month` | `-m` | Yes | Month used for the generated `TODOS - YYYYMM` files |
| `--path` | `-p` | No | Output directory for generated files |

## Environment Variable

| Variable | Scope | Default | Description |
|----------|-------|---------|-------------|
| `TODOS_DEFAULT_PATH` | Run time | Unset | Output directory used when `--path`/`-p` is omitted |

## Resolution Rules

1. If `--path`/`-p` is supplied, its value is used and `TODOS_DEFAULT_PATH` is ignored.
2. If `--path`/`-p` is omitted and `TODOS_DEFAULT_PATH` is set, the variable's value is used.
3. If neither is supplied, the guide states the resulting behavior and directs the user to provide an explicit path (see distribution-archive.md Error Contract).

## Files Produced

| File | Description |
|------|-------------|
| `TODOS - YYYYMM.md` | Monthly TODOS markdown built from the bundled `header.md` and `1.md`–`7.md` templates |
| `TODOS - YYYYMM.ics` | Calendar file whose event times come from the bundled `todos_due_times.csv` |

Both files are written to the same resolved output directory. Generation behavior is identical for `arm64` and `armv7` packages.

## Contract Stability

This contract reflects existing todos-cli behavior. The guide MUST describe it accurately and MUST NOT promise behavior not present in the CLI, since no code changes are part of this feature.

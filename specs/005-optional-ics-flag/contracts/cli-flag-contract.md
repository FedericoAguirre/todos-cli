# Contract: CLI Flag Interface

This contract defines the command-line interface change. Existing arguments keep their names and behavior.

## Arguments

| Argument | Alias | Required | Description |
|----------|-------|----------|-------------|
| `--year` | `-y` | Yes | Year for the generated files |
| `--month` | `-m` | Yes | Month for the generated files (1–12) |
| `--path` | `-p` | No | Output directory for generated files |
| `--generate-ics` | none | No | Boolean flag; requests ICS calendar generation |

## Behavior Matrix

| Invocation | Markdown file | ICS file |
|------------|---------------|----------|
| No `--generate-ics` | Created | Not created |
| With `--generate-ics` | Created | Created (same directory) |

## Output Path Resolution

1. `--path`/`-p` supplied → use it, ignore the default-path environment variable.
2. No path, environment variable set → use the variable.
3. Neither → current directory.

The same resolved directory is used for both files. The new flag does not change resolution.

## Help Output

Help MUST list `--generate-ics` and state that calendars are not generated unless the flag is passed.

## Exit Status and Diagnostics

| Outcome | Exit status | Diagnostics |
|---------|-------------|-------------|
| Markdown created, no calendar requested | 0 | Normal output only |
| Both files created | 0 | Normal output only |
| Calendar requested but generation fails | Non-zero | Clear error mentioning the calendar on stderr |
| Markdown generation fails | Non-zero | Existing behavior |

On calendar failure, the already-created markdown file is retained and no partial ICS file is written.

## Compatibility

All previously supported argument combinations remain valid. Scripts that expected a calendar on every run must now pass `--generate-ics`; this change is documented in the README and help output.

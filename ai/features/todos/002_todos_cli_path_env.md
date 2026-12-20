# TODOS_CLI_PATH environment variable

Status: Implemented 2026-12-19 on branch `feature/002-003-004-releases`
(pending the v0.5.0 release, tap repo, and HOMEBREW_TAP_TOKEN secret).
Release version for the complete 002+003+004 set: **0.5.0**.
Repository: https://github.com/FedericoAguirre/todos-cli

## User story

As a **todos-cli user on macOS and Linux**, I want **one consistent
environment variable, `TODOS_CLI_PATH`, pointing at `$HOME/.todos_cli`**,
so that **deploys behave the same on both platforms** instead of relying on
the current `TODOS_DEFAULT_PATH="$HOME/Documents/Mapas/TODOS"` setup.

The output is a **Markdown** file (`TODOS - YYYYMM.md`), plus the opt-in
ICS calendar with `--generate-ics`. No other tool compatibility is claimed
in the documentation.

## Decisions (product owner, 2026-12-19)

1. **Semantics: output directory only.** `TODOS_CLI_PATH` is where the
   generated Markdown (and ICS) files are written. It is not an
   application home, with one exception: the template override folder is
   `$TODOS_CLI_PATH/templates` (decision A below).
2. **Migration: fallback with deprecation warning.** Precedence:
   `--path` > `TODOS_CLI_PATH` > `TODOS_DEFAULT_PATH` (honored, with a
   deprecation warning on stderr naming the new variable) > default.
3. **Unset variable: default `$HOME/.todos_cli`.** The current-directory
   (`.`) default is removed. README.md is updated to document the new
   variable, the default, and the precedence.
4. **Missing directory: create it**, including parents. If creation or
   writing fails (e.g. not writable), fail with an actionable error and
   leave no partial files.

## Decisions (continued)

A. **Template override: `$TODOS_CLI_PATH/templates`.** Lookup order:
   `templates/` in the working directory, then next to the executable,
   then `$TODOS_CLI_PATH/templates` (using the variable value, or the
   `$HOME/.todos_cli` default when unset — independent of `--path` and of
   the legacy fallback), then the embedded templates. The first folder
   present wins; if it is incomplete, the run fails loudly with no
   partial files instead of falling through to the next source.
B. **Version: 0.5.0**, released when features 002, 003, and 004 are all
   complete.
C. **Path forms**: a leading `~/` is expanded against `$HOME`; relative
   paths are accepted and resolved against the working directory. This
   applies to `TODOS_CLI_PATH`, `TODOS_DEFAULT_PATH`, and `--path`.

## Acceptance criteria

**Scenario 1: New variable honored**
Given `TODOS_CLI_PATH` is set and no `--path` is provided,
When the CLI runs with `--year` and `--month`,
Then the Markdown file (and ICS, if `--generate-ics`) is written under
`TODOS_CLI_PATH`.

**Scenario 2: Explicit path wins**
Given both `--path` and `TODOS_CLI_PATH`,
When the CLI runs,
Then output goes to the `--path` directory and no deprecation warning is
printed.

**Scenario 3: Legacy fallback with warning**
Given only `TODOS_DEFAULT_PATH` is set,
When the CLI runs,
Then output goes to `TODOS_DEFAULT_PATH` and stderr warns that
`TODOS_DEFAULT_PATH` is deprecated in favor of `TODOS_CLI_PATH`.

**Scenario 4: New variable beats legacy**
Given both variables are set,
When the CLI runs without `--path`,
Then output goes to `TODOS_CLI_PATH`.

**Scenario 5: Default when unset**
Given neither `--path` nor any variable,
When the CLI runs,
Then output goes to `$HOME/.todos_cli`, creating it if needed.

**Scenario 6: Missing nested directory**
Given the resolved directory does not exist,
When the CLI runs,
Then the directory (with parents) is created and the files are written.

**Scenario 7: Template override in TODOS_CLI_PATH**
Given a complete `$TODOS_CLI_PATH/templates` folder and no `templates/`
in the working directory or next to the executable,
When the CLI runs,
Then the Markdown and ICS are generated from the override templates.
Given that folder present but incomplete, the run fails loudly with no
partial files and does not fall back to the embedded templates.

**Scenario 8: Tilde and relative paths**
Given `TODOS_CLI_PATH=~/todos` or a relative value,
When the CLI runs,
Then output goes to `$HOME/todos` or the cwd-relative directory,
respectively.

**Scenario 9: Unwritable directory**
Given the resolved directory cannot be created or written,
When the CLI runs,
Then it exits non-zero with an actionable error and leaves no partial
Markdown or ICS file.

## Definition of Done

- Path resolution implements the precedence above in one testable
  function; automated tests cover every scenario (env values injected,
  not mutated globally).
- README.md documents `export TODOS_CLI_PATH="$HOME/.todos_cli"` for zsh
  and bash, the `$HOME/.todos_cli` default, the precedence, and the
  `TODOS_DEFAULT_PATH` deprecation. The output is described as Markdown;
  no third-party tool compatibility is claimed.
- `--help` documents the variable, default, and precedence.
- Release/customization documents (features 003/004) use the new variable.

## Architect notes

- Resolve `$HOME` via the standard home-directory lookup; if `HOME` is
  unset and no path/variable is given, fail with a clear error instead of
  writing to a relative `.todos_cli`.
- The deprecation warning goes to stderr once per run, never to stdout,
  so scripts consuming stdout are unaffected.

## Estimate (minutes)

| Task | Estimate |
|---|---:|
| Path resolution + precedence + deprecation warning + tests | 90 |
| Directory creation / error handling + tests | 60 |
| README/help/migration docs | 45 |
| **Total** | **195** |

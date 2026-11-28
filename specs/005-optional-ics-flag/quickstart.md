# Quickstart: Validate the Optional ICS Generation Flag

This guide validates the opt-in calendar behavior end-to-end. Interface details are in [cli-flag-contract.md](contracts/cli-flag-contract.md) and [ics-generation-contract.md](contracts/ics-generation-contract.md); entity rules are in [data-model.md](data-model.md).

## Prerequisites

- Built todos-cli binary (`cargo build --release`).
- The canonical `templates/` directory available in the working directory.
- A writable temporary output directory.

## Setup

```sh
export BIN="./target/release/todos-cli"
export WORK=$(mktemp -d)
mkdir -p "$WORK/out"
```

Run every scenario from the repository root unless stated otherwise, so the bundled templates are visible.

---

## Scenario 1: No flag means no calendar

```sh
"$BIN" -y 2026 -m 11 -p "$WORK/out"
ls "$WORK/out"
```

**Expected outcome**: `TODOS - 202611.md` exists, `TODOS - 202611.ics` does not (SC-001).

## Scenario 2: Flag requests a calendar

```sh
"$BIN" -y 2026 -m 11 -p "$WORK/out" --generate-ics
ls "$WORK/out"
```

**Expected outcome**: Both `TODOS - 202611.md` and `TODOS - 202611.ics` exist; the ICS contains the expected events for November 2026 (SC-002).

## Scenario 3: Output path precedence

```sh
export TODOS_DEFAULT_PATH="$WORK/default"
"$BIN" -y 2026 -m 12 --generate-ics
"$BIN" -y 2026 -m 12 -p "$WORK/explicit" --generate-ics
```

**Expected outcome**: The default-path run writes both files to `$WORK/default`; the explicit-path run writes both to `$WORK/explicit` and ignores the variable (FR-005).

## Scenario 4: Calendar failure is explicit and leaves no partial file

```sh
mkdir -p "$WORK/no-csv/templates"
cp templates/*.md "$WORK/no-csv/templates/"
mkdir -p "$WORK/failed-out"
cd "$WORK/no-csv"
"$BIN" -y 2026 -m 11 -p "$WORK/failed-out" --generate-ics
echo "exit=$?"
ls "$WORK/failed-out"
```

**Expected outcome**: Exit status is non-zero; stderr contains a clear error mentioning the calendar; the markdown file is present; no ICS file exists (FR-008, SC-005).

## Scenario 5: Existing calendar is preserved without the flag

```sh
echo "keep me" > "$WORK/out/TODOS - 202611.ics"
cd /Users/federicoaguirre/Documents/proyectos/todos-cli
"$BIN" -y 2026 -m 11 -p "$WORK/out"
cat "$WORK/out/TODOS - 202611.ics"
```

**Expected outcome**: The pre-existing ICS file is unchanged (FR-009, SC-007).

## Scenario 6: Markdown output is identical in both modes

```sh
mkdir -p "$WORK/md-a" "$WORK/md-b"
"$BIN" -y 2026 -m 10 -p "$WORK/md-a"
"$BIN" -y 2026 -m 10 -p "$WORK/md-b" --generate-ics
diff "$WORK/md-a/TODOS - 202610.md" "$WORK/md-b/TODOS - 202610.md"
```

**Expected outcome**: No differences (SC-003).

## Scenario 7: Help documents the flag

```sh
"$BIN" --help | grep -A2 -- '--generate-ics'
```

**Expected outcome**: The flag is listed and the help text states that calendars are not generated unless it is passed (FR-006, SC-004).

---

## Completion Criteria

All seven scenarios pass, the test suite and coverage gate pass, and the README documents the default behavior and the opt-in flag (FR-007). See the contracts for full interface and failure rules.

## Validation Record (2026-11-28)

Executed during `/speckit.implement` against the completed implementation:

| Scenario | Result | Evidence / note |
|----------|--------|-----------------|
| 1 — no flag, no calendar | PASS | Markdown created, no ICS file in the output directory. |
| 2 — flag requests calendar | PASS | Both markdown and ICS created for the same year/month. |
| 3 — output path precedence | PASS | Both files written to `TODOS_DEFAULT_PATH` and to an explicit `-p` path (variable ignored). |
| 4 — calendar failure | PASS | Missing scheduling data produced a non-zero exit and `Error creating ICS calendar` on stderr; markdown retained; no partial ICS. |
| 5 — existing ICS preserved | PASS | Pre-existing ICS content unchanged after a no-flag run. |
| 6 — markdown equivalence | PASS | Markdown bytes identical with and without the flag. |
| 7 — help documents flag | PASS | `--generate-ics` listed with opt-in description. |

**Quality gates**: `cargo fmt --check` clean, `cargo clippy --all-targets` clean, 58 tests passing across all targets, line coverage 96.37% (186/193) via `cargo tarpaulin`.

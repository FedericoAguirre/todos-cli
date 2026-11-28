# Contract: ICS Generation and Failure Handling

This contract defines when and how the ICS calendar is written, and what happens on failure.

## Trigger

- Flag absent: the scheduling data file is not read and no ICS file is created.
- Flag present: the scheduling data is read, events are generated, and the ICS file is written to the resolved output directory.

## Output

| Property | Value |
|----------|-------|
| Filename | `TODOS - YYYYMM.ics` |
| Directory | Same resolved destination as the markdown file |
| Content | Equivalent to current supported ICS output: calendar events with times and reminders derived from the markdown and scheduling data |

## Failure Contract

| Condition | Required behavior |
|-----------|-------------------|
| Scheduling data missing or malformed | Clear error mentioning the calendar on stderr; non-zero exit; markdown retained; no ICS file |
| ICS write fails | Clear error mentioning the calendar on stderr; non-zero exit; markdown retained; no partial ICS file |
| Markdown generation fails | Existing behavior; calendar is not attempted |
| ICS file already exists and flag is absent | Leave the existing file untouched |

## Preconditions

- Markdown file has been generated for the same year, month, and destination.
- When the flag is present, scheduling data must be readable and valid.

## Verification Points

- With the flag, the ICS file exists and contains the expected number of events for the month.
- Without the flag, no new ICS file exists.
- After an induced failure, no partial ICS file exists and the markdown file still exists.

# Feature Specification: Optional ICS Generation Flag

**Feature Branch**: `006-optional-ics-flag`

**Created**: 2026-11-28

**Status**: Draft

**Input**: User description: "As a todos-cli user I want to be able to generate an ICS calendar only when the --generate-ics flag is passed to the cli"

## Clarifications

### Session 2026-11-28

- Q: When `--generate-ics` is passed but the calendar cannot be produced, what should happen to the markdown file already created in that run? → A: Keep the markdown file, report a clear calendar error, and write no calendar file.
- Q: What exit status should the tool return when a calendar is requested but cannot be generated? → A: Non-zero exit status, with the error written to the diagnostics stream.

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - Generate No Calendar by Default (Priority: P1)

As a todos-cli user, I want a normal run to produce only the monthly TODOS markdown file, so that I do not get calendar files I did not ask for and my output directory stays clean.

**Why this priority**: This is the core of the request — the calendar must stop being produced automatically. Without this, adding a flag would not change the default behavior users care about.

**Independent Test**: Run the tool for a year and month without any calendar flag and confirm that the markdown file is created while no ICS calendar file appears in the output directory. This can be tested without using the new flag at all.

**Acceptance Scenarios**:

1. **Given** an empty output directory, **When** the user runs the tool for a month without `--generate-ics`, **Then** the monthly TODOS markdown file is created and no ICS file is created.
2. **Given** a previous ICS file already exists in the output directory, **When** the user runs the tool without `--generate-ics`, **Then** that existing ICS file is left untouched.
3. **Given** the tool's help output, **When** the user reads it, **Then** the default (no calendar generated) is stated clearly.

---

### User Story 2 - Generate a Calendar on Request (Priority: P1)

As a todos-cli user, I want to request a calendar explicitly by passing `--generate-ics`, so that when I do want a calendar I get the same useful output I get today without any extra setup.

**Why this priority**: This is the second half of the explicit request; users who rely on calendars need a reliable opt-in path.

**Independent Test**: Run the tool for a year and month with `--generate-ics` and confirm that both the markdown file and a valid ICS calendar are created in the resolved output directory. This can be tested without reference to the default behavior.

**Acceptance Scenarios**:

1. **Given** an empty output directory, **When** the user runs the tool with `--generate-ics`, **Then** both the markdown file and an ICS calendar for the same year and month are created.
2. **Given** `--generate-ics` is passed together with an explicit output path, **When** the tool runs, **Then** both files are written to that explicit path.
3. **Given** `--generate-ics` is passed without an explicit output path while the default-path environment variable is set, **When** the tool runs, **Then** both files are written to the default path.
4. **Given** the flag is passed, **When** the generated calendar is inspected, **Then** it contains the same calendar events and time information that calendar output has today.

---

### User Story 3 - Understand and Recover from Calendar Behavior (Priority: P2)

As a todos-cli user, I want the tool to explain the new flag and to fail clearly if a requested calendar cannot be produced, so that I can decide when to use it and can recover without guessing.

**Why this priority**: Because this changes existing behavior, discoverability and clear failure handling reduce support burden and prevent silent surprises.

**Independent Test**: A user reads the tool's help and user documentation, then deliberately makes calendar generation fail; they can identify the cause from the message and confirm no partial calendar file was left behind.

**Acceptance Scenarios**:

1. **Given** the tool's help output, **When** the user looks for calendar options, **Then** they find `--generate-ics` and a short description of what it does.
2. **Given** the user documentation, **When** the user reads the usage section, **Then** the default behavior and the opt-in flag are both documented.
3. **Given** calendar generation is requested but the required scheduling data is unavailable, **When** the tool runs, **Then** it keeps the markdown file, reports a clear error mentioning the calendar to the diagnostics stream, exits with a non-zero status, and does not leave a partial ICS file.
4. **Given** an existing script that expected a calendar on every run, **When** the user reads the documentation, **Then** the behavior change is called out so they know to pass the flag.

---

### Edge Cases

- What happens when the output directory does not exist? The tool must continue to create it as it does today, for both flag states.
- What happens when `--generate-ics` is specified more than once in the same invocation? It must be treated as a single request for a calendar.
- What happens when the flag is used together with the short or long forms of the existing year, month, and path arguments? All existing arguments must keep their current meaning.
- What happens when calendar generation fails after the markdown file was already created? The tool must keep the markdown file, report the failure clearly, and leave no partial calendar file.
- What happens when calendar scheduling data is missing or malformed? The tool must report an actionable error rather than producing an empty or invalid calendar.
- What happens on a run without the flag when an old calendar file exists from a previous release? The tool must not delete, rename, or overwrite that file.

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: The CLI MUST accept a `--generate-ics` flag that requests calendar generation.
- **FR-002**: When `--generate-ics` is absent, the CLI MUST NOT create a new ICS calendar file.
- **FR-003**: When `--generate-ics` is present, the CLI MUST create the monthly ICS calendar alongside the markdown file.
- **FR-004**: Markdown generation and its output MUST be identical whether or not `--generate-ics` is present.
- **FR-005**: Output path resolution from the explicit path argument or the default-path environment variable MUST apply equally to both files and MUST NOT be changed by the flag.
- **FR-006**: The CLI's help output MUST describe `--generate-ics` and state that calendars are not generated by default.
- **FR-007**: User documentation MUST describe the default behavior, the opt-in flag, and the change from the previous always-on behavior.
- **FR-008**: When calendar generation is requested and fails, the CLI MUST keep the already-created markdown file, report a clear error mentioning the calendar to the diagnostics stream, exit with a non-zero status, and MUST NOT leave a partial calendar file.
- **FR-009**: A run without `--generate-ics` MUST NOT delete, rename, or modify an existing ICS calendar file in the output directory.
- **FR-010**: All existing arguments and their behavior MUST remain valid and unchanged.
- **FR-011**: Calendar content produced with `--generate-ics` MUST preserve the currently supported event structure, event times, and reminders.

### Key Entities *(include if feature involves data)*

- **Calendar Generation Flag**: An optional boolean CLI flag (`--generate-ics`). Attributes: name, presence/absence, effect on output.
- **Monthly Markdown Output**: The always-generated TODOS file. Attributes: year, month, output directory, content.
- **Monthly Calendar Output**: The conditionally generated ICS file. Attributes: year, month, output directory, events, event times, reminders.
- **Output Location Setting**: The resolved destination directory. Attributes: explicit path argument, default-path environment variable, precedence.

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: 100% of runs without `--generate-ics` produce no new calendar file, verified across all supported output-path configurations.
- **SC-002**: 100% of runs with `--generate-ics` produce a calendar containing the expected events and times for the requested month.
- **SC-003**: Markdown output for the same year, month, and destination is byte-for-byte identical with and without the flag in 100% of test cases.
- **SC-004**: In a user test, 95% of participants can determine the default behavior and how to request a calendar from help or documentation alone.
- **SC-005**: 100% of deliberately induced calendar failures produce an actionable error message on the diagnostics stream, a non-zero exit status, and no partial calendar file.
- **SC-006**: Zero regressions in existing argument behavior across the full set of previously supported invocations.
- **SC-007**: 100% of pre-existing calendar files remain unchanged after a run without the flag.
- **SC-008**: 90% of users report that the new behavior matches their expectation for an opt-in calendar.

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- Calendar generation becomes opt-in intentionally; this is a behavior change from the current always-on calendar output and will be called out in the documentation.
- `--generate-ics` is a boolean flag with no value and no short alias unless requested later.
- The markdown file is always generated; the flag affects only calendar output.
- Calendar content, file naming, and format remain unchanged — only the condition for generating it changes.
- If calendar generation fails after markdown creation, the markdown file is retained as valid output and no calendar file is produced.
- Existing calendar files in the output directory are user data and are never deleted or modified by a run without the flag.
- The existing precedence of an explicit path over the default-path environment variable is unchanged.
- Existing arguments for year, month, and path keep their names and behavior.
- Documentation updated for this feature includes the CLI help text and the user-facing usage guide.

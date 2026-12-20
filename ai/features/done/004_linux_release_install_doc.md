# Linux release installation document

Status: Implemented 2026-12-19 on branch `feature/002-003-004-releases`
(pending the v0.5.0 release, tap repo, and HOMEBREW_TAP_TOKEN secret).
Release version for the complete 002+003+004 set: **0.5.0**.
Repository: https://github.com/FedericoAguirre/todos-cli

## User story

As a **todos-cli user on Linux**, I want **an installation document inside
the Linux release**, so that **from the GitHub Release download I can
verify, install, configure, upgrade, and uninstall todos-cli without
reading the source or the distributor guide**.

Context: `release.yml` already publishes Linux tarballs on `v*` tags
(`x86_64` and ARMv6 `arm-unknown-linux-gnueabihf.2.31` for Raspberry Pi)
with binary, `templates/`, `ARM-DISTRIBUTION-GUIDE.md`, and sha256 files.
That guide is written for distributors; end users need install steps.

## Decisions (product owner, 2026-12-19)

10. **Both architectures**: `x86_64` and ARMv6/Raspberry Pi, with a
    `uname -m` table to pick the right asset. No `aarch64` Linux asset
    in this feature.
11. **Both install locations documented**, recommending `~/.local/bin`
    (no sudo, with the PATH note) over `/usr/local/bin` (sudo). Editable
    templates live in `$TODOS_CLI_PATH/templates`
    (`$HOME/.todos_cli/templates` by default), per feature 002 decision A.
12. **Document in both places**: `INSTALL-LINUX.md` inside every Linux
    tarball and in the repo `docs/`, linked from the release notes,
    beside (not replacing) `ARM-DISTRIBUTION-GUIDE.md`.

## Decisions (continued)

A. **Template override: `$TODOS_CLI_PATH/templates`** (feature 002
   decision A), with the same lookup order and fail-loud semantics.
B. **Language: English**, like the rest of the repo docs.
C. **Lifecycle scope**: checksum verification (`sha256sum -c`),
   `TODOS_CLI_PATH` setup in `.bashrc`/`.zshrc`, first run with
   `--generate-ics`, upgrade preserving templates/config, and uninstall
   stating what remains in `$HOME/.todos_cli` are in scope.
   `.deb`/`.rpm`/AppImage packages are out of scope.
D. **Version: 0.5.0**, released when features 002, 003, and 004 are all
   complete.

## Acceptance criteria

**Scenario 1: Install from the release download**
Given a Linux machine and the correct release tarball for its
architecture (per the `uname -m` table),
When the user follows `INSTALL-LINUX.md` step by step,
Then `todos-cli --version` works from a new shell.

**Scenario 2: Verify before installing**
Given the tarball and its `.sha256` file,
When the user runs the documented verification command,
Then it reports OK, and a corrupted download is detected before install.

**Scenario 3: First generation**
Given the installed CLI and the documented `TODOS_CLI_PATH` setup
(feature 002, default `$HOME/.todos_cli`),
When the user runs the documented example with `--generate-ics`,
Then the Markdown and ICS files appear in the configured directory,
using embedded templates if no override folder exists.

**Scenario 4: Upgrade and uninstall**
Given an installed older version,
When the user follows the upgrade steps,
Then the new version runs and user templates/config survive; following
the uninstall steps removes the binary and states what remains.

## Definition of Done

- `INSTALL-LINUX.md` ships in each Linux tarball and in `docs/` from one
  source file staged by `release.yml`; the completeness check verifies
  its presence in each tarball.
- Every command in the document is copy-pasteable and was executed
  verbatim on `x86_64` Linux and on ARMv6 (or its documented equivalent)
  before release.
- README links the Linux install path next to the macOS brew path
  (feature 003).

## Architect notes

- Stage the document into the tarballs the same way
  `ARM-DISTRIBUTION-GUIDE.md` is staged today, so the shipped copy cannot
  drift from the reviewed one.
- Embedded templates make the binary standalone; the document says so
  explicitly, so a missing `templates/` folder next to the binary is not
  mistaken for a broken install — while a present-but-incomplete override
  folder still fails loudly by design.

## Estimate (minutes)

| Task | Estimate |
|---|---:|
| Installation document (install/verify/configure/upgrade/uninstall) | 90 |
| Release workflow staging + completeness check | 45 |
| Verbatim execution test on x86_64 + ARMv6 | 60 |
| README/release notes links | 30 |
| **Total** | **225** |

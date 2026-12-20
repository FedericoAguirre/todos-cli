# macOS release installable with Homebrew (M family)

Status: Implemented 2026-12-19 on branch `feature/002-003-004-releases`
(pending the v0.5.0 release, tap repo, and HOMEBREW_TAP_TOKEN secret).
Release version for the complete 002+003+004 set: **0.5.0**.
Repository: https://github.com/FedericoAguirre/todos-cli

## User story

As a **todos-cli user on an Apple silicon (M family) Mac**, I want **to
install the release with Homebrew from the GitHub Release**, so that
**installing and upgrading is one `brew` command**, and I want **a
customization document in the release** so I can adapt templates and paths
without reading the source.

Context: the speed build already exists (`.github/actions/build-m3`,
`build-macos-m3.yml` Gitflow workflow, `make m3`, `[profile.speed]`,
templates embedded in the binary plus `dist/templates/`). A local-only
formula generator exists (`scripts/brew-local.sh`, `file://` url). What is
missing is the public path: a tap formula pointing at a GitHub Release
asset. GitHub Actions artifacts cannot serve this (they expire and require
authentication).

## Decisions (product owner, 2026-12-19)

5. **Tap: `FedericoAguirre/homebrew-tap`** — install command:
   `brew install FedericoAguirre/tap/todos-cli`.
6/7. **Compatibility: the whole M family.** One family asset:
   `[profile.speed]` with `-C target-cpu=apple-m1`, running on M1 and
   newer. A binary compiled with `-C target-cpu=apple-m3` may use
   instructions M1/M2 lack, so the release asset is not M3-tuned; the
   maintainer's local `make m3` build stays `apple-m3`.
8. **Customization document in both places**: `CUSTOMIZATION.md` inside
   the release tarball and in the repo `docs/`, linked from the release
   notes, in English.
9. **Formula updates are automatic** on each `v*` tag: the release
   workflow updates version + sha256 in the tap (requires a token secret
   with write access to `homebrew-tap`).

## Decisions (continued)

A. **Chip-asset strategy: one family asset** (decision 6/7 above),
   published as `todos-cli-<version>-macos-arm64.tar.gz`. No per-chip
   formula selection, no M3-only caveat.
B. **Document language: English**, like the rest of the repo docs.
   `CUSTOMIZATION.md` covers `TODOS_CLI_PATH` and the
   `$TODOS_CLI_PATH/templates` override (feature 002), editing
   `templates/*.md`, `todos_due_times.csv` rules, `--generate-ics`,
   shell profile setup, and upgrade/uninstall.
C. **Signing: unsigned is accepted.** No ad-hoc signing step; Homebrew's
   handling of the unsigned binary is the documented behavior.
D. **Version: 0.5.0**, released when features 002, 003, and 004 are all
   complete.

## Acceptance criteria

**Scenario 1: Install from the tap**
Given Homebrew on an M1-or-newer Mac with macOS 14+,
When the user runs `brew install FedericoAguirre/tap/todos-cli`,
Then `todos-cli --version` works, the binary uses the speed profile, and
templates are embedded.

**Scenario 2: Generate from any directory**
Given the brew-installed CLI and no `templates/` folder in the working
directory,
When the user generates a month with `--generate-ics`,
Then the Markdown and ICS files are produced from the embedded templates,
in `TODOS_CLI_PATH` or the `$HOME/.todos_cli` default (feature 002).

**Scenario 3: Customization document present**
Given the downloaded release tarball and the repo `docs/`,
When either is opened,
Then `CUSTOMIZATION.md` is present in both and its steps work as written.

**Scenario 4: Automatic formula update**
Given a new `v*` tag whose version matches `Cargo.toml`,
When the release workflow finishes,
Then the GitHub Release contains the macOS asset + sha256 and the tap
formula points at it with the matching checksum, with no manual step.

**Scenario 5: Upgrade**
Given an older brew-installed version and a newer release,
When the user runs `brew upgrade`,
Then the new version installs with the checksum verified.

## Definition of Done

- `release.yml` publishes the agreed macOS asset(s) + sha256 on `v*`
  tags; completeness check covers binary, all nine template files, and
  `CUSTOMIZATION.md`.
- Tap repo exists with `Formula/todos-cli.rb`; install/upgrade/uninstall
  verified; `brew test` generates a month and ICS in a temp dir.
- README documents the brew install command and the supported chips.
- The local formula generator (`scripts/brew-local.sh`) remains for
  pre-release testing; it is not the distribution channel.

## Architect notes

- Formula: `depends_on arch: :arm64`, `depends_on macos: :sonoma`,
  templates to `pkgshare` as editable copies; embedded templates remain
  the runtime default, and a present-but-incomplete on-disk override
  still fails loudly.
- The release asset uses `-C target-cpu=apple-m1`; do not reuse the
  local M3 build artifact (`apple-m3`) as the release asset.

## Estimate (minutes)

| Task | Estimate |
|---|---:|
| macOS asset in release workflow + checksums + completeness check | 120 |
| Tap repo + formula + brew test | 90 |
| Automatic formula update on tag | 90 |
| Customization document (tarball + docs/) | 60 |
| README/release notes | 30 |
| **Total** | **390** |

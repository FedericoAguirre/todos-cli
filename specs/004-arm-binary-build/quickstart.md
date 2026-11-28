# Quickstart: Validate the ARM Binary Generation Guide

This guide validates that the generation instructions in `docs/arm-distribution-guide.md` are complete and consistent with the existing distribution workflow. Interface details are in [arm-build-contract.md](contracts/arm-build-contract.md) and [guide-update-contract.md](contracts/guide-update-contract.md); entity rules are in [data-model.md](data-model.md).

## Prerequisites

- Repository checkout with `docs/arm-distribution-guide.md` present.
- Rust toolchain available for a host release build.
- For a live cross-build only: both Linux GNU targets installed and both cross linkers available.

Scenario 3 uses a host build because the ARM cross toolchain is not guaranteed in a clean environment; the commands and settings themselves are validated exactly as documented.

## Setup

```sh
export GUIDE="docs/arm-distribution-guide.md"
export BUILD_CONTRACT="specs/004-arm-binary-build/contracts/arm-build-contract.md"
```

---

## Scenario 1: Guide placement and required content

```sh
grep -n '^## ' "$GUIDE"
```

**Expected outcome**: A section titled "Generate the binaries yourself (optional)" appears between Prerequisites and Archive layout and naming; later sections are renumbered sequentially and internal references match. The section contains all nine required content items from [guide-update-contract.md](contracts/guide-update-contract.md).

## Scenario 2: Prerequisite checks

```sh
rustc --version
rustup target list --installed
command -v aarch64-linux-gnu-gcc
command -v arm-linux-gnueabihf-gcc
```

**Expected outcome**: The guide lists a read-only check for each prerequisite and states what to do when one is missing. Missing items on the host are reported, not silently assumed.

## Scenario 3: Build commands and settings

```sh
grep -n 'cargo build --release --target' "$GUIDE"
grep -n 'CARGO_TARGET_' "$BUILD_CONTRACT"
cargo build --release
```

**Expected outcome**: Both target-specific release build commands are documented with the exact target names from [arm-build-contract.md](contracts/arm-build-contract.md); the two linker environment variable names match the contract; a host release build succeeds, confirming the command/profile pattern.

## Scenario 4: Architecture verification step

```sh
file target/release/todos-cli
grep -n 'file <generated-binary>' "$GUIDE"
```

**Expected outcome**: The guide requires metadata inspection of every generated binary and forbids packaging when metadata disagrees with the canonical label. A live positive match requires a real cross-built binary from a distributor.

## Scenario 5: Checksum file and packaging handoff

```sh
TMPDIR_OUT=$(mktemp -d)
cp target/release/todos-cli "$TMPDIR_OUT/todos-cli"
cd "$TMPDIR_OUT"
shasum -a 256 todos-cli > SHA256SUMS
cat SHA256SUMS
```

**Expected outcome**: `SHA256SUMS` is produced beside the binary and contains a digest that the existing packaging check can compare against. The guide points onward to that check (see `specs/003-arm-distro-guide/contracts/distribution-archive.md`).

## Scenario 6: Prebuilt path remains valid

```sh
grep -n 'maintainer' "$GUIDE"
```

**Expected outcome**: The maintainer-supplied prebuilt path is still documented and usable without following the generation section; no existing archive, template, or runtime environment-variable instruction was removed.

---

## Completion Criteria

All six scenarios pass, the spec quality checklist remains fully checked, and a distributor with the documented prerequisites can generate and package both binaries using only the guide (SC-001, SC-008). Live ARM cross-builds are recorded as distributor actions because this environment lacks the ARM cross toolchain.

## Validation Record (2026-11-28)

Executed during `/speckit.implement` against the completed `docs/arm-distribution-guide.md`:

| Scenario | Result | Evidence / note |
|----------|--------|-----------------|
| 1 — guide placement and content | PASS | Section 3 "Generate the binaries yourself (optional)" sits between Prerequisites and Archive layout; headings 1–13 are sequential and every cross-reference resolves. All nine contracted content items are present. |
| 2 — prerequisite checks | PASS | Guide lists read-only checks for toolchain, both targets, both linkers, and the pinned checkout. Host lacks `aarch64` target and cross linkers, which the guide correctly flags as prerequisites. |
| 3 — build commands and settings | PASS | Both target-specific `cargo build --release --target` commands and both linker environment variables match `arm-build-contract.md`; a host release build succeeded, confirming the command/profile pattern. |
| 4 — architecture verification | PASS (negative path) | Guide requires metadata inspection before packaging. Live positive ARM matches require a cross-built binary from a distributor. |
| 5 — checksum handoff | PASS | `SHA256SUMS` produced beside a staged binary matched the binary digest and feeds the existing Section 5 check. |
| 6 — prebuilt path preserved | PASS | Maintainer-supplied path remains documented and usable; no archive, template, or runtime environment-variable instruction was removed. |

Live ARM cross-builds remain distributor actions: this host has neither the `aarch64-unknown-linux-gnu` target nor the cross linkers installed, and installing them is not part of this documentation-only feature.

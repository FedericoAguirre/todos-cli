# ARM Distribution Guide — todos-cli

**Version**: 1.0

**Audience**: Software distributors who need to hand off ready-to-run todos-cli copies for ARM devices.

**Scope**: Produce distribution archives for macOS on `arm64` (Apple Silicon, macOS 14+) and for Linux on `arm-unknown-linux-gnueabihf` and `x86_64`, from binaries supplied by the project maintainer or generated locally as described in Section 3.

**What you will produce**: One compressed archive per target, each containing the runnable copy, the canonical template set, and this guide.

**Out of scope**: Other operating systems, other 32-bit ARM revisions, installer packages, package-manager repositories, and any change to todos-cli itself.

## 1. Supported targets and canonical labels

Use these labels everywhere — in archive names, folder names, and any handoff notes. Do not shorten them to a bare "ARM".

| Target | Canonical label | Archive suffix |
|--------|-----------------|----------------|
| Apple Silicon (macOS 14+) | `arm64 (Apple Silicon, macOS 14+)` | `arm64` |
| 32-bit ARM Linux | `arm-unknown-linux-gnueabihf` | `arm-unknown-linux-gnueabihf.2.31` |
| 64-bit x86 Linux | `x86_64` | `x86_64` |

Only these three targets are supported. Other operating systems, other 32-bit ARM revisions, and other x86 variants are **not** covered by this guide; do not describe a package as supported if it targets anything else. The `arm64` archive is a macOS binary and will not run on Linux.

## 2. Prerequisites

Before you start, make sure you have:

- A **binary** per target (`arm64`, `arm-unknown-linux-gnueabihf.2.31`, `x86_64`), either maintainer-supplied prebuilt or generated locally.
- The **SHA-256 value** for each binary — supplied by the maintainer, or recorded by you in a checksum file if you generate it.
- The canonical template set: `header.md`, `1.md` through `7.md`, and `todos_due_times.csv`.
- A standard archive utility (`tar`), a checksum utility (`shasum -a 256` on macOS or `sha256sum` on Linux), and `file` for metadata inspection.
- Optional: an ARM device or emulator, needed only for the runtime checks in Section 11.

If you want to generate the binaries yourself instead of using maintainer-supplied ones, continue with Section 3. Otherwise, skip to Section 4.

## 3. Generate the binaries yourself (optional)

This section is optional. If you already have maintainer-supplied prebuilt binaries, skip it and follow Sections 4–10 unchanged. Generating a binary does not change the archive layout, the template set, or the runtime environment variable described later.

### 3.1 Prerequisites and how to verify them

Before building, confirm each item below:

| Prerequisite | Purpose | Verification |
|--------------|---------|--------------|
| Rust toolchain | Runs the standard build tooling | `rustc --version` and `cargo --version` succeed |
| `aarch64-apple-darwin` target | Produces the macOS Apple Silicon binary | Listed by `rustup target list --installed` |
| ARMv6 Raspbian build environment | Produces the 32-bit ARM binary (ARMv6, VFPv2, glibc 2.31) | `balenalib/raspberry-pi-debian:bullseye` reports `armv6l` from `uname -m` |
| `x86_64-unknown-linux-gnu` target | Produces the 64-bit x86 binary | Listed by `rustup target list --installed` |
| Source checkout | Provides the code to build | A fresh checkout of the project repository pinned to a stated release version |

The `arm-unknown-linux-gnueabihf` binary must be **built natively** on ARMv6 with glibc 2.31. Cross-compiling with a Debian armhf toolchain produces ARMv7/VFPv3 code that crashes with a segmentation fault on Raspberry Pi 1 (ARMv6/VFPv2). The `.2.31` suffix states the glibc compatibility guarantee; do not claim it for a binary built against a newer glibc.

No cross linker is required for `x86_64` when building on an x86_64 Linux host; the system linker is used. On a different host, install the appropriate x86_64 Linux cross linker and select it with the standard per-target linker setting.

Install any missing target with `rustup target add <target-name>`, then re-run the verification before building. Build the `arm64` binary on macOS 14 or newer and set the deployment target to 14.0 so the result runs on M3 and newer Apple Silicon. No cross linker is needed for `arm64` or `x86_64` when building on their native hosts.

### 3.2 Generate the `arm64 (Apple Silicon, macOS 14+)` binary

1. From the pinned source checkout on a macOS 14+ host, set the minimum OS version:

   ```sh
   export MACOSX_DEPLOYMENT_TARGET=14.0
   ```

2. Build with the optimized release profile:

   ```sh
   cargo build --release --target aarch64-apple-darwin
   ```

3. Read the binary from `target/aarch64-apple-darwin/release/todos-cli`.
4. Check its metadata as described in Section 7. It must identify a **Mach-O 64-bit arm64** executable. An ELF AArch64 binary is a Linux build and will not run on macOS; do not package it.
5. Record its checksum beside it in the staging folder:

   ```sh
   shasum -a 256 <generated-binary> > SHA256SUMS
   ```

The 64-bit path can be used on its own; it does not require the 32-bit build. The resulting binary runs on Apple Silicon Macs with macOS 14 or newer, not on Linux ARM devices.

### 3.3 Generate the `arm-unknown-linux-gnueabihf` binary (ARMv6, glibc 2.31)

Build natively on ARMv6 with Raspbian bullseye (glibc 2.31). The release workflow uses this exact container; the same command works locally with Docker:

```sh
export HOST_UID=$(id -u) HOST_GID=$(id -g)
docker run --rm --platform linux/arm/v7 -e HOST_UID -e HOST_GID \
  -v "$PWD:/work" -w /work \
  balenalib/raspberry-pi-debian:bullseye \
  bash -euo pipefail -c '
    apt-get update -qq
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      curl ca-certificates build-essential >/dev/null
    curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal --default-toolchain stable >/dev/null
    . "$HOME/.cargo/env"
    rustc -vV
    cargo build --release --locked
    chown -R "${HOST_UID}:${HOST_GID}" /work/target
  '
```

Then:

1. Read the binary from `target/release/todos-cli`.
2. Check its metadata as described in Section 7. It must identify a **32-bit ARM / EABI5** executable **and** have `Tag_CPU_arch: v6` with `Tag_FP_arch: VFPv2`. An ARMv7/VFPv3 binary will crash on Raspberry Pi 1; do not package it.
3. Record its checksum in a `SHA256SUMS` file beside the binary in its staging folder.

On an x86_64 Linux host without `arm/v6` binfmt support, the container may fail with `exec format error`; use `qemu-user-static` with the image rootfs (as the release workflow does) or build on an actual ARMv6 machine. Do not fall back to a Debian armhf cross-build: it produces the ARMv7 binary that segfaults on Raspberry Pi 1.

This path is independent of the other two; a failure here does not invalidate them. The only differences are the build environment, the output path and the expected metadata.

### 3.4 Generate the `x86_64` binary

1. If the target is not already installed, add it:

   ```sh
   rustup target add x86_64-unknown-linux-gnu
   ```

2. Build with the optimized release profile. No cross-linker variable is needed on an x86_64 Linux host:

   ```sh
   cargo build --release --target x86_64-unknown-linux-gnu
   ```

3. Read the binary from `target/x86_64-unknown-linux-gnu/release/todos-cli`.
4. Check its metadata as described in Section 7. It must identify a **64-bit x86-64** executable. If it does not, do not package it.
5. Record its checksum in a `SHA256SUMS` file beside the binary in its staging folder.

This path is independent of the other two. The release workflow builds this target as its additional matrix entry.

### 3.5 Hand off to the packaging steps

Once a generated binary passes the metadata check and its `SHA256SUMS` file is written beside it, continue with the same steps used for a maintainer-supplied binary:

1. Verify the checksum against the staged `SHA256SUMS` file as described in Section 5, using that file instead of a maintainer-published value.
2. Build the archive with the layout in Section 4 and the templates in Section 12.
3. Apply the completeness check in Section 6.

If a prerequisite is missing, a build fails, the metadata disagrees with the label, or a checksum is stale, do not package the binary. Regenerate the checksum file from the exact binary being packaged, or rebuild with the correct settings.

## 4. Archive layout and naming

Produce exactly one archive per target, named `todos-cli-<version>-<arch>.tar.gz`, where `<arch>` is `arm64`, `arm-unknown-linux-gnueabihf.2.31`, or `x86_64`. Each archive extracts to a single top-level folder:

```text
todos-cli-<version>-<arch>/
├── todos-cli
├── templates/
│   ├── header.md
│   ├── 1.md … 7.md
│   └── todos_due_times.csv
└── ARM-DISTRIBUTION-GUIDE.md
```

The binary, the `templates/` folder, and this guide all sit inside that one top-level folder. Keep this exact structure so the bundled copy can find its templates at run time.

## 5. Verify binary integrity

Do this **before** packaging either binary.

macOS:

```sh
shasum -a 256 <path-to-binary>
```

Linux:

```sh
sha256sum <path-to-binary>
```

Compare the printed digest with the SHA-256 value published for that target — supplied by the maintainer, or recorded in the `SHA256SUMS` file you staged when generating the binary locally. They must match exactly.

- **Match**: continue to Section 6.
- **Mismatch**: stop. Request a replacement binary from the maintainer. Do **not** package it, and do **not** hand it to anyone.

Repeat for every target. A package may never be handed off with a binary whose checksum was not verified.

## 6. Pre-handoff completeness check

Before releasing either archive, confirm every item below:

- [ ] Archive name contains the correct `<arch>` suffix (`arm64`, `arm-unknown-linux-gnueabihf.2.31`, or `x86_64`).
- [ ] Binary's metadata agrees with the label claimed by the archive (Section 7).
- [ ] Checksum matched the maintainer-published value (Section 5).
- [ ] `todos-cli` is present at the top level.
- [ ] `templates/` contains `header.md`, `1.md`, `2.md`, `3.md`, `4.md`, `5.md`, `6.md`, `7.md`, and `todos_due_times.csv`.
- [ ] `ARM-DISTRIBUTION-GUIDE.md` is present.
- [ ] No required file is missing from the extracted folder.

If any item fails, do not hand off the archive.

## 7. Confirm target identity without target hardware

You do not need a device for the target architecture to check what a binary targets. Inspect its metadata:

```sh
file <path-to-binary>
```

- For `arm64 (Apple Silicon, macOS 14+)`, expect output identifying a **Mach-O 64-bit executable arm64**. An ELF AArch64 binary is a Linux build and will not run on macOS.
- For `arm-unknown-linux-gnueabihf`, expect output identifying a **32-bit ARM / EABI5** executable. Also check `readelf -A <binary>`: `Tag_CPU_arch: v6` and `Tag_FP_arch: VFPv2` are required for Raspberry Pi 1 compatibility. `Tag_CPU_arch: v7` or `VFPv3` means the binary will crash on ARMv6 hardware.
- For `x86_64`, expect output identifying a **64-bit x86-64** executable.

The metadata must agree with the label you intend to use. If the label and the binary's own metadata disagree, stop and request the correct binary from the maintainer. Label agreement alone is not proof of identity — always check both signals.

## 8. Produce the `arm64 (Apple Silicon, macOS 14+)` distribution

Follow these steps in order, substituting your actual version and paths:

1. Obtain the `arm64` prebuilt binary and its published SHA-256 value from the maintainer.
2. Verify the checksum as shown in Section 5. If it does not match, stop and request a replacement.
3. Confirm the binary metadata matches `arm64 (Apple Silicon, macOS 14+)` as shown in Section 7.
4. Create a staging folder named `todos-cli-<version>-arm64/`.
5. Place the binary in it as `todos-cli`, the canonical templates in `templates/`, and a copy of this guide as `ARM-DISTRIBUTION-GUIDE.md`.
6. Create the archive from the staging folder's parent:

   ```sh
   tar -czf todos-cli-<version>-arm64.tar.gz -C <staging-parent> todos-cli-<version>-arm64
   ```

7. Inspect the result:

   ```sh
   tar -tzf todos-cli-<version>-arm64.tar.gz
   ```

8. Apply the completeness check in Section 6. Only then is the archive ready to hand off.

## 9. Produce the `arm-unknown-linux-gnueabihf` distribution

Repeat the Section 8 steps using the `arm-unknown-linux-gnueabihf.2.31` inputs:

1. Obtain the `arm-unknown-linux-gnueabihf.2.31` prebuilt binary and its published SHA-256 value from the maintainer.
2. Verify the checksum (Section 5); stop and request a replacement on mismatch.
3. Confirm the metadata matches `arm-unknown-linux-gnueabihf` (Section 7).
4. Stage the files in `todos-cli-<version>-arm-unknown-linux-gnueabihf.2.31/`.
5. Create the archive:

   ```sh
   tar -czf todos-cli-<version>-arm-unknown-linux-gnueabihf.2.31.tar.gz -C <staging-parent> todos-cli-<version>-arm-unknown-linux-gnueabihf.2.31
   ```

6. Inspect it with `tar -tzf` and apply the Section 6 completeness check.

Each procedure is independent: you may produce any one on its own. The generated output must be identical for every target.

## 10. Produce the `x86_64` distribution

Repeat the Section 8 steps using the `x86_64` inputs:

1. Obtain the `x86_64` prebuilt binary and its SHA-256 value from the maintainer, or generate it as described in Section 3.4.
2. Verify the checksum (Section 5); stop and request a replacement on mismatch.
3. Confirm the binary metadata matches `x86_64` (Section 7).
4. Stage the files in `todos-cli-<version>-x86_64/`.
5. Create the archive:

   ```sh
   tar -czf todos-cli-<version>-x86_64.tar.gz -C <staging-parent> todos-cli-<version>-x86_64
   ```

6. Inspect it with `tar -tzf` and apply the Section 6 completeness check.

This procedure is independent of the other two. All three archives must produce identical output for the same year and month.

## 11. Environment variables for recipients

The distributed copy reads one optional environment variable at run time. Distributors must document it for recipients; no build-time variables are needed because the binary is already built.

| Variable | Purpose | Scope | Expected value |
|----------|---------|-------|----------------|
| `TODOS_DEFAULT_PATH` | Default output directory when no explicit path is given | Run time | A directory path, absolute or relative |

Resolution rules, in order:

1. If `--path` or `-p` is supplied, that value is used and `TODOS_DEFAULT_PATH` is ignored.
2. Otherwise, if `TODOS_DEFAULT_PATH` is set, its value is used.
3. Otherwise, the current directory (`.`) is used.

Example session:

```sh
export TODOS_DEFAULT_PATH="$HOME/Documents/TODOS"
./todos-cli -y 2026 -m 11                  # writes to $HOME/Documents/TODOS
./todos-cli -y 2026 -m 11 -p "$HOME/other" # writes to $HOME/other; variable ignored
unset TODOS_DEFAULT_PATH
./todos-cli -y 2026 -m 11                  # writes to the current directory
```

Run the binary from inside the extracted top-level folder so that its `templates/` folder is visible in the working directory.

## 12. Template inventory and placement

Every archive must contain exactly this canonical set in a `templates/` folder:

| File | Role |
|------|------|
| `header.md` | Header of the generated `TODOS - YYYYMM.md` file |
| `1.md` | Monday section |
| `2.md` | Tuesday section |
| `3.md` | Wednesday section |
| `4.md` | Thursday section |
| `5.md` | Friday section |
| `6.md` | Saturday section |
| `7.md` | Sunday section |
| `todos_due_times.csv` | Weekday/priority to hour and alarm-minute mapping used for the ICS calendar |

The weekday files use Spanish day names (`Lunes` through `Domingo`) and match the due-times CSV. Do not translate, rename, add, remove, or edit them — changing a template changes the generated output for every recipient.

Placement rule: `templates/` sits beside `todos-cli` in the single top-level folder. Recipients must run the binary from that folder, because the tool looks for templates relative to the working directory.

If a required template is absent, the completeness check in Section 6 catches it before handoff. A package missing templates is not a valid distribution.

## 13. If something goes wrong

| Situation | Required action |
|-----------|-----------------|
| Checksum does not match the published value | Stop, request a replacement from the maintainer, and package nothing |
| Binary metadata disagrees with the intended architecture label | Stop and request the correct binary |
| A `.2.31` binary reports `Tag_CPU_arch: v7` or `VFPv3` | Rebuild natively on ARMv6; an ARMv7 binary segfaults on Raspberry Pi 1 |
| A `.2.31` archive was built against a newer glibc | Rebuild in the Raspbian bullseye environment; do not publish the misleading suffix |
| A required template is missing | Fail the completeness check and repackage before handoff |
| `TODOS_DEFAULT_PATH` is unset and no explicit path is supplied | Recipients can rely on the current directory; see Section 11 |
| No target hardware available for testing | Use the metadata check in Section 7; runtime checks are optional |

## 14. Self-containment and support boundary

This document is self-contained: you do not need any other project documentation to produce or validate any distribution. It covers exactly three supported targets — `arm64 (Apple Silicon, macOS 14+)` on macOS, and `arm-unknown-linux-gnueabihf` and `x86_64` on Linux — and no others. All three archives must produce equivalent output for the same year and month. Anything outside this boundary is unsupported and must not be described as covered by this guide.


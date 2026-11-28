# Contract: ARM Cross-Build Interface

This contract defines the commands, settings, and outputs that the distribution guide documents for locally generating the two supported binaries. It is a documentation contract: no build configuration file is added to the repository.

## Targets

| Canonical label | Build target | Expected binary metadata |
|-----------------|--------------|--------------------------|
| `arm64 (AArch64)` | `aarch64-unknown-linux-gnu` | 64-bit ARM / AArch64 |
| `armv7 (32-bit ARM)` | `armv7-unknown-linux-gnueabihf` | 32-bit ARM / EABI5 |

## Build-Time Environment Variables

| Variable | Purpose | Expected value |
|----------|---------|----------------|
| `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER` | Select the cross linker for the 64-bit target | `aarch64-linux-gnu-gcc` |
| `CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER` | Select the cross linker for the 32-bit target | `arm-linux-gnueabihf-gcc` |

Both are build-time only. They do not affect the distributed binary's runtime interface.

## Prerequisite Checks

The guide MUST give a read-only check for each prerequisite before building:

- toolchain version is available
- both Linux GNU targets are installed
- both cross linkers resolve on the host
- source checkout is pinned to a stated release version

## Build Commands

```sh
# 64-bit ARM
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
cargo build --release --target aarch64-unknown-linux-gnu

# 32-bit ARM
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
cargo build --release --target armv7-unknown-linux-gnueabihf
```

The optimized `release` profile MUST be used. Output binaries are read from `target/<target-triple>/release/todos-cli`.

## Verification and Checksum

```sh
file <generated-binary>            # must match the expected metadata above
shasum -a 256 <generated-binary> > SHA256SUMS     # macOS
sha256sum <generated-binary> > SHA256SUMS         # Linux
```

`SHA256SUMS` is written beside the binary in the staging folder and consumed by the guide's existing pre-packaging checksum check.

## Error Contract

| Condition | Required guide behavior |
|-----------|-------------------------|
| Prerequisite missing | State how to recognize it and install or configure it before retrying |
| Build command fails | State that the artifact must not be packaged and where to report the failure |
| Binary metadata disagrees with label | Do not package; rebuild with the correct target and settings |
| Checksum file missing or stale | Regenerate `SHA256SUMS` from the exact binary being packaged |
| One architecture fails | The other architecture's path remains usable independently |

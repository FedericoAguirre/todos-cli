# todos-cli

## Objective

todos-cli is a Rust command-line tool that generates a monthly TODOs **Markdown** file using the [Ivy Lee method](https://doodle.com/es/the-ivy-lee-method-six-tasks-to-productivity/) for productivity.

## Usage

The CLI accepts three arguments and one optional flag:

- `--year` or `-y`: Year for the TODOs file
- `--month` or `-m`: Month for the TODOs file
- `--path` or `-p`: Output file path for the generated files
- `--generate-ics`: Optional flag; generate the ICS calendar file (off by default)

**Note**: Output directory precedence is `--path` > `TODOS_CLI_PATH` > `TODOS_DEFAULT_PATH` (deprecated) > `$HOME/.todos_cli`. The directory is created if it does not exist.

Examples:

```sh
cargo run -- --year 2025 --month 9 --path ~/.todos_cli
cargo run -- --year 2025 --month 9
cargo run -- -y 2025 -m 9 -p ~/.todos_cli
cargo run -- -y 2025 -m 9
cargo run -- -y 2025 -m 9 --generate-ics   # also writes the ICS calendar
```

### Todos Calendar

When `--generate-ics` is passed, the CLI also generates an **ICS calendar file** (`TODOS - YYYYMM.ics`) alongside the markdown file. The ICS file follows the [RFC 5545](https://tools.ietf.org/html/rfc5545) iCalendar standard and can be imported into **Google Calendar**, **Apple Calendar**, **Outlook**, **Android**, or any app that supports the `.ics` format.

**Behavior change**: earlier releases generated the calendar automatically on every run. It is now opt-in — scripts that need a calendar must add `--generate-ics`. Without the flag, only the markdown file is created, and any existing calendar file is left untouched.

Each todo item from the markdown file becomes a **VEVENT** component (calendar event) with:

| ICS Field | Description |
|-----------|-------------|
| `SUMMARY` | `[P<N>]` prefix + description with `[[ ]]` wiki-link brackets removed |
| `DTSTART` | Event start time — configurable per weekday + priority (see below) |
| `DTEND` | End time = DTSTART + 1 hour |
| `VALARM` | Optional reminder alarm that fires N minutes before DTSTART |

**Why VEVENT?** Earlier versions used `VTODO` (task) components. However, macOS Removed native VTODO import from Reminders.app starting in Monterey (2021), causing Calendar.app to reject the file with "No valid events found." Switching to `VEVENT` fixed cross-platform compatibility — it works on macOS Calendar, iOS, Android, Google Calendar, and Outlook alike.

**Event scheduling logic**: When calendar generation is requested, the CLI reads `templates/todos_due_times.csv` to map each weekday + priority combination to a specific start hour and alarm offset. If a match is found, `DTSTART` is set to `md.date + csv.hour`, `DTEND` to 1 hour later, and a `VALARM` triggers `csv.minutes` minutes before start. If no match exists, `DTSTART` defaults to 09:00.

Example mapping (from `templates/todos_due_times.csv`):

```csv
weekday,priority,hour,minutes
Lunes,1,9:00,30
Lunes,2,16:00,30
...
```

The CSV uses Spanish weekday names (Lunes, Martes, ..., Domingo) matching the markdown output.

The ICS file is generated only when `--generate-ics` is passed. Both `TODOS - YYYYMM.md` and `TODOS - YYYYMM.ics` are then written to the same output directory. If the calendar cannot be generated (for example, the scheduling file is missing), the CLI reports an error on stderr, exits with a non-zero status, keeps the markdown file, and leaves no partial calendar file.

### ENV Setting

Set `TODOS_CLI_PATH` to choose the output directory on macOS and Linux:

```shell
echo 'export TODOS_CLI_PATH="$HOME/.todos_cli"' >> ~/.zshrc   # zsh (macOS)
echo 'export TODOS_CLI_PATH="$HOME/.todos_cli"' >> ~/.bashrc  # bash (Linux)
```

When neither `--path` nor `TODOS_CLI_PATH` is set, output goes to
`$HOME/.todos_cli`. The old `TODOS_DEFAULT_PATH` variable is still honored
as a fallback, with a deprecation warning; rename it to `TODOS_CLI_PATH`.
Editable template overrides can live in `$TODOS_CLI_PATH/templates`; see
[docs/CUSTOMIZATION.md](docs/CUSTOMIZATION.md).

## Install

- **macOS (Apple silicon M1 or newer)**: `brew install FedericoAguirre/tap/todos-cli`
- **Linux**: download the release tarball and follow
  [docs/INSTALL-LINUX.md](docs/INSTALL-LINUX.md).

## Templates

Templates are stored in the `templates/` directory:

- `header.md`: Header for the TODOs file
- `1.md` to `7.md`: Templates for each day (Monday to Sunday)

## Dependencies

- [Tera](https://keats.github.io/tera/docs/) — Templating engine for markdown generation
- [Clap](https://docs.rs/clap/latest/clap/) — Argument parsing
- [Chrono](https://docs.rs/chrono/latest/chrono/) — Date handling, calendar arithmetic, and weekday resolution

## Development

- Build: `cargo build`
- Test: `cargo test`
- Run: `cargo run -- -y 2025 -m 11 -p .`
- Format: `cargo fmt`
- Add dependencies: `cargo add <crate>`
- Release: `cargo build -r`

## Deployments (macOS ARM64 and Linux)

todos-cli is distributed for macOS on `arm64` (Apple Silicon, macOS 14+) and for Linux on `arm-unknown-linux-gnueabihf` (native ARMv6 build, archive suffix `.2.31` for glibc 2.31) and `x86_64`. The `arm64` archive is a macOS binary and will not run on Linux. The full distributor guide — prerequisites, local build commands, checksum verification, packaging and the completeness check — is in [docs/arm-distribution-guide.md](docs/arm-distribution-guide.md).

### Generate the binaries locally

1. Install the Rust targets and cross linkers:

   | Target | Rust target | Linker environment variable |
   |--------|-------------|-----------------------------|
   | `arm64 (Apple Silicon, macOS 14+)` | `aarch64-apple-darwin` | None — built natively on macOS 14+ |
   | `arm-unknown-linux-gnueabihf` (ARMv6, glibc 2.31) | Native build in `balenalib/raspberry-pi-debian:bullseye` | None — built on ARMv6 |
   | `x86_64` | `x86_64-unknown-linux-gnu` | None — the system linker is used on an x86_64 Linux host |

   `rustup target add <target>` installs the Rust targets. Build the `arm64` binary on macOS 14+ with `MACOSX_DEPLOYMENT_TARGET=14.0` so it runs on M3 and newer Apple Silicon; no cross linker is needed. The 32-bit ARM binary must be built **natively** on ARMv6 with Raspbian bullseye (glibc 2.31) — cross-compiling with Debian armhf yields ARMv7/VFPv3 code that segfaults on Raspberry Pi 1. See the container command below and the distribution guide.

2. Build with the optimized release profile:

   ```sh
   MACOSX_DEPLOYMENT_TARGET=14.0 cargo build --release --locked --target aarch64-apple-darwin

   cargo build --release --locked --target x86_64-unknown-linux-gnu
   ```

   For the 32-bit ARM target, build natively on ARMv6 with Raspbian bullseye:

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
       cargo build --release --locked
       chown -R "${HOST_UID}:${HOST_GID}" /work/target
     '
   ```

   The ARM64 and x86_64 binaries are written to `target/<rust-target>/release/todos-cli`; the ARMv6 binary is written to `target/release/todos-cli`.

3. Verify each binary with `file` — expect **Mach-O 64-bit executable arm64** for `arm64`, **32-bit ARM / EABI5** for `arm-unknown-linux-gnueabihf`, and **64-bit x86-64** for `x86_64`. For the 32-bit binary also run `readelf -A` and require `Tag_CPU_arch: v6` with `Tag_FP_arch: VFPv2`; ARMv7/VFPv3 binaries segfault on Raspberry Pi 1. Record `SHA256SUMS` beside the binary, then stage the binary, the canonical `templates/` set, and the distribution guide inside `todos-cli-<version>-<arch>/` and create `todos-cli-<version>-<arch>.tar.gz`. For the 32-bit target, `<arch>` is `arm-unknown-linux-gnueabihf.2.31`. The guide lists every required file in its completeness check.

The three paths are independent: any target can be generated on its own.

### Automated release workflow

[`.github/workflows/release.yml`](.github/workflows/release.yml) performs the same packaging automatically:

- **Trigger**: push a `v*` tag whose version matches `Cargo.toml` (for example `git tag v0.1.0 && git push origin v0.1.0`).
- **Runners**: `macos-13` for `arm64` (cross-compiles to `aarch64-apple-darwin` with deployment target 14.0); `ubuntu-22.04` for `x86_64` and for the 32-bit ARM job, which builds inside a Raspbian bullseye rootfs through `qemu-user-static` with the `arm-unknown-linux-gnueabihf` target pinned to ARMv6/glibc 2.31.
- **Matrix**: `arm64` (`aarch64-apple-darwin`), `arm-unknown-linux-gnueabihf` (archive suffix `arm-unknown-linux-gnueabihf.2.31`), and `x86_64` (`x86_64-unknown-linux-gnu`). All three targets are documented in the distribution guide.
- For each target the workflow builds with the release profile, confirms the architecture with `file` (plus `readelf -A` CPU-attribute checks for the ARMv6 target), writes and verifies `SHA256SUMS`, and assembles `todos-cli-<version>-<arch>.tar.gz` containing the binary, all nine template files and `ARM-DISTRIBUTION-GUIDE.md`.
- A pre-handoff completeness check verifies every required path in the archive. Artifacts are uploaded and then published to a GitHub Release together with a combined `SHA256SUMS` file.

The workflow settings at the top of the file are `BIN_NAME`, `TEMPLATES_DIR` (`templates`) and `GUIDE_SRC` (`docs/arm-distribution-guide.md`); update them if those files move.

Published assets per architecture:

| Asset | Contents |
|-------|----------|
| `todos-cli-<version>-<arch>.tar.gz` | Binary, templates and distribution guide |
| `todos-cli-<version>-<arch>.binary.sha256` | Checksum of the binary inside the archive |
| `todos-cli-<version>-<arch>.tar.gz.sha256` | Checksum of the archive |

Verify downloads against the `.sha256` files before unpacking.

## Project Structure

- `src/main.rs`: CLI entry point (argument parsing, orchestration)
- `src/lib.rs`: Core logic — `Todos` struct, `create_todos_file()` and `create_ics_file()`
- `src/calendar.rs`: ICS calendar generation (VTODO, VALARM, RFC 5545)
- `src/parser.rs`: Markdown and CSV parsing
- `templates/`: Markdown templates (`header.md`, `1.md`–`7.md`)
- `templates/todos_due_times.csv`: Due time mapping (weekday + priority → hour + alarm)
- `Cargo.toml`: Project manifest
- `docs/arm-distribution-guide.md`: Distributor guide for the Linux release archives
- `.github/workflows/release.yml`: Builds and publishes the release archives

## Templates explanation

The project has 8 templates to create the "TODOS - &lt;YYYYMM&gt;.md" file.

The **Markdown** templates are located under the **templates/** folder.

The templating system uses the [Tera crate](https://crates.io/crates/tera) to generate the final "TODOS - &lt;YYYYMM&gt;.md" file.

### header.md

The **header.md** template has the header of the file. It contains the data to show first in the final "TODOS - &lt;YYYYMM&gt;.md" file.

It reads the YYYYMM variable that represent the year (YYYY) in 4 digits format and the month (MM) in 2 digits format.

The actual contents of **header.md** template are:

```Markdown
# TODOS {{ YYYYMM }}

---


```

### Templates from 1.md to 7.md

Each template from 1.md to 7.md represents a day of the week, starting from Monday (1.md), Tuesday (2.md), ..., until Sunday (7.md).

Each day template includes only six tasks, following the [Ivy Lee method](https://doodle.com/es/the-ivy-lee-method-six-tasks-to-productivity/) for productivity.

The templates read the YYYYMMDD variable that represent the year (YYYY) in 4 digits format, the month (MM) in 2 digits format, and the day (DD) in 2 digits format.

The tasks are Markdown checkboxes.

The actual contents of **1.md** template are:

```Markdown
## {{YYYYMMDD}} - Lunes

- [ ] 1. [[Ejercicio]]
- [ ] 2. Ticket
- [ ] 3. Trabajar en RSVR
- [ ] 4. Leer 33 estrategias de la guerra
- [ ] 5. Tarea5
- [ ] 6. Tarea6

```

In Markdown, a task is a line like this:

```Markdown
- [ ] <task>
```

In this example, the numerals were added to keep track up to 6 TODOS per day.

Wiki-style references between `[[ ]]` are kept as plain text in the Markdown, as in the *Ejercicio* line.

```Markdown
- [ ] 1. [[Ejercicio]]
```

---

See [context.md](context.md) for more details on requirements and design.

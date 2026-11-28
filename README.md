# todos-cli

## Objective

todos-cli is a Rust command-line tool to generate a monthly TODOs file compatible with the [Obsidian](https://obsidian.md/) software using the [Ivy Lee method](https://doodle.com/es/the-ivy-lee-method-six-tasks-to-productivity/) for productivity.

## Usage

The CLI accepts three arguments and one optional flag:

- `--year` or `-y`: Year for the TODOs file
- `--month` or `-m`: Month for the TODOs file
- `--path` or `-p`: Output file path for the generated files
- `--generate-ics`: Optional flag; generate the ICS calendar file (off by default)

**Note**: If the `--path` argument is omitted it is read from env variable `TODOS_DEFAULT_PATH`.

Examples:

```sh
cargo run -- --year 2025 --month 9 --path ~/Documents/Mapas/TODOS
cargo run -- --year 2025 --month 9
cargo run -- -y 2025 -m 9 -p ~/Documents/Mapas/TODOS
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

To set the TODOS_DEFAULT_PATH env variable in all sessions:

```shell
echo 'export TODOS_DEFAULT_PATH="$HOME/Documents/Mapas/TODOS"' >> ~/.zshrc
source ~/.zshrc
```

To set the TODOS_DEFAULT_PATH env variable in the current session:

```shell
export TODOS_DEFAULT_PATH="$HOME/Documents/Mapas/TODOS"
```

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

## Linux deployments (ARM and x86_64)

todos-cli is distributed for Linux on three targets: `arm64 (AArch64)`, `arm-unknown-linux-gnueabihf` (32-bit ARM, archive suffix `.2.31` for glibc 2.31), and `x86_64`. The full distributor guide — prerequisites, local build commands, checksum verification, packaging and the completeness check — is in [docs/arm-distribution-guide.md](docs/arm-distribution-guide.md).

### Generate the binaries locally

1. Install the Rust targets and cross linkers:

   | Target | Rust target | Linker environment variable |
   |--------|-------------|-----------------------------|
   | `arm64 (AArch64)` | `aarch64-unknown-linux-gnu` | `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc` |
   | `arm-unknown-linux-gnueabihf` (glibc 2.31) | `arm-unknown-linux-gnueabihf` | `CARGO_TARGET_ARM_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc` |
   | `x86_64` | `x86_64-unknown-linux-gnu` | None — the system linker is used on an x86_64 Linux host |

   `rustup target add <target>` installs each target. The `arm64` cross linker comes from the system package manager (`gcc-aarch64-linux-gnu`). The `arm-unknown-linux-gnueabihf` binary must be built against glibc 2.31 — use a Debian bullseye container as shown below and described in the distribution guide. `x86_64` needs no cross linker when building natively.

2. Build with the optimized release profile:

   ```sh
   CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
     cargo build --release --locked --target aarch64-unknown-linux-gnu

   cargo build --release --locked --target x86_64-unknown-linux-gnu
   ```

   For the 32-bit ARM target, build inside a glibc 2.31 environment:

   ```sh
   export HOST_UID=$(id -u) HOST_GID=$(id -g)
   docker run --rm -e HOST_UID -e HOST_GID \
     -v "$PWD:/work" -w /work debian:bullseye-slim bash -euo pipefail -c '
     sed -i "s|deb.debian.org/debian-security|archive.debian.org/debian-security|g; s|security.debian.org/debian-security|archive.debian.org/debian-security|g" /etc/apt/sources.list
     apt-get update -o Acquire::Check-Valid-Until=false
     DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
       curl ca-certificates build-essential \
       gcc-arm-linux-gnueabihf libc6-dev-armhf-cross
     curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs \
       | sh -s -- -y --profile minimal --default-toolchain stable --target arm-unknown-linux-gnueabihf
     . "$HOME/.cargo/env"
     export CARGO_TARGET_ARM_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
     cargo build --release --locked --target arm-unknown-linux-gnueabihf
     chown -R "${HOST_UID}:${HOST_GID}" /work/target
   '
   ```

   The binaries are written to `target/<rust-target>/release/todos-cli`.

3. Verify each binary with `file` — expect **64-bit ARM / AArch64** for `arm64`, **32-bit ARM / EABI5** for `arm-unknown-linux-gnueabihf`, and **64-bit x86-64** for `x86_64`. Record `SHA256SUMS` beside the binary, then stage the binary, the canonical `templates/` set, and the distribution guide inside `todos-cli-<version>-<arch>/` and create `todos-cli-<version>-<arch>.tar.gz`. For the 32-bit target, `<arch>` is `arm-unknown-linux-gnueabihf.2.31`. The guide lists every required file in its completeness check.

The three paths are independent: any target can be generated on its own.

### Automated release workflow

[`.github/workflows/release.yml`](.github/workflows/release.yml) performs the same packaging automatically:

- **Trigger**: push a `v*` tag whose version matches `Cargo.toml` (for example `git tag v0.1.0 && git push origin v0.1.0`).
- **Runner**: `ubuntu-22.04`, with the 32-bit ARM job building inside a `debian:bullseye-slim` container so it links against glibc 2.31.
- **Matrix**: `arm64`, `arm-unknown-linux-gnueabihf` (archive suffix `arm-unknown-linux-gnueabihf.2.31`), and `x86_64` (`x86_64-unknown-linux-gnu`). All three targets are documented in the distribution guide.
- For each target the workflow builds with the release profile, confirms the architecture with `file`, writes and verifies `SHA256SUMS`, and assembles `todos-cli-<version>-<arch>.tar.gz` containing the binary, all nine template files and `ARM-DISTRIBUTION-GUIDE.md`.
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

The tasks are designed to be displayed as checkboxes in the [Obsidian](https://obsidian.md/) software.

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

In Obsidian, you can represent a task by adding a line like this:

```Markdown
- [ ] <task>
```

In this example, the numerals were added to keep track up to 6 TODOS per day.

You can add references to other Obsidian notes putting the title name between `[[ ]]`, as in the *Ejercicio* line.

```Markdown
- [ ] 1. [[Ejercicio]]
```

---

See [context.md](context.md) for more details on requirements and design.

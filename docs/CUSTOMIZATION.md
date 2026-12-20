# Customizing todos-cli

todos-cli generates a monthly TODOs **Markdown** file
(`TODOS - YYYYMM.md`) and, with `--generate-ics`, an ICS calendar
(`TODOS - YYYYMM.ics`) next to it.

## Install (macOS, Apple silicon M1 or newer)

```sh
brew install FedericoAguirre/tap/todos-cli
todos-cli --version
```

The Homebrew build runs on the whole Apple silicon M family (M1 and
newer, macOS 14+). Upgrade with `brew upgrade todos-cli`; remove with
`brew uninstall todos-cli`.

## Output directory: TODOS_CLI_PATH

Output directory precedence:

1. `--path <dir>`
2. `TODOS_CLI_PATH`
3. `TODOS_DEFAULT_PATH` (deprecated; prints a warning — rename it)
4. `$HOME/.todos_cli`

The directory is created if it does not exist. A leading `~/` is expanded
and relative paths are resolved against the working directory.

```sh
echo 'export TODOS_CLI_PATH="$HOME/.todos_cli"' >> ~/.zshrc
source ~/.zshrc
todos-cli -y 2026 -m 12 --generate-ics
```

## Template overrides

Templates are embedded in the binary, so no `templates/` folder is
required. To customize, copy the `templates/` folder shipped in the
release tarball (or installed by Homebrew under
`$(brew --prefix)/share/todos-cli/templates`) to one of these locations,
checked in order — the first folder present wins:

1. `./templates` in the working directory
2. `templates/` next to the executable
3. `$TODOS_CLI_PATH/templates` (default `$HOME/.todos_cli/templates`)

```sh
mkdir -p "$HOME/.todos_cli"
cp -R "$(brew --prefix)/share/todos-cli/templates" "$HOME/.todos_cli/templates"
```

A present but incomplete override folder (for example `.md` files without
`todos_due_times.csv`) fails with an error and leaves no partial files,
instead of silently using the embedded templates. Keep all nine files:
`header.md`, `1.md`–`7.md`, and `todos_due_times.csv`.

### Markdown templates

- `header.md` — file header; reads `{{ YYYYMM }}`.
- `1.md`–`7.md` — one per weekday (Monday–Sunday); each reads
  `{{ YYYYMMDD }}` and lists the day's tasks as Markdown checkboxes,
  `- [ ] P. Description`, where `P` is the priority number.

### Scheduling rules: todos_due_times.csv

Used only with `--generate-ics`. Each row maps a weekday + priority to a
start hour and a reminder offset:

```csv
weekday,priority,hour,minutes
Lunes,1,9:00,30
Lunes,2,16:00,30
```

Weekday names are in Spanish (Lunes, Martes, Miércoles, Jueves, Viernes,
Sábado, Domingo). A todo with no matching row starts at 09:00.

## Upgrade and uninstall

```sh
brew upgrade todos-cli     # keeps $HOME/.todos_cli and your templates
brew uninstall todos-cli   # removes the binary; $HOME/.todos_cli remains
```

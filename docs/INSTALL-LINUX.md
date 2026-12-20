# Installing todos-cli on Linux

todos-cli generates a monthly TODOs **Markdown** file
(`TODOS - YYYYMM.md`) and, with `--generate-ics`, an ICS calendar
(`TODOS - YYYYMM.ics`) next to it. Templates are embedded in the binary,
so the binary works on its own.

## 1. Download the right release asset

From the GitHub Release
(<https://github.com/FedericoAguirre/todos-cli/releases>), pick the tarball
for your machine (`uname -m`):

| `uname -m` | Asset |
|---|---|
| `x86_64` | `todos-cli-<version>-x86_64.tar.gz` |
| `armv6l` (Raspberry Pi 1 / Zero) | `todos-cli-<version>-arm-unknown-linux-gnueabihf.2.31.tar.gz` |

Download the matching `.tar.gz.sha256` file as well.

## 2. Verify the download

```sh
sha256sum -c todos-cli-<version>-x86_64.tar.gz.sha256
```

It must print `OK`. If it does not, delete the download and fetch it again;
do not install a corrupted or tampered archive.

## 3. Install

Recommended, no sudo — `~/.local/bin`:

```sh
tar -xzf todos-cli-<version>-x86_64.tar.gz
mkdir -p "$HOME/.local/bin" "$HOME/.todos_cli"
cp todos-cli-<version>-x86_64/todos-cli "$HOME/.local/bin/"
cp -R todos-cli-<version>-x86_64/templates "$HOME/.todos_cli/templates"
```

Make sure `~/.local/bin` is on your PATH (most distributions already do
this; otherwise add it in `~/.bashrc` or `~/.zshrc`):

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Alternative, system-wide with sudo:

```sh
sudo cp todos-cli-<version>-x86_64/todos-cli /usr/local/bin/
```

Templates are embedded in the binary, so the `templates/` copy above is
only needed if you want to customize them; see
[CUSTOMIZATION.md](CUSTOMIZATION.md). A present but incomplete override
folder fails with an error instead of silently using the embedded
templates.

## 4. Configure the output directory

Output directory precedence: `--path` > `TODOS_CLI_PATH` >
`TODOS_DEFAULT_PATH` (deprecated) > `$HOME/.todos_cli`. The directory is
created if it does not exist.

```sh
echo 'export TODOS_CLI_PATH="$HOME/.todos_cli"' >> ~/.bashrc   # or ~/.zshrc
source ~/.bashrc
```

## 5. First run

```sh
todos-cli --version
todos-cli -y 2026 -m 12 --generate-ics
ls "$HOME/.todos_cli"
```

You should see `TODOS - 202612.md` and `TODOS - 202612.ics`.

## Upgrade

Download and verify the new tarball (steps 1–2), then replace the binary:

```sh
cp todos-cli-<new-version>-x86_64/todos-cli "$HOME/.local/bin/"
```

Your `$HOME/.todos_cli` output and customized templates are untouched.
Compare the new shipped `templates/` with yours before overwriting any
customized template.

## Uninstall

```sh
rm "$HOME/.local/bin/todos-cli"        # or: sudo rm /usr/local/bin/todos-cli
```

`$HOME/.todos_cli` (generated files and customized templates) remains;
delete it manually only if you no longer want them:

```sh
rm -rf "$HOME/.todos_cli"
```

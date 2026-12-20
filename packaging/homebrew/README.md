# Installing todos-cli with Homebrew

Yes — two ways, depending on who installs it.

## 1. Local build on this Mac (today)

```bash
cd ~/Documents/proyectos/todos-cli
make brew-local
```

That runs the M3 speed build (`make m3`), packages `dist/` into
`dist/todos-cli-<version>-macos-arm64-m3.tar.gz` (binary + `templates/`),
generates `packaging/homebrew/todos-cli.rb` pointing at that tarball with
its sha256, and `brew install`s it (or `brew reinstall`s on later runs).
Afterwards `todos-cli` is on your PATH via Homebrew, and
`brew uninstall todos-cli` removes it.

Limits: the formula url is a `file://` path in `dist/`, so this only works
on this Mac, and the formula must be regenerated after every build
(`make brew-local` does that). Templates are embedded in the binary, so the
installed CLI works from any directory; the formula also installs editable
template copies under `$(brew --prefix)/share/todos-cli/templates`.

## 2. Other machines: tap + GitHub Release asset (implemented, feature 003)

Homebrew formulae live in a tap: a Git repo named `homebrew-<name>`
(e.g. `FedericoAguirre/homebrew-tap`) with `Formula/todos-cli.rb` in it.
Users then run:

```bash
brew install FedericoAguirre/tap/todos-cli
```

The formula `url` is a stable public download — the GitHub Release asset
`todos-cli-<version>-macos-arm64.tar.gz` (speed profile,
`-C target-cpu=apple-m1`, runs on M1 and newer) — not a GitHub Actions
artifact (those expire and need auth) and not a `file://` path.

On each `v*` tag, `release.yml` renders `tap-formula.rb.tmpl` with the
version and sha256 and pushes `Formula/todos-cli.rb` to
`FedericoAguirre/homebrew-tap` via `scripts/update-tap-formula.sh`. That
step needs the `HOMEBREW_TAP_TOKEN` secret (write access to the tap repo)
and the tap repo to exist.

`homebrew/core` (plain `brew install todos-cli` for everyone) is a third
path, but it has notability and build-from-source requirements; a personal
tap is the right size for this tool.

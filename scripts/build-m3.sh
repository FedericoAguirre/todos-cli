#!/usr/bin/env bash
# Local equivalent of .github/actions/build-m3.
# Use this on the M3 Mac itself: `act` cannot run macOS jobs, so this script
# is the local path and the workflow is the CI path. Both use identical flags.
set -euo pipefail

cd "$(dirname "$0")/.."

export RUSTFLAGS="-C target-cpu=apple-m3"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-14.0}"

# Templates are embedded into the binary via include_str! in src/lib.rs,
# so they must exist at compile time. Fail early if they do not.
for f in header.md 1.md 2.md 3.md 4.md 5.md 6.md 7.md todos_due_times.csv; do
  test -f "templates/$f" || { echo "Missing templates/$f" >&2; exit 1; }
done

locked=""
[ -f Cargo.lock ] && locked="--locked"

cargo build --profile speed --target aarch64-apple-darwin $locked

mkdir -p dist/templates
find target/aarch64-apple-darwin/speed -maxdepth 1 -type f -perm +111 \
  ! -name '*.d' -exec cp {} dist/ \;
# Also ship templates/ next to the binary as an editable override.
# The binary embeds them too, so it still works if copied on its own.
cp templates/*.md templates/todos_due_times.csv dist/templates/
test -f dist/templates/header.md
test -f dist/templates/todos_due_times.csv

echo "Built for Apple M3 (binary + templates/):"
ls -lhR dist
file dist/todos-cli

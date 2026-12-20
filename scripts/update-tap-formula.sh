#!/usr/bin/env bash
# Render the Homebrew tap formula for a release and push it to
# FedericoAguirre/homebrew-tap (feature 003, automatic formula update).
#
# Usage: scripts/update-tap-formula.sh <version> <sha256-of-macos-tarball>
# Requires HOMEBREW_TAP_TOKEN: a token with write access to the tap repo.
set -euo pipefail

VERSION="${1:?usage: update-tap-formula.sh <version> <sha256>}"
SHA256="${2:?usage: update-tap-formula.sh <version> <sha256>}"
: "${HOMEBREW_TAP_TOKEN:?HOMEBREW_TAP_TOKEN is required (write access to FedericoAguirre/homebrew-tap)}"

cd "$(dirname "$0")/.."

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

git clone --depth 1 \
  "https://x-access-token:${HOMEBREW_TAP_TOKEN}@github.com/FedericoAguirre/homebrew-tap.git" \
  "$WORK/tap"

mkdir -p "$WORK/tap/Formula"
sed -e "s/__VERSION__/${VERSION}/g" -e "s/__SHA256__/${SHA256}/g" \
  packaging/homebrew/tap-formula.rb.tmpl > "$WORK/tap/Formula/todos-cli.rb"

cd "$WORK/tap"
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git add Formula/todos-cli.rb
if git diff --cached --quiet; then
  echo "Tap formula already at ${VERSION}; nothing to push."
  exit 0
fi
git commit -m "todos-cli ${VERSION}"
git push origin HEAD
echo "Tap formula updated to ${VERSION}."

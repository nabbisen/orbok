#!/usr/bin/env bash
# fetch-generator.sh — fetch flatpak-cargo-generator.py at the commit
# pinned in packaging/flatpak/generator.lock, verify its sha256 against
# the same file, and install its Python dependencies from the same
# file's own hashed requirements (HANDOFF-065 §2). Shared by
# packaging/flatpak/test/build.sh and the release-checks.yml rehearsal
# job, so the two pins (which commit, which sha256) are read from one
# place rather than duplicated.
#
# Usage: fetch-generator.sh <dest-dir>
#
# On success, <dest-dir> holds:
#   - flatpak-cargo-generator.py, verified against the pin's sha256
#   - venv/, a fresh virtualenv with the pin's Python dependencies
#     installed via --require-hashes (nothing pip would install is
#     missing a hash -- see generator.lock's own header)
#
# A sha256 mismatch stops this script before anything is installed or
# run -- the whole point of pinning: a compromised or tampered fetch at
# the pinned commit is caught here, not run.
set -euo pipefail

dest="${1:?usage: fetch-generator.sh <dest-dir>}"
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
lock="${GENERATOR_LOCK:-$repo_root/packaging/flatpak/generator.lock}"

[ -f "$lock" ] || { echo "fetch-generator.sh: missing $lock" >&2; exit 1; }

generator_commit="$(sed -n 's/^# GENERATOR_COMMIT=//p' "$lock" | head -1)"
generator_sha256="$(sed -n 's/^# GENERATOR_SHA256=//p' "$lock" | head -1)"
[ -n "$generator_commit" ] || { echo "fetch-generator.sh: no '# GENERATOR_COMMIT=...' line in $lock" >&2; exit 1; }
[ -n "$generator_sha256" ] || { echo "fetch-generator.sh: no '# GENERATOR_SHA256=...' line in $lock" >&2; exit 1; }

mkdir -p "$dest"
generator="$dest/flatpak-cargo-generator.py"
curl -fsSL -o "$generator" \
    "https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/$generator_commit/cargo/flatpak-cargo-generator.py"

actual_sha256="$(sha256sum "$generator" | awk '{print $1}')"
if [ "$actual_sha256" != "$generator_sha256" ]; then
    echo "fetch-generator.sh: flatpak-cargo-generator.py at $generator_commit has sha256 $actual_sha256, pinned to $generator_sha256 in $lock -- stopping before running it. If this commit's own content legitimately changed, re-verify by hand before moving the pin (see generator.lock's own header)." >&2
    rm -f "$generator"
    exit 1
fi
echo "fetch-generator.sh: flatpak-cargo-generator.py at $generator_commit verified ($actual_sha256)"

python3 -m venv "$dest/venv"
"$dest/venv/bin/pip" install --quiet --require-hashes -r "$lock"
echo "fetch-generator.sh: Python dependencies installed from $lock, hash-verified"

#!/usr/bin/env bash
# check-changelog-section.test.sh — self-test for
# check-changelog-section.sh (HANDOFF-068 §1).
set -euo pipefail

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "check-changelog-section.test.sh: FAILED: $1" >&2; exit 1; }

cat > "$tmp/CHANGELOG.md" <<'EOF'
# Changelog

## [Unreleased]

### Changed

- something

## [0.32.0] — 2026-12-15

### Security

- something else
EOF

bash scripts/check-changelog-section.sh 0.32.0 "$tmp/CHANGELOG.md" >/dev/null \
  || fail "(a) expected exit 0 for a version with a dated section"
echo "ok: (a) a version with a dated section is accepted"

if bash scripts/check-changelog-section.sh 0.33.0 "$tmp/CHANGELOG.md" >/dev/null 2>&1; then
  fail "(b) expected exit 1 for a version with no section at all"
fi
echo "ok: (b) a version with no section at all is refused"

if bash scripts/check-changelog-section.sh Unreleased "$tmp/CHANGELOG.md" >/dev/null 2>&1; then
  fail "(c) expected exit 1 for 'Unreleased', which is not a dated release"
fi
echo "ok: (c) 'Unreleased' itself is refused"

echo "check-changelog-section.test.sh: ok"

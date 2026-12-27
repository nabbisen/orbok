#!/usr/bin/env bash
# check-changelog-section.sh — release.yml's `verify` job (HANDOFF-068
# §1): the version being released has a dated section in CHANGELOG.md
# ("## [X.Y.Z] -- YYYY-MM-DD"), never only "## [Unreleased]".
#
#   check-changelog-section.sh <version> [<changelog>]
#
# Overridable for the self-test: positional <changelog> only.
set -euo pipefail

version="${1:-}"
changelog="${2:-CHANGELOG.md}"
[ -n "$version" ] || { echo "usage: $0 <version> [<changelog>]" >&2; exit 1; }
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "check-changelog-section: '$version' is not X.Y.Z" >&2; exit 1; }
[ -f "$changelog" ] || { echo "check-changelog-section: missing $changelog" >&2; exit 1; }

escaped="$(printf '%s' "$version" | sed 's/[.[\*^$]/\\&/g')"
if ! grep -qE "^## \[${escaped}\]" "$changelog"; then
  echo "check-changelog-section: $changelog has no '## [$version]' section" >&2
  exit 1
fi
echo "check-changelog-section: ok ($changelog has a section for $version)"

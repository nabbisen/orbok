#!/usr/bin/env bash
# check-release-date.sh — release.yml's `verify` job (Review 343 §2.1,
# Review 344 §2.5, RFC-065 §11.7): a release must not ship a metainfo
# whose newest <release date> is stale. release-checks.yml's own
# rehearsal already reports this as a warning between releases
# (legitimately stale there); this script is the separate, harder
# check that runs at tag time.
#
#   check-release-date.sh [--dry-run] [<commit>]
#
# <commit> defaults to HEAD. Without --dry-run (a real tag push), a
# metainfo release date more than 3 days from the commit's own date is
# a hard failure. With --dry-run, the same staleness is only a warning
# (RFC-068 §3.1: workflow_dispatch is always a dry run; the metainfo is
# legitimately older than HEAD between releases).
#
# Overridable for the self-test: CARGO_TOML, METAINFO, GIT_ROOT.
set -euo pipefail

dry_run=0
if [ "${1:-}" = "--dry-run" ]; then
  dry_run=1
  shift
fi
commit="${1:-HEAD}"

cargo_toml="${CARGO_TOML:-Cargo.toml}"
metainfo="${METAINFO:-packaging/flatpak/io.github.nabbisen.orbok.metainfo.xml}"
git_root="${GIT_ROOT:-.}"

git_() { git -C "$git_root" "$@"; }

version="$(awk '
  /^\[/ { s = ($0 == "[workspace.package]"); next }
  s && /^[[:space:]]*version[[:space:]]*=/ { line = $0; sub(/^[^"]*"/, "", line); sub(/".*$/, "", line); print line; exit }
' "$cargo_toml")"
[ -n "$version" ] || { echo "check-release-date: no version in [workspace.package] of $cargo_toml" >&2; exit 1; }

release_date="$(sed -n "s#.*<release version=\"${version}\" date=\"\\([^\"]*\\)\".*#\\1#p" "$metainfo" | head -1)"
[ -n "$release_date" ] || { echo "check-release-date: no <release version=\"$version\" date=\"...\"> entry in $metainfo" >&2; exit 1; }

commit_date="$(git_ show -s --format=%cd --date=short "$commit")"
diff_days=$(( ($(date -u -d "$commit_date" +%s) - $(date -u -d "$release_date" +%s)) / 86400 ))
abs_days=${diff_days#-}
summary="metainfo release date $release_date vs. commit date $commit_date: $diff_days day(s)"

if [ "$abs_days" -gt 3 ]; then
  if [ "$dry_run" -eq 1 ]; then
    echo "::warning::check-release-date: $summary -- outside the 3-day window (fine on a dry run; must not ship on a real tag)"
    exit 0
  fi
  echo "::error::check-release-date: $summary -- outside the 3-day window; RFC-065 §11.7 requires the metainfo's newest release to be current at tag time" >&2
  exit 1
fi

echo "check-release-date: ok ($summary)"

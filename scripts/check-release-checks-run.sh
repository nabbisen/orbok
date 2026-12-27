#!/usr/bin/env bash
# check-release-checks-run.sh — release.yml's `verify` job (HANDOFF-068
# §1): a real `release-checks.yml` run (Task 155 / HANDOFF-065) already
# succeeded for the exact commit being released, so a tag is never the
# first time that commit's Flatpak/metadata/licence checks ran.
#
# release-checks.yml's own `run-name:` is "Release checks @ <commit>" --
# the only field the REST API exposes that names the dispatch's own
# `candidate_commit` input, so that is what is matched here.
#
#   check-release-checks-run.sh <repo> <commit> [--dry-run]
#
# On a real tag push (no --dry-run), no successful run is a hard
# failure. On --dry-run (workflow_dispatch), it is only a notice --
# RFC-068's dry run never requires a secret or a real dispatch of
# another workflow to pass.
#
# Overridable for the self-test: GH (the `gh` binary to call).
set -euo pipefail

repo="${1:-}"
commit="${2:-}"
dry_run=0
[ "${3:-}" = "--dry-run" ] && dry_run=1
[ -n "$repo" ] && [ -n "$commit" ] || {
  echo "usage: $0 <repo> <commit> [--dry-run]" >&2
  exit 1
}

gh_cmd="${GH:-gh}"
name="Release checks @ ${commit}"

conclusion="$("$gh_cmd" api "repos/${repo}/actions/workflows/release-checks.yml/runs" \
  --jq ".workflow_runs[] | select(.name == \"${name}\") | .conclusion" 2>/dev/null | head -1)"

if [ "$conclusion" = "success" ]; then
  echo "check-release-checks-run: ok (a successful release-checks.yml run exists for $commit)"
  exit 0
fi

message="check-release-checks-run: no successful release-checks.yml run found for $commit (looked for a run named '$name')"
if [ "$dry_run" -eq 1 ]; then
  echo "::notice::$message -- not a failure on a dry run"
  exit 0
fi
echo "::error::$message -- dispatch release-checks.yml for this commit first" >&2
exit 1

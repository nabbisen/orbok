#!/usr/bin/env bash
# check-release-authorization.sh — release.yml's `verify` job (HANDOFF-068
# §1, RFC-068 §3.2): a release tag is annotated, carries the owner's own
# authorization line, and names a commit that is actually on `main` --
# never an unreviewed branch nobody else has seen.
#
#   check-release-authorization.sh <tag-ref> [<base-ref>]
#
# <base-ref> defaults to origin/main. Three checks, in order:
#   1. `git cat-file -t <tag-ref>` is `tag` -- a lightweight tag (a bare
#      ref to a commit) carries no message at all, so it could never
#      hold the authorization line below.
#   2. The tag's own message has a line matching exactly
#      `Authorized: <YYYY-MM-DD> (Owner Task <N>)` -- the architect's
#      own record of the owner's authorization, written before the tag.
#   3. `git merge-base --is-ancestor <tag-ref>^{commit} <base-ref>` --
#      the tagged commit is reachable from `main`, so no code the base
#      branch never saw is ever released.
#
# Overridable for the self-test: GIT_ROOT.
set -euo pipefail

tag_ref="${1:-}"
base_ref="${2:-origin/main}"
git_root="${GIT_ROOT:-.}"
[ -n "$tag_ref" ] || { echo "usage: $0 <tag-ref> [<base-ref>]" >&2; exit 1; }

git_() { git -C "$git_root" "$@"; }

type="$(git_ cat-file -t "$tag_ref" 2>&1)" || {
  echo "check-release-authorization: $tag_ref does not exist" >&2
  exit 1
}
if [ "$type" != "tag" ]; then
  echo "check-release-authorization: $tag_ref is not an annotated tag (git cat-file -t says '$type') -- a lightweight tag carries no message, so it cannot hold the authorization line" >&2
  exit 1
fi

# Task 163 §7: `git tag -l --format=...` takes its argument as a name
# *pattern* matched against bare tag names -- a full ref like
# `refs/tags/0.33.0` never matches, silently yielding an empty message and
# a wrong "no Authorized line" failure. `for-each-ref` takes a real ref
# instead, so the tag name is normalized to its bare form first and
# re-prefixed, accepting both `0.33.0` and `refs/tags/0.33.0`.
tag_name="${tag_ref#refs/tags/}"
message="$(git_ for-each-ref --format='%(contents)' "refs/tags/$tag_name")"
if ! grep -qE '^Authorized: [0-9]{4}-[0-9]{2}-[0-9]{2} \(Owner Task [0-9]+\)$' <<<"$message"; then
  echo "check-release-authorization: $tag_ref's message has no 'Authorized: <date> (Owner Task NNN)' line" >&2
  exit 1
fi

if ! git_ merge-base --is-ancestor "${tag_ref}^{commit}" "$base_ref" 2>/dev/null; then
  echo "check-release-authorization: $tag_ref's commit is not an ancestor of $base_ref" >&2
  exit 1
fi

echo "check-release-authorization: ok ($tag_ref: annotated, authorized, an ancestor of $base_ref)"
